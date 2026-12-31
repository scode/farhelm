//! Disposable machines share one connection actor and one lifecycle owner.
//!
//! The supervisor inside an environment remains an ordinary supervisor. A new
//! provider supplies the machine operations around it through
//! [`EnvironmentProvider`], and joins the explicit slots in [`Providers`].
//! Provider decisions have a few named homes so adding a provider exposes each
//! choice to the compiler.
//!
//! - [`farhelm_proto::ProviderKind`] owns durable identity and static facts,
//!   including [`farhelm_proto::SessionOwnedStop`],
//!   [`farhelm_proto::ProviderKind::auto_suspend_when_idle`], the policy for a
//!   status channel that could not answer, and whether an environment is asked
//!   for its status before setup recorded its installation
//!   ([`farhelm_proto::ProviderKind::checks_status_before_installation`]).
//! - [`ProviderHandle`] owns the provider-specific binding. The store decodes
//!   it through [`HostRow::environment_binding`], preserving existing columns.
//! - [`recipes::Recipe`] is the shared catalog definition. Its wire base decides
//!   supported providers exhaustively. Tensorlake keeps its existing snapshot
//!   state, with Podman artifacts keyed by place host in the same state_json.
//!   [`recipes::RecipeState`] checks whether a proposed base refers to a
//!   snapshot another recipe write can retire.
//!   Shared state methods and the build registry's place projection decide
//!   resource presence and freshness exhaustively over [`Place`]. These are
//!   local facts; a projection never probes every place or exposes install paths.
//!   [`CreationPolicy`] supplies local prerequisites once per place.
//!   [`farhelm_proto::environment::CreationScope`] applies provider policy
//!   both to the projection and to the definition used at admission.
//! - [`EnvironmentProvider`] owns I/O and the interpretation of provider
//!   observations. Tensorlake's adapter lives in [`crate::tensorlake::hosts`]
//!   and its bounded lifecycle polling in [`crate::tensorlake::lifecycle`].
//!   [`podman`] owns rootless commands, image jobs and its Containers HTTP
//!   adapter; the concrete HTTP handle is the same instance in the registry.
//! - [`build::RecipeBuilds`] admits or joins both providers'
//!   work. Its recipe-wide deletion guard closes admission before providers
//!   cancel/wait and clean resources; state remains until cleanup is confirmed.
//!   Prepared artifacts carry source exclusion through create's first Running.
//! - [`EnvironmentPreparer`] is the one route/home installer, implemented in
//!   [`crate::provisioning::snapshot_preparer`]. Tensorlake's wrapper supplies
//!   its gateway access and logind setup; Podman supplies observed image login.
//!   Both use the ordinary payloads, installer actions and checkpoint guard.
//! - [`lifecycle`] owns the provisioning lock, connection hold and suspension
//!   attribution. Each provider validates the locked row before the hold and
//!   confirms the transition. Whole-resource removal uses the same provider
//!   dispatch and the row-specific [`Destroyed`] proof, or [`ForgottenByUser`]
//!   when the user chose to forget what no key can confirm (R-HMJBJ).
//!   [`crate::hosts::bounded_removal`] gets the full error for either user
//!   route (R-3575J), even when Hosts shortens it for a question.
//! - [`crate::manager`] owns the pure status gate and connection lifetime.
//!   It never translates vendor states or decides policy by provider identity.
//!   [`farhelm_proto::ProviderKind::on_stopped`] decides whether the actor may
//!   start a stopped machine once. Whether Farhelm is connected on the place's
//!   own host has no say in that start or in manual Resume: the provider that
//!   answered Stopped is the one that starts it. [`stopped_refusal`] tells
//!   callers why session operations have to wait for the machine to start.
//!   [`status_timeout_detail`] names the machine a status check waited on.
//!   The connected hook's leases span acquisition through serving and end
//!   before a connection hold acknowledges parking.
//! - [`crate::access`] owns the common execution route and command lowering
//!   used by supervisor transport, provisioning and credential delivery.
//!   Registry access is resolved afresh for each operation, so a place host's
//!   editable destination cannot become a stale container route.
//! - Configuration bundles (`crate::store::config_bundle`) decide what moves
//!   between machines through exhaustive methods only: host kinds through
//!   `HostKind::config_bundle_role` (environment hosts never travel) and
//!   `HostKind::removal_deletes_machine` (they block an import), recipe state
//!   through a full destructure of [`recipes::RecipeState`] (it never travels)
//!   and [`recipes::RecipeState::needs_cleanup`] (it blocks an import), and
//!   stored places through [`farhelm_proto::Place::remap_host_id`]. The size
//!   a configuration may push to the app counts each provider's recipe places
//!   through [`recipes::example_place`].
//!
//! [`crate::provisioning::service::ProvisioningService`] owns the shared launch
//! task: pending row, progress, private artifact, durable admission, credentials,
//! attachment and ordinary session creation. ProviderHandle's exhaustive
//! registration/admission methods preserve each provider's durable facts.
//! The UI owns public wording and marks, including the destination and
//! removal wording in a failed launch notice (R-6Y7V6). The task saves
//! the provider and the place name it used for progress. Text the
//! helm writes itself is decided here instead, per provider: refusals over the
//! handle, [`plain_stop_refusal`], [`suspended_refusal`],
//! [`agent_removal_refusal`], [`removal_timeout`], a failed launch whose cleanup failed too
//! ([`launch_left_behind`]), an expired Attach ([`launch_attach_timeout`]),
//! the provider names a recipe cleanup refusal
//! gives ([`cleanup_provider_name`]), and the launch's progress names and wait
//! explanations over the place ([`LaunchStepNames`]). Tensorlake's account
//! remedies, snapshot wait explanation and Copy plan disclosures live in
//! [`tensorlake_creation`].

pub(crate) mod auto_suspend;
pub(crate) mod build;
pub(crate) mod forget_host;
pub(crate) mod lifecycle;
pub(crate) mod podman;
pub(crate) mod podman_probe;
pub(crate) mod recipes;

pub(crate) use podman_probe::observe_status_command;

use crate::{
    client::SupervisorClient,
    feed::FleetEvents,
    store::{HostId, HostRow, TensorlakeBinding},
};
use farhelm_proto::{Place, ProviderKind, text::sentence_gap};
use std::sync::Arc;

/// The resource coordinates recorded by this helm, apart from install identity.
/// Handles retain each provider's ownership evidence, including an unanswered
/// create. A missing name lookup alone cannot erase that evidence.
#[derive(Clone, Debug)]
pub(crate) struct EnvironmentBinding {
    pub(crate) host: HostId,
    pub(crate) handle: ProviderHandle,
}

impl EnvironmentBinding {
    /// The handle is the single authority for provider identity.
    pub(crate) fn provider(&self) -> ProviderKind {
        self.handle.provider()
    }
}

/// The host-backed destination an agent's environment approval names. An
/// account-backed place has no host connection to pin. Host-backed launches
/// must still own this place when the pending environment becomes durable.
pub(crate) struct PlacePin {
    host: HostId,
    identity: crate::store::PodmanPlaceIdentity,
    incarnation: Option<u64>,
}

impl PlacePin {
    /// Take both observations before asking. A cached available place alone
    /// cannot authorize a launch if its durable claim has already gone.
    pub(crate) async fn capture(
        state: &crate::AppState,
        place: Place,
    ) -> anyhow::Result<Option<Self>> {
        match place {
            Place::TensorlakeAccount => Ok(None),
            Place::PodmanHost(host) => {
                let identity = state
                    .store
                    .podman_place_identity(host)
                    .await?
                    .ok_or_else(|| {
                        crate::SupervisorError::helm(
                            farhelm_proto::ErrorKind::Unavailable,
                            "the container host's identity is not verified; nothing was started"
                                .to_string(),
                        )
                    })?;
                let incarnation = state.manager.status(host).map(|status| status.incarnation);
                Ok(Some(Self {
                    host,
                    identity,
                    incarnation,
                }))
            }
        }
    }

    /// Allow belongs to the observed endpoint and supervisor connection.
    /// The registration transaction checks endpoint ownership again before
    /// inserting the durable reference. From then on the host's address can
    /// change only to one confirmed to reach the same machine and account.
    pub(crate) async fn recheck(&self, state: &crate::AppState) -> anyhow::Result<()> {
        let identity = state.store.podman_place_identity(self.host).await?;
        let incarnation = state
            .manager
            .status(self.host)
            .map(|status| status.incarnation);
        if identity.as_ref() != Some(&self.identity) || incarnation != self.incarnation {
            return Err(crate::SupervisorError::helm(
                farhelm_proto::ErrorKind::Unavailable,
                "the container host's identity or connection changed while this request waited for approval; nothing was started"
                    .to_string(),
            ).into());
        }
        Ok(())
    }
}

/// Provider-owned coordinates, decoded from the current host representation.
/// A Podman handle keeps its place ID, so later access resolves the place's
/// current endpoint rather than retaining the destination observed at create.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ProviderHandle {
    Tensorlake(TensorlakeBinding),
    Podman(crate::store::PodmanBinding),
}

#[warn(clippy::wildcard_enum_match_arm)]
impl ProviderHandle {
    /// Can an observation made with this handle still describe the current
    /// machine? Checking a sandbox can itself record a new key that reached
    /// it. That leaves the identity unchanged. A container's place and
    /// account, including the absence of a recorded account on legacy rows,
    /// are part of its identity.
    pub(crate) fn same_creation(&self, current: &Self) -> bool {
        match self {
            Self::Tensorlake(checked) => {
                let Self::Tensorlake(current) = current else {
                    return false;
                };
                checked.same_creation(current)
            }
            Self::Podman(checked) => {
                let Self::Podman(current) = current else {
                    return false;
                };
                checked == current
            }
        }
    }

    /// Credentials and connected relays share the current catalog selection.
    /// This name does not select a newer image for create recovery.
    pub(crate) fn recipe(&self) -> &str {
        match self {
            Self::Tensorlake(binding) => &binding.recipe,
            Self::Podman(binding) => &binding.recipe,
        }
    }

    /// Hosts and Clone recover the original recipe and place from the
    /// binding without contacting the source (R-QFTN1, R-AZ03K).
    pub(crate) fn launch_target(&self) -> farhelm_proto::LaunchTarget {
        farhelm_proto::LaunchTarget::Environment {
            recipe: self.recipe().to_owned(),
            place: self.place(),
        }
    }

    /// The place survives a change to its host's name or address. Resolve
    /// either from the host entry when needed.
    pub(crate) fn place(&self) -> Place {
        match self {
            Self::Tensorlake(_) => Place::TensorlakeAccount,
            Self::Podman(binding) => Place::PodmanHost(binding.place_host),
        }
    }

    /// A bounded display name and reserved lookup coordinate, never authority
    /// to delete a resource without the provider's ownership confirmation.
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Tensorlake(binding) => &binding.sandbox,
            Self::Podman(binding) => &binding.name,
        }
    }

    /// Registration reserves a name before the provider can charge for the
    /// machine. Once create may have been sent, a lost reply leaves the
    /// machine outstanding even without an ID.
    pub(crate) fn has_created_or_pending_resource(&self) -> bool {
        match self {
            Self::Tensorlake(binding) => {
                binding.sandbox_id.is_some() || binding.pending_create_at.is_some()
            }
            Self::Podman(binding) => {
                binding.container_id.is_some() || binding.pending_create_at.is_some()
            }
        }
    }

    /// Whether the machine's own ID was saved, rather than only the name a
    /// create was sent under. Only then does "not found" mean that the machine
    /// is gone. For a create that is still outstanding it says nothing yet.
    pub(crate) fn has_saved_resource(&self) -> bool {
        match self {
            Self::Tensorlake(binding) => binding.sandbox_id.is_some(),
            Self::Podman(binding) => binding.container_id.is_some(),
        }
    }

    /// The size recorded for this machine at registration. Editing its
    /// recipe later only changes the size of future machines.
    pub(crate) fn allocated_size(&self) -> Option<farhelm_proto::recipes::RecipeSize> {
        match self {
            Self::Tensorlake(binding) => binding.resources,
            Self::Podman(_) => None,
        }
    }

    /// Register the launch's cleanup owner before preparation or creation.
    /// Only sandbox registration consumes the validated recipe size. A
    /// container has no allocation even when the recipe retains a size.
    /// Host-backed images have no observed account yet; their provider records
    /// it atomically with the selected install facts before sending run.
    pub(crate) async fn register_session(
        store: &crate::store::HelmStore,
        name: String,
        recipe: String,
        place: Place,
        size: Option<farhelm_proto::recipes::RecipeSize>,
        pin: Option<PlacePin>,
    ) -> anyhow::Result<HostId> {
        if let Some(pin) = &pin {
            anyhow::ensure!(
                place.host() == Some(pin.host),
                "the approval names another environment place"
            );
        }
        match place {
            Place::TensorlakeAccount => {
                store
                    .register_session_sandbox(crate::store::NewTensorlakeHost {
                        destination: crate::tensorlake::ssh::destination(&name),
                        entry: Default::default(),
                        sandbox: name,
                        recipe,
                        resources: size
                            .ok_or_else(|| anyhow::anyhow!("the recipe has no sandbox size"))?,
                    })
                    .await
            }
            Place::PodmanHost(host) => {
                store
                    .register_pending_session_container(
                        name,
                        recipe,
                        host,
                        pin.map(|pin| pin.identity),
                    )
                    .await
            }
        }
    }

    /// Recovery must admit the installation selected by this resource's own
    /// create, even when the catalog has since published another image.
    pub(crate) async fn prepared_install(
        &self,
        store: &crate::store::HelmStore,
        host: HostId,
    ) -> anyhow::Result<Option<recipes::PreparedInstallFacts>> {
        match self {
            Self::Tensorlake(_) => store.tensorlake_prepared_install(host).await,
            Self::Podman(_) => store.podman_prepared_install(host).await,
        }
    }

    /// The setup owner calls this only after validating its saved prepared
    /// facts and the copied-state boundary. Supervisor identity still comes
    /// from hello; these paths only open the first-dial admission gate.
    pub(crate) async fn admit_install(
        &self,
        store: &crate::store::HelmStore,
        row: &HostRow,
        farhelm: &str,
        state_dir: &str,
    ) -> anyhow::Result<bool> {
        match self {
            Self::Tensorlake(_) => {
                store
                    .admit_tensorlake_install(row.id, farhelm, state_dir)
                    .await
            }
            Self::Podman(_) => {
                store
                    .admit_podman_install(
                        crate::store::PodmanInstallGuard::of(row)?,
                        farhelm,
                        state_dir,
                    )
                    .await
            }
        }
    }

    /// Rollback of a registration before any provider work owns no resource.
    /// This explicit exception must never be used after create was attempted.
    pub(crate) fn never_created(&self, host: HostId) -> Destroyed {
        match self {
            Self::Tensorlake(_) => Destroyed::Tensorlake(
                crate::tensorlake::hosts::SandboxDeleted::never_created(host),
            ),
            Self::Podman(_) => Destroyed::Podman(podman::ContainerDeleted::never_created(host)),
        }
    }

    /// Provisioning cannot wake suspended processes as a side effect.
    /// Keep the remedy with the binding: Tensorlake users resume a sandbox,
    /// while a paused container needs unpausing before exec can answer.
    pub(crate) fn suspended_provisioning_refusal(&self) -> &'static str {
        match self {
            Self::Tensorlake(_) => {
                "this host's Tensorlake sandbox is suspended, so Farhelm cannot reach it; resume the sandbox first, then try again"
            }
            Self::Podman(_) => {
                "this host's container is paused, so Farhelm cannot reach it; resume the container first, then try again"
            }
        }
    }

    /// Every new handle must name its provider explicitly.
    pub(crate) fn provider(&self) -> ProviderKind {
        match self {
            Self::Tensorlake(_) => ProviderKind::Tensorlake,
            Self::Podman(_) => ProviderKind::Podman,
        }
    }

    /// Copied-state admission must finish before a resource's first dial.
    /// This is the existing durable install-coordinate guard's remedy.
    pub(crate) fn initial_setup_refusal(&self) -> &'static str {
        match self {
            Self::Tensorlake(_) => {
                "Setup for this Tensorlake sandbox hasn't finished. Run setup again to continue."
            }
            Self::Podman(_) => "Setup for this container hasn't finished.",
        }
    }
}

/// Plain UI Stop may leave a billable machine running. Only session-owned
/// hosts need the policy check, and a missing binding there cannot authorize
/// plain Stop. A standalone host stays under its user's separate control.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn plain_stop_refusal(row: &HostRow) -> Option<&'static str> {
    use farhelm_proto::SessionOwnedStop;
    if !row.is_session_owned() {
        return None;
    }
    let Some(binding) = row.environment_binding() else {
        return Some(
            "Farhelm can't tell whether this session runs in a billed sandbox. Check the host in Hosts before stopping the session.",
        );
    };
    match binding.provider().session_owned_stop() {
        SessionOwnedStop::AllowPlainStop => None,
        SessionOwnedStop::ReplaceWithStopAndSuspend => Some(match binding.provider() {
            ProviderKind::Tensorlake => {
                "Use Stop and suspend so this session's sandbox doesn't keep billing."
            }
            ProviderKind::Podman => "Use Stop and suspend to pause this session's container.",
        }),
    }
}

/// Why a session operation or create on a suspended host is refused, with its
/// provider's failed resume (`resume_failed`) when it has one: the detail of the
/// routing refusal (`sessions::refusal_text`), which the GUI shows as it is.
///
/// Worded here, per provider, because a paused container is not a Tensorlake
/// sandbox: until 2026-11-16 the routing refusal called every suspended host a
/// "Tensorlake sandbox", and a real container run read that for a paused
/// container. `None` is a host no provider made; only an environment is ever
/// observed suspended, so that wording names no machine.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn suspended_refusal(
    provider: Option<ProviderKind>,
    host: &str,
    resume_failed: Option<&str>,
) -> String {
    let state = match provider {
        Some(ProviderKind::Tensorlake) | None => "suspended",
        Some(ProviderKind::Podman) => "paused",
    };
    let what = format!("The {} for {host} is {state}", refusal_noun(provider));
    match resume_failed {
        None => format!("{what}. Resume it to continue."),
        Some(details) => format!("{what}. The last resume failed — {details}"),
    }
}

/// The Hosts route also serves Containers' Delete of a leftover with a host row (R-TV9YX).
/// The deadline covers the whole operation, including local work before and after the
/// provider call. Say which request has no answer yet without guessing where it stalled.
/// A whole-environment Delete from a session supplies no provider.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn removal_timeout(provider: Option<ProviderKind>, seconds: u64) -> String {
    match provider {
        Some(ProviderKind::Podman) => format!(
            "No reply after {seconds} seconds. Farhelm is still deleting the container on its host."
        ),
        Some(ProviderKind::Tensorlake) => format!(
            "Deleting the sandbox didn't finish within {seconds} seconds. It's still in progress."
        ),
        None => format!(
            "Deleting the sandbox or container didn't finish within {seconds} seconds. It's still in progress."
        ),
    }
}

/// Why an agent may not remove the host `host_name`, whose removal deletes the
/// machine behind it (R-7S8S4). An agent reads it in its terminal, so it says
/// what would be lost and who can do it instead.
///
/// Worded per provider like [`suspended_refusal`]. `None` cannot come from a
/// host whose removal deletes a machine, and names none.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn agent_removal_refusal(host_name: &str, provider: Option<ProviderKind>) -> String {
    let (what, deleted) = match provider {
        Some(ProviderKind::Tensorlake) => ("a Tensorlake sandbox", "the sandbox"),
        Some(ProviderKind::Podman) => ("a container", "the container"),
        None => ("an environment", "it"),
    };
    format!(
        "{host_name} is {what}; removing it deletes {deleted}, so only the user can do that, in \
         Farhelm"
    )
}

/// The failed launch can outlive the host that explained it. A quoted
/// diagnosis may already end in a full stop inside the closing quote.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn launch_attach_timeout(
    provider: ProviderKind,
    timeout: std::time::Duration,
    diagnosis: Option<&str>,
) -> String {
    let what = match provider {
        ProviderKind::Tensorlake => "sandbox",
        ProviderKind::Podman => "container",
    };
    let mut message = format!(
        "Farhelm could not connect to the new {what} within {} seconds",
        timeout.as_secs()
    );
    if let Some(reason) = diagnosis {
        message.push_str(": ");
        message.push_str(reason);
    }
    let gap = sentence_gap(message.trim_end().trim_end_matches('"'));
    message.push_str(gap);
    message.push_str("Launch again.");
    message
}

/// Explain why cleaning up a failed first launch did not finish (R-0NTQR).
/// The machine can be gone while one of its snapshots is left.
///
/// Every provider's launch ends here, so the noun and the button come from the
/// provider (R-0GR9Q). `cleanup` often names that button itself, with what to do
/// there. If the create went unanswered, checking for a session must come
/// before any such instruction, even one that already points to Hosts.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn launch_left_behind(
    provider: ProviderKind,
    resource: &str,
    cleanup: &str,
    create_unanswered: bool,
) -> String {
    let (what, button) = match provider {
        ProviderKind::Tensorlake => ("sandbox", "Delete sandbox"),
        ProviderKind::Podman => ("container", "Delete container"),
    };
    let mut message = format!("Cleaning up {what} {resource} failed: {cleanup}");
    if create_unanswered {
        return format!(
            "The session may have started. Check Hosts before deleting anything or launching again. {message}"
        );
    }
    if !cleanup.contains(button) {
        message.push_str(sentence_gap(cleanup));
        message.push_str(&format!(
            "Open Hosts to retry {button}, or to recover its files first."
        ));
    }
    message
}

/// Session refusals name the resource separately from the host alias.
/// Without a known provider, avoid guessing which resource the user owns.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn refusal_noun(provider: Option<ProviderKind>) -> &'static str {
    match provider {
        Some(ProviderKind::Tensorlake) => "Tensorlake sandbox",
        Some(ProviderKind::Podman) => "container",
        None => "sandbox or container",
    }
}

/// Name the machine that runs the container as of the deadline (R-6Y9YG).
/// Its own supervisor connection is useful context, but the status check
/// runs independently of it. In particular, the local check can stall even
/// when the local supervisor isn't running.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn status_timeout_detail(
    place: Place,
    hosts: &[crate::manager::HostSnapshot],
) -> String {
    use crate::manager::HostState;

    const CHECKING: &str = "checking host status";
    let host = match place {
        Place::TensorlakeAccount => return CHECKING.into(),
        Place::PodmanHost(id) => hosts.iter().find(|host| host.id == id),
    };
    let Some(host) = host else {
        return CHECKING.into();
    };
    // An unaliased SSH destination can fill the entire 1 KiB public
    // diagnostic. Reserve room for the deadline, failed step and state
    // before the manager normalizes the complete sentence.
    let name = crate::manager::diagnostic_excerpt(&host.display_name(), 768);
    let unfinished = || format!("the container status check on {name} did not finish");
    if host.kind.is_reserved_local() {
        return unfinished();
    }
    // Keep the distinctions Hosts makes when the connection phase alone
    // would hide a sign-in prompt or misidentify what stopped responding.
    let state = match &host.state {
        HostState::Connecting {
            stage: crate::manager::ConnectionStage::WaitingForSignIn,
            ..
        } => "waiting for sign-in",
        HostState::Connecting { .. } => "connecting",
        HostState::SignInNeeded => "sign-in needed",
        HostState::Unreachable {
            cause: crate::manager::UnreachableCause::RemoteSupervisorStopped,
            ..
        } => "Farhelm not running",
        HostState::Unreachable { .. } => "unreachable",
        HostState::Connected { .. } => return unfinished(),
        HostState::VersionSkew { .. } => "incompatible versions",
        HostState::IdentityMismatch { .. } => "host identity changed",
        HostState::OwnedElsewhere { .. } => "managed by another Farhelm",
        HostState::IdentityUnverified { .. } => "host identity unverified",
        HostState::Duplicate { .. } => "duplicate host",
        HostState::EnvironmentChanging { .. } => "changing state",
        HostState::Stopped { .. } => "stopped",
        HostState::Suspended { .. } => "suspended",
        HostState::Retired { .. } => "disconnected",
        HostState::Deleting { failure: Some(_) } => "delete failed",
        HostState::Deleting { failure: None } => "deleting",
    };
    format!(
        "{name}, which runs this container, did not answer the container status check ({state})"
    )
}

/// Why an operation on a stopped environment is refused, with the Resume that
/// starts it. A failed automatic start keeps its diagnostic verbatim.
pub(crate) fn stopped_refusal(
    provider: Option<ProviderKind>,
    host: &str,
    start_failed: Option<&str>,
) -> String {
    let stopped = format!("The {} for {host} is stopped", refusal_noun(provider));
    match start_failed {
        None => format!("{stopped}. Use Resume to start it."),
        Some(reason) => {
            format!("{stopped}. Use Resume to try again. Automatic start failed — {reason}")
        }
    }
}

/// What a new environment's launch progress calls its provider-shaped steps,
/// in the words of R-XVXMX (sandbox) and R-778KG (container). The run's
/// step ids are the same for every provider. The preparation step's name
/// and explanation travel together so both describe the same artifact.
///
/// The steps those rules do not name (selecting the recipe source, configuring
/// credentials, launching the session) keep the shared launch's own wording.
/// Every step keeps a distinct name: the launcher's pill shows the running
/// step's name and restarts its seconds when that name changes, so two steps
/// sharing a name would read as one.
pub(crate) struct LaunchStepNames {
    /// Name and wait explanation for `prepare-snapshot`, shown only when needed.
    pub(crate) preparing: (String, &'static str),
    /// `create-sandbox`, whatever the provider creates.
    pub(crate) creating: String,
    /// `attach-supervisor`.
    pub(crate) starting: String,
}

#[warn(clippy::wildcard_enum_match_arm)]
impl LaunchStepNames {
    /// The names for a launch of `recipe` at `place`. `place_name` is the
    /// helm's display name for a host-backed place, as Hosts shows it, and
    /// account places ignore it. The shared launch always supplies the name;
    /// without one a place host reads "host <id>".
    pub(crate) fn at(place: Place, recipe: &str, place_name: Option<&str>) -> Self {
        match place {
            Place::TensorlakeAccount => Self {
                preparing: (
                    format!("Preparing {recipe} for sessions…"),
                    tensorlake_creation::PREPARATION_EXPLANATION,
                ),
                creating: format!("Creating a {recipe} sandbox…"),
                starting: "Starting Farhelm in the sandbox…".into(),
            },
            Place::PodmanHost(host) => {
                let host = place_name.map_or_else(|| format!("host {host}"), str::to_owned);
                Self {
                    preparing: (
                        format!("Preparing {recipe} on {host}…"),
                        "Farhelm prepares a container image on first use, after a rebuild or Farhelm update, \
                         or when the prepared image is more than 24 hours old.",
                    ),
                    creating: format!("Creating a {recipe} container on {host}…"),
                    starting: "Starting Farhelm in the container…".into(),
                }
            }
        }
    }
}

/// When Hosts gives advice that assumes the machine stays, the provider
/// supplies the diagnosis alone for a launch that will clean it up. Both
/// texts are public. Private command output travels separately (R-H3RQE).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StatusReason {
    pub(crate) host: String,
    pub(crate) launch: Option<String>,
}

impl StatusReason {
    /// Only a retained host can promise to connect later.
    pub(crate) fn retrying(reason: String) -> Self {
        Self {
            host: format!("{reason}; Farhelm connects once it is running"),
            launch: Some(reason),
        }
    }
}

impl From<String> for StatusReason {
    fn from(host: String) -> Self {
        Self { host, launch: None }
    }
}

impl From<&str> for StatusReason {
    fn from(reason: &str) -> Self {
        Self::from(reason.to_owned())
    }
}

/// An answer from the provider, including states this build cannot use.
/// Failed reads use [`StatusUnanswered`] so unknown answers cannot acquire the
/// dial-anyway policy reserved for an independent status channel's failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EnvironmentStatus {
    Running,
    /// Allows one automatic start where the provider's policy does (R-JXX48).
    /// The actor owns the attempt/failure episode; status is observation only.
    Stopped,
    /// The provider is changing state. The provider supplies the retry wording.
    Changing(StatusReason),
    /// The provider has begun suspending. Dialing is unsafe already, but
    /// the resource might still be running and charging for compute.
    Suspending,
    /// Suspended resources require explicit Resume. The provider retains any
    /// diagnosis of a failed resume, including its fallback when none was given.
    Suspended {
        resume_failed: Option<String>,
    },
    /// The recorded machine is gone, with the provider's deletion remedy:
    /// Tensorlake says that it terminated the sandbox, or Podman no longer has
    /// the container.
    Missing(StatusReason),
    /// Tensorlake knows no such sandbox. For one that ran, that means it is
    /// gone, and the text is the same deletion remedy. For a create that is
    /// still outstanding it settles nothing (R-689P5).
    NotFound(StatusReason),
    /// The provider answered with a state this build cannot safely use.
    Unknown(StatusReason),
}

/// What can turn an unanswered status check into an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AskAgain {
    /// Asking again, as after an outage.
    Later,
    /// Only another account key: the saved one is not known to reach the
    /// machine. Running setup again cannot help either, so its advice gives
    /// way to the provider's reason.
    WithAnotherKey,
}

/// No status answer was obtained. Keep both versions of the provider's
/// reason even if we dial anyway. A failed dial can carry that reason
/// into both Hosts and a launch timeout.
/// Only the local GUI may see the accompanying command evidence (R-H3RQE),
/// which is boxed to keep every status check's result small.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StatusUnanswered(
    pub(crate) StatusReason,
    pub(crate) Option<Box<crate::diagnostic::CommandFailure>>,
    pub(crate) AskAgain,
);

/// Cached place availability. Reading this never fans out network probes.
pub(crate) struct EnvironmentPlace {
    pub(crate) place: Place,
    pub(crate) reason: Option<String>,
    /// Raw values for the GUI when the reason is a Farhelm ID conflict.
    /// The agent gets the same refusal via the plain-text reason.
    pub(crate) duplicate_identity: Option<farhelm_proto::ui_channel::DuplicateIdentityRefusal>,
    pub(crate) creation: CreationPolicy,
}

/// Provider facts shared by every recipe at a place. A missing key may
/// block a session while an explicit Add probe can still generate one.
/// `session_reason` is separate from [`EnvironmentPlace::reason`] because a
/// caller of [`EnvironmentProvider::places`] that only asks whether the place
/// exists and answers must not be stopped by it.
/// No credential or installation path belongs in a recipe projection.
#[derive(Default)]
pub(crate) struct CreationPolicy {
    pub(crate) skip_authorized: bool,
    pub(crate) session_reason: Option<&'static str>,
    pub(crate) standalone_reason: Option<&'static str>,
}

/// Tensorlake's creation disclosures and remedies. A missing or unreadable
/// key can be reported without copying key paths into the catalog.
pub(crate) mod tensorlake_creation {
    use farhelm_proto::environment::{CreationOwnership, CreationScope};
    use farhelm_proto::provisioning::PlanSteps;
    use farhelm_proto::recipes::RecipeSize;

    pub(crate) const ACCOUNT_UNREADABLE: &str = "Farhelm could not read its Tensorlake settings";
    pub(crate) const API_KEY_MISSING: &str =
        "No Tensorlake API key is saved in Settings → Tensorlake";
    pub(crate) const SSH_KEY_MISSING: &str = "Create Farhelm's SSH key in Settings → Tensorlake";
    pub(crate) const SSH_KEY_UNAVAILABLE: &str = "Check Farhelm's SSH key in Settings → Tensorlake";
    /// Why a session cannot start without a readable key, for an agent's launch,
    /// a launch already under way and a confirmed host setup.
    /// [`SSH_KEY_MISSING`] and [`SSH_KEY_UNAVAILABLE`] are the recipe list's,
    /// which can tell a missing key from an unreadable one and shows the setup
    /// beside it. This one stands alone, so it also says to register the key.
    pub(crate) const SESSION_SSH_KEY_NOT_READY: &str =
        "create and register Farhelm's SSH key in Settings → Tensorlake first";

    /// The reason for the wait stays on the step as phase messages change.
    /// A rebuild can invalidate even a brand new prepared snapshot.
    pub(crate) const PREPARATION_EXPLANATION: &str = "Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, \
         or when the prepared snapshot is more than 24 hours old.";

    /// Copy plan needs the possible charges even when the steps omit work
    /// that looks unnecessary at probe time (R-HW2HV). On a setup retry
    /// the row's owner still determines the timeout and deletion policy,
    /// even when the host has no sessions. Keep these disclosures in sync
    /// with the GUI's creation summary in environment_ui.rs.
    pub(crate) fn setup_disclosure(
        scope: &CreationScope,
        resources: RecipeSize,
        steps: &PlanSteps,
    ) -> String {
        let (owner, lifetime) = match scope.ownership {
            CreationOwnership::Standalone => (
                "Tensorlake host",
                "On Usage Credits, Tensorlake suspends the idle sandbox after 24 hours without a Farhelm connection. \
                 This sandbox stays until you delete it in Hosts.",
            ),
            CreationOwnership::Session => (
                "Sandbox session",
                "Tensorlake suspends the idle sandbox after 30 minutes without a Farhelm connection. \
                 Deleting its last session irreversibly removes the sandbox, every process, its files and snapshots, \
                 except any snapshot that a recipe on this helm uses as its base. \
                 If the sandbox has no sessions, delete it in Hosts.",
            ),
        };
        let work = if scope.allow_build {
            let unit = if resources.cpus == 1 { "CPU" } else { "CPUs" };
            format!(
                "Farhelm may use billed temporary sandboxes to build a missing snapshot and to prepare a snapshot if needed. Each temporary sandbox can use {} {unit}, {} GB memory and up to {} GB disk.",
                resources.cpus, resources.memory_gb, resources.disk_gb
            )
        } else {
            "Setup will not build or prepare a snapshot.".to_owned()
        };
        let actions = steps
            .steps
            .iter()
            .map(|s| match &s.explanation {
                Some(explanation) => format!("{}\n  {explanation}", s.name),
                None => s.name.clone(),
            })
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "{}\n{owner} · Recipe: {}\n{actions}\n{work}\n\
             This sandbox bills while running. See https://www.tensorlake.ai/pricing. \
             While Farhelm is connected, it suspends idle sandboxes after {} minutes by default. \
             You can change the delay or turn auto-suspend off in Settings → Hosts. \
             Snapshot storage still bills while suspended, and Farhelm never resumes a sandbox on its own. \
             {lifetime}",
            steps.lead,
            scope.recipe,
            farhelm_proto::DEFAULT_IDLE_AUTO_SUSPEND_MINUTES,
        )
    }
}

/// Provider-owned selection retains source exclusion until create first
/// observes Running. Private inner fields prevent fabricating that guard.
pub(crate) enum PreparedArtifact {
    Tensorlake(crate::tensorlake::hosts::PreparedSandbox),
    Podman(podman::PreparedContainer),
}

/// Progress sinks reveal preparation only when work is actually required.
/// Named text is bounded by the provider before reaching the operation view.
#[async_trait::async_trait]
pub(crate) trait PreparationProgress: Send + Sync {
    /// Invalidate Hosts when a create becomes outstanding or is refused.
    /// Waiting for the next progress step can hide a long-running create.
    /// Preparation alone never has a host binding to publish.
    fn binding_changed(&self) {}

    async fn needed(&self);
    async fn step(&self, text: String);
}

/// The single ordinary installer used by both providers' checkpoint work.
/// Providers establish the machine's login manager/home before calling it;
/// success verifies stopped enablement, whole-state absence and machine-id.
#[async_trait::async_trait]
pub(crate) trait EnvironmentPreparer: Send + Sync {
    async fn prepare(
        &self,
        route: &crate::access::RemoteRoute,
        home: std::path::PathBuf,
    ) -> anyhow::Result<recipes::PreparedInstallFacts>;
}

/// Creation may recover an existing resource. Its install coordinates are
/// read from the saved create record, never from the currently selected image.
pub(crate) struct CreatedEnvironment {
    pub(crate) created: bool,
}

/// Provider discovery retains canonical identity separately from its name.
/// The optional fields describe a leftover at listing time. None of them
/// establishes ownership or authorizes cleanup.
pub(crate) struct OwnedEnvironment {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) place: Place,
    pub(crate) role: String,
    pub(crate) recipe: Option<String>,
    pub(crate) status: Option<String>,
    /// Unix seconds.
    pub(crate) created_at: Option<i64>,
}

/// The I/O seam used by actors, lifecycle operations and confirmed removal.
/// Scripted implementations can control observations without changing the
/// static policy selected by the binding's provider.
#[async_trait::async_trait]
pub(crate) trait EnvironmentProvider: Send + Sync {
    /// Admit/join explicit Settings work, then answer while the shared
    /// registry/feed retains progress. Launch preparation never calls this.
    async fn rebuild_recipe(
        &self,
        name: &str,
        place: Place,
        events: Arc<FleetEvents>,
    ) -> anyhow::Result<()>;

    /// Cleanup follows shared recipe-wide deletion admission. Each provider
    /// owns enumeration, cancellation and confirmed cleanup at all its places.
    async fn clean_recipe(&self, name: &str, deletion: &build::DeleteGuard) -> anyhow::Result<()>;
    /// Read cached place availability and local account state only, never
    /// contacting a host. A launch refusal can reach an agent, so this
    /// projection must omit private command evidence.
    async fn places(&self) -> anyhow::Result<Vec<EnvironmentPlace>>;

    /// Recheck the saved opt-out for this attempt. A provider without an
    /// opt-out cannot authorize a skip. Unbilled work needs no skip.
    async fn skip_authorized(&self) -> anyhow::Result<bool> {
        Ok(false)
    }

    /// Recipe cards may include a local diagnosis for the same refusal.
    /// The UI channel re-reads these after each fleet bump, so this must
    /// never start a check. Most providers have only one projection.
    async fn places_for_gui(&self) -> anyhow::Result<Vec<EnvironmentPlace>> {
        self.places().await
    }

    /// Session launches may prepare a built Tensorlake source but may never
    /// start a billed software build. Podman builds lazily at its place.
    async fn ensure_prepared(
        &self,
        name: &str,
        recipe: &recipes::Recipe,
        place: Place,
        events: Arc<FleetEvents>,
        progress: &dyn PreparationProgress,
    ) -> anyhow::Result<PreparedArtifact>;

    /// A missing artifact permits recorded-create recovery only. The row
    /// and its reserved name exist before any create request is sent.
    async fn create(
        &self,
        binding: &EnvironmentBinding,
        prepared: Option<PreparedArtifact>,
        progress: &dyn PreparationProgress,
    ) -> anyhow::Result<CreatedEnvironment>;

    /// Confirm this helm's ownership marks at the selected place. Incomplete
    /// session rows must remain distinguishable from actual hosted sessions.
    async fn list_owned(&self, place: Place) -> anyhow::Result<Vec<OwnedEnvironment>>;
    /// Read status once per attempt, inside the actor's bounded attempt budget.
    /// `Ok(Unknown)` is an answer and must refuse dialing. `Err` means the
    /// provider could not answer and invokes its static unanswered-status policy.
    async fn status(
        &self,
        binding: &EnvironmentBinding,
    ) -> Result<EnvironmentStatus, StatusUnanswered>;

    /// Validate the locked row before calling [`lifecycle::Change::perform`].
    /// Both Suspend and Resume need the same connection hold and attribution
    /// rules, including when the machine is already at the target state.
    async fn change_lifecycle(&self, change: lifecycle::Change<'_>) -> anyhow::Result<()>;

    /// Confirm destruction of recorded resources and provider leftovers before
    /// permitting the host row to be forgotten. Failure retains ownership.
    async fn destroy(&self, binding: &EnvironmentBinding) -> anyhow::Result<Destroyed>;

    /// Acquire resources for this exact connection before it becomes routable.
    /// Cancellation must drop partially acquired leases. Their lifetime covers
    /// the hook-to-Connected publication gap and ends before a hold parks.
    async fn connected(
        &self,
        row: &HostRow,
        client: Arc<SupervisorClient>,
        events: Arc<FleetEvents>,
    ) -> ConnectedResources;
}

/// Connection-scoped credentials and recipe relays. Dropping a tunnel lease
/// also retires its claiming client, even when another owner keeps an Arc.
/// An ordinary SSH host's connection carries a credentials lease too (from
/// the manager's own hook rather than a provider), and never tunnels.
#[derive(Default)]
pub(crate) struct ConnectedResources {
    pub(crate) _tunnels: Option<crate::tensorlake::tunnels::TunnelLease>,
    pub(crate) _credentials: Option<crate::provisioning::credential_delivery::ConnectionLease>,
}

/// Explicit provider slots keep dispatch exhaustive. Production installs both
/// real services once; isolated ordinary-host tests may omit unavailable I/O.
/// Missing slots report an unanswered read rather than successful provider work.
#[derive(Clone, Default)]
pub(crate) struct Providers {
    tensorlake: Option<Arc<dyn EnvironmentProvider>>,
    podman: Option<Arc<dyn EnvironmentProvider>>,
    #[cfg(test)]
    tensorlake_test: Option<Arc<TestProvider>>,
}

/// Names used in both the cleanup error and the store's independent recheck.
/// A recipe can still own resources on a provider its current base excludes.
pub(crate) fn cleanup_provider_name(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::Tensorlake => "Tensorlake",
        ProviderKind::Podman => "Podman",
    }
}

impl Providers {
    /// Try every installed provider under the one deletion guard. A failure
    /// retains its resources while independent places can finish cleanup.
    /// Return every failure in the message and keep the first as the cause
    /// for the caller's HTTP status and consent handling.
    pub(crate) async fn clean_recipe(
        &self,
        name: &str,
        deletion: &mut build::DeleteGuard,
    ) -> anyhow::Result<()> {
        #[cfg(not(test))]
        let Self { tensorlake, podman } = self;
        #[cfg(test)]
        let Self {
            tensorlake,
            podman,
            tensorlake_test: _,
        } = self;
        // Tensorlake comes last, because only its cleanup can drop records
        // that still name something alive. If Podman's work is not done, the
        // recipe stays, and so must those records: the choice to forget them
        // is part of deleting the recipe (R-G6YCY).
        let mut failures = Vec::new();
        for (kind, provider) in [
            (ProviderKind::Podman, podman),
            (ProviderKind::Tensorlake, tensorlake),
        ] {
            if let Some(provider) = provider
                && let Err(error) = provider.clean_recipe(name, deletion).await
            {
                deletion.block_removal(error.is::<recipes::UnconfirmedImageCapture>());
                failures.push((cleanup_provider_name(kind), error));
            }
        }
        // The reply and the order of two questions name Tensorlake first.
        failures.reverse();
        // Keep the first error in the chain so the HTTP layer still sees
        // its status and, for a missing capture, its confirmation marker.
        // A capture blocked behind another provider's failure will ask
        // for confirmation on retry from its saved absence observation.
        //
        // An ordinary failure goes before an offer to forget something: the
        // user would answer that question and then meet the failure anyway.
        // Two questions keep their order, and the app sends both answers.
        failures.sort_by_key(|(_, error)| {
            error.is::<recipes::RecipeCleanupUnconfirmed>()
                || error.is::<recipes::UnconfirmedImageCapture>()
        });
        let mut failures = failures.into_iter();
        let Some((first_name, first)) = failures.next() else {
            return Ok(());
        };
        // Name every provider before any remote text. The late-failure
        // log keeps only the first 400 characters of the response.
        let mut names = vec![first_name];
        let mut details = String::new();
        for (provider, error) in failures {
            names.push(provider);
            details.push_str(&format!(" — {provider}: {error:#}"));
        }
        if !details.is_empty() {
            // http_error uses {:#}, so anyhow appends the first cause
            // and its separator after this provider's name.
            details.push_str(&format!(" — {first_name}"));
        }
        Err(first.context(format!(
            "Recipe cleanup failed on {}{details}",
            names.join(" and ")
        )))
    }
    /// Aggregate cached availability for the GUI only. Explicit field destructuring makes
    /// a new slot require a decision here as well as in ordinary dispatch.
    pub(crate) async fn places(&self) -> anyhow::Result<Vec<EnvironmentPlace>> {
        #[cfg(not(test))]
        let Self { tensorlake, podman } = self;
        #[cfg(test)]
        let Self {
            tensorlake,
            podman,
            tensorlake_test: _,
        } = self;
        let mut places = Vec::new();
        for provider in [tensorlake, podman].into_iter().flatten() {
            places.extend(provider.places_for_gui().await?);
        }
        Ok(places)
    }
    /// Production installs both real services once before actors start.
    pub(crate) fn new(
        tensorlake: Arc<dyn EnvironmentProvider>,
        podman: Arc<dyn EnvironmentProvider>,
    ) -> Self {
        Self {
            tensorlake: Some(tensorlake),
            podman: Some(podman),
            #[cfg(test)]
            tensorlake_test: None,
        }
    }
    /// Install the current concrete provider before any host actor starts.
    #[cfg(test)]
    pub(crate) fn with_tensorlake(tensorlake: Arc<dyn EnvironmentProvider>) -> Self {
        Self::test_tensorlake(None, tensorlake)
    }

    /// Fixtures keep scripted actor observations while the real provider
    /// owns lifecycle/create/cleanup. Replacing an injected service updates
    /// that same registry adapter, never a second AppState registry.
    #[cfg(test)]
    pub(crate) fn with_scripted_tensorlake(
        observations: Arc<dyn EnvironmentProvider>,
        actual: Arc<dyn EnvironmentProvider>,
    ) -> Self {
        Self::test_tensorlake(Some(observations), actual)
    }

    #[cfg(test)]
    fn test_tensorlake(
        observations: Option<Arc<dyn EnvironmentProvider>>,
        actual: Arc<dyn EnvironmentProvider>,
    ) -> Self {
        let adapter = Arc::new(TestProvider {
            observations,
            actual: std::sync::Mutex::new(actual),
            validation: Default::default(),
        });
        Self {
            tensorlake: Some(adapter.clone()),
            podman: None,
            tensorlake_test: Some(adapter),
        }
    }

    /// Fill the Podman slot of a fixture's providers before its actors start.
    /// Fixtures otherwise leave it empty, which keeps container rows offline.
    #[cfg(test)]
    pub(crate) fn set_test_podman(&mut self, podman: Arc<dyn EnvironmentProvider>) {
        self.podman = Some(podman);
    }

    #[cfg(test)]
    pub(crate) fn set_test_tensorlake(&self, actual: Arc<dyn EnvironmentProvider>) {
        let adapter = self
            .tensorlake_test
            .as_ref()
            .expect("fixture installed its provider adapter before starting actors");
        *adapter.actual.lock().unwrap() = actual;
    }

    /// Resolve every provider explicitly. Absence follows the same status
    /// policy as another unanswered read, while mutation callers return it.
    pub(crate) fn get(
        &self,
        kind: ProviderKind,
    ) -> Result<&dyn EnvironmentProvider, StatusUnanswered> {
        match kind {
            ProviderKind::Tensorlake => self.tensorlake.as_deref().ok_or_else(|| {
                StatusUnanswered("Farhelm could not ask Tensorlake whether the sandbox is running: this helm has no Tensorlake account to ask".into(), None, AskAgain::Later)
            }),
            ProviderKind::Podman => self.podman.as_deref().ok_or_else(|| {
                StatusUnanswered("Farhelm could not ask Podman whether the container is running: this helm has no Podman provider".into(), None, AskAgain::Later)
            }),
        }
    }
}

/// Only test fixtures can replace service seams after their manager starts.
/// Scripted observations remain independent of real lifecycle ownership.
#[cfg(test)]
struct TestProvider {
    observations: Option<Arc<dyn EnvironmentProvider>>,
    actual: std::sync::Mutex<Arc<dyn EnvironmentProvider>>,
    /// Pause the next lifecycle operation after dispatch, before the real
    /// provider's validation and final permission check. The first vendor
    /// API call would be too late, as the actor is already held by then.
    validation: std::sync::Mutex<Option<ValidationGate>>,
}

/// The test gets the release handle only once dispatch has reached the provider.
#[cfg(test)]
type ValidationGate = tokio::sync::oneshot::Sender<tokio::sync::oneshot::Sender<()>>;

#[cfg(test)]
impl TestProvider {
    /// Arm before expiry. Only the test holding the release handle can
    /// let the real provider proceed with the already-dispatched change.
    fn hold_validation(&self) -> tokio::sync::oneshot::Receiver<tokio::sync::oneshot::Sender<()>> {
        let (entered, wait) = tokio::sync::oneshot::channel();
        assert!(self.validation.lock().unwrap().replace(entered).is_none());
        wait
    }

    fn actual(&self) -> Arc<dyn EnvironmentProvider> {
        self.actual.lock().unwrap().clone()
    }
    fn observations(&self) -> Arc<dyn EnvironmentProvider> {
        self.observations.clone().unwrap_or_else(|| self.actual())
    }
}

#[cfg(test)]
#[async_trait::async_trait]
impl EnvironmentProvider for TestProvider {
    async fn skip_authorized(&self) -> anyhow::Result<bool> {
        self.actual().skip_authorized().await
    }

    async fn places(&self) -> anyhow::Result<Vec<EnvironmentPlace>> {
        self.actual().places().await
    }
    async fn places_for_gui(&self) -> anyhow::Result<Vec<EnvironmentPlace>> {
        self.actual().places_for_gui().await
    }
    async fn rebuild_recipe(
        &self,
        name: &str,
        place: Place,
        events: Arc<FleetEvents>,
    ) -> anyhow::Result<()> {
        self.actual().rebuild_recipe(name, place, events).await
    }
    async fn clean_recipe(&self, name: &str, deletion: &build::DeleteGuard) -> anyhow::Result<()> {
        self.actual().clean_recipe(name, deletion).await
    }
    async fn ensure_prepared(
        &self,
        name: &str,
        recipe: &recipes::Recipe,
        place: Place,
        events: Arc<FleetEvents>,
        progress: &dyn PreparationProgress,
    ) -> anyhow::Result<PreparedArtifact> {
        self.actual()
            .ensure_prepared(name, recipe, place, events, progress)
            .await
    }
    async fn create(
        &self,
        binding: &EnvironmentBinding,
        artifact: Option<PreparedArtifact>,
        progress: &dyn PreparationProgress,
    ) -> anyhow::Result<CreatedEnvironment> {
        self.actual().create(binding, artifact, progress).await
    }
    async fn list_owned(&self, place: Place) -> anyhow::Result<Vec<OwnedEnvironment>> {
        self.actual().list_owned(place).await
    }
    async fn status(
        &self,
        binding: &EnvironmentBinding,
    ) -> Result<EnvironmentStatus, StatusUnanswered> {
        self.observations().status(binding).await
    }
    async fn change_lifecycle(&self, change: lifecycle::Change<'_>) -> anyhow::Result<()> {
        let hold = self.validation.lock().unwrap().take();
        if let Some(entered) = hold {
            let (release, wait) = tokio::sync::oneshot::channel();
            entered.send(release).unwrap();
            wait.await.unwrap();
        }
        self.actual().change_lifecycle(change).await
    }
    async fn destroy(&self, binding: &EnvironmentBinding) -> anyhow::Result<Destroyed> {
        self.actual().destroy(binding).await
    }
    async fn connected(
        &self,
        row: &HostRow,
        client: Arc<SupervisorClient>,
        events: Arc<FleetEvents>,
    ) -> ConnectedResources {
        self.observations().connected(row, client, events).await
    }
}

/// What to do when a host's deletion can be neither carried out nor confirmed
/// with any saved key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OnUnconfirmed {
    /// Keep the host. Everything but the answer to the Hosts question.
    Keep,
    /// Forget it. The user chose that after a warning about its cost.
    Forget,
}

/// The user's choice to forget a host whose environment may still exist and
/// cost money. It permits forgetting the row like a [`Destroyed`] proof, but it
/// is not one, so that nothing can mistake it for a confirmed deletion.
///
/// Only a deletion that just ended unconfirmed can become one, so an outage or
/// a deletion that works never forgets anything (R-ZSN74).
#[derive(Debug)]
pub(crate) struct ForgottenByUser {
    host: HostId,
}

impl ForgottenByUser {
    pub(crate) fn after(unconfirmed: &crate::tensorlake::hosts::DeletionUnconfirmed) -> Self {
        Self {
            host: unconfirmed.host(),
        }
    }

    /// The one row this choice permits forgetting.
    pub(crate) fn host(&self) -> HostId {
        self.host
    }
}

/// Why an environment host's row may be forgotten.
#[derive(Debug)]
pub(crate) enum Cleared {
    Destroyed(Destroyed),
    Forgotten(ForgottenByUser),
}

/// Provider-owned evidence permits forgetting exactly one resource row.
/// Each provider keeps its successful-cleanup constructor private. Wrapping its
/// opaque proof preserves that boundary when callers use the shared I/O seam.
#[derive(Debug)]
pub(crate) enum Destroyed {
    Tensorlake(crate::tensorlake::hosts::SandboxDeleted),
    Podman(podman::ContainerDeleted),
}

impl Destroyed {
    /// The store rejects a proof issued for another registry row.
    pub(crate) fn host(&self) -> HostId {
        match self {
            Self::Tensorlake(proof) => proof.host(),
            Self::Podman(proof) => proof.host(),
        }
    }
}
