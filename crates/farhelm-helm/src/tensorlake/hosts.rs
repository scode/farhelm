//! Tensorlake hosts against Tensorlake's API. Setup and session launches
//! share the wait for a new sandbox in [`Tensorlake::create_recorded`].
//! Once set up, the host checks its sandbox before every dial. Removing
//! the host deletes the sandbox.
//!
//! A Tensorlake host is an ssh host whose machine Farhelm created (see
//! [`crate::store::HostKind::Tensorlake`]). Two things about that machine are
//! only knowable from Tensorlake:
//!
//! - Whether it is running. A suspended sandbox refuses new ssh connections
//!   and hangs new sessions on an old one. Keep Suspending and Suspended
//!   distinct in [`Tensorlake::check_sandbox`] for R-7KD19 and R-EGQGR.
//! - How to make it stop billing. Removing the host terminates the sandbox and
//!   deletes the snapshots it left behind, except a recipe's base, before the
//!   row is forgotten ([`EnvironmentProvider::destroy`]); the store refuses to
//!   forget the row without the proof this returns.

use super::Tensorlake;
use super::api::{
    ApiKey, SandboxStatus, SnapshotList, StatusPolls, TensorlakeApi, TensorlakeError,
};
use super::reach::{Settled, Unconfirmed, Unsettled, find_recorded, may_still_appear, settle};
use crate::environment::{
    AskAgain, ConnectedResources, Destroyed, EnvironmentBinding, EnvironmentProvider,
    EnvironmentStatus, ProviderHandle, StatusReason, StatusUnanswered,
    build::{SnapshotClaim, SnapshotProtection},
    tensorlake_creation,
};
use crate::store::{HostId, HostRow};
use anyhow::Context as _;
use farhelm_proto::ErrorKind;
use farhelm_proto::text::sentence_gap;
use std::time::Duration;

/// Only the provider can select this source under its publication lock.
/// Moving it into create holds exclusion through the first Running answer.
pub(crate) struct PreparedSandbox {
    snapshot: super::prepared::PreparedSnapshot,
    guard: tokio::sync::OwnedMutexGuard<()>,
}

/// Setup can find the sandbox while deciding whether it needs a snapshot.
/// Keep that answer with the key that reached it. A negative answer, on
/// the other hand, can go stale while the snapshot is being prepared.
pub(crate) enum SandboxInput {
    Found(ApiKey, Box<super::api::SandboxInfo>),
    Lookup(Option<super::api::SandboxSource>),
}

impl From<Option<super::api::SandboxSource>> for SandboxInput {
    fn from(source: Option<super::api::SandboxSource>) -> Self {
        Self::Lookup(source)
    }
}

/// How long the status check before a dial may take. Shorter than the
/// client's own call timeout because it runs inside the actor's 20-second
/// attempt budget, which the dial itself needs most of. A check that runs
/// out of time counts as "Tensorlake could not answer", which dials anyway.
const STATUS_CHECK_TIMEOUT: Duration = Duration::from_secs(10);

/// The bound on each API call a removal makes, and on each read of
/// [`wait_until_terminated`]. A sandbox can have many snapshots, so the
/// cleanup as a whole can outlast the reply to the user.
const REMOVAL_CALL_TIMEOUT: Duration = Duration::from_secs(20);

/// How long [`wait_until_terminated`] waits for Tensorlake to report the
/// sandbox terminated before giving up (the caller's record stays, and
/// repeating the removal or cleanup resumes). Waiting at all matters: a
/// suspend that was in flight when the sandbox was terminated can still be
/// writing its snapshot, and sweeping before it exists would leave that
/// snapshot billing.
const TERMINATION_WAIT: Duration = Duration::from_secs(30);

/// How often [`wait_until_terminated`] asks whether the sandbox has terminated.
const TERMINATION_POLL: Duration = Duration::from_secs(1);

/// Evidence for removing one host row. Only this provider can attest to
/// remote cleanup. Registration rollback and local removal instead rely on
/// the absence of both ownership records (R-YER9T).
#[derive(Debug)]
pub(crate) struct SandboxDeleted {
    host: HostId,
}

impl SandboxDeleted {
    /// The caller established that the row has neither an ID nor a pending
    /// create. A definite refusal can leave it in this state too.
    pub(crate) fn never_created(host: HostId) -> Self {
        Self { host }
    }

    /// Issue successful-cleanup evidence only after the provider confirms it.
    fn attest(host: HostId) -> Self {
        Self { host }
    }

    /// Bind the shared removal gate to this proof's original registry row.
    pub(crate) fn host(&self) -> HostId {
        self.host
    }
}

/// A sandbox host's deletion that no saved key can confirm (R-ZSN74). The host
/// stays, and this type is the only thing that lets the user forget it: an
/// outage, or a create that may still appear, is never one.
///
/// Its text is for every place that cannot ask, such as a session's Delete or
/// **Retry**, and so names the one that can. **Delete sandbox** itself shows
/// only [`Self::reason`].
#[derive(Debug, thiserror::Error)]
#[error(
    "{reason}{}To delete this sandbox, save a key that can see it in Settings → Tensorlake and try again. To forget it \
     without confirming deletion, use Delete sandbox in Hosts.",
    sentence_gap(.reason)
)]
pub(crate) struct DeletionUnconfirmed {
    host: HostId,
    reason: String,
}

impl DeletionUnconfirmed {
    fn error(host: HostId, sandbox: &str, why: &Unconfirmed) -> anyhow::Error {
        anyhow::Error::new(Self {
            host,
            reason: why.reason(&format!("sandbox {sandbox}")),
        })
    }

    pub(crate) fn host(&self) -> HostId {
        self.host
    }

    /// Why, as a sentence. It ends with a period only if Tensorlake's own words do.
    pub(crate) fn reason(&self) -> &str {
        &self.reason
    }
}

/// Translate vendor states once, at the provider boundary. Suspending already
/// forbids dialing, while pending/snapshotting remain ordinary ladder failures.
pub(crate) fn environment_status(
    sandbox: &str,
    status: SandboxStatus,
    error_details: Option<String>,
) -> EnvironmentStatus {
    match status {
        SandboxStatus::Running => EnvironmentStatus::Running,
        SandboxStatus::Suspending => EnvironmentStatus::Suspending,
        SandboxStatus::Suspended => EnvironmentStatus::Suspended {
            resume_failed: None,
        },
        SandboxStatus::ResumeFailed => EnvironmentStatus::Suspended {
            resume_failed: Some(
                error_details.unwrap_or_else(|| "Tensorlake gave no reason".into()),
            ),
        },
        SandboxStatus::Pending => EnvironmentStatus::Changing(StatusReason::retrying(format!(
            "sandbox {sandbox} is starting"
        ))),
        SandboxStatus::Snapshotting => EnvironmentStatus::Changing(StatusReason::retrying(
            format!("sandbox {sandbox} is taking a snapshot"),
        )),
        SandboxStatus::Unknown => EnvironmentStatus::Unknown(StatusReason::retrying(format!(
            "sandbox {sandbox} is in a state Farhelm does not know"
        ))),
        SandboxStatus::Terminated => missing(sandbox),
    }
}

/// Tensorlake terminated the sandbox and says so, which is definitive under
/// any key. "Not found" is not: see [`not_found`].
pub(crate) fn missing(sandbox: &str) -> EnvironmentStatus {
    EnvironmentStatus::Missing(removal_remedy(sandbox))
}

/// Tensorlake has no record of the sandbox, asked with a key that would have
/// seen it ([`super::reach`]). This is kept apart from [`missing`] because only
/// the caller knows whether a create is outstanding.
pub(crate) fn not_found(sandbox: &str) -> EnvironmentStatus {
    EnvironmentStatus::NotFound(removal_remedy(sandbox))
}

/// The last failed attempt can outlive the evidence while a new dial
/// is pending. Tie its advice to the current status in Hosts (R-08DR0).
fn removal_remedy(sandbox: &str) -> StatusReason {
    StatusReason {
        host: format!(
            "Tensorlake reported that sandbox {sandbox} no longer exists (terminated or deleted outside Farhelm). \
             Delete this host only if Hosts still says the sandbox no longer exists."
        ),
        launch: Some(gone(sandbox)),
    }
}

/// Setup and first launch agree on what happened, but only setup keeps the
/// entry whose removal it recommends.
fn gone(sandbox: &str) -> String {
    format!(
        "Tensorlake no longer has sandbox {sandbox} (it was terminated or deleted outside Farhelm)"
    )
}

const DELETE_HOST: &str = "Delete this host to remove it from the list";

/// Setup found the sandbox suspended or on its way there.
///
/// A type of its own because the failure path acts on it: it lets status
/// checks go on, so that Hosts can show the suspension and offer Resume, where
/// any other failed first setup keeps the connection held (R-W601X).
///
/// The texts are for setup, which keeps the sandbox for Resume and appends its
/// own instruction to run setup again. That includes a rerun on a sandbox that
/// a failed session launch left behind. A launch says [`during_launch`]'s.
#[derive(Clone, Copy, Debug, thiserror::Error)]
pub(crate) enum SandboxSuspended {
    #[error("The sandbox is suspended. Resume it first")]
    Suspended,
    #[error("The sandbox is suspending. Wait for it to finish, then resume it")]
    Suspending,
}

/// A failure whose text already names the next step.
///
/// Setup adds "run setup again" to an error that names no step, so this type
/// is what keeps that advice away where it can't help, or would come twice.
/// `complete_advice` in `provisioning/tensorlake_add.rs` lists the few other
/// errors with a step of their own.
///
/// Shown as it is, the text is for setup, which keeps the host, so its next
/// step can name it. A session launch replaces that step ([`during_launch`]).
/// Who is running decides, not who owns the sandbox: setup can run again on a
/// sandbox that a failed launch left behind, and then keeps it.
#[derive(Debug, thiserror::Error)]
#[error("{what}{}{next}", sentence_gap(.what))]
pub(crate) struct FailedWithNextStep {
    pub(crate) what: String,
    pub(crate) next: &'static str,
}

/// The sandbox recorded for this host no longer exists. It is never replaced
/// by a new one (R-10Y8Q), so all that is left is to delete the host.
fn recorded_sandbox_gone(sandbox: &str) -> FailedWithNextStep {
    FailedWithNextStep {
        what: gone(sandbox),
        next: DELETE_HOST,
    }
}

/// What Tensorlake's answer to a lookup by name means for a host's status. See
/// [`Tensorlake::check_sandbox`] for the rule.
fn judged_status(
    binding: &crate::store::TensorlakeBinding,
    key: &ApiKey,
    answer: Result<super::api::SandboxInfo, TensorlakeError>,
) -> Result<EnvironmentStatus, StatusUnanswered> {
    let sandbox = binding.sandbox.as_str();
    match answer {
        Ok(info) if binding.sandbox_id.as_ref().is_some_and(|id| *id != info.id) => {
            Err(out_of_sight(sandbox, AskAgain::Later))
        }
        Ok(info) => Ok(environment_status(sandbox, info.status, info.error_details)),
        // Nothing was ever recorded there, so setup is what can help.
        Err(TensorlakeError::NotFound { .. })
            if binding.sandbox_id.is_none() && binding.pending_create_at.is_none() =>
        {
            Err(out_of_sight(sandbox, AskAgain::Later))
        }
        Err(TensorlakeError::NotFound { .. })
            if binding.key.as_ref() == Some(&key.fingerprint()) =>
        {
            Ok(not_found(sandbox))
        }
        Err(TensorlakeError::NotFound { .. }) => {
            Err(out_of_sight(sandbox, AskAgain::WithAnotherKey))
        }
        Err(error) => Err(unanswered(error.to_string())),
    }
}

/// Setup could not settle what became of the host's recorded sandbox. Only a
/// key that reaches it can, so running setup again under this one would end
/// here again.
pub(crate) fn unsettled_setup(sandbox: &str, unsettled: Unsettled) -> anyhow::Error {
    match unsettled {
        Unsettled::Unconfirmed(why) => FailedWithNextStep {
            what: why.reason(&format!("sandbox {sandbox}")),
            next: SAVE_ITS_KEY,
        }
        .into(),
        Unsettled::Failed(error) => error.into(),
    }
}

/// Every key of the sandbox's own project works, but the user may not know which project that is. So this names the one
/// key that is certain to work as well.
const SAVE_ITS_KEY: &str = "Save the key this sandbox was created with, or another key that can see it, in Settings → Tensorlake, or \
                            delete this host";

/// Give a failed start the words for a session launch, which tries to delete
/// the sandbox and its host before the user sees the error (R-DS5H8). Resume,
/// "this host" and running setup again would point at nothing. That cleanup
/// can fail too. The launch then adds which sandbox is left, and that Hosts is
/// the place to delete it.
///
/// Errors that name no next step pass unchanged.
fn during_launch(error: anyhow::Error) -> anyhow::Error {
    let what = if let Some(suspended) = error.downcast_ref::<SandboxSuspended>() {
        match suspended {
            SandboxSuspended::Suspended => "The sandbox was suspended during launch",
            SandboxSuspended::Suspending => "The sandbox started suspending during launch",
        }
    } else if let Some(failed) = error.downcast_ref::<FailedWithNextStep>() {
        &failed.what
    } else {
        return error;
    };
    anyhow::anyhow!("{what}{}Launch again", sentence_gap(what))
}

/// Keep vendor context in the provider so the actor can append it unchanged.
pub(crate) fn unanswered(reason: String) -> StatusUnanswered {
    StatusUnanswered(
        format!("Farhelm could not ask Tensorlake whether the sandbox is running: {reason}").into(),
        None,
        AskAgain::Later,
    )
}

/// Tensorlake answered, but not about this sandbox, or that it has none, to a
/// key that might not reach it. The host's status stays unknown (R-JKZVP).
/// The reason still explains a failed dial after launch cleanup. The advice
/// only makes sense while the user can still act on the entry in Hosts.
pub(crate) fn out_of_sight(sandbox: &str, again: AskAgain) -> StatusUnanswered {
    let reason = format!(
        "{}, so Farhelm can't tell whether it still exists",
        Unconfirmed::NotSeen.reason(&format!("sandbox {sandbox}"))
    );
    StatusUnanswered(
        StatusReason {
            host: format!("{reason}. {SAVE_ITS_KEY}"),
            launch: Some(reason),
        },
        None,
        again,
    )
}

#[async_trait::async_trait]
impl EnvironmentProvider for Tensorlake {
    async fn rebuild_recipe(
        &self,
        name: &str,
        place: farhelm_proto::Place,
        events: std::sync::Arc<crate::feed::FleetEvents>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            place == farhelm_proto::Place::TensorlakeAccount,
            "the place belongs to another provider"
        );
        self.builds()
            .start_or_join(name, events)
            .await
            .map_err(|error| {
                use super::build::StartRefusal;
                let (kind, message) = match error {
                    StartRefusal::Missing => {
                        (ErrorKind::NotFound, "the recipe no longer exists".into())
                    }
                    StartRefusal::UnsupportedBase => (
                        ErrorKind::InvalidRequest,
                        "this recipe's base cannot run on Tensorlake".into(),
                    ),
                    StartRefusal::NoApiKey => (
                        ErrorKind::InvalidRequest,
                        "save a Tensorlake API key in Settings first".into(),
                    ),
                    StartRefusal::NoSshKey(reason) => (ErrorKind::InvalidRequest, reason),
                    StartRefusal::Deleting => {
                        (ErrorKind::Conflict, "the recipe is being deleted".into())
                    }
                    StartRefusal::ConfigImport => (
                        ErrorKind::Conflict,
                        crate::environment::build::CONFIG_IMPORT_OVERLAP.into(),
                    ),
                    // The user gets a general message, so the log is the only
                    // place that says what failed.
                    StartRefusal::Storage(error) => {
                        let message = "could not read or record recipe build ownership";
                        crate::store::warn_storage(message, &error);
                        (ErrorKind::Internal, message.into())
                    }
                };
                refusal(kind, message)
            })
    }

    async fn clean_recipe(
        &self,
        name: &str,
        deletion: &crate::environment::build::DeleteGuard,
    ) -> anyhow::Result<()> {
        self.builds().clean_tensorlake(name, deletion).await.map_err(|error| {
            use super::build::CleanupRefusal;
            let (kind, message) = match error {
                CleanupRefusal::Unconfirmed { reason, entries } => {
                    return crate::environment::recipes::RecipeCleanupUnconfirmed { reason, entries }.into();
                }
                CleanupRefusal::Missing => (ErrorKind::NotFound, "the recipe no longer exists".into()),
                CleanupRefusal::NoApiKey => (ErrorKind::InvalidRequest, "this recipe has Tensorlake resources; save a Tensorlake API key to clean them up".into()),
                CleanupRefusal::Tensorlake(reason) => (ErrorKind::Unavailable, reason),
                CleanupRefusal::Storage(error) => {
                    let message = "could not read or record recipe cleanup ownership";
                    crate::store::warn_storage(message, &error);
                    (ErrorKind::Internal, message.into())
                }
            };
            refusal(kind, message)
        })
    }
    /// The account, whatever its setup. `reason` comes from the API key alone,
    /// because the launch task refuses on it. What only a session needs goes in
    /// `session_reason`, for the agent launch to refuse before its card; the
    /// launch task checks the key itself, in [`Self::ensure_prepared`].
    /// Reading the settings never creates a key (R-DMAPJ), and a failed read is
    /// a reason too, so it cannot fail this for the callers that ignore it.
    async fn places(&self) -> anyhow::Result<Vec<crate::environment::EnvironmentPlace>> {
        use farhelm_proto::tensorlake::SshKeyStatus;
        let session_reason = match self.settings().await {
            Err(_) => Some(tensorlake_creation::ACCOUNT_UNREADABLE),
            Ok(settings) => match settings.ssh_key {
                SshKeyStatus::Ready { .. } => None,
                SshKeyStatus::NotCreated | SshKeyStatus::Unavailable { .. } => {
                    Some(tensorlake_creation::SESSION_SSH_KEY_NOT_READY)
                }
            },
        };
        Ok(vec![crate::environment::EnvironmentPlace {
            duplicate_identity: None,
            place: farhelm_proto::Place::TensorlakeAccount,
            reason: self.api_key().await.err(),
            creation: crate::environment::CreationPolicy {
                session_reason,
                ..Default::default()
            },
        }])
    }

    async fn skip_authorized(&self) -> anyhow::Result<bool> {
        Ok(self
            .0
            .store
            .tensorlake_config()
            .await?
            .create_without_asking)
    }

    /// Read the account once for the entire catalog. Keep key contents and
    /// paths in Settings, even on failure. A failed read must leave other
    /// providers' places visible.
    async fn places_for_gui(&self) -> anyhow::Result<Vec<crate::environment::EnvironmentPlace>> {
        use crate::environment::EnvironmentPlace;
        use farhelm_proto::tensorlake::SshKeyStatus;
        let mut account = EnvironmentPlace {
            duplicate_identity: None,
            place: farhelm_proto::Place::TensorlakeAccount,
            reason: None,
            creation: Default::default(),
        };
        match self.settings().await {
            Err(_) => account.reason = Some(tensorlake_creation::ACCOUNT_UNREADABLE.into()),
            Ok(settings) => {
                if !settings.api_key_set {
                    account.reason = Some(tensorlake_creation::API_KEY_MISSING.into());
                }
                account.creation.skip_authorized = settings.create_without_asking;
                match settings.ssh_key {
                    SshKeyStatus::Ready { .. } => {}
                    SshKeyStatus::NotCreated => {
                        account.creation.session_reason =
                            Some(tensorlake_creation::SSH_KEY_MISSING);
                    }
                    SshKeyStatus::Unavailable { .. } => {
                        account.creation.session_reason =
                            Some(tensorlake_creation::SSH_KEY_UNAVAILABLE);
                        account.creation.standalone_reason =
                            Some(tensorlake_creation::SSH_KEY_UNAVAILABLE);
                    }
                }
            }
        }
        Ok(vec![account])
    }

    async fn ensure_prepared(
        &self,
        name: &str,
        recipe: &crate::environment::recipes::Recipe,
        place: farhelm_proto::Place,
        events: std::sync::Arc<crate::feed::FleetEvents>,
        progress: &dyn crate::environment::PreparationProgress,
    ) -> anyhow::Result<crate::environment::PreparedArtifact> {
        anyhow::ensure!(
            place == farhelm_proto::Place::TensorlakeAccount,
            "the place belongs to another provider"
        );
        // A fresh checkpoint skips the build engine's SSH-access admission.
        // Preserve the session launch's local-key prerequisite before any
        // billed preparation or create. Account registration remains the user's.
        self.require_session_ssh_key().await?;
        self.ensure_host_key().await.map_err(anyhow::Error::msg)?;
        let builds = self.builds();
        loop {
            if builds.fresh_prepared_snapshot(name).await?.is_none() {
                progress.needed().await;
            }
            builds
                .ensure_prepared_snapshot_from_built(
                    name,
                    recipe,
                    events.clone(),
                    |text| async move {
                        // A rebuild or expiry can invalidate the cache after the first freshness read.
                        progress.needed().await;
                        progress.step(text).await;
                    },
                )
                .await?;
            let guard = builds.lock_snapshot_use(name).await?;
            if let Some(snapshot) = builds.fresh_prepared_snapshot(name).await? {
                anyhow::ensure!(
                    recipe.sandbox_size()?.disk_gb >= snapshot.disk_gb,
                    // Only launches get here, and they choose no host: the
                    // disk size is the recipe's.
                    "The prepared snapshot needs at least {} GB disk. Increase the recipe's disk size or rebuild its snapshot",
                    snapshot.disk_gb
                );
                return Ok(crate::environment::PreparedArtifact::Tensorlake(
                    PreparedSandbox { snapshot, guard },
                ));
            }
        }
    }

    async fn create(
        &self,
        binding: &EnvironmentBinding,
        prepared: Option<crate::environment::PreparedArtifact>,
        progress: &dyn crate::environment::PreparationProgress,
    ) -> anyhow::Result<crate::environment::CreatedEnvironment> {
        let (source, facts, guard) = match prepared {
            Some(crate::environment::PreparedArtifact::Tensorlake(prepared)) => (
                Some(super::api::SandboxSource::Snapshot(prepared.snapshot.id)),
                Some(prepared.snapshot.facts),
                Some(prepared.guard),
            ),
            Some(crate::environment::PreparedArtifact::Podman(_)) => {
                anyhow::bail!("the prepared artifact belongs to another provider")
            }
            None => (None, None, None),
        };
        let created = self
            .create_recorded(
                binding,
                source,
                facts.as_ref(),
                guard,
                progress,
                self.0.delivery.backend(),
            )
            .await
            // Only session launches create through this trait. Setup calls
            // `create_recorded` itself and keeps the advice about its host.
            .map_err(during_launch)?;
        Ok(crate::environment::CreatedEnvironment { created })
    }

    async fn list_owned(
        &self,
        place: farhelm_proto::Place,
    ) -> anyhow::Result<Vec<crate::environment::OwnedEnvironment>> {
        anyhow::ensure!(
            place == farhelm_proto::Place::TensorlakeAccount,
            "the place belongs to another provider"
        );
        let key = self.api_key().await.map_err(anyhow::Error::msg)?;
        let tag = super::config::helm_tag(&self.0.store.registry_namespace().await?);
        let prefixes = [
            (format!("farhelm-sess-{tag}-"), "session"),
            (format!("farhelm-host-{tag}-"), "host"),
            (format!("farhelm-build-{tag}-"), "build"),
            (format!("farhelm-prepare-{tag}-"), "prepare"),
        ];
        Ok(super::api::list_all_sandboxes(self.api(), &key)
            .await?
            .into_iter()
            .filter_map(|item| {
                let name = item.name?;
                let role = prefixes
                    .iter()
                    .find_map(|(prefix, role)| name.starts_with(prefix).then_some(*role))?;
                Some(crate::environment::OwnedEnvironment {
                    id: item.id,
                    name,
                    place,
                    role: role.into(),
                    recipe: None,
                    status: None,
                    created_at: None,
                })
            })
            .collect())
    }
    async fn status(
        &self,
        binding: &EnvironmentBinding,
    ) -> Result<EnvironmentStatus, StatusUnanswered> {
        let host = binding.host;
        let ProviderHandle::Tensorlake(binding) = &binding.handle else {
            return Err(unanswered(
                "the registry binding belongs to another provider".into(),
            ));
        };
        self.check_sandbox(host, binding).await
    }

    async fn change_lifecycle(
        &self,
        change: crate::environment::lifecycle::Change<'_>,
    ) -> anyhow::Result<()> {
        super::lifecycle::change_tensorlake(self, change).await
    }

    async fn destroy(&self, binding: &EnvironmentBinding) -> anyhow::Result<Destroyed> {
        let ProviderHandle::Tensorlake(tensorlake) = &binding.handle else {
            anyhow::bail!("the registry binding belongs to another provider");
        };
        self.delete_binding(binding.host, tensorlake).await
    }

    async fn connected(
        &self,
        row: &HostRow,
        client: std::sync::Arc<crate::client::SupervisorClient>,
        events: std::sync::Arc<crate::feed::FleetEvents>,
    ) -> ConnectedResources {
        if row.tensorlake.is_none() {
            return ConnectedResources::default();
        }
        // Registration precedes every credential read, and the returned lease
        // covers the later Connected publication as well as serving itself.
        let lease = self.0.delivery.enter(row);
        self.0.delivery.connect(row, &events).await;
        ConnectedResources {
            _tunnels: self.start_tunnels(row, client, events).await,
            _credentials: Some(lease),
        }
    }
}

impl Tensorlake {
    /// A session needs the saved local key even when its source is already prepared.
    /// The account owner registers its public half separately.
    pub(crate) async fn require_session_ssh_key(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            matches!(
                self.settings().await?.ssh_key,
                farhelm_proto::tensorlake::SshKeyStatus::Ready { .. }
            ),
            tensorlake_creation::SESSION_SSH_KEY_NOT_READY
        );
        Ok(())
    }

    /// The single create/recovery implementation serves prepared sessions and
    /// ordinary Add. Only durable pending-send or saved ID permits adoption.
    /// A missing source never sends a replacement request. The guard ends at
    /// Running, before the existing gateway readiness helper is called.
    /// Progress follows the outstanding operation (R-XVXMX). A capacity
    /// delay can explain startup, but cannot explain a later SSH delay.
    pub(crate) async fn create_recorded(
        &self,
        binding: &EnvironmentBinding,
        input: impl Into<SandboxInput>,
        facts: Option<&super::prepared::PreparedInstallFacts>,
        guard: Option<tokio::sync::OwnedMutexGuard<()>>,
        progress: &dyn crate::environment::PreparationProgress,
        backend: Option<std::sync::Arc<dyn crate::provisioning::ProvisioningBackend>>,
    ) -> anyhow::Result<bool> {
        use super::api::{
            CREATE_BUSY_WAIT_NOTE, CreateSandbox, Resources, StartObservation,
            format_start_timeout, format_termination_reason,
        };
        const WAITING: &str = "Waiting for the sandbox to start.";
        const START_TIMEOUT: Duration = Duration::from_secs(900);
        let ProviderHandle::Tensorlake(expected) = &binding.handle else {
            anyhow::bail!("the registry binding belongs to another provider")
        };
        let row = self
            .0
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|row| row.id == binding.host)
            .ok_or(crate::store::HostStoreError::HostNotFound(binding.host))?;
        let current = row
            .tensorlake
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("the host is no longer a Tensorlake sandbox"))?;
        anyhow::ensure!(
            current.sandbox == expected.sandbox,
            "the sandbox binding changed before creation"
        );
        let (key, found, source) = match input.into() {
            SandboxInput::Found(key, info) => (key, Some(*info), None),
            SandboxInput::Lookup(source) => {
                let key = self.api_key().await.map_err(anyhow::Error::msg)?;
                let found = find_recorded(self.api(), &key, current)
                    .await
                    .map_err(|unsettled| unsettled_setup(&current.sandbox, unsettled))?;
                (key, found, source)
            }
        };
        let (id, created, mut start) = match found {
            Some(info) => {
                if current.sandbox_id.is_none() && current.pending_create_at.is_none() {
                    return Err(FailedWithNextStep {
                        what: format!(
                            "A sandbox named {} already exists, but Farhelm has no record of asking for it",
                            current.sandbox
                        ),
                        next: "Delete this host entry and add a new host. Deleting this entry leaves the existing sandbox untouched",
                    }
                    .into());
                }
                let (id, start) = info.into_recovered_host_start();
                if start.waiting() {
                    progress
                        .step(start.explanation().unwrap_or(WAITING).into())
                        .await;
                }
                (id, false, start)
            }
            None if current.sandbox_id.is_none() => {
                if current.pending_create_at.is_some_and(may_still_appear) {
                    return Err(FailedWithNextStep {
                        what: "A sandbox Farhelm asked Tensorlake for may still be starting".into(),
                        next: "Try running setup again or use Delete sandbox in a few minutes",
                    }
                    .into());
                }
                let resources = current
                    .resources
                    .context("the sandbox has no recorded creation size")?;
                let request = CreateSandbox {
                    name: current.sandbox.clone(),
                    source: source.ok_or_else(|| FailedWithNextStep {
                        what: "The sandbox disappeared before setup".into(),
                        next: "Run setup again",
                    })?,
                    resources: Resources {
                        cpus: resources.cpus.into(),
                        memory_mb: u64::from(resources.memory_gb) * 1024,
                        disk_mb: u64::from(resources.disk_gb) * 1024,
                    },
                    timeout_secs: if row.is_session_owned() { 1800 } else { 0 },
                    auto_resume: false,
                    max_pending_secs: 900,
                };
                let saved = if let Some(facts) = facts {
                    self.0
                        .store
                        .set_tensorlake_prepared_create(
                            binding.host,
                            crate::environment::recipes::now_secs(),
                            &key.fingerprint(),
                            facts,
                        )
                        .await?
                } else {
                    self.0
                        .store
                        .set_tensorlake_pending_create(
                            binding.host,
                            Some((crate::environment::recipes::now_secs(), key.fingerprint())),
                        )
                        .await?
                };
                anyhow::ensure!(saved, "the host disappeared before create");
                progress.binding_changed();
                progress.step(CREATE_BUSY_WAIT_NOTE.into()).await;
                match self.api().create_sandbox(&key, &request).await {
                    Ok(created) => {
                        progress.step(WAITING.into()).await;
                        (created.sandbox_id, true, StartObservation::default())
                    }
                    Err(error) if super::build::create_was_refused(&error) => {
                        self.0
                            .store
                            .set_tensorlake_pending_create(binding.host, None)
                            .await?;
                        progress.binding_changed();
                        return Err(error.into());
                    }
                    Err(error) => {
                        // The create call ended, but the sandbox may have
                        // started. Even this lookup can take 30 seconds.
                        progress.step(WAITING.into()).await;
                        match self.api().get_sandbox(&key, &current.sandbox).await {
                            Ok(info) => {
                                let (id, start) = info.into_recovered_host_start();
                                if let Some(reason) = start.explanation() {
                                    progress.step(reason.into()).await;
                                }
                                (id, false, start)
                            }
                            _ => return Err(error.into()),
                        }
                    }
                }
            }
            // Not found under its recorded ID, by a key that reached it.
            None => return Err(recorded_sandbox_gone(&current.sandbox).into()),
        };
        anyhow::ensure!(
            self.0
                .store
                .set_tensorlake_sandbox_id(binding.host, &id, &key.fingerprint())
                .await?,
            "the host disappeared before its sandbox ID was recorded"
        );
        // Only an answer can replace or withdraw the previous reason. A
        // failed check can explain the timeout alongside it (R-1T7K3).
        let mut polls = StatusPolls::default();
        let started = tokio::time::timeout(START_TIMEOUT, async {
            loop {
                let read = polls.settle(start.read(self.api(), &key, &id).await);
                if let Err(TensorlakeError::NotFound { .. }) = read {
                    return Err(recorded_sandbox_gone(&current.sandbox).into());
                }
                if let Some(info) = read? {
                    match info.status {
                        SandboxStatus::Running => return Ok::<_, anyhow::Error>(()),
                        SandboxStatus::Terminated => {
                            let reason = format_termination_reason(
                                info.termination_reason.as_deref(),
                                info.error_details.as_deref(),
                            );
                            return Err(FailedWithNextStep {
                                what: format!("Tensorlake terminated this sandbox: {reason}"),
                                next: "Delete this host and add a new one",
                            }
                            .into());
                        }
                        SandboxStatus::Suspended | SandboxStatus::ResumeFailed => {
                            return Err(SandboxSuspended::Suspended.into());
                        }
                        SandboxStatus::Suspending => {
                            return Err(SandboxSuspended::Suspending.into());
                        }
                        SandboxStatus::Pending
                        | SandboxStatus::Snapshotting
                        | SandboxStatus::Unknown => {}
                    }
                    // Each progress update wakes the fleet feed. A long wait
                    // with the same answer needs only one publication.
                    if start.update_wait(&info) {
                        progress
                            .step(start.explanation().unwrap_or(WAITING).into())
                            .await;
                    }
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        })
        .await;
        match started {
            Ok(started) => started?,
            Err(_) => {
                return Err(FailedWithNextStep {
                    what: format_start_timeout(
                        "the sandbox",
                        START_TIMEOUT,
                        &start,
                        &polls.failure_note(),
                    ),
                    next: "Run setup again",
                }
                .into());
            }
        }
        drop(guard);
        if self
            .0
            .store
            .tensorlake_prepared_install(binding.host)
            .await?
            .is_some()
        {
            let backend = backend.context("this helm has no provisioning transport")?;
            progress.step("Connecting to the sandbox.".into()).await;
            backend
                .wait_tensorlake_ssh(&crate::provisioning::ProvisioningTarget::remote(
                    super::ssh::route(super::ssh::destination(&current.sandbox)),
                ))
                .await?;
        }
        Ok(created)
    }
    /// What Tensorlake says about a host's sandbox right now, for the actor's
    /// dial gate. Failed reads carry a complete sentence while successful
    /// unknown states stay answers. The actor applies the provider's static
    /// policy.
    ///
    /// The lookup goes by name, so an answer counts only for the sandbox with
    /// the recorded ID, and "not found" only under a key known to reach it.
    /// Otherwise a sandbox that still runs in another project would show as
    /// gone and stop counting as possibly billing. The first answer about the
    /// sandbox under a new key records that key.
    ///
    /// A row with neither an ID nor an outstanding create, from an early
    /// version, still takes any successful answer, and records nothing.
    pub(crate) async fn check_sandbox(
        &self,
        host: HostId,
        binding: &crate::store::TensorlakeBinding,
    ) -> Result<EnvironmentStatus, StatusUnanswered> {
        let sandbox = binding.sandbox.as_str();
        let key = match self.api_key().await {
            Ok(key) => key,
            Err(reason) => return Err(unanswered(reason)),
        };
        let answer =
            match tokio::time::timeout(STATUS_CHECK_TIMEOUT, self.0.api.get_sandbox(&key, sandbox))
                .await
            {
                Ok(answer) => answer,
                Err(_) => {
                    return Err(unanswered(format!(
                        "Tensorlake did not answer within {} seconds",
                        STATUS_CHECK_TIMEOUT.as_secs()
                    )));
                }
            };
        if let (Ok(info), Some(id)) = (&answer, &binding.sandbox_id)
            && info.id == *id
            && binding.key.as_ref() != Some(&key.fingerprint())
        {
            self.note_key(host, id, &key).await;
        }
        judged_status(binding, &key, answer)
    }

    /// Remember that `key` reaches the host's sandbox. Without the record only
    /// a later "not found" is worth less, so a failed write is logged and the
    /// caller goes on.
    async fn note_key(&self, host: HostId, sandbox_id: &str, key: &ApiKey) {
        if let Err(error) = self
            .0
            .store
            .note_tensorlake_key(host, sandbox_id, &key.fingerprint(), true)
            .await
        {
            crate::store::warn_storage(
                "could not record which Tensorlake key reaches a sandbox",
                &error,
            );
        }
    }

    /// Terminate a Tensorlake host's sandbox and delete the snapshots taken
    /// from it, except a recipe's base ([`Self::sweep_sandbox_snapshots`]),
    /// returning the proof the store needs to forget the row
    /// ([`crate::store::HelmStore::remove_host_row`]).
    ///
    /// Idempotent, so a removal that failed or was interrupted partway is
    /// finished by the next one: a sandbox that the key once reached and
    /// Tensorlake no longer has counts as terminated, a snapshot it no longer
    /// has as deleted. With neither an ID nor an outstanding create, removal
    /// is local and needs no key. An unanswered create retains the row until its name resolves,
    /// or until the shared settle window makes a missing lookup conclusive
    /// under the key that sent it. Any other failure leaves the row in place
    /// and says why.
    ///
    /// With either record but no key that can confirm deletion, the row stays:
    /// forgetting it would leave the sandbox billing with nothing in Farhelm
    /// pointing at it. That failure alone is a [`DeletionUnconfirmed`], which
    /// lets the user forget it anyway, knowingly (R-ZSN74).
    #[cfg(test)]
    pub(crate) async fn delete_sandbox(&self, row: &HostRow) -> anyhow::Result<Destroyed> {
        let Some(binding) = row.tensorlake.as_ref() else {
            anyhow::bail!("host {} is not a Tensorlake host", row.id);
        };
        self.delete_binding(row.id, binding).await
    }

    /// Preserve recorded ownership through every retry. The saved ID survives
    /// name disappearance and the pending marker bounds ambiguous creates.
    async fn delete_binding(
        &self,
        host: HostId,
        binding: &crate::store::TensorlakeBinding,
    ) -> anyhow::Result<Destroyed> {
        let sandbox = binding.sandbox.as_str();
        // An unreadable account says nothing about the key, so it must not
        // lead to the offer that a missing key does.
        let config = self.0.store.tensorlake_config().await.map_err(|error| {
            crate::store::warn_storage(
                "could not read the Tensorlake settings to delete a sandbox",
                &error,
            );
            refusal(
                ErrorKind::Unavailable,
                format!(
                    "{}, so it did not delete sandbox {sandbox}. {DELETE_SANDBOX_AGAIN}",
                    tensorlake_creation::ACCOUNT_UNREADABLE
                ),
            )
        })?;
        // The name alone could identify another helm's sandbox (R-SQ526).
        // Check the locked row before asking for a key. Even an old pending
        // create still needs one to settle what happened.
        if binding.sandbox_id.is_none() && binding.pending_create_at.is_none() {
            return Ok(Destroyed::Tensorlake(SandboxDeleted::never_created(host)));
        }
        let starting =
            binding.sandbox_id.is_none() && binding.pending_create_at.is_some_and(may_still_appear);
        let key = config.api_key().ok_or_else(|| {
            if starting {
                refusal(
                    ErrorKind::Conflict,
                    "Farhelm needs a Tensorlake API key to delete this sandbox. Save one in Settings → \
                     Tensorlake, then use Delete sandbox in Hosts to try again."
                        .to_string(),
                )
            } else {
                DeletionUnconfirmed::error(host, sandbox, &Unconfirmed::NoKey)
            }
        })?;
        let fingerprint = key.fingerprint();
        let unsettled = |doing, unsettled| match unsettled {
            Unsettled::Unconfirmed(why) => DeletionUnconfirmed::error(host, sandbox, &why),
            Unsettled::Failed(error) => api_failure(doing, sandbox, error),
        };
        let api = self.0.api.as_ref();
        // The key known to reach the sandbox, which a lookup below can settle.
        let mut reached_by = binding.key.clone();
        // The ID finds the snapshots once the sandbox is gone. Without it
        // we can try recovery by name here because the early return above
        // leaves only rows with an outstanding create in that arm.
        let id = match &binding.sandbox_id {
            Some(id) => id.clone(),
            None => {
                let answer = bounded(api.get_sandbox(&key, sandbox)).await;
                let settled = match answer {
                    Err(TensorlakeError::NotFound { .. }) if starting => {
                        return Err(refusal(ErrorKind::Unavailable,
                            "A sandbox Farhelm asked Tensorlake for may still be starting, so the host stays in the list. Wait a few minutes, then use Delete sandbox in Hosts to try again.".into()));
                    }
                    Err(error) if starting => Err(Unsettled::Failed(error)),
                    answer => settle(binding.key.as_ref(), &key, answer),
                };
                match settled.map_err(|why| unsettled("look up", why))? {
                    Settled::Gone => {
                        return Ok(Destroyed::Tensorlake(SandboxDeleted::attest(host)));
                    }
                    Settled::Reached(info) => {
                        // Saved before anything is terminated: a terminated
                        // sandbox's name may stop resolving, and a removal that
                        // fails after the terminate (a refused snapshot delete,
                        // a crash) must still find its snapshots on the retry.
                        // Only the saved id can; without it the retry would take
                        // a "not found" answer by name and leave them
                        // billing. If the id cannot be saved, nothing is
                        // terminated.
                        match self
                            .0
                            .store
                            .set_tensorlake_sandbox_id(host, &info.id, &fingerprint)
                            .await
                        {
                            Ok(true) => {
                                reached_by = Some(fingerprint.clone());
                                info.id
                            }
                            Ok(false) => anyhow::bail!(
                                "host {} is no longer a Tensorlake host in the registry",
                                host
                            ),
                            Err(error) => {
                                crate::store::warn_storage(
                                    "could not record the ID of a sandbox being deleted",
                                    &error,
                                );
                                return Err(refusal(
                                    ErrorKind::Unavailable,
                                    format!(
                                        "Farhelm could not record the ID of sandbox {sandbox}, so it did not \
                                         delete the sandbox. {DELETE_SANDBOX_AGAIN}"
                                    ),
                                ));
                            }
                        }
                    }
                }
            }
        };
        let terminated = bounded(api.terminate_sandbox(&key, &id)).await;
        let terminated = settle(reached_by.as_ref(), &key, terminated)
            .map_err(|why| unsettled("terminate", why))?;
        if terminated == Settled::Reached(()) && reached_by.as_ref() != Some(&fingerprint) {
            // Before the steps that can still fail: the retry finds the
            // sandbox gone, and only this record makes that count.
            self.note_key(host, &id, &key).await;
        }
        wait_until_terminated(api, &key, sandbox, &id)
            .await
            .map_err(|error| match error {
                TerminationUnconfirmed::Unanswered(error) => {
                    api_failure("confirm the deletion of", sandbox, error)
                }
                // Says which sandbox by itself.
                timed_out @ TerminationUnconfirmed::TimedOut { .. } => {
                    host_stays(&timed_out.to_string())
                }
            })?;
        let snapshots = bounded(api.list_snapshots(&key))
            .await
            .map_err(|error| api_failure("list the snapshots of", sandbox, error))?;
        self.sweep_sandbox_snapshots(&key, &id, snapshots)
            .await
            .map_err(|failure| match failure {
                SnapshotSweepFailure::Recipes(reason) => refusal(
                    ErrorKind::Unavailable,
                    format!(
                        "Farhelm terminated sandbox {sandbox} but {reason}. Once Farhelm can read \
                         its recipes, use Delete sandbox in Hosts to finish."
                    ),
                ),
                SnapshotSweepFailure::Delete(snapshot, error) => {
                    snapshot_left(sandbox, &snapshot, &error)
                }
            })?;
        Ok(Destroyed::Tensorlake(SandboxDeleted::attest(host)))
    }

    /// Finish deleting a host or leftover, stopping at the first failure so
    /// the caller keeps its entry for a retry (R-PEHDG, R-BY75T).
    ///
    /// A recipe saved while Tensorlake deletes one snapshot can still
    /// protect the next. Claim only the snapshot about to go, which also
    /// means a sandbox with no snapshots needs no readable recipe settings.
    pub(super) async fn sweep_sandbox_snapshots(
        &self,
        key: &ApiKey,
        sandbox_id: &str,
        listed: SnapshotList,
    ) -> Result<(), SnapshotSweepFailure> {
        for snapshot in listed
            .snapshots
            .into_iter()
            .filter(|snapshot| snapshot.sandbox_id.as_deref() == Some(sandbox_id))
        {
            let claim = self
                .0
                .store
                .claim_tensorlake_snapshot_for_delete(
                    &self.builds().snapshot_claims,
                    &snapshot.id,
                    SnapshotProtection::Bases,
                )
                .await
                .map_err(|error| {
                    SnapshotSweepFailure::Recipes(format!(
                        "left the remaining snapshots alone because it couldn't check whether a recipe on this helm \
                         uses one as its base ({error})"
                    ))
                })?;
            let SnapshotClaim::Claimed(guard) = claim else {
                continue;
            };
            let result = bounded(self.api().delete_snapshot(key, &snapshot.id)).await;
            guard.settle(&result);
            match result {
                // The same key just listed this snapshot, so absence is conclusive.
                Ok(()) | Err(TensorlakeError::NotFound { .. }) => (),
                Err(error) => return Err(SnapshotSweepFailure::Delete(snapshot.id, error)),
            }
        }
        Ok(())
    }

    /// The saved API key, or a sentence saying why there is none.
    pub(crate) async fn api_key(&self) -> Result<ApiKey, String> {
        let config = self
            .0
            .store
            .tensorlake_config()
            .await
            .map_err(|_| tensorlake_creation::ACCOUNT_UNREADABLE.to_string())?;
        config
            .api_key()
            .ok_or_else(|| tensorlake_creation::API_KEY_MISSING.to_string())
    }
}

/// Hosts can name the failed snapshot and offer Delete sandbox again.
/// Settings has only the leftover's Retry cleanup and no host to point to.
pub(super) enum SnapshotSweepFailure {
    Recipes(String),
    Delete(String, TensorlakeError),
}

/// Why [`wait_until_terminated`] ended without an answer that the sandbox is
/// gone. The two are apart because only the time-out names the sandbox, so a
/// caller that names it as well needs to know which one it has.
#[derive(Debug, thiserror::Error)]
pub(super) enum TerminationUnconfirmed {
    /// A status check failed.
    #[error(transparent)]
    Unanswered(TensorlakeError),
    /// Every check was answered, and the sandbox was still there.
    #[error(
        "Tensorlake has not finished terminating sandbox {sandbox} after {} seconds",
        TERMINATION_WAIT.as_secs()
    )]
    TimedOut { sandbox: String },
}

/// For the sweeps of a recipe's machines, which treat both as a call that got no answer.
impl From<TerminationUnconfirmed> for TensorlakeError {
    fn from(unconfirmed: TerminationUnconfirmed) -> Self {
        match unconfirmed {
            TerminationUnconfirmed::Unanswered(error) => error,
            timed_out @ TerminationUnconfirmed::TimedOut { .. } => {
                Self::Transport(timed_out.to_string())
            }
        }
    }
}

/// Poll until Tensorlake reports the sandbox terminated or no longer has it,
/// within [`TERMINATION_WAIT`].
///
/// The error says only what happened, never what to do next: a host's removal,
/// a leftover's cleanup and the sweep of a recipe's build or preparation
/// machine share this wait, and only the first has a host whose removal could
/// be repeated. A caller that has advice adds it.
///
/// Unlike the waits for a start, this one ends at the first failed read
/// (R-1T7K3). Its callers keep their record and can simply be repeated.
pub(super) async fn wait_until_terminated(
    api: &dyn TensorlakeApi,
    key: &ApiKey,
    sandbox: &str,
    id: &str,
) -> Result<(), TerminationUnconfirmed> {
    let polls = async {
        loop {
            match bounded(api.get_sandbox(key, id)).await {
                Ok(info) if info.status == SandboxStatus::Terminated => return Ok(()),
                Err(TensorlakeError::NotFound { .. }) => return Ok(()),
                Ok(_) => {}
                Err(error) => return Err(TerminationUnconfirmed::Unanswered(error)),
            }
            tokio::time::sleep(TERMINATION_POLL).await;
        }
    };
    // Each API call keeps its own bound. The phase deadline also cuts off a poll that started near its end.
    tokio::time::timeout(TERMINATION_WAIT, polls)
        .await
        .unwrap_or_else(|_| {
            Err(TerminationUnconfirmed::TimedOut {
                sandbox: sandbox.to_string(),
            })
        })
}

/// One API call under [`REMOVAL_CALL_TIMEOUT`]; running out of time is a
/// transport failure like any other unanswered call.
pub(super) async fn bounded<T>(
    call: impl std::future::Future<Output = Result<T, TensorlakeError>>,
) -> Result<T, TensorlakeError> {
    super::api::bounded_by(REMOVAL_CALL_TIMEOUT, call).await
}

/// A refusal the REST edge reports with `kind` and `message` as they are.
fn refusal(kind: ErrorKind, message: String) -> anyhow::Error {
    anyhow::Error::new(crate::SupervisorError::helm(kind, message))
}

/// How to go on after a removal that failed. It names Hosts because a session's
/// Delete shows it too, where there is no **Delete sandbox**.
const DELETE_SANDBOX_AGAIN: &str = "To try again, use Delete sandbox in Hosts.";

/// A failed call during removal, worded for the person removing the host:
/// what Farhelm was doing, Tensorlake's own reason, and that the host stays.
fn api_failure(doing: &str, sandbox: &str, error: TensorlakeError) -> anyhow::Error {
    host_stays(&format!(
        "Farhelm could not {doing} sandbox {sandbox}: {error}"
    ))
}

/// The sandbox is gone, but one of its snapshots is not, and that one goes on
/// costing money. The host stays so that its deletion can finish the job.
fn snapshot_left(sandbox: &str, snapshot: &str, error: &TensorlakeError) -> anyhow::Error {
    let what = format!(
        "Farhelm terminated sandbox {sandbox} but could not delete its snapshot {snapshot}: {error}"
    );
    refusal(
        ErrorKind::Unavailable,
        format!(
            "{what}{}To finish, use Delete sandbox in Hosts.",
            sentence_gap(&what)
        ),
    )
}

/// Say that the host stays, and how to try again, after `what` went wrong.
fn host_stays(what: &str) -> anyhow::Error {
    refusal(
        ErrorKind::Unavailable,
        format!(
            "{what}{}The host stays in the list until its sandbox is deleted. {DELETE_SANDBOX_AGAIN}",
            sentence_gap(what)
        ),
    )
}

/// Planting Tensorlake host rows for tests elsewhere in the crate. None of
/// these tests needs the add flow: they start from rows written through the
/// store's own registration, independently of provisioning.
#[cfg(test)]
pub(crate) mod test_support {
    pub(crate) use super::tests::{add_second_sandbox, running_sandbox};
    use crate::store::{HelmStore, HostId, NewHostEntry, NewTensorlakeHost};
    use farhelm_proto::tensorlake::recipes::RecipeSize;

    /// The destination Tensorlake's gateway gives a sandbox named `sandbox`.
    pub(crate) fn destination(sandbox: &str) -> String {
        crate::tensorlake::ssh::destination(sandbox)
    }

    /// Register a Tensorlake host named `name` (its alias) for `sandbox`,
    /// made from recipe `recipe` at 2 CPUs, 4 GB and 20 GB, and record
    /// `sandbox_id` when given, as a create that answered under `tl_test_key`
    /// would.
    pub(crate) async fn plant(
        store: &HelmStore,
        name: &str,
        sandbox: &str,
        recipe: &str,
        sandbox_id: Option<&str>,
    ) -> HostId {
        let host = store
            .register_tensorlake_host(NewTensorlakeHost {
                destination: destination(sandbox),
                entry: NewHostEntry::new(Some(name)).expect("a valid name"),
                sandbox: sandbox.to_string(),
                recipe: recipe.to_string(),
                resources: RecipeSize {
                    cpus: 2,
                    memory_gb: 4,
                    disk_gb: 20,
                },
            })
            .await
            .expect("register the Tensorlake host");
        if let Some(id) = sandbox_id {
            assert!(
                store
                    .set_tensorlake_sandbox_id(
                        host,
                        id,
                        &super::super::reach::fingerprint_of("tl_test_key"),
                    )
                    .await
                    .expect("record the sandbox id")
            );
        }
        host
    }
}

#[cfg(test)]
#[path = "hosts_tests.rs"]
mod tests;
