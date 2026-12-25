//! Tensorlake sandboxes as hosts: the account, recipes, and the hosts'
//! lifecycle against the API.
//!
//! Farhelm creates and manages Tensorlake sandboxes through Tensorlake's REST
//! API, with an API key the user pastes into Settings → Tensorlake, and
//! reaches them over Tensorlake's ssh gateway with an ssh key of its own.
//! This module owns both credentials and the API client:
//!
//! - [`api`]: the [`TensorlakeApi`] trait every caller uses, its types, and
//!   the error classification; [`http`] is the production implementation and
//!   [`e2e`] a filesystem-controlled fake that tests use.
//! - [`config`]: the stored account row (the API key and the "create
//!   sandboxes without asking" choice) and the helm tag.
//! - [`ssh_key`]: Farhelm's own ssh key pair, generated when the user asks.
//! - The [`Tensorlake`] service and the `/api/tensorlake` routes below, which
//!   follow the ntfy settings' write-only rule: no reply ever carries the key.
//! - [`crate::environment::recipes`] owns the shared catalog and its routes
//!   under `/api/tensorlake/recipes`. The build route stays here.
//! - [`build`]: snapshot builds of managed recipes, which run their scripts
//!   ([`build_script`]) in a builder sandbox through [`shell`] over ssh with
//!   Farhelm's Tensorlake ssh options ([`ssh`]).
//! - [`prepared`]: the provisioning-owned checkpoint installer contract and the
//!   install coordinates carried to new hosts. The build registry owns its jobs.
//! - [`reach`]: which key reaches which recorded sandbox and snapshot, and what
//!   an answer therefore proves; [`key_check`] asks that about a key before it
//!   is saved.
//! - [`hosts`]: what a Tensorlake host needs from the API once it exists: the
//!   status check before every dial, and removal, which deletes the sandbox.
//!   It implements the shared [`crate::environment::EnvironmentProvider`] seam.
//!   The host model itself (`HostKind::Tensorlake` and its columns) is in
//!   [`crate::store`]; its ssh connections use the same [`ssh`] options as
//!   the builder.
//!
//! Host creation is an outer provisioning plan in [`crate::provisioning`].
//! [`lifecycle`] retains the provider's explicit Suspend/Resume ordering under
//! the shared environment dispatcher.
//! [`tunnels`] ties recipe forwards to each connected actor's lifetime;
//! [`orphans`] lists reserved-name sandboxes with no owner on this helm and
//! deletes one only on an explicit request.

#[cfg(test)]
pub(crate) mod accounts;
pub(crate) mod api;
pub(crate) mod build;
pub(crate) mod build_script;
pub(crate) mod config;
pub(crate) mod e2e;
pub(crate) mod hosts;
mod http;
pub(crate) mod key_check;
pub(crate) mod lifecycle;
pub(crate) mod orphans;
pub(crate) mod prepared;
pub(crate) mod reach;
pub(crate) mod records;
pub(crate) mod shell;
pub(crate) mod ssh;
pub(crate) mod ssh_key;
pub(crate) mod tunnels;

#[cfg(test)]
mod tests;

use crate::environment::build::RecipeBuilds;
use crate::{AppState, store::HelmStore};
use api::{ApiKey, Offline, TensorlakeApi, TensorlakeError, list_all_sandboxes_by};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use build::BuildTimings;
use config::{SaveError, helm_tag};
use farhelm_proto::tensorlake::{SaveSettings, Settings, SshKeyStatus, TestResult};
use farhelm_proto::text::sentence_gap;
use shell::{OfflineShell, SandboxShell, SshSandboxShell};
use ssh_key::SshKeyStore;
use std::{path::Path, sync::Arc};

/// The helm's Tensorlake account: its stored configuration, the API client,
/// and Farhelm's ssh key. Cheap to clone; every clone shares one client and
/// one key-generation lock.
#[derive(Clone)]
pub(crate) struct Tensorlake(Arc<Inner>);

struct Inner {
    store: HelmStore,
    delivery: Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
    api: Arc<dyn TensorlakeApi>,
    /// `None` for a helm built without a state directory (the test seam
    /// [`AppState::with_provisioning`]), which has nowhere to keep a key.
    ssh_keys: Option<Arc<SshKeyStore>>,
    /// The commands builds run in sandboxes: ssh, or a fake. Kept here only
    /// so the test seams can rebuild the registry around a new API.
    #[cfg(test)]
    shell: Arc<dyn SandboxShell>,
    /// The shared registry. Its snapshot jobs use this service’s API and key.
    builds: Arc<RecipeBuilds>,
    /// Kept when test seams replace API or shell; preparation must keep its
    /// selected backend instead of silently falling back to an offline installer.
    #[cfg(test)]
    preparer: Arc<dyn prepared::SnapshotPreparer>,
    /// Forwards are read here and owned by the connected actors' leases.
    tunnels: tunnels::Tunnels,
    /// A fake serving connected tunnels from the same sandbox model as the
    /// API. Production leaves it `None`; only the tunnel tests that inject
    /// [`e2e::E2eTensorlake`] through `Inner::new` set one.
    tunnel_fake: Option<Arc<e2e::E2eTensorlake>>,
    /// Explicit orphan deletions outlive the requesting component. Only
    /// successful snapshot cleanup removes their retry context.
    orphan_cleanups: orphans::Cleanups,
}

impl Inner {
    /// Assemble the service, with a build registry over the same API,
    /// shell and key.
    fn new(
        store: HelmStore,
        api: Arc<dyn TensorlakeApi>,
        shell: Arc<dyn SandboxShell>,
        ssh_keys: Option<Arc<SshKeyStore>>,
        tunnel_fake: Option<Arc<e2e::E2eTensorlake>>,
        delivery: Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
        preparer: Arc<dyn prepared::SnapshotPreparer>,
    ) -> Self {
        let builds = Arc::new(RecipeBuilds::new(
            store.clone(),
            Arc::clone(&api),
            Arc::clone(&shell),
            ssh_keys.clone(),
            BuildTimings::default(),
            Arc::clone(&preparer),
            farhelm_proto::BUILD_VERSION.to_string(),
        ));
        Self {
            store,
            delivery,
            api,
            ssh_keys,
            #[cfg(test)]
            shell,
            builds,
            #[cfg(test)]
            preparer,
            tunnels: tunnels::Tunnels::default(),
            tunnel_fake,
            orphan_cleanups: orphans::Cleanups::default(),
        }
    }
}

impl Tensorlake {
    /// The API used by host creation, shared with status checks and builds.
    pub(crate) fn api(&self) -> &dyn TensorlakeApi {
        self.0.api.as_ref()
    }

    /// Generate the helm's key during an explicit add probe, before billing.
    pub(crate) async fn ensure_host_key(&self) -> Result<(), String> {
        self.create_ssh_key().await
    }
    /// The helm's service as `AppState::new` builds it: the real API and
    /// ssh shell, and the ssh key under `<state>/tensorlake/`.
    ///
    /// Test builds never reach Tensorlake: their API is offline unless a
    /// test injects one ([`Self::with_api`]).
    pub(crate) fn production_with_delivery(
        store: HelmStore,
        state_dir: &Path,
        delivery: Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
        preparer: Arc<dyn prepared::SnapshotPreparer>,
    ) -> anyhow::Result<Self> {
        let (api, shell): ProductionSeams = if cfg!(test) {
            (Arc::new(Offline::test()), Arc::new(OfflineShell))
        } else {
            production_seams()?
        };
        let tensorlake_dir = tensorlake_dir(state_dir)?;
        Ok(Self(Arc::new(Inner::new(
            store,
            api,
            shell,
            Some(Arc::new(SshKeyStore::new(tensorlake_dir))),
            None,
            delivery,
            preparer,
        ))))
    }

    /// A service that can neither reach Tensorlake nor keep a key: what a
    /// helm assembled without a state directory holds until `AppState::new`
    /// replaces it with the production one.
    #[cfg(test)]
    pub(crate) fn detached(store: HelmStore) -> Self {
        let delivery =
            crate::provisioning::credential_delivery::CredentialDelivery::detached(store.clone());
        Self::detached_with_delivery(store, delivery)
    }

    /// An injected provisioning service supplies file operations while API and
    /// key storage remain offline until their own test seams are selected.
    pub(crate) fn detached_with_delivery(
        store: HelmStore,
        delivery: Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
    ) -> Self {
        Self(Arc::new(Inner::new(
            store,
            Arc::new(Offline::test()),
            Arc::new(OfflineShell),
            None,
            None,
            delivery,
            Arc::new(prepared::UnavailablePreparer),
        )))
    }

    /// The same service with another API behind it, for tests that point
    /// the client at a stub server or a scripted fake. Builds get the new
    /// API too; running builds stay with the old service.
    #[cfg(test)]
    pub(crate) fn with_api(&self, api: Arc<dyn TensorlakeApi>) -> Self {
        Self(Arc::new(Inner::new(
            self.0.store.clone(),
            api,
            Arc::clone(&self.0.shell),
            self.0.ssh_keys.clone(),
            None,
            Arc::clone(&self.0.delivery),
            Arc::clone(&self.0.preparer),
        )))
    }

    /// The same service with another sandbox shell behind its builds, for
    /// tests that script what a build's commands answer.
    #[cfg(test)]
    pub(crate) fn with_shell(&self, shell: Arc<dyn SandboxShell>) -> Self {
        Self(Arc::new(Inner::new(
            self.0.store.clone(),
            Arc::clone(&self.0.api),
            shell,
            self.0.ssh_keys.clone(),
            None,
            Arc::clone(&self.0.delivery),
            Arc::clone(&self.0.preparer),
        )))
    }

    /// The same service with `keygen` writing Farhelm's ssh key, in the same
    /// key directory, for tests that stand in for `ssh-keygen`. A service
    /// without a key store keeps none.
    #[cfg(test)]
    pub(crate) fn with_keygen(&self, keygen: Arc<dyn ssh_key::Keygen>) -> Self {
        let keys = self.0.ssh_keys.as_ref().map(|keys| {
            Arc::new(SshKeyStore::with_keygen(
                keys.tensorlake_dir().to_path_buf(),
                keygen,
            ))
        });
        Self(Arc::new(Inner::new(
            self.0.store.clone(),
            Arc::clone(&self.0.api),
            Arc::clone(&self.0.shell),
            keys,
            None,
            Arc::clone(&self.0.delivery),
            Arc::clone(&self.0.preparer),
        )))
    }

    /// Podman and snapshot jobs use the same admission and deletion guards.
    pub(crate) fn builds(&self) -> &Arc<RecipeBuilds> {
        &self.0.builds
    }

    /// Select one fixture's installer and delivery/backend together. Creation
    /// uses that backend for gateway readiness after Running, so replacing
    /// only preparation would silently lose the fixture's readiness oracle.
    /// Already-running jobs stay with the old registry, as with other seams.
    #[cfg(test)]
    pub(crate) fn with_preparer(
        &self,
        preparer: Arc<dyn prepared::SnapshotPreparer>,
        delivery: Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
    ) -> Self {
        Self(Arc::new(Inner::new(
            self.0.store.clone(),
            Arc::clone(&self.0.api),
            Arc::clone(&self.0.shell),
            self.0.ssh_keys.clone(),
            self.0.tunnel_fake.clone(),
            delivery,
            preparer,
        )))
    }

    /// Settings/key tests need the ordinary key directory, without any file
    /// delivery backend or second production environment selection.
    #[cfg(test)]
    pub(crate) fn production(store: HelmStore, state_dir: &Path) -> anyhow::Result<Self> {
        let delivery =
            crate::provisioning::credential_delivery::CredentialDelivery::detached(store.clone());
        Self::production_with_delivery(
            store,
            state_dir,
            delivery,
            Arc::new(prepared::UnavailablePreparer),
        )
    }

    /// Setup, host presentation and replacement routes share the connect hook's
    /// lifetime tracking and backend rather than constructing another service.
    pub(crate) fn credential_delivery(
        &self,
    ) -> &Arc<crate::provisioning::credential_delivery::CredentialDelivery> {
        &self.0.delivery
    }

    /// Live forwarding health, absent outside a connected phase.
    pub(crate) fn tunnel_view(
        &self,
        host: crate::store::HostId,
    ) -> Option<farhelm_proto::TunnelView> {
        self.0.tunnels.view(host)
    }

    /// The registration command and key creation must use the same tag.
    /// A registry lookup failure gets the same local diagnostic on both paths.
    async fn registration_tag(&self) -> anyhow::Result<String> {
        let namespace = self
            .0
            .store
            .registry_namespace()
            .await
            .inspect_err(|error| {
                crate::store::warn_storage("could not read this helm's registry", error);
            })?;
        Ok(helm_tag(&namespace))
    }

    /// The settings snapshot the routes return. Read-only: it reports
    /// Farhelm's ssh key as it is on disk and never creates one, so opening
    /// Settings (which mounts every section) leaves no credential behind for
    /// someone who never uses Tensorlake. Generation happens on an explicit
    /// Settings request or as part of an add probe.
    pub(crate) async fn settings(&self) -> anyhow::Result<Settings> {
        let config = self.0.store.tensorlake_config().await?;
        let tag = self.registration_tag().await?;
        let ssh_key = match &self.0.ssh_keys {
            None => no_key_store(),
            Some(keys) => match keys.read().await {
                Ok(Some(key)) => ready(key, &tag),
                Ok(None) => SshKeyStatus::NotCreated,
                Err(reason) => SshKeyStatus::Unavailable { reason },
            },
        };
        Ok(Settings {
            api_key_set: config.api_key.is_some(),
            create_without_asking: config.create_without_asking,
            helm_tag: tag,
            ssh_key,
        })
    }

    /// Generate Farhelm's ssh key if this helm has none, on the user's
    /// explicit request from Settings. An existing key is kept as it is:
    /// replacing it would break a registration the user already made.
    async fn create_ssh_key(&self) -> Result<(), String> {
        let Some(keys) = &self.0.ssh_keys else {
            return Err("this helm keeps no SSH key for Tensorlake".into());
        };
        let tag = self
            .registration_tag()
            .await
            .map_err(|_| "could not read this helm's registry".to_string())?;
        keys.ensure(&key_name(&tag)).await.map(|_| ())
    }

    /// Prove the saved key works by listing the account's sandboxes, giving
    /// up at `reply_by` (see [`list_all_sandboxes_by`]).
    async fn test(&self, reply_by: tokio::time::Instant) -> Result<TestResult, TestFailure> {
        let config = self
            .0
            .store
            .tensorlake_config()
            .await
            .map_err(|_| TestFailure::Storage)?;
        let key: ApiKey = config.api_key().ok_or(TestFailure::NoKey)?;
        let sandboxes = list_all_sandboxes_by(reply_by, self.0.api.as_ref(), &key)
            .await
            .map_err(TestFailure::Api)?;
        Ok(TestResult {
            sandboxes: sandboxes.len() as u64,
        })
    }
}

/// The helm's Tensorlake directory, `<state>/tensorlake`, made absolute: the
/// one place it is computed. Farhelm's ssh key ([`ssh_key`]) and the
/// gateway's known_hosts file ([`ssh`]) live in it, and every user of either
/// (the key store, the snapshot builder, a host's connections) finds them
/// through here, so they cannot disagree about where the files are.
/// Absolute because the registration command names the public key by path,
/// and an ssh option naming a relative path would mean something else in
/// another working directory; it also never starts with `~`, which ssh
/// would expand.
pub(crate) fn tensorlake_dir(state_dir: &Path) -> std::io::Result<std::path::PathBuf> {
    Ok(std::path::absolute(state_dir)?.join("tensorlake"))
}

/// The name the key gets in the user's Tensorlake key list, and its comment:
/// the tag says which helm it belongs to when several share one account.
fn key_name(tag: &str) -> String {
    format!("farhelm-{tag}")
}

/// The state a helm without a key store reports.
fn no_key_store() -> SshKeyStatus {
    SshKeyStatus::Unavailable {
        reason: "this helm keeps no SSH key for Tensorlake".into(),
    }
}

/// An existing key as the UI shows it, with its registration command.
///
/// The command carries the public key's text rather than its file's path,
/// which `tl sbx ssh keys add` accepts too: the old browser client often showed Settings
/// on another machine than the helm, and a path would only mean
/// something on the helm's machine. The key line is quoted as one shell word.
fn ready(key: ssh_key::SshKey, tag: &str) -> SshKeyStatus {
    let name = key_name(tag);
    SshKeyStatus::Ready {
        register_command: format!(
            "tl sbx ssh keys add --name {name} {}",
            shell_words::quote(&key.public_key)
        ),
        public_key: key.public_key,
        public_key_path: key.public_key_path.to_string_lossy().into_owned(),
        name,
    }
}

/// The API client and the sandbox shell, chosen together.
type ProductionSeams = (Arc<dyn TensorlakeApi>, Arc<dyn SandboxShell>);

/// The real client and ssh.
fn production_seams() -> anyhow::Result<ProductionSeams> {
    let shell = Arc::new(SshSandboxShell::new());
    match http::HttpTensorlake::production() {
        Ok(client) => Ok((Arc::new(client), shell)),
        // A machine whose TLS setup cannot build a client (no CA bundle,
        // say) still serves everything else; Tensorlake calls then fail
        // with a reason that names the likely fix.
        Err(error) => {
            tracing::warn!(%error, "the Tensorlake HTTP client could not be built");
            Ok((Arc::new(Offline::no_client()), shell))
        }
    }
}

/// Why Test did not list sandboxes.
enum TestFailure {
    NoKey,
    Storage,
    Api(TensorlakeError),
}

/// GET never serializes the stored key.
pub(crate) async fn get(State(state): State<Arc<AppState>>) -> Response {
    match state.tensorlake.settings().await {
        Ok(settings) => axum::Json(settings).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not read Tensorlake settings",
        )
            .into_response(),
    }
}

/// Reject malformed JSON with a fixed body: axum's usual diagnostic can quote
/// a submitted string, which is unsafe for a request that carries a key.
pub(crate) async fn put(
    State(state): State<Arc<AppState>>,
    body: Result<axum::Json<SaveSettings>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Ok(axum::Json(save)) = body else {
        return (StatusCode::BAD_REQUEST, "invalid Tensorlake settings").into_response();
    };
    match state.store.save_tensorlake_config(save).await {
        Ok(_) => {
            // Both key availability and the saved opt-out affect creation offers.
            state.manager.events().bump();
            get(State(state)).await
        }
        Err(SaveError::Invalid(reason)) => (StatusCode::BAD_REQUEST, reason).into_response(),
        Err(SaveError::Storage) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not save Tensorlake settings",
        )
            .into_response(),
    }
}

/// Create Farhelm's ssh key on the user's request and answer the new
/// snapshot. A failure is the reason, for display; an existing key is kept.
///
/// It answers within the host reply bound
/// ([`crate::sessions::HOST_REPLY_BOUND`]), as every route the GUI sends that
/// can wait does: `ssh-keygen` may run for up to its own 30-second bound, and
/// the GUI's channel resets the window when a command stays unanswered for 30
/// seconds. The generation runs on a task of its own and carries on past a
/// timeout reply, which is a 504 saying so; the settings read reports no key
/// until the pair is in place, and a Create sent again meanwhile waits for the
/// running generation and answers its key ([`ssh_key::SshKeyStore::ensure`]).
/// A generation that fails after the reply is only logged and leaves no key,
/// so the next Create generates again.
pub(crate) async fn create_ssh_key(State(state): State<Arc<AppState>>) -> Response {
    crate::sessions::within_host_reply_bound_saying(
        async move {
            if let Err(reason) = state.tensorlake.create_ssh_key().await {
                return (StatusCode::INTERNAL_SERVER_ERROR, reason).into_response();
            }
            state.manager.events().bump();
            get(State(state)).await
        },
        format!(
            "Farhelm's SSH key was not ready within {} seconds; its creation carries on. Select \
             Create SSH key again in a few seconds to show the key",
            crate::sessions::HOST_REPLY_BOUND.as_secs()
        ),
    )
    .await
}

/// One user-initiated listing with the saved key. Its reply says how many
/// sandboxes the key can see, or why it could not list them; neither ever
/// carries the key. It answers within the host reply bound, counted from
/// here: a Tensorlake that has not finished the listing by then gets the same
/// 502 as any other unanswered call, saying it did not answer within 20
/// seconds. The stored key's read counts against the bound, but nothing
/// bounds that local read itself.
pub(crate) async fn test(State(state): State<Arc<AppState>>) -> Response {
    let reply_by = tokio::time::Instant::now() + crate::sessions::HOST_REPLY_BOUND;
    match state.tensorlake.test(reply_by).await {
        Ok(result) => axum::Json(result).into_response(),
        Err(TestFailure::NoKey) => (
            StatusCode::BAD_REQUEST,
            "save an API key before testing it",
        )
            .into_response(),
        Err(TestFailure::Storage) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not read Tensorlake settings",
        )
            .into_response(),
        Err(TestFailure::Api(error @ TensorlakeError::Auth { .. })) => (
            StatusCode::BAD_GATEWAY,
            format!(
                "{error}{}Check that the key belongs to the Tensorlake project you want sandboxes in, or paste a new one.",
                sentence_gap(&error.to_string())
            ),
        )
            .into_response(),
        Err(TestFailure::Api(error)) => {
            (StatusCode::BAD_GATEWAY, error.to_string()).into_response()
        }
    }
}
