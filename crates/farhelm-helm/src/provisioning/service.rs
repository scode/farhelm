//! Process-local orchestration authority for probes and one run per host.

#[path = "automatic.rs"]
mod automatic;
#[path = "tensorlake_add.rs"]
mod tensorlake_add;

#[cfg(test)]
#[path = "session_launch_failure_tests.rs"]
pub(crate) mod session_launch_failure_tests;
#[cfg(test)]
pub(super) use automatic::AttemptState;
pub(crate) use automatic::AutomaticUpdates;

#[cfg(test)]
use super::backend::OfflineBackend;
#[cfg(not(test))]
use super::backend::SystemBackend;
use super::backend::{
    ActionOutcome, BackendFailure, PreparedPayload, ProbeObservation, ProbeTarget,
    ProvisioningBackend, ReachOutcome, path_text,
};
use super::credential_delivery::CredentialDelivery;
use super::http::{
    AddRequest, HostPlanResponse, ProbeDestination, ProbeRequest, ProbeResponse,
    ProgressViews as _, ProvisionRequest, ProvisioningRequestError, ProvisioningRuns,
    ProvisioningView, RunAccepted, RunStatus, StepStatus,
};
use super::payloads::{PayloadSelection, PayloadSource, production_payloads};
use super::plan::{
    PlanLayout, ProvisioningAction, ProvisioningOperation, ProvisioningPlan, ProvisioningTarget,
    ResolvedPath, UninstallFacts,
};
use super::setup_sign_in::SignInIntent;
use super::uninstall_refusal::REMOVE_INSTEAD;
use crate::manager::{ConnectionManager, HostState, PromptedSignIn, ProvisionLockGuard, peer_text};
use crate::store::{
    DialedAs, FirstContactOutcome, HelmStore, HostId, HostKind, HostRow, HostStoreError,
};
use anyhow::{Context as _, bail};
use farhelm_proto::AgentKind;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// What the hosts panel says instead of installing or updating a
/// supervisor on the helm's own machine.
///
/// The panel never does either there (D1/D9). The desktop app starts this
/// machine's supervisor itself whenever it opens and none answers
/// (`farhelm-desktop`'s `spawn`), so the remedy for a missing one is to
/// reopen the app, not an install from the panel beside it.
const LOCAL_REOPEN_HANDOFF: &str = "this is the helm's own machine: the Farhelm app starts its supervisor here when it \
     opens; quit Farhelm and open it again to start it";

/// What the hosts panel says when uninstall is chosen for the helm's own
/// machine. The panel never removes Farhelm there: `farhelm uninstall` does,
/// with the ownership checks that machine's installation needs.
const LOCAL_UNINSTALL_HANDOFF: &str =
    "this is the helm's own machine; remove Farhelm here with farhelm uninstall";

/// How many running sessions an uninstall refusal names before summarizing
/// the rest as a count, so a busy host cannot make the message unbounded.
const UNINSTALL_REFUSAL_NAMED_SESSIONS: usize = 10;

const ATTACH_TIMEOUT: Duration = Duration::from_secs(30);

const MAX_PENDING_PLANS: usize = 64;
/// Setup, manual Update, uninstall, Tensorlake setup and new environment
/// launches share these four interactive runs across the fleet (R-WWEPC).
pub(super) const MAX_CONCURRENT_RUNS: usize = 4;
/// Interactive probes and planning can proceed even with all four runs busy.
const MAX_CONCURRENT_PLANS: usize = 4;
/// Keep the previous ceiling for automatic checks while reserving all four
/// interactive places for the user. A scan and a check resuming after SSH
/// sign-in on another host must be able to make progress together.
const MAX_CONCURRENT_AUTOMATIC_PLANS: usize = 4;
/// One host at a time (R-R4XDT): automatic updates take turns with each
/// other, never with interactive runs. Unlike the other budgets, nothing
/// queues for it: admission declines while it is taken ([`AutomaticRunSlot`]),
/// except for an update whose SSH sign-in check has just succeeded (normally
/// on the user's answer), which starts beside the one holding it
/// ([`AutomaticAdmission::AnsweredSignIn`]).
pub(super) const MAX_CONCURRENT_AUTOMATIC_RUNS: usize = 1;
const MAX_CONCURRENT_PROGRESS_READS: usize = 8;
/// How many failed session launches whose environment is gone the helm keeps
/// listing ([`ProvisioningMemory::ended_launches`]). The session launcher
/// reads the reason as soon as the failure is pushed, so a few suffice.
/// The bound keeps a long-running helm from accumulating every failure.
const MAX_ENDED_LAUNCHES: usize = 16;

/// Bounded process-local state behind plan confirmation and progress reads.
#[derive(Default)]
pub(super) struct ProvisioningMemory {
    pub(super) plans: HashMap<String, PendingPlan>,
    tensorlake_plans: HashMap<String, tensorlake_add::TensorlakeAddPlan>,
    takeovers: HashMap<String, PendingTakeover>,
    plan_order: VecDeque<String>,
    pub(super) runs: HashMap<HostId, ProvisioningView>,
    /// A silent host can first identify itself at the final attach. Keep
    /// that answer with the run ID so Adopt can recognize advice for the
    /// replacement even after Retry changes the live connection status.
    /// This is evidence for displaying advice only, never for connecting.
    refused_attach: HashMap<HostId, RefusedAttach>,
    pub(super) busy: std::collections::HashSet<HostId>,
    /// Give a host action time to replay planning and confirm after a shared sign-in.
    manual_ssh_handoffs: HashMap<HostId, tokio::time::Instant>,
    tasks: HashMap<HostId, tokio::task::JoinHandle<()>>,
    /// Bind failure suppression to the automatic run, so a simultaneous manual
    /// run cannot accidentally claim or clear the automatic retry boundary.
    automatic_runs: HashMap<HostId, AutomaticRun>,
    /// Runs of failed session launches whose cleanup removed their fresh
    /// environment, oldest first, at most [`MAX_ENDED_LAUNCHES`].
    ///
    /// Removing the host forgets its entry in `runs` with it, yet the run is
    /// where an accepted environment create's outcome lands (R-JC44E). The launcher
    /// has nowhere else to read the reason. So the launch keeps a copy
    /// here, taken before its cleanup starts so that the listing never goes
    /// without the run, and publishes the failure on it
    /// ([`Self::launch_run_to_end`] finds it). Kept apart from `runs` so that
    /// map still holds only registered hosts; host ids are never reused, so a
    /// kept run cannot come to describe another host. Gone with the helm
    /// process, like every run.
    pub(super) ended_launches: VecDeque<ProvisioningView>,
}

impl ProvisioningMemory {
    /// A running manual action already holds the admission fence through its busy claim.
    pub(super) fn begin_manual_ssh_handoff(
        &mut self,
        host: HostId,
        now: tokio::time::Instant,
    ) -> Option<tokio::time::Instant> {
        if self.busy.contains(&host) {
            return None;
        }
        let deadline = now + Duration::from_secs(30);
        self.manual_ssh_handoffs.insert(host, deadline);
        Some(deadline)
    }

    /// Both planning and final admission consult the same deadline, even if the expiry wake is delayed.
    pub(super) fn manual_ssh_handoff_active(&self, host: HostId) -> bool {
        self.manual_ssh_handoffs
            .get(&host)
            .is_some_and(|deadline| tokio::time::Instant::now() < *deadline)
    }

    /// Whether automatic updates stay away from `host` because of what the
    /// user did there: a sign-in just answered for their own action, or an
    /// Uninstall that failed (R-39HEM). An update after that Uninstall would
    /// put back what it had already removed.
    ///
    /// The failed run itself is the memory: any setup, Update or Uninstall the
    /// user starts there replaces it. Adopt and a helm restart forget it.
    pub(super) fn yields_to_user(&self, host: HostId) -> bool {
        self.manual_ssh_handoff_active(host) || self.failed_uninstall(host)
    }

    /// The same run that keeps automatic updates away is the only one Adopt can discard.
    fn failed_uninstall(&self, host: HostId) -> bool {
        self.runs.get(&host).is_some_and(|run| {
            run.operation == Some(ProvisioningOperation::Uninstall)
                && run.status == RunStatus::Failed
        })
    }

    /// New approvals of every kind share the existing pending-plan bound.
    /// Removing the oldest id must also drop its payload.
    fn remember_approval(&mut self, probe_id: &str) {
        if self.plan_order.len() >= MAX_PENDING_PLANS
            && let Some(expired) = self.plan_order.pop_front()
        {
            self.plans.remove(&expired);
            self.tensorlake_plans.remove(&expired);
            self.takeovers.remove(&expired);
        }
        self.plan_order.push_back(probe_id.to_string());
    }

    /// Keep `run` as an ended launch's, dropping the oldest ended ones past
    /// the bound. A copy still running belongs to a launch whose cleanup has
    /// not finished and is never dropped: that launch still has to publish its
    /// failure on it. Those are bounded anyway, by the run slots.
    pub(super) fn keep_ended_launch(&mut self, run: ProvisioningView) {
        self.ended_launches.push_back(run);
        while self.ended_launches.len() > MAX_ENDED_LAUNCHES {
            let Some(oldest) = self
                .ended_launches
                .iter()
                .position(|kept| kept.status != RunStatus::Running)
            else {
                break;
            };
            self.ended_launches.remove(oldest);
        }
    }

    /// The run `run_id` of `host` that a launch publishes its end on: the
    /// host's own entry while the host is registered, with any copy kept of
    /// it dropped (a copy left running would never be evicted), or else the
    /// copy kept once cleanup removed the host. Both failure publications
    /// (a failed launch's and a panicked one's) find their run here.
    pub(super) fn launch_run_to_end(
        &mut self,
        host: HostId,
        run_id: &str,
    ) -> Option<&mut ProvisioningView> {
        let is_it =
            |run: &ProvisioningView| run.host_id == host && run.run_id.as_deref() == Some(run_id);
        if self.runs.get(&host).is_some_and(is_it) {
            self.ended_launches.retain(|kept| !is_it(kept));
            return self.runs.get_mut(&host);
        }
        self.ended_launches.iter_mut().find(|run| is_it(run))
    }
}

/// An automatic update's hold on [`MAX_CONCURRENT_AUTOMATIC_RUNS`], taken at
/// admission and kept by the run's task until the task ends.
///
/// Admission only claims a host once this is in hand, so a host never sits
/// busy and locked in a queue behind other hosts' updates (R-5PK8W): it
/// stays unclaimed, and the automatic scan admits it once the slot frees.
/// That makes the release a wake-up the scan depends on. The scan skips
/// planning while the slot is taken, and a scan woken by the run's own end
/// (`end_run` bumps before the task finishes) can still see it taken. So
/// dropping this releases the permit first and bumps the fleet's events
/// after, on every path that ends the run's hold: a normal end, a launch
/// withdrawn before its task started, a Remove aborting the task, a panic.
///
/// An update admitted beside the slot's holder ([`Self::beside`]) carries
/// no permit at all. It still counts as an automatic run for
/// `launch_claimed_run`, which is what keeps it off the interactive slots.
pub(super) struct AutomaticRunSlot {
    permit: Option<tokio::sync::OwnedSemaphorePermit>,
    events: Arc<crate::feed::FleetEvents>,
}

impl AutomaticRunSlot {
    /// Hold `permit` until dropped, then wake whoever watches `events`.
    pub(super) fn new(
        permit: tokio::sync::OwnedSemaphorePermit,
        events: Arc<crate::feed::FleetEvents>,
    ) -> Self {
        Self {
            permit: Some(permit),
            events,
        }
    }

    /// The update of a host whose sign-in check just succeeded (normally the
    /// user's answer), running beside the one that holds the automatic slot
    /// (R-R4XDT's exception): no permit, so the scan's
    /// one-at-a-time turn is untouched, and no interactive slot either.
    /// Dropping it wakes nobody: it frees nothing the scan waits for, and
    /// `end_run` has already woken the fleet for the host it frees.
    pub(super) fn beside(events: Arc<crate::feed::FleetEvents>) -> Self {
        Self {
            permit: None,
            events,
        }
    }
}

impl Drop for AutomaticRunSlot {
    fn drop(&mut self) {
        // Release before waking: a scan woken first could still see the
        // slot taken and plan nothing, with no later wake to retry.
        if let Some(permit) = self.permit.take() {
            drop(permit);
            self.events.bump();
        }
    }
}

/// Which automatic update is asking to start, for the one case where that
/// changes the answer: the automatic slot is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AutomaticAdmission {
    /// The fleet scan found the host eligible. It waits its turn: admission
    /// declines while another host's update holds the slot (R-5PK8W).
    Scan,
    /// The host's automatic SSH sign-in check has just succeeded, normally
    /// because the user answered it. The update starts at once, beside any
    /// update holding the slot, because the fresh connection lapses after
    /// about a minute and waiting would mean asking the same question again
    /// (R-R4XDT's exception, decided 2026-12-13).
    AnsweredSignIn,
}

/// The connection at failure, which can differ from the one planning observed:
/// an update may reconnect after learning its install paths before it fails.
struct AutomaticRun {
    run_id: String,
    failed_incarnation: Option<u64>,
}

/// The identity that answered this run's final dial, before Adopt or
/// Retry could replace the refusal in the host's current status.
struct RefusedAttach {
    run_id: String,
    identity: String,
}

/// A confirmed plan retains the registration inputs used before execution.
#[derive(Clone)]
pub(super) struct PendingPlan {
    plan: ProvisioningPlan,
    confirmation: PendingConfirmation,
}

/// The facts a confirmation must revalidate before its first mutation.
#[derive(Clone)]
enum PendingConfirmation {
    Add {
        registration: ProbeRegistration,
        original_target: ProbeTarget,
    },
    Update {
        host: HostId,
        target: ProbeTarget,
        expected_identity: Option<String>,
        registration: ProbeRegistration,
    },
    /// UNINSTALL revalidates by planning again and requiring the same plan
    /// (see [`ProvisioningService::revalidate`]), so beyond the host it needs
    /// only the registration the plan was made against.
    Uninstall {
        host: HostId,
        registration: ProbeRegistration,
    },
}

/// Only Execute authorizes the frozen plan. Discovery can settle Add
/// without work, and an identity conflict stops Uninstall before removal.
enum Revalidation {
    Execute,
    UseAsIs(String),
    /// The connection reported a duplicate after planning. Keep this
    /// preflight refusal with the run, before any step can execute.
    DuplicateUninstall(String, farhelm_proto::ui_channel::DuplicateIdentityRefusal),
}

/// Registry input paired with a probe, separate from the executor's target
/// because registration owns SSH metadata while execution owns transport.
#[derive(Clone, PartialEq, Eq)]
enum ProbeRegistration {
    Local,
    /// A disposable host already owns its row. Its synthetic destination
    /// must never pass through ordinary SSH registration.
    ExistingEnvironment {
        guard: crate::store::PodmanInstallGuard,
    },
    Ssh {
        destination: String,
        /// Preserve the route that proved the supervisor identity or produced this install plan.
        tailscale: bool,
        remote_farhelm: Option<String>,
        remote_state_dir: Option<String>,
        /// A probe of a registered host can only converge that entry. The destination may be reused after Remove.
        existing_host: Option<(HostId, String)>,
        /// Set only for an add from the add host dialog
        /// ([`crate::store::NewHostEntry`]); kept through a pending setup
        /// confirmation so the confirmed add still refuses a duplicate and
        /// still writes the alias. A registration derived from a stored row
        /// never carries one.
        new_entry: Option<crate::store::NewHostEntry>,
    },
}

/// The exact connection coordinates and identity proved by one completed
/// hello. Keeping this owned lets registration commit the same facts after
/// the probe process has been reaped.
struct DiscoveredDial {
    farhelm: PathBuf,
    state_dir: Option<PathBuf>,
    identity: Option<String>,
    /// The probe used the registered entry's own settings, as Update's does.
    /// Paths it resolved then name the supervisor that the entry already
    /// reached. An Add's probe uses the settings that came with the Add.
    through_entry: bool,
}

/// The discovery that an explicit Add host confirmation can accept. Keep
/// the registration and dial coordinates together so a confirmation cannot
/// authorize takeover of a newly probed destination.
struct PendingTakeover {
    registration: ProbeRegistration,
    discovered: DiscoveredDial,
    build_version: String,
    owner_revision: String,
}

/// What [`ProvisioningService::delete_registered_host`] does with the host's
/// run task, if it still has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RunTask {
    /// Abort it and wait for it to end: Remove, which holds the host's
    /// provisioning lock itself, so any task left is a finished run's.
    Abort,
    /// Only drop its handle: UNINSTALL's last step, which IS that task.
    Detach,
}

/// The run is over and its failure published, so its task has nothing left to
/// do.
struct RunEnded;

/// Process-local orchestration authority for probes and one run per host.
pub struct ProvisioningService {
    backend: Arc<dyn ProvisioningBackend>,
    pub(super) setup_sign_in: Option<Arc<super::setup_sign_in::SetupSignIn>>,
    delivery: Arc<CredentialDelivery>,
    /// The localhost tunnels of the helm's application state, which takes
    /// them from here ([`Self::tunnels`]), so that forgetting a host closes
    /// its tunnels whoever forgets it (R-C5RDQ). The listeners hold the
    /// application state only weakly, so sharing them keeps no helm alive.
    tunnels: Arc<crate::tunnels::TunnelManager>,
    payloads: Arc<dyn PayloadSource>,
    store: HelmStore,
    pub(super) manager: Arc<ConnectionManager>,
    layout: PlanLayout,
    local_farhelm: PathBuf,
    /// The oldest source release whose update mechanics this helm supports.
    /// Injected services use a fixed floor so release-policy changes cannot
    /// silently change orchestration fixtures' admission assumptions.
    pub(super) upgrade_floor: &'static str,
    pub(super) memory: tokio::sync::Mutex<ProvisioningMemory>,
    /// Order policy commits against automatic prompt activation and the final busy/progress claim.
    /// Held only for local authorization and admission, never for host locks or
    /// remote work; manual Update does not acquire it.
    pub(crate) automatic_update_admission: tokio::sync::Mutex<()>,
    /// Interactive runs' fleet-wide budget ([`MAX_CONCURRENT_RUNS`]), shared
    /// with Tensorlake setup and environment session launches in
    /// `tensorlake_add.rs`. Automatic updates never take one of these.
    pub(super) run_slots: Arc<tokio::sync::Semaphore>,
    /// Automatic updates' own budget ([`MAX_CONCURRENT_AUTOMATIC_RUNS`]).
    /// Before it existed, automatic updates took `run_slots` like any other
    /// run, so four slow background updates could stall every setup, manual
    /// Update, uninstall and new sandbox or container launch in the fleet.
    /// Taken at admission, never waited for ([`AutomaticRunSlot`]).
    pub(super) automatic_run_slots: Arc<tokio::sync::Semaphore>,
    /// Serializes ADD confirmations from looking up the destination's row
    /// to the run claiming its host, so two confirmations for the same
    /// destination cannot both see it unclaimed and the later one rewrite
    /// the row under the earlier one's run (see [`Self::start_add`]).
    /// Session environment admission and recipe Delete's use check
    /// ([`Self::exclude_registration`]) take it too, so a recipe cannot gain
    /// a host while its deletion is being admitted.
    add_confirmations: Arc<tokio::sync::Mutex<()>>,
    /// Interactive checks share this limit across setup, Update and uninstall.
    pub(super) plan_slots: tokio::sync::Semaphore,
    /// A slow fleet scan must leave room for manual checks on unrelated hosts
    /// even before any automatic run has started.
    pub(super) automatic_plan_slots: tokio::sync::Semaphore,
    /// Feed bumps can make every mounted row read at once. Queue those cheap
    /// reads modestly so fleet size cannot become handler fan-out.
    progress_read_slots: tokio::sync::Semaphore,
    /// Fail the next durable-to-live registry handoff so tests can prove the
    /// database and actor set do not diverge after registration commits.
    #[cfg(test)]
    pub(super) fail_registry_sync: std::sync::atomic::AtomicBool,
    /// Hold the next durable-to-live registry handoff. Lets a test drop the
    /// request that is registering a host after its row is saved and before
    /// its actor is reconciled.
    #[cfg(test)]
    pub(super) registry_sync_gate: std::sync::Mutex<Option<Arc<TestBoundaryGate>>>,
    /// Hold the next automatic attempt immediately before its admission lock,
    /// so a completed opt-out can be ordered before the final policy check.
    #[cfg(test)]
    pub(super) automatic_admission_gate: std::sync::Mutex<Option<AutomaticAdmissionHold>>,
    /// Hold the next run's task once [`Self::end_run`] has published the
    /// run's end, before the task goes on. It stands in for a scheduler that
    /// parks the task right there, the gap in which a client could once read
    /// a finished run while the run still held its host's provisioning lock.
    #[cfg(test)]
    pub(super) run_end_gate: std::sync::Mutex<Option<Arc<TestBoundaryGate>>>,
    /// Make the next session launch's task panic before its first step, so a
    /// test can show that the launch's run still ends (see
    /// `start_session_environment`). Nothing else can make that task panic
    /// on purpose.
    #[cfg(test)]
    pub(super) panic_session_launch: std::sync::atomic::AtomicBool,
    /// Stands in for this helm's build in [`Self::helm_build`]: every test
    /// binary is a development build (`0.0.0-unreleased`), for which
    /// nothing is ever newer, so the downgrade refusal needs a release
    /// build to compare against.
    #[cfg(test)]
    pub(super) helm_build_override: std::sync::Mutex<Option<String>>,
}

/// A one-shot hold on a named test boundary. Registry reconciliation,
/// automatic admission and a run's end use independent instances so tests
/// release only the operation whose lifetime they are proving.
#[cfg(test)]
pub(super) struct TestBoundaryGate {
    /// Notified when the operation reaches the boundary.
    pub(super) reached: tokio::sync::Notify,
    /// Notified by the test to let the operation go on.
    pub(super) release: tokio::sync::Notify,
}

/// Keep an optional sender inside the held admission future. Its receiver's
/// cancellation proves that future was dropped before the test releases the
/// hold; an empty action list alone would leave detached admission unobserved.
#[cfg(test)]
pub(super) type AutomaticAdmissionHold = (
    Arc<TestBoundaryGate>,
    Option<tokio::sync::oneshot::Sender<()>>,
);

/// The attach step's failure for a state in which the helm answered the
/// supervisor this run installed and refused it, or `None` for any other
/// state.
///
/// The four refusals are the connection manager's answers to a supervisor
/// that does respond: another protocol version, an identity other than the
/// one on record, no identity at all, or an identity another registry entry
/// holds. Each message names the refusal and what to do about it, reusing
/// the wording the hosts panel already uses, so the run fails with the
/// reason the panel shows instead of a bare "timed out".
/// `listed_twice` holds what a [`HostState::Duplicate`]'s message names
/// ([`ProvisioningService::listed_twice`]). The whole sentence is the failure's
/// context with an empty second half, because it is a complete reason of
/// Farhelm's own. Builds and identities came from the peer, so they go
/// through [`peer_text`] (escaped and bounded).
///
/// `Unreachable` and `Retired` deliberately get no early stop: the attach
/// step's fresh window outlasts an unreachable verdict, and anything else is
/// left to its ordinary 30-second budget.
fn attach_refusal(state: &HostState, listed_twice: Option<&ListedTwice>) -> Option<BackendFailure> {
    const REFUSED: &str = "the helm refused the supervisor this run installed";
    let sentence = match state {
        HostState::VersionSkew {
            peer_protocol,
            peer_build,
            our_protocol,
            our_build,
            remediation,
            ..
        } => {
            let skew = farhelm_proto::io::VersionSkew {
                peer_protocol: *peer_protocol,
                peer_build: peer_text(peer_build),
                our_protocol: *our_protocol,
                our_build: our_build.clone(),
                // Built only for its rendering, which names nothing else.
                peer_database_schema: None,
                peer_helm: None,
                peer_owner_refusal: None,
                peer_host_identity: None,
            };
            format!("{REFUSED}: {skew}. {remediation}")
        }
        HostState::IdentityMismatch { recorded, reported } => format!(
            "{REFUSED}: it reports identity {}, but this host's recorded identity is {}; adopt the \
             identity or fix the destination",
            peer_text(reported),
            peer_text(recorded),
        ),
        HostState::OwnedElsewhere { owner, .. } => format!("{REFUSED}. {}", owner_refusal(owner)),
        HostState::IdentityUnverified { recorded } => {
            format!("{REFUSED}: it {}", unverified_identity_remedy(recorded))
        }
        HostState::Duplicate { identity, .. } => {
            format!("{REFUSED}: {}.", shared_identity(listed_twice?, identity))
        }
        // Not a refusal of the supervisor, but just as final for this run:
        // nothing is dialed while the sandbox is suspended, so waiting out
        // the attach would only time out.
        HostState::Suspended { .. } => "the host's environment was suspended during \
             setup; resume it and run setup again"
            .to_string(),
        HostState::Stopped { .. } => {
            "the host's environment is stopped; use Resume to start it".into()
        }
        HostState::EnvironmentChanging { .. } => "the host's environment is changing \
             its running state; wait for that operation, then run setup again"
            .to_string(),
        _ => return None,
    };
    Some(BackendFailure::new(sentence, ""))
}

/// A refusal can establish which supervisor answered during discovery. After
/// installation the new supervisor also has to accept the connection.
enum AttachGoal {
    CheckPeer,
    Connect,
}

/// What the registry confirmed when setup, Update or Uninstall refused a duplicate.
pub(super) enum ListedTwice {
    /// A frozen duplicate can outlive the claim. An unreadable registry
    /// leaves us just as uncertain about the holder as a missing match.
    Unconfirmed,
    /// Both kinds and the holder's name come from the same registry read.
    /// Keep the display name raw. The GUI quotes it separately from our prose.
    Confirmed {
        refused: HostKind,
        holder: HostKind,
        name: String,
    },
}

/// Why a host listed twice is refused, and the way out (R-JWFRY).
///
/// Both kinds matter. Only an SSH entry is merely forgotten when it is removed:
/// the local host has no Remove, and removing a sandbox or container deletes
/// it, so the other entry is offered for removal only when it is an SSH host.
/// And only an SSH entry has a destination to change, so any other refused host
/// is told about its own Delete, where it has one. The Hosts panel words the
/// same choices with the menu's own command names.
///
/// A failed run can stay visible after a claim changes hands. Date the
/// match to the refusal and defer to Hosts for the current conflict.
pub(super) fn shared_identity(listed: &ListedTwice, identity: &str) -> String {
    let identity = peer_text(identity);
    match listed {
        ListedTwice::Confirmed {
            refused,
            holder,
            name,
        } => {
            let name = peer_text(name);
            let removal_only_forgets =
                !holder.is_reserved_local() && !holder.removal_deletes_machine();
            let advice = if refused.destination_is_editable() {
                if removal_only_forgets {
                    "correct the wrong SSH address or remove whichever entry you don't want"
                } else {
                    "remove this entry or correct its SSH address"
                }
            } else {
                match (removal_only_forgets, refused.removal_deletes_machine()) {
                    (true, true) => {
                        "remove the other entry or use this host's menu to delete its sandbox or container"
                    }
                    (true, false) => "remove the other entry",
                    (false, true) => "use this host's menu to delete its sandbox or container",
                    // Neither entry can be given up without losing a machine, so there is nothing to advise.
                    (false, false) => {
                        return format!(
                            "the reported Farhelm ID ({identity}) matched {name} when Farhelm checked. Check Hosts for the current status"
                        );
                    }
                }
            };
            format!(
                "the reported Farhelm ID ({identity}) matched {name} when Farhelm checked. \
                 If Hosts shows the same conflict, {advice}. If you keep this entry, choose Retry from its menu"
            )
        }
        ListedTwice::Unconfirmed => format!(
            "the reported Farhelm ID ({identity}) matched another entry, but Farhelm couldn't \
             confirm which entry still has it. Choose Retry from this host's menu in Hosts"
        ),
    }
}

/// A collision found during registration is a conflict both on the
/// initial probe and when a running supervisor appears at confirmation.
fn registration_refusal(reason: &str) -> anyhow::Error {
    ProvisioningRequestError::Refused(format!(
        "Farhelm couldn't register this supervisor because {reason}."
    ))
    .into()
}

/// Registration bounds and quotes each peer value before composing its
/// duplicate refusal. Applying the diagnostic excerpt limit to the whole
/// message could cut off the remedy after a long escaped ID. Keep display
/// escaping, and keep the excerpt limit for all other registration errors.
fn registration_failure(context: &str, error: anyhow::Error) -> BackendFailure {
    if let Some(ProvisioningRequestError::Refused(message)) = error.downcast_ref() {
        return BackendFailure::new(crate::diagnostic::escaped_lines(message), "");
    }
    BackendFailure::own(context, format!("{error:#}"))
}

/// Why Update is refused for a host that reports another identity than the
/// recorded one, whether the connection, planning's own check or the last check
/// after confirmation saw it.
fn changed_identity_refusal(recorded: &str, reported: &str) -> String {
    format!(
        "Farhelm can't update this host because it now reports host ID {} instead of the \
         expected {}. Choose Adopt or fix this host's destination first.",
        peer_text(reported),
        peer_text(recorded),
    )
}

/// An answered hello with no identity calls for a fresh report or a registry change.
fn unverified_identity_remedy(recorded: &str) -> String {
    format!(
        "answered without an identity, but this host has identity {} on record. Wait until it \
         reports its identity again, or change this entry's destination or remove the entry.",
        peer_text(recorded),
    )
}

/// The running supervisor and the installed binary can each rule out an
/// Update after confirmation. Keep this local explanation out of host stderr.
pub(super) fn changed_update_target(refusal: String) -> BackendFailure {
    BackendFailure::new(
        format!(
            "This host changed before Update could run, so Farhelm didn't update it:\n{refusal}"
        ),
        "",
    )
}

/// UPDATE cannot use a completed hello without reestablishing the recorded identity.
fn update_identity_unverified(recorded: &str) -> String {
    format!(
        "Farhelm can't update this host until its host ID is verified. The supervisor {}",
        unverified_identity_remedy(recorded)
    )
}

/// A listed host offers Take over in Hosts, whether the connection actor
/// or the provisioning probe learned that another Farhelm manages it.
fn owner_refusal(owner: &farhelm_proto::HelmOwnerRefusal) -> String {
    format!(
        "Another Farhelm ({}) manages this host. Use Take over in Hosts first.",
        owner.tag
    )
}

/// Refuse an install over a known newer build (R-V0PFN). Only Update can
/// replace a running supervisor. Setup uses one that answers as it is.
///
/// Both actions install this helm's build, so a downgrade could leave
/// the host unreachable (R-K25S1).
/// As with the host list's version advisories, an unparseable version on
/// either side leaves the order unknown. The install can go ahead then.
fn downgrade_refusal(found: FoundBuild, host_build: &str, helm_build: &str) -> Option<String> {
    crate::hosts::build_is_newer(host_build, helm_build).then(|| {
        let description = match found {
            FoundBuild::Running => format!("This host runs Farhelm {host_build}"),
            FoundBuild::InstalledForSetup | FoundBuild::InstalledForUpdate => format!(
                "No supervisor is answering on this host, but Farhelm {} is installed there",
                peer_text(host_build)
            ),
        };
        if matches!(found, FoundBuild::InstalledForSetup) {
            return format!(
                "{description}. Setup would install the older version {helm_build}. \
                 Update Farhelm on this computer first."
            );
        }
        format!(
            "{description}, which is newer than this helm's {helm_build}. Update never installs an \
             older version over a newer one, so update this helm instead."
        )
    })
}

/// Which install [`downgrade_refusal`] would prevent. Only Update can
/// install over a running supervisor, and a stopped host needs different
/// wording because the build was found on disk.
#[derive(Clone, Copy)]
enum FoundBuild {
    Running,
    InstalledForSetup,
    InstalledForUpdate,
}

/// Why Update must not run against a host whose supervisor reports
/// `host_schema` as its database schema, or `None` when it may.
///
/// Version order alone misses this: a development build ranks below every
/// release, so updating a host back from a devbuild passes the downgrade
/// check, yet its supervisor may have migrated the database past what the
/// supervisor this helm installs can open, and that one would refuse it and
/// restart forever. A host that reports no schema keeps the old behavior.
fn schema_refusal(host_schema: Option<i64>) -> Option<String> {
    let ours = farhelm_proto::SUPERVISOR_SCHEMA_VERSION;
    host_schema.filter(|&theirs| theirs > ours).map(|theirs| {
        format!(
            "the host's supervisor database is at schema {theirs}, but the supervisor this \
             helm would install opens only up to {ours} and would refuse it; update this host \
             from a build at least as new as the one that last ran there"
        )
    })
}

/// Explain manual recovery when this helm cannot update the source release.
///
/// The probe can find a different installation than the registry names.
/// It precedes OS inspection, so give both stop commands (R-KFY6N,
/// R-KXYW8). Keep all host values quoted and out of those commands so
/// a line break in a path can't introduce another instruction.
pub(super) fn upgrade_floor_refusal(
    host_build: &str,
    floor: &str,
    dial_farhelm: &Path,
    dial_state_dir: Option<&Path>,
) -> Option<String> {
    if !farhelm_proto::below_upgrade_floor(host_build, floor) {
        return None;
    }
    let program = peer_text(&dial_farhelm.to_string_lossy());
    let data = match dial_state_dir {
        Some(path) => format!(
            "Its data folder is {}. Keep it, or delete it only if you accept losing \
             its Farhelm data. A new installation may not use every feature's older data.",
            peer_text(&path.to_string_lossy()),
        ),
        None => "The supervisor did not report its data folder. Locate it before choosing \
                 to delete data, and delete it only if you accept losing that data."
            .to_string(),
    };
    Some(format!(
        "The host runs Farhelm {}, which is too old to update in place. The oldest version \
         this Farhelm can update from is {floor}.\n\
         1. On that host, stop its Farhelm supervisor service. If Farhelm set it up, run the command for that host's operating system.\n\
         Linux: systemctl --user disable --now {}\n\
         macOS: launchctl bootout \"user/$(id -u)/io.farhelm.supervisor\"\n\
         2. Its Farhelm executable is {program}. Remove its installation folder only if that folder is \
         dedicated to Farhelm (normally ~/.local/lib/farhelm). For a shared or custom binary \
         folder, remove only the Farhelm-owned files, including that executable, and do not \
         delete the shared parent folder.\n\
         3. {data}\n\
         4. Remove the host from Farhelm and set it up again.",
        peer_text(host_build),
        crate::units::SUPERVISOR_UNIT_NAME,
    ))
}

/// Choose one unit from the total so a slow upload doesn't change
/// scales midway through. Tenths of a MiB keep the line short.
fn upload_amount(received: u64, total: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * KIB;
    let (scale, unit) = if total >= MIB {
        (MIB, "MiB")
    } else if total >= KIB {
        (KIB, "KiB")
    } else {
        return format!("{received} of {total} bytes");
    };
    format!(
        "{:.1} of {:.1} {unit}",
        received as f64 / scale as f64,
        total as f64 / scale as f64
    )
}

/// Select transport and payloads before the manager can run a connection hook.
/// Host setup and credential delivery share their validated backend. Snapshot
/// preparation selects its one-shot backend here too; a late attachment or a
/// second environment selection would leave initial work using different seams.
pub(crate) struct ProductionProvisioning {
    backend: Arc<dyn ProvisioningBackend>,
    setup_sign_in: Option<Arc<super::setup_sign_in::SetupSignIn>>,
    preparation_backend: Arc<dyn ProvisioningBackend>,
    payloads: Arc<dyn PayloadSource>,
    pub(crate) delivery: Arc<CredentialDelivery>,
}

/// The provisioning backend, preparation backend and payload source a helm
/// sets hosts up with, as [`ProductionProvisioning::new`] selects them.
type Transport = (
    Arc<dyn ProvisioningBackend>,
    Arc<dyn ProvisioningBackend>,
    Arc<dyn PayloadSource>,
);

/// The scripted backend, when this debug build was started with
/// [`E2E_BACKEND_ENV`] naming a marked directory inside its state directory.
///
/// That is how the GPUI app's end-to-end steps add, set up, update and fail
/// fake SSH hosts through the helm's real routes, plans, registration and
/// progress (`scripts/gui-agent.py start --scripted-hosts` prepares the
/// directory). It stands in for every command the helm runs on a host (setup,
/// Update and uninstall, and on environment hosts credential delivery and
/// preparation); connecting to a host's supervisor stays real ssh. The old browser
/// suite switched it on the same way in any build. Now only builds with debug
/// assertions read the variable, the condition that also keeps the
/// test-automation bridge out of release builds and devbuilds, so an installed
/// app neither consults it nor contains the backend. Unit tests never read it
/// either: they build the backend they want directly, and reading the process
/// environment would let a stray variable change them. A directory that fails
/// the backend's own containment and marker checks stops the helm from
/// starting rather than falling back to real ssh.
#[cfg(all(debug_assertions, not(test)))]
fn scripted_backend(state_dir: &Path) -> anyhow::Result<Option<Transport>> {
    use super::e2e::{E2E_BACKEND_ENV, E2ePayloads, E2eProvisioningBackend};
    let Some(root) = std::env::var_os(E2E_BACKEND_ENV).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let root = PathBuf::from(root);
    let backend: Arc<dyn ProvisioningBackend> =
        Arc::new(E2eProvisioningBackend::new(root.clone(), state_dir)?);
    tracing::warn!(
        directory = %root.display(),
        "the scripted provisioning backend is enabled: host setup and update actions are simulated"
    );
    Ok(Some((
        Arc::clone(&backend),
        backend,
        Arc::new(E2ePayloads(root.join("ENABLED"))),
    )))
}

/// Release builds and unit tests never select the scripted backend here; see
/// the debug build's version of this function.
#[cfg(any(test, not(debug_assertions)))]
fn scripted_backend(_state_dir: &Path) -> anyhow::Result<Option<Transport>> {
    Ok(None)
}

/// Select the default transport when no scripted backend is active.
///
/// Non-test builds use real [`SystemBackend`] instances (a shared connection
/// for ordinary provisioning and a one-shot backend for snapshot preparation,
/// per R-GYNR5). Unit-test builds select [`OfflineBackend`] instead so test
/// helms assembled via [`ProductionProvisioning::new`] never spawn real `ssh`
/// against fixture hostnames; tests that want [`SystemBackend`] construct it
/// directly.
#[cfg(not(test))]
fn default_transport(
    store: &HelmStore,
    state_dir: &Path,
    selection: PayloadSelection,
    release_build: bool,
) -> anyhow::Result<Transport> {
    // Resolve a relative payload selection against the same cwd as
    // the former service constructor, preserving its alias guard.
    let cwd = std::env::current_dir().context("reading the current working directory")?;
    Ok((
        Arc::new(SystemBackend::new(state_dir.to_path_buf()).with_helm_store(store.clone())),
        Arc::new(SystemBackend::one_shot(state_dir.to_path_buf()).with_helm_store(store.clone())),
        production_payloads(selection, state_dir, release_build, &cwd)?,
    ))
}

/// Offline transport for unit-test builds; see the non-test [`default_transport`].
#[cfg(test)]
fn default_transport(
    _store: &HelmStore,
    state_dir: &Path,
    selection: PayloadSelection,
    release_build: bool,
) -> anyhow::Result<Transport> {
    let cwd = std::env::current_dir().context("reading the current working directory")?;
    let offline: Arc<dyn ProvisioningBackend> = Arc::new(OfflineBackend);
    Ok((
        Arc::clone(&offline),
        offline,
        production_payloads(selection, state_dir, release_build, &cwd)?,
    ))
}

impl ProductionProvisioning {
    /// Select the ordinary transport and payload source once.
    /// Release payload policy follows the binary build, independently of the
    /// UI serving mode, just as it did in the former service constructor.
    /// A debug build may select the scripted backend instead (see
    /// [`scripted_backend`]). Unit-test builds select [`OfflineBackend`] so
    /// test helms never open real SSH connections.
    pub(crate) fn new(
        store: HelmStore,
        state_dir: &Path,
        selection: PayloadSelection,
        release_build: bool,
        ssh_sign_in: Option<Arc<crate::ssh_sign_in::SignIn>>,
    ) -> anyhow::Result<Self> {
        let scripted = scripted_backend(state_dir)?;
        // A scripted or offline test backend may list made-up hosts. It must
        // not open actual SSH connections to them.
        let setup_sign_in = if !cfg!(test) && scripted.is_none() {
            ssh_sign_in
                .map(|relay| Arc::new(super::setup_sign_in::SetupSignIn::new(relay, "ssh".into())))
        } else {
            None
        };
        let (backend, preparation_backend, payloads): Transport = match scripted {
            Some(scripted) => scripted,
            None => default_transport(&store, state_dir, selection, release_build)?,
        };
        let places = crate::environment::podman_probe::PodmanPlaces::new(state_dir);
        let delivery = CredentialDelivery::with_places(store, Arc::clone(&backend), places);
        Ok(Self {
            backend,
            setup_sign_in,
            preparation_backend,
            payloads,
            delivery,
        })
    }

    /// Replace the Podman check's commands with a test's stand-ins, before
    /// anything else is built from these sources. Delivery is rebuilt around a
    /// new cache because the cache's commands are fixed at construction, and
    /// every later reader (Tensorlake, the helm state) takes the cache from
    /// delivery, so they all share the stand-in one as production shares its.
    /// That includes the connection manager, which registers ordinary SSH
    /// hosts' connections in delivery: this runs before the manager is built,
    /// and `AppState` refuses a manager holding the replaced instance.
    #[cfg(test)]
    pub(crate) fn with_place_commands(
        mut self,
        store: HelmStore,
        commands: Arc<dyn crate::environment::podman_probe::PlaceCommands>,
    ) -> Self {
        self.delivery = CredentialDelivery::with_places(
            store,
            Arc::clone(&self.backend),
            crate::environment::podman_probe::PodmanPlaces::with_commands(commands),
        );
        self
    }

    /// Construct preparation before the manager exists, using the transport
    /// and payload policy already selected for this helm. It has no store,
    /// delivery service or manager through which it could configure a host.
    pub(crate) fn snapshot_preparer(
        &self,
        state_dir: &Path,
    ) -> Arc<dyn crate::tensorlake::prepared::SnapshotPreparer> {
        Arc::new(
            crate::tensorlake::prepared::TensorlakeSnapshotPreparer::new(
                Arc::clone(&self.preparation_backend),
                self.environment_preparer(state_dir),
                state_dir,
            )
            .expect("the selected helm state directory has valid Tensorlake access"),
        )
    }

    /// Both providers checkpoint installations through this same executor.
    pub(crate) fn environment_preparer(
        &self,
        state_dir: &Path,
    ) -> Arc<dyn crate::environment::EnvironmentPreparer> {
        Arc::new(super::snapshot_preparer::InstallerSnapshotPreparer::new(
            Arc::clone(&self.preparation_backend),
            Arc::clone(&self.payloads),
            PlanLayout::production(state_dir.to_path_buf()),
            farhelm_proto::BUILD_VERSION.to_string(),
        ))
    }
}

impl ProvisioningService {
    /// A skewed host can enter SignInNeeded without changing incarnation.
    /// Both admission and a late sign-in failure must still belong to an
    /// entry and connection that need the update.
    pub(super) fn automatic_connection_matches(
        &self,
        host: HostId,
        entry: &str,
        incarnation: u64,
    ) -> bool {
        self.manager.status(host).is_some_and(|current| {
            current.entry_uuid == entry
                && current.incarnation == incarnation
                && automatic::connection_needs_update(&current.state, &self.helm_build())
        })
    }

    /// Give an owned fixture the same installer seams without retaining the
    /// service, manager or delivery hook. The injected backend must implement
    /// the explicit checkpoint guard; its default still refuses preparation.
    #[cfg(test)]
    pub(super) fn snapshot_preparer(
        &self,
    ) -> Arc<dyn crate::tensorlake::prepared::SnapshotPreparer> {
        let installer = Arc::new(super::snapshot_preparer::InstallerSnapshotPreparer::new(
            Arc::clone(&self.backend),
            Arc::clone(&self.payloads),
            self.layout.clone(),
            self.helm_build(),
        ));
        Arc::new(
            crate::tensorlake::prepared::TensorlakeSnapshotPreparer::new(
                self.backend.clone(),
                installer,
                &self.layout.local_state_dir,
            )
            .expect("the injected state directory has valid Tensorlake access"),
        )
    }

    /// Drive one real scan with caller-owned attempt memory, without a timer or
    /// background scheduling, so retry tests can name the exact event boundary.
    #[cfg(test)]
    pub(super) async fn scan_automatic_updates(
        self: &Arc<Self>,
        attempted: &mut HashMap<HostId, AttemptState>,
    ) -> anyhow::Result<()> {
        automatic::scan(self, attempted).await
    }

    /// The preference writer calls this under the admission lock after it commits an opt-out.
    /// The fleet watch may coalesce an immediate re-enable, so the cancellation belongs to the write.
    pub(crate) fn cancel_automatic_sign_ins(&self) {
        if let Some(setup) = &self.setup_sign_in {
            setup.cancel_automatic_checks();
        }
    }

    /// Make sure the setup connection to `destination`, an address typed for `host` and not saved, is signed in.
    ///
    /// `Ok` means a command can use it now, or that this connection cannot ask questions and the command will say
    /// what is wrong. An error from [`super::provisioning_error`]'s pending kind means the user has to sign in first:
    /// answer with it, start it through [`super::activate_pending_sign_in`], and expect the request again.
    pub(crate) async fn sign_in_to_new_address(
        &self,
        host: &HostRow,
        destination: &str,
        deadline: tokio::time::Instant,
    ) -> anyhow::Result<()> {
        match &self.setup_sign_in {
            Some(setup) => setup.prepare_new_address(host, destination, deadline).await,
            None => Ok(()),
        }
    }

    /// Route edits take the host's route write guard after retiring its automatic-only preflight.
    pub(crate) fn cancel_automatic_sign_in_on_host(&self, host: HostId) {
        if let Some(setup) = &self.setup_sign_in {
            setup.cancel_automatic_host(host);
        }
    }

    /// Wake the ordinary fleet scan when priority expires. A manual admission or a later deadline can
    /// retire this timer before it acts. The timer does not keep the helm alive.
    pub(super) fn wake_after_manual_ssh_handoff(
        self: &Arc<Self>,
        host: HostId,
        deadline: tokio::time::Instant,
    ) {
        let service = Arc::downgrade(self);
        tokio::spawn(async move {
            tokio::time::sleep_until(deadline).await;
            let Some(service) = service.upgrade() else {
                return;
            };
            let mut memory = service.memory.lock().await;
            if memory.manual_ssh_handoffs.get(&host) == Some(&deadline) {
                memory.manual_ssh_handoffs.remove(&host);
                drop(memory);
                service.manager.events().bump();
            }
        });
    }

    /// Production composition uses real process/file operations and
    /// resolves `selection`/`release_build` (D13, D18) into a real payload
    /// source via [`production_payloads`] — see that function for what each
    /// [`PayloadSelection`] resolves to.
    pub(crate) fn production(
        store: HelmStore,
        manager: Arc<ConnectionManager>,
        helm_state_dir: PathBuf,
        sources: ProductionProvisioning,
    ) -> anyhow::Result<Arc<Self>> {
        let local_farhelm =
            std::env::current_exe().context("locating the running farhelm binary")?;
        Ok(Arc::new(Self {
            backend: sources.backend,
            setup_sign_in: sources.setup_sign_in,
            delivery: sources.delivery,
            tunnels: Arc::default(),
            payloads: sources.payloads,
            store,
            manager,
            layout: PlanLayout::production(helm_state_dir),
            local_farhelm,
            upgrade_floor: farhelm_proto::UPGRADE_FLOOR,
            memory: tokio::sync::Mutex::new(ProvisioningMemory::default()),
            automatic_update_admission: tokio::sync::Mutex::new(()),
            run_slots: Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT_RUNS)),
            automatic_run_slots: Arc::new(tokio::sync::Semaphore::new(
                MAX_CONCURRENT_AUTOMATIC_RUNS,
            )),
            add_confirmations: Arc::default(),
            plan_slots: tokio::sync::Semaphore::new(MAX_CONCURRENT_PLANS),
            automatic_plan_slots: tokio::sync::Semaphore::new(MAX_CONCURRENT_AUTOMATIC_PLANS),
            progress_read_slots: tokio::sync::Semaphore::new(MAX_CONCURRENT_PROGRESS_READS),
            #[cfg(test)]
            fail_registry_sync: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            registry_sync_gate: std::sync::Mutex::new(None),
            #[cfg(test)]
            automatic_admission_gate: std::sync::Mutex::new(None),
            #[cfg(test)]
            run_end_gate: std::sync::Mutex::new(None),
            #[cfg(test)]
            panic_session_launch: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            helm_build_override: std::sync::Mutex::new(None),
        }))
    }

    /// Keep the production run machinery while the fixture chooses its
    /// backend, payload and install paths. A real install test must control
    /// all three to keep its writes inside the fixture.
    #[cfg(any(test, feature = "test-seams"))]
    pub(super) fn injected(
        store: HelmStore,
        manager: Arc<ConnectionManager>,
        backend: Arc<dyn ProvisioningBackend>,
        payloads: Arc<dyn PayloadSource>,
        layout: PlanLayout,
        local_farhelm: PathBuf,
    ) -> Arc<Self> {
        Arc::new(Self {
            delivery: CredentialDelivery::new(store.clone(), Arc::clone(&backend)),
            tunnels: Arc::default(),
            backend,
            setup_sign_in: None,
            payloads,
            store,
            manager,
            layout,
            local_farhelm,
            upgrade_floor: "0.0.0",
            memory: tokio::sync::Mutex::new(ProvisioningMemory::default()),
            automatic_update_admission: tokio::sync::Mutex::new(()),
            run_slots: Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT_RUNS)),
            automatic_run_slots: Arc::new(tokio::sync::Semaphore::new(
                MAX_CONCURRENT_AUTOMATIC_RUNS,
            )),
            add_confirmations: Arc::default(),
            plan_slots: tokio::sync::Semaphore::new(MAX_CONCURRENT_PLANS),
            automatic_plan_slots: tokio::sync::Semaphore::new(MAX_CONCURRENT_AUTOMATIC_PLANS),
            progress_read_slots: tokio::sync::Semaphore::new(MAX_CONCURRENT_PROGRESS_READS),
            #[cfg(test)]
            fail_registry_sync: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            registry_sync_gate: std::sync::Mutex::new(None),
            #[cfg(test)]
            automatic_admission_gate: std::sync::Mutex::new(None),
            #[cfg(test)]
            run_end_gate: std::sync::Mutex::new(None),
            #[cfg(test)]
            panic_session_launch: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            helm_build_override: std::sync::Mutex::new(None),
        })
    }

    /// Split one request into probe transport and eventual registry input.
    /// `access` is how the stored row for an SSH destination is reached, or the user's own setup when there is none.
    /// Carry that row's identity through the probe and confirmation because Remove can finish while either is open.
    fn target(
        &self,
        request: &ProbeRequest,
        access: crate::ssh::SshAccessKind,
        stored: Option<&HostRow>,
    ) -> anyhow::Result<(ProbeTarget, ProbeRegistration)> {
        match &request.target {
            ProbeDestination::Tensorlake { .. } | ProbeDestination::TensorlakeHost { .. } => {
                Err(anyhow::Error::new(ProvisioningRequestError::InvalidProbe(
                    "use the Tensorlake add flow for this target".into(),
                )))
            }
            ProbeDestination::Local => {
                if request.remote_farhelm.is_some()
                    || request.remote_state_dir.is_some()
                    || request.new_entry.is_some()
                {
                    return Err(anyhow::Error::new(ProvisioningRequestError::InvalidProbe(
                        "the local probe does not accept remote_farhelm, remote_state_dir or \
                         new_entry"
                            .to_string(),
                    )));
                }
                Ok((
                    ProbeTarget {
                        transport: ProvisioningTarget::Local,
                        probe_farhelm: self.local_farhelm.clone(),
                        probe_state_dir: Some(self.layout.local_state_dir.clone()),
                    },
                    ProbeRegistration::Local,
                ))
            }
            ProbeDestination::Ssh { destination, .. }
            | ProbeDestination::SshHost { destination, .. } => {
                crate::store::require_usable_destination(destination).map_err(|refusal| {
                    anyhow::Error::new(ProvisioningRequestError::InvalidProbe(refusal.to_string()))
                })?;
                if access == crate::ssh::SshAccessKind::Tailscale
                    && let Err(error) = crate::ssh::tailscale::destination_host(destination)
                {
                    return Err(ProvisioningRequestError::InvalidProbe(error.to_string()).into());
                }
                let new_entry = request
                    .new_entry
                    .as_ref()
                    .map(|entry| crate::store::NewHostEntry::new(entry.alias.as_deref()))
                    .transpose()
                    .map_err(anyhow::Error::new)?;
                let registration = ProbeRegistration::Ssh {
                    destination: destination.clone(),
                    tailscale: access == crate::ssh::SshAccessKind::Tailscale,
                    remote_farhelm: request.remote_farhelm.clone(),
                    remote_state_dir: request.remote_state_dir.clone(),
                    existing_host: stored.map(|row| (row.id, row.entry_uuid.clone())),
                    new_entry,
                };
                Ok((
                    ProbeTarget {
                        transport: ProvisioningTarget::remote(crate::access::RemoteRoute::Ssh {
                            destination: destination.clone(),
                            access,
                        }),
                        probe_farhelm: PathBuf::from(
                            request.remote_farhelm.as_deref().unwrap_or("farhelm"),
                        ),
                        probe_state_dir: request.remote_state_dir.as_deref().map(PathBuf::from),
                    },
                    registration,
                ))
            }
        }
    }

    /// Complete discovery before either registering an answer or retaining a
    /// non-mutating plan for later confirmation.
    ///
    /// On a helm-owned task (see `crate::run_owned`): the backend's probe
    /// starts a child in its own process group and kills that group only on
    /// its own exit paths, so a request dropped mid-probe (its client gone,
    /// during a probe of up to `PROBE_TIMEOUT`) killed only the
    /// direct child and could leave helpers it started, such as a
    /// user-configured ssh `ProxyCommand`, running. A dropped request now
    /// loses only the reply. The probe then runs to its end, so one that
    /// finds a running supervisor still registers the host, as the
    /// registration step already did on its own.
    pub async fn probe(self: &Arc<Self>, request: ProbeRequest) -> anyhow::Result<ProbeResponse> {
        let service = Arc::clone(self);
        crate::run_owned(async move { service.probe_owned(request).await }).await
    }

    /// The body of [`Self::probe`], run on a helm-owned task.
    async fn probe_owned(
        self: Arc<Self>,
        mut request: ProbeRequest,
    ) -> anyhow::Result<ProbeResponse> {
        let _slot = self
            .plan_slots
            .acquire()
            .await
            .expect("the provisioning planning semaphore is never closed");
        // The stored row for this destination, if this helm knows one. Its
        // paths fill in any the request leaves out (below), and a requested
        // path EQUAL to the stored one is not new input either: the host
        // row's own set up action sends its stored paths back.
        let stored = match &request.target {
            ProbeDestination::SshHost { host, destination } => {
                let row = self.host_row(*host).await?;
                if row.kind != HostKind::Ssh || row.destination.as_deref() != Some(destination) {
                    return Err(HostStoreError::StaleAttempt { host: *host }.into());
                }
                Some(row)
            }
            ProbeDestination::Ssh { destination, .. } => self
                .store
                .list_hosts()
                .await?
                .into_iter()
                .find(|row| row.destination.as_deref() == Some(destination.as_str())),
            ProbeDestination::Local
            | ProbeDestination::Tensorlake { .. }
            | ProbeDestination::TensorlakeHost { .. } => None,
        };
        // The ordinary SSH discovery path can adopt an answering supervisor
        // and persist its coordinates. An unfinished environment must instead
        // pass its provider's copied-state check before that durable dial gate
        // can open, even when a caller names its destination.
        if let Some(row) = &stored {
            require_environment_installed(row)?;
        }
        // What the person entered is held to the full rule, in the registry's
        // own words, before anything is probed: probing `~/...` reported
        // "not installed" for a host where Farhelm is installed and offered
        // to set it up. A path the helm already stores for this destination
        // keeps the looser rule, so a host stored before the full rule
        // existed can be set up again, which is what repairs it (the install
        // uses absolute paths and the host is re-registered with them).
        if matches!(
            request.target,
            ProbeDestination::Ssh { .. } | ProbeDestination::SshHost { .. }
        ) {
            fn entered<'a>(requested: Option<&'a str>, kept: Option<&str>) -> Option<&'a str> {
                requested.filter(|value| Some(*value) != kept)
            }
            crate::store::require_usable_remote_paths(
                entered(
                    request.remote_farhelm.as_deref(),
                    stored
                        .as_ref()
                        .and_then(|row| row.remote_farhelm.as_deref()),
                ),
                entered(
                    request.remote_state_dir.as_deref(),
                    stored
                        .as_ref()
                        .and_then(|row| row.remote_state_dir.as_deref()),
                ),
            )
            .map_err(|refusal| {
                anyhow::Error::new(ProvisioningRequestError::InvalidProbe(refusal.to_string()))
            })?;
        }
        // A rerun against a row this helm already knows must probe the
        // installed path recorded at registration, not fall back to PATH.
        // A brand-new helm has no such row; the remote probe itself also
        // checks the standard flat install path for that recovery case.
        // Resolve the existing row's lifecycle before an independent probe can dial it.
        if let Some(reason) = stored.as_ref().and_then(|row| self.lifecycle_refusal(row)) {
            return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                reason.to_string(),
            )));
        }
        if let Some(reason) = stored
            .as_ref()
            .and_then(|row| self.known_owner_refusal(row.id))
        {
            return Err(ProvisioningRequestError::Refused(reason).into());
        }
        let requested_mode = match request.target {
            ProbeDestination::Ssh { tailscale, .. } => tailscale,
            _ => None,
        };
        if let (Some(row), Some(requested_mode)) = (&stored, requested_mode)
            && row.tailscale != requested_mode
        {
            return Err(ProvisioningRequestError::Refused(
                "Change the Tailscale setting for this host in Host settings, then try again."
                    .into(),
            )
            .into());
        }
        // Registry SSH hosts keep their chosen mode. A Tensorlake host still uses Farhelm's key.
        let access = stored.as_ref().and_then(HostRow::ssh_access).unwrap_or(
            if requested_mode == Some(true) {
                crate::ssh::SshAccessKind::Tailscale
            } else {
                crate::ssh::SshAccessKind::UserConfig
            },
        );
        let _planning = self.lock_ssh_plan(stored.as_ref()).await?;
        if let Some(row) = &stored {
            request.remote_farhelm = request
                .remote_farhelm
                .or_else(|| row.remote_farhelm.clone());
            request.remote_state_dir = request
                .remote_state_dir
                .or_else(|| row.remote_state_dir.clone());
        }
        let from_agent = request
            .new_entry
            .as_ref()
            .is_some_and(|entry| entry.from_agent);
        let (mut target, registration) = self.target(&request, access, stored.as_ref())?;
        // An add from the add host dialog is refused before anything
        // contacts the destination when the destination is already a host
        // entry, the alias is already a host's name or, without an alias, the
        // destination is another host's alias (R-NDRWS). Registration checks
        // all of it again in its own transaction.
        if let ProbeRegistration::Ssh {
            destination,
            new_entry,
            ..
        } = &registration
        {
            if let Some(entry) = new_entry {
                self.store.check_new_entry(destination, entry).await?;
            }
            // An Add must name a duplicate even if its address predates
            // the port check. An unmarked probe can reuse that address
            // only while it belongs to a registered host.
            if new_entry.is_some() || stored.is_none() {
                crate::store::check_new_destination_port(destination).map_err(|refusal| {
                    ProvisioningRequestError::InvalidProbe(refusal.to_string())
                })?;
            }
        }
        // Pinned before anything contacts the host, so the sign-in check, the probe, the inspection and the plan all
        // describe one machine (R-HG9BC).
        self.pin_tailscale_peer(&mut target.transport, None, ProvisioningOperation::Add)
            .await?;
        if let Some(setup) = &self.setup_sign_in {
            setup
                .prepare(&target.transport, stored.as_ref(), SignInIntent::Discovery)
                .await?;
        }
        // Discovery comes FIRST, on every transport including the local
        // one: a running supervisor answers the protocol hello and is
        // registered as-is; the local handoff below only answers an absent
        // one.
        match self
            .backend
            .probe(&target)
            .await
            .map_err(anyhow::Error::new)?
        {
            ProbeObservation::Supervisor {
                build_version,
                host_identity,
                dial_farhelm,
                dial_state_dir,
                ..
            } => {
                let host_id = self
                    .register_discovered(
                        registration,
                        DiscoveredDial {
                            farhelm: dial_farhelm,
                            state_dir: dial_state_dir,
                            identity: host_identity.clone(),
                            through_entry: false,
                        },
                        build_version.clone(),
                        None,
                    )
                    .await?;
                Ok(ProbeResponse::Discovered {
                    host_id,
                    build_version,
                    host_identity,
                })
            }
            ProbeObservation::OwnedSupervisor {
                owner,
                build_version,
                host_identity,
                dial_farhelm,
                dial_state_dir,
            } => {
                if !matches!(
                    &registration,
                    ProbeRegistration::Ssh {
                        new_entry: Some(_),
                        ..
                    }
                ) {
                    if let Some(row) = &stored {
                        self.refresh_after_refusal(row.id, false).await;
                    }
                    return Err(ProvisioningRequestError::Refused(owner_refusal(&owner)).into());
                }
                // A new entry has no row offering Take over, and its probe
                // must report an install identity before Add host can offer it.
                if host_identity.is_none() {
                    return Err(ProvisioningRequestError::Refused(format!(
                        "Another Farhelm ({}) manages this host. Farhelm cannot take it over because the host reported no install identity.",
                        owner.tag
                    ))
                    .into());
                }
                if from_agent {
                    return Err(ProvisioningRequestError::Refused(format!(
                        "Another Farhelm ({}) manages this host. To take it over, close this dialog and choose Add host in Hosts.",
                        owner.tag
                    ))
                    .into());
                }
                let probe_id = uuid::Uuid::new_v4().to_string();
                let mut memory = self.memory.lock().await;
                memory.remember_approval(&probe_id);
                memory.takeovers.insert(
                    probe_id.clone(),
                    PendingTakeover {
                        registration,
                        discovered: DiscoveredDial {
                            farhelm: dial_farhelm,
                            state_dir: dial_state_dir,
                            identity: host_identity,
                            through_entry: false,
                        },
                        build_version,
                        owner_revision: owner.owner_revision.clone(),
                    },
                );
                Ok(ProbeResponse::OwnedElsewhere { probe_id, owner })
            }
            // A supervisor that answered but speaks another protocol is
            // still DISCOVERED: register it like any answering supervisor so
            // the host shows up with the manager's
            // version-skew state and its row carries the update action that
            // fixes it. Installing over it, or erroring out, would both be
            // wrong: something live owns that state directory. Its identity
            // stays unknown: a skewed peer may be too old to report one, and
            // one it does report proves nothing (R-DMXPN, R-0AYHN).
            ProbeObservation::SkewedSupervisor {
                peer_build,
                dial_farhelm,
                dial_state_dir,
                ..
            } => {
                let host_id = self
                    .register_discovered(
                        registration,
                        DiscoveredDial {
                            farhelm: dial_farhelm,
                            state_dir: dial_state_dir,
                            identity: None,
                            through_entry: false,
                        },
                        peer_build.clone(),
                        None,
                    )
                    .await?;
                Ok(ProbeResponse::Discovered {
                    host_id,
                    build_version: peer_build,
                    host_identity: None,
                })
            }
            ProbeObservation::Absent => {
                // Nothing answered on the helm's OWN machine, so the next
                // step would have been to install one — which is exactly
                // what the panel no longer does here. Tell the user to reopen
                // the Farhelm app.
                if matches!(target.transport, ProvisioningTarget::Local) {
                    return Ok(ProbeResponse::Manual {
                        reason: LOCAL_REOPEN_HANDOFF.to_string(),
                    });
                }
                let reach = match self
                    .backend
                    .inspect(&target)
                    .await
                    .map_err(anyhow::Error::new)?
                {
                    ReachOutcome::Supported(reach) => reach,
                    ReachOutcome::MacDesktopApp => {
                        return Ok(ProbeResponse::Manual {
                            reason: mac_app_refusal(ProvisioningOperation::Add),
                        });
                    }
                    ReachOutcome::Manual(reason) => return Ok(ProbeResponse::Manual { reason }),
                };
                let probe_id = uuid::Uuid::new_v4().to_string();
                let plan = self.layout.plan(
                    ProvisioningOperation::Add,
                    target.transport.clone(),
                    &reach,
                    &probe_id,
                )?;
                if let Some(refusal) = self.silent_downgrade_refusal(&target, &plan).await? {
                    return Err(ProvisioningRequestError::Refused(refusal).into());
                }
                let confirmation = plan.confirmation();
                let mut memory = self.memory.lock().await;
                memory.remember_approval(&probe_id);
                memory.plans.insert(
                    probe_id.clone(),
                    PendingPlan {
                        plan: plan.clone(),
                        confirmation: PendingConfirmation::Add {
                            registration,
                            original_target: target,
                        },
                    },
                );
                Ok(ProbeResponse::Provisionable {
                    probe_id,
                    steps: Box::new(plan.steps()),
                    plan,
                    confirmation,
                })
            }
        }
    }

    /// Register a host a probe found already running a supervisor, and
    /// settle a failed ADD the discovery makes obsolete, on a task this
    /// service owns (R-S6GA7).
    ///
    /// Registration saves the row and then reconciles the actor set and dials
    /// the host. Run on the request's task, a request dropped between those
    /// steps (its client gone) left a saved host with no actor: absent
    /// from the host list and never dialed, or for a re-probed host, still
    /// dialing its old paths, until something unrelated re-read the
    /// registry. A dropped request now loses only the reply. The probe that
    /// calls this now runs on a helm-owned task itself, so this inner one is
    /// belt and braces: it keeps registration owned if another caller
    /// appears.
    async fn register_discovered(
        self: &Arc<Self>,
        registration: ProbeRegistration,
        discovered: DiscoveredDial,
        build_version: String,
        owner_revision: Option<String>,
    ) -> anyhow::Result<HostId> {
        let service = Arc::clone(self);
        crate::run_owned(async move {
            let approved = if let Some(revision) = owner_revision {
                let identity = discovered
                    .identity
                    .clone()
                    .context("the host did not report its identity")?;
                Some((identity, revision))
            } else {
                None
            };
            let host_id = service
                .register(&registration, None, Some(discovered), approved)
                .await?;
            service
                .resolve_failed_add_discovery(host_id, &build_version)
                .await;
            anyhow::Ok(host_id)
        })
        .await
    }

    /// Accept an Add host decision exactly once. The registration task owns
    /// reconciliation and arming the actor even if the GUI stops waiting.
    pub(super) async fn confirm_takeover(
        self: &Arc<Self>,
        request: ProvisionRequest,
    ) -> anyhow::Result<ProbeResponse> {
        let service = Arc::clone(self);
        crate::run_owned(async move {
            let pending = {
                let mut memory = service.memory.lock().await;
                let pending = memory
                    .takeovers
                    .remove(&request.probe_id)
                    .ok_or(ProvisioningRequestError::UnknownPlan)?;
                memory.plan_order.retain(|id| id != &request.probe_id);
                pending
            };
            let host_identity = pending.discovered.identity.clone();
            let host_id = service
                .register_discovered(
                    pending.registration,
                    pending.discovered,
                    pending.build_version.clone(),
                    Some(pending.owner_revision),
                )
                .await?;
            Ok(ProbeResponse::Discovered {
                host_id,
                build_version: pending.build_version,
                host_identity,
            })
        })
        .await
    }

    /// Establish the host id and the exact dial configuration proved by the
    /// probe or chosen by a confirmed plan before a run starts.
    async fn register(
        &self,
        registration: &ProbeRegistration,
        plan: Option<&ProvisioningPlan>,
        discovered: Option<DiscoveredDial>,
        takeover: Option<(String, String)>,
    ) -> anyhow::Result<HostId> {
        let (host, inserted) = match registration {
            ProbeRegistration::ExistingEnvironment { guard } => {
                let farhelm = plan
                    .map(|plan| path_text(&plan.farhelm_path))
                    .transpose()?
                    .or(discovered
                        .as_ref()
                        .map(|dial| path_text(&dial.farhelm))
                        .transpose()?)
                    .or(guard.farhelm.clone());
                let state_dir = plan
                    .map(|plan| path_text(&plan.state_dir))
                    .transpose()?
                    .or(discovered
                        .as_ref()
                        .and_then(|dial| dial.state_dir.as_deref())
                        .map(path_text)
                        .transpose()?)
                    .or(guard.state_dir.clone());
                let (Some(farhelm), Some(state_dir)) = (farhelm, state_dir) else {
                    bail!("the container has no admitted installation coordinates");
                };
                anyhow::ensure!(
                    self.store
                        .admit_podman_install(guard.clone(), &farhelm, &state_dir)
                        .await?,
                    "the environment binding changed during provisioning"
                );
                (guard.host, false)
            }
            ProbeRegistration::Local => {
                let row = self
                    .store
                    .list_hosts()
                    .await?
                    .into_iter()
                    .find(|row| row.kind.is_reserved_local())
                    .context("the guaranteed local host row is missing")?;
                if let Some(identity) = discovered.and_then(|dial| dial.identity) {
                    match self
                        .store
                        .record_first_contact(row.id, &DialedAs::of(&row), &identity)
                        .await?
                    {
                        FirstContactOutcome::Recorded => {}
                        // Variant roles: `actual` = helm.db's value,
                        // `expected` = the caller's; see HostStoreError::IdentityMismatch.
                        FirstContactOutcome::Mismatch { recorded, reported } => {
                            return Err(anyhow::Error::new(HostStoreError::IdentityMismatch {
                                host: row.id,
                                expected: reported,
                                actual: Some(recorded),
                            }));
                        }
                        FirstContactOutcome::Collision { .. } => {
                            return Err(self.registration_collision(row.id, &identity).await);
                        }
                        FirstContactOutcome::StaleAttempt { .. } => {
                            return Err(anyhow::Error::new(HostStoreError::StaleAttempt {
                                host: row.id,
                            }));
                        }
                    }
                }
                (row.id, false)
            }
            ProbeRegistration::Ssh {
                destination,
                tailscale,
                remote_farhelm,
                remote_state_dir,
                existing_host,
                new_entry,
            } => {
                let discovered_identity = discovered
                    .as_ref()
                    .and_then(|dial| dial.identity.as_deref());
                let installed_farhelm = plan
                    .map(|plan| plan.farhelm_path.as_path())
                    .or_else(|| discovered.as_ref().map(|dial| dial.farhelm.as_path()));
                let installed_state = plan.map(|plan| plan.state_dir.as_path()).or_else(|| {
                    discovered
                        .as_ref()
                        .and_then(|dial| dial.state_dir.as_deref())
                });
                let farhelm = installed_farhelm
                    .map(path_text)
                    .transpose()?
                    .or_else(|| remote_farhelm.clone());
                let state_dir = installed_state
                    .map(path_text)
                    .transpose()?
                    .or_else(|| remote_state_dir.clone());
                let result = self
                    .store
                    .register_probed_ssh_host_with_mode(
                        destination,
                        farhelm.as_deref(),
                        state_dir.as_deref(),
                        discovered_identity,
                        new_entry.as_ref(),
                        *tailscale,
                        existing_host
                            .as_ref()
                            .map(|(id, entry)| (*id, entry.as_str())),
                        discovered.as_ref().is_some_and(|dial| dial.through_entry),
                    )
                    .await;
                // A new destination refused before registration has no entry
                // to retry. Keep the store's separate advice for that case.
                if let Err(error) = &result {
                    match error.downcast_ref() {
                        Some(HostStoreError::IdentityClaimed { host, identity, .. }) => {
                            return Err(self.registration_collision(*host, identity).await);
                        }
                        // Registration compares a recorded ID before looking for
                        // another holder. Here `expected` is the probe's ID.
                        Some(HostStoreError::IdentityMismatch { host, expected, .. }) => {
                            if let Some(reason) = self.claimed_mismatch(*host, expected).await {
                                return Err(registration_refusal(&reason));
                            }
                        }
                        _ => {}
                    }
                }
                result?
            }
        };
        let reconciled = async {
            self.sync_registry().await?;
            if let Some((expected_identity, owner_revision)) = takeover {
                self.manager
                    .take_over_discovered(host, &expected_identity, &owner_revision)?;
            } else if inserted && self.setup_sign_in.is_some() {
                // The newly started sessions actor owns its first dial. A second retry could interrupt its askpass.
                anyhow::ensure!(
                    self.manager.status(host).is_some(),
                    "the registered host actor is missing"
                );
            } else if self.setup_sign_in.is_some() {
                // Reconciliation applies a changed destination. Discovering an already-running supervisor at
                // confirmation does not give this run the right to interrupt the unchanged actor's question.
                anyhow::ensure!(
                    self.manager
                        .retry_for_provisioning(host, false)
                        .await?
                        .is_some(),
                    "the registered host actor was not available for retry"
                );
            } else if !self.manager.retry_now(host).await? {
                bail!("the registered host actor was not available for retry");
            }
            anyhow::Ok(())
        }
        .await;
        if let Err(error) = reconciled {
            if inserted {
                let rollback = self.store.remove_ssh_host(host).await;
                self.manager.stop_actor(host).await;
                if rollback.is_ok() {
                    self.manager.forget_cache_lock(host);
                }
                if let Err(rollback) = rollback {
                    return Err(error.context(format!(
                        "the new host row could not be reconciled, and rolling it back also failed ({rollback:#})"
                    )));
                }
            } else if let ProbeRegistration::Ssh {
                existing_host: Some((id, entry)),
                destination,
                ..
            } = registration
            {
                // Registry edits can commit between this probe's write and actor reconciliation.
                let row = self.host_row(*id).await?;
                if row.entry_uuid != *entry || row.destination.as_deref() != Some(destination) {
                    return Err(HostStoreError::StaleAttempt { host: *id }.into());
                }
            }
            return Err(error);
        }
        Ok(host)
    }

    /// This helm's own build, the version Setup or Update would install.
    fn helm_build(&self) -> String {
        #[cfg(test)]
        if let Some(build) = self
            .helm_build_override
            .lock()
            .expect("helm build override mutex poisoned")
            .clone()
        {
            return build;
        }
        farhelm_proto::BUILD_VERSION.to_string()
    }

    /// Reconcile durable registry changes with the actor set. The test seam
    /// exists to prove that a newly inserted row is rolled back when this
    /// post-commit step fails.
    async fn sync_registry(&self) -> anyhow::Result<()> {
        #[cfg(test)]
        if self
            .fail_registry_sync
            .swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            bail!("planted registry synchronization failure");
        }
        #[cfg(test)]
        {
            let gate = self
                .registry_sync_gate
                .lock()
                .expect("registry sync gate mutex poisoned")
                .take();
            if let Some(gate) = gate {
                gate.reached.notify_one();
                gate.release.notified().await;
            }
        }
        self.manager.sync_registry().await
    }

    /// Consume a confirmed plan exactly once, register first, then start ADD.
    ///
    /// Registering rewrites an existing row's dial paths and drops its
    /// connection, so for a destination that already has a row the run is
    /// claimed first: a host with a run in flight (an UPDATE restarting its
    /// supervisor is exactly when a probe mints an ADD plan for it) refuses
    /// with Busy before anything is rewritten, and the plan is kept for a
    /// later confirmation. Otherwise the refused request would still have
    /// repointed the host at paths the running UPDATE never installed, under
    /// the run that `host_provision_lock` promises a stable row.
    ///
    /// Everything from the claim on runs on a task this service owns
    /// (R-S6GA7): a claimed host left
    /// behind by a dropped request would refuse every later run as busy.
    pub async fn start_add(self: &Arc<Self>, request: AddRequest) -> anyhow::Result<RunAccepted> {
        let tensorlake = {
            let mut memory = self.memory.lock().await;
            let plan = memory.tensorlake_plans.remove(&request.probe_id);
            if plan.is_some() {
                memory.plan_order.retain(|id| id != &request.probe_id);
            }
            plan
        };
        if let Some(plan) = tensorlake {
            let service = Arc::clone(self);
            return crate::run_owned(async move {
                service.start_tensorlake_add(plan, request.consent).await
            })
            .await;
        }
        let pending = self.consume_plan(&request.probe_id).await?;
        if request.consent.is_some() {
            return Err(anyhow::Error::new(ProvisioningRequestError::InvalidProbe(
                "This setup plan doesn't use billing confirmation. Run setup again.".into(),
            )));
        }
        let service = Arc::clone(self);
        tokio::spawn(async move {
            service
                .claim_register_and_start(request.probe_id, pending)
                .await
        })
        .await
        .context("the add task ended unexpectedly")?
    }

    /// Exclude registration from the recipe-use check through Delete's
    /// admission. Release before any provider cleanup. Add and session launch
    /// check the resulting deletion guard under this same lock.
    pub(crate) async fn exclude_registration(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.add_confirmations.lock().await
    }

    /// The body of [`Self::start_add`] after the plan is consumed.
    async fn claim_register_and_start(
        self: Arc<Self>,
        probe_id: String,
        mut pending: PendingPlan,
    ) -> anyhow::Result<RunAccepted> {
        let PendingConfirmation::Add { registration, .. } = &pending.confirmation else {
            return Err(anyhow::Error::new(ProvisioningRequestError::UnknownPlan));
        };
        // Held until the run has claimed its host: another confirmation for
        // the same destination then finds the host busy instead of racing
        // this one past the lookup.
        let _confirming = Arc::clone(&self.add_confirmations).lock_owned().await;
        // A duplicate or a taken alias that appeared while the setup
        // confirmation was open is refused here, before the existing row is
        // claimed or anything is installed.
        if let ProbeRegistration::Ssh {
            destination,
            new_entry: Some(entry),
            ..
        } = registration
        {
            self.store.check_new_entry(destination, entry).await?;
        }
        let existing = match registration {
            // A stale confirmation must never claim the busy slot of a replacement at the same destination.
            ProbeRegistration::Ssh {
                existing_host: Some((host, _)),
                ..
            } => Some(*host),
            ProbeRegistration::Ssh { destination, .. } => self
                .store
                .list_hosts()
                .await?
                .into_iter()
                // Matched on the destination alone: only a row reached over
                // SSH has one, and naming a kind here would be the direct
                // kind comparison `HostKind`'s named questions replace.
                .find(|row| row.destination.as_deref() == Some(destination))
                .map(|row| row.id),
            ProbeRegistration::Local => None,
            ProbeRegistration::ExistingEnvironment { guard } => Some(guard.host),
        };
        if let Some(reason) = existing.and_then(|host| self.known_owner_refusal(host)) {
            return Err(ProvisioningRequestError::Refused(reason).into());
        }
        // Saving new paths can replace the actor that reports lifecycle state. Bind registration
        // to the existing row's provisioning lock before either changing paths or reconciling.
        let existing_write = if let Some(host) = existing {
            let mut memory = self.memory.lock().await;
            if memory.busy.contains(&host) {
                drop(memory);
                self.retain_plan(probe_id, pending).await;
                return Err(anyhow::Error::new(ProvisioningRequestError::Busy));
            }
            let lock = self.manager.try_host_provision_lock(host).ok_or_else(|| {
                ProvisioningRequestError::Refused(
                    "this host is busy with another operation; once it finishes, run setup again"
                        .into(),
                )
            })?;
            memory.busy.insert(host);
            Some(lock)
        } else {
            None
        };
        let registered = async {
            if let Some(host) = existing {
                let row = self.host_row(host).await?;
                if let Some(reason) = self.lifecycle_refusal(&row) {
                    return Err(ProvisioningRequestError::Refused(reason.into()).into());
                }
            }
            let host = self
                .register(registration, Some(&pending.plan), None, None)
                .await?;
            anyhow::Ok((host, registration_for_row(&self.host_row(host).await?)?))
        }
        .await;
        let (host, registered) = match registered {
            Ok(registered) => registered,
            Err(error) => {
                if let Some(existing) = existing {
                    // An automatic scan may have skipped this temporary claim
                    // even though registration failed before publishing a run.
                    self.memory.lock().await.busy.remove(&existing);
                    self.manager.events().bump();
                }
                return Err(error);
            }
        };
        if let PendingConfirmation::Add { registration, .. } = &mut pending.confirmation {
            *registration = registered;
        }
        let claimed = existing == Some(host);
        if let Some(existing) = existing.filter(|existing| *existing != host) {
            // The row found by destination was not the one registration
            // wrote (a concurrent change of the registry); release that
            // claim and let the run claim its own host.
            self.memory.lock().await.busy.remove(&existing);
            self.manager.events().bump();
        }
        let host_write = existing_write.filter(|_| claimed);
        self.start_run(host, pending, claimed, host_write).await
    }

    /// Exercise the manual Update path without starting an interactive SSH check.
    #[cfg(any(test, feature = "test-seams"))]
    pub async fn plan_update(self: &Arc<Self>, host: HostId) -> anyhow::Result<HostPlanResponse> {
        self.plan_update_guarded(host, None, false).await
    }

    /// Exercise caller loss with the same task ownership as an Update resuming after sign-in.
    #[cfg(test)]
    pub(super) async fn plan_update_for_budget_test(
        self: &Arc<Self>,
        host: HostId,
        automatic: bool,
    ) -> anyhow::Result<HostPlanResponse> {
        self.plan_update_guarded(host, None, automatic).await
    }

    /// Let a test poll the permit acquisition itself to distinguish queuing from an unscheduled task.
    /// Production callers must go through the owned task so a disconnect cannot interrupt cleanup.
    #[cfg(test)]
    pub(super) async fn plan_update_owned_for_budget_test(
        &self,
        host: HostId,
        automatic: bool,
    ) -> anyhow::Result<HostPlanResponse> {
        self.plan_update_owned(host, None, automatic).await
    }

    /// The desktop can receive a pending reply and resume planning after setup authentication.
    pub(super) async fn plan_update_for_ui(
        self: &Arc<Self>,
        host: HostId,
    ) -> anyhow::Result<HostPlanResponse> {
        self.plan_update_guarded(host, Some(SignInIntent::ManualHostAction), false)
            .await
    }

    /// Inspect an existing row and retain one exact UPDATE plan without
    /// changing anything on the host. A refusal can refresh the connection (R-89MR5).
    ///
    /// Whether to ask SSH and whether the user started the Update are independent.
    /// After sign-in an automatic Update plans again without asking, and stays automatic.
    ///
    /// A LOCAL row never gets that far. UPDATE is the path that writes the
    /// unit file and the binary beside it, and on the helm's own machine
    /// the panel never does that, whether or not a supervisor unit happens
    /// to be there right now (D1): the desktop app starts this machine's
    /// supervisor itself. Refusing every local row — rather than only the
    /// ones already carrying a recognizable unit — is what closes the
    /// alternate route to the install the ADD path stopped offering.
    ///
    /// Refusing before the probe also removes a time-of-check problem the
    /// narrower rule had: a plan retained here is confirmed later, under
    /// the host write claim, and nothing re-read the unit file in between.
    /// With no local plan reachable at all, there is no stale local plan
    /// for a newly written unit to lose a race against — see the note in
    /// [`Self::start_update`].
    async fn plan_update_guarded(
        self: &Arc<Self>,
        host: HostId,
        interactive: Option<SignInIntent>,
        automatic: bool,
    ) -> anyhow::Result<HostPlanResponse> {
        let row = self.host_row(host).await?;
        if !row.kind.panel_updates() {
            return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                LOCAL_REOPEN_HANDOFF.to_string(),
            )));
        }
        self.plan_update_unguarded(host, interactive, automatic)
            .await
    }

    /// [`Self::plan_update`] without the local-row refusal, for the tests
    /// that must still drive the direct-local executor.
    ///
    /// The executor's local branch — file operations and process spawns
    /// with no ssh anywhere — is still production code reached by SSH
    /// planning's shared action vocabulary, and the real-systemd
    /// integration test is the only thing that exercises it end to end
    /// against a live user manager. That test used to enter through the
    /// panel's own ADD, then through its UPDATE; both are now closed for
    /// local rows on purpose, so it enters here instead. This seam
    /// deliberately exposes no HTTP surface and no production caller: the
    /// panel cannot reach it, which is the whole point of the rule above.
    #[cfg(any(test, feature = "test-seams"))]
    pub async fn plan_update_for_local_executor_tests(
        self: &Arc<Self>,
        host: HostId,
    ) -> anyhow::Result<HostPlanResponse> {
        self.plan_update_unguarded(host, None, false).await
    }

    /// Own UPDATE's bounded probe through its process-group cleanup.
    /// The local-executor test entry shares this boundary but bypasses the
    /// panel's local-row refusal; neither path lets a dropped request cancel it.
    async fn plan_update_unguarded(
        self: &Arc<Self>,
        host: HostId,
        interactive: Option<SignInIntent>,
        automatic: bool,
    ) -> anyhow::Result<HostPlanResponse> {
        let service = Arc::clone(self);
        crate::run_owned(async move {
            service
                .plan_update_owned(host, interactive, automatic)
                .await
        })
        .await
    }

    /// Finish UPDATE planning even if its requester disappears during the probe.
    /// The backend reaps its process group only when its bounded probe finishes;
    /// keeping this work owned prevents SSH helpers and pipe readers being orphaned.
    async fn plan_update_owned(
        &self,
        host: HostId,
        interactive: Option<SignInIntent>,
        automatic: bool,
    ) -> anyhow::Result<HostPlanResponse> {
        // Sign-in intent alone cannot distinguish the two budgets. A scan can
        // ask for SSH sign-in, then plan again without asking once it succeeds.
        // Both checks hold their permit here on the owned task through cleanup.
        let slots = if automatic {
            &self.automatic_plan_slots
        } else {
            &self.plan_slots
        };
        let _slot = slots
            .acquire()
            .await
            .expect("the provisioning planning semaphore is never closed");
        let row = self.host_row(host).await?;
        let _planning = self.lock_ssh_plan(Some(&row)).await?;
        // Update can discover and adopt install coordinates too. It cannot
        // replace the provider's initial copied-state admission check.
        require_environment_installed(&row)?;
        if let Some(reason) = self.lifecycle_refusal(&row) {
            return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                reason.to_string(),
            )));
        }
        if let Some(refusal) = self.untrusted_update_refusal(host).await? {
            return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                refusal,
            )));
        }
        let mut original_target = self.probe_target_for_row(&row).await?;
        // As for a setup: one peer for the whole plan, chosen before anything contacts the host (R-HG9BC).
        self.pin_tailscale_peer(
            &mut original_target.transport,
            None,
            ProvisioningOperation::Update,
        )
        .await?;
        if let (Some(intent), Some(setup)) = (interactive, &self.setup_sign_in) {
            setup
                .prepare(&original_target.transport, Some(&row), intent)
                .await?;
        }
        let observation = self
            .backend
            .probe(&original_target)
            .await
            .map_err(anyhow::Error::new)?;
        let mut effective_row = row.clone();
        let mut expected_identity = row.host_identity.clone();
        let silent = matches!(observation, ProbeObservation::Absent);
        let target = match observation {
            ProbeObservation::Supervisor {
                build_version,
                host_identity,
                dial_farhelm,
                dial_state_dir,
                database_schema,
            } => {
                let identity_refusal = self
                    .update_identity_refusal(
                        host,
                        automatic,
                        row.host_identity.as_deref(),
                        host_identity.as_deref(),
                    )
                    .await;
                if let Some(refusal) =
                    downgrade_refusal(FoundBuild::Running, &build_version, &self.helm_build())
                        .or_else(|| schema_refusal(database_schema))
                        .or_else(|| {
                            upgrade_floor_refusal(
                                &build_version,
                                self.upgrade_floor,
                                &dial_farhelm,
                                dial_state_dir.as_deref(),
                            )
                        })
                        .or(identity_refusal)
                {
                    return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                        refusal,
                    )));
                }
                expected_identity = expected_identity.or(host_identity);
                if row.kind.has_remote_install() {
                    effective_row.remote_farhelm = Some(path_text(&dial_farhelm)?);
                    effective_row.remote_state_dir =
                        dial_state_dir.as_deref().map(path_text).transpose()?;
                }
                ProbeTarget {
                    transport: original_target.transport.clone(),
                    probe_farhelm: dial_farhelm,
                    probe_state_dir: dial_state_dir,
                }
            }
            // The skewed supervisor is UPDATE's home case: a host left
            // behind by a protocol bump. Its identity cannot be verified: it
            // may be too old to report one, and one it does report proves
            // nothing (R-DMXPN). So the recorded identity is carried forward
            // unverified rather than treated as a mismatch: refusing here
            // would make the one host update exists for permanently
            // un-updatable, and the plan
            // still targets the same registered ssh destination the user
            // clicked. The dial coordinates resolve like the completed
            // hello's.
            ProbeObservation::SkewedSupervisor {
                peer_build,
                dial_farhelm,
                dial_state_dir,
                database_schema,
            } => {
                if let Some(refusal) =
                    downgrade_refusal(FoundBuild::Running, &peer_build, &self.helm_build())
                        .or_else(|| schema_refusal(database_schema))
                        .or_else(|| {
                            upgrade_floor_refusal(
                                &peer_build,
                                self.upgrade_floor,
                                &dial_farhelm,
                                dial_state_dir.as_deref(),
                            )
                        })
                {
                    return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                        refusal,
                    )));
                }
                if row.kind.has_remote_install() {
                    effective_row.remote_farhelm = Some(path_text(&dial_farhelm)?);
                    effective_row.remote_state_dir =
                        dial_state_dir.as_deref().map(path_text).transpose()?;
                }
                ProbeTarget {
                    transport: original_target.transport.clone(),
                    probe_farhelm: dial_farhelm,
                    probe_state_dir: dial_state_dir,
                }
            }
            ProbeObservation::OwnedSupervisor { owner, .. } => {
                self.refresh_after_refusal(host, automatic).await;
                return Err(ProvisioningRequestError::Refused(owner_refusal(&owner)).into());
            }
            ProbeObservation::Absent => original_target,
        };
        let reach = match self
            .backend
            .inspect(&target)
            .await
            .map_err(anyhow::Error::new)?
        {
            ReachOutcome::Supported(reach) => reach,
            ReachOutcome::MacDesktopApp => {
                return Err(ProvisioningRequestError::Refused(mac_app_refusal(
                    ProvisioningOperation::Update,
                ))
                .into());
            }
            ReachOutcome::Manual(reason) => {
                return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                    reason,
                )));
            }
        };
        let probe_id = uuid::Uuid::new_v4().to_string();
        let plan = self.layout.plan_for_row(
            &effective_row,
            target.transport.clone(),
            &reach,
            &probe_id,
        )?;
        if silent && let Some(refusal) = self.silent_downgrade_refusal(&target, &plan).await? {
            return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                refusal,
            )));
        }
        let confirmation = plan.confirmation();
        // Confirmation compares the row the user actually planned from.
        // Any resolved dial coordinates are committed only after that check.
        let registration = registration_for_row(&row)?;
        self.retain_plan(
            probe_id.clone(),
            PendingPlan {
                plan: plan.clone(),
                confirmation: PendingConfirmation::Update {
                    host,
                    target,
                    expected_identity,
                    registration,
                },
            },
        )
        .await;
        Ok(HostPlanResponse {
            probe_id,
            steps: plan.steps(),
            plan,
            confirmation,
        })
    }

    /// Consume one host-bound UPDATE plan and only then claim the run.
    ///
    /// Confirmation revalidates the registry row and update trust, the
    /// supervisor's identity when one speaking this helm's protocol answers
    /// (R-0AYHN has the hosts whose identity can't be checked), and inspects
    /// the host again when no supervisor answers
    /// ([`Self::require_unchanged_reach`]). It deliberately does NOT
    /// re-read this machine's supervisor unit. It has nothing to re-read: a
    /// plan can only exist for a row [`Self::plan_update_guarded`] accepted, and it
    /// accepts no local row at all. A unit appearing between planning and
    /// confirmation therefore cannot be overwritten by a stale local plan,
    /// because no such plan can be minted. If a local plan ever becomes
    /// reachable again, the ownership check has to be repeated HERE, under
    /// the host write claim — planning-time evidence is stale by then.
    ///
    /// A host whose provisioning lock another operation holds (a Tensorlake
    /// host's Suspend, Resume or removal, a destination or alias change)
    /// refuses at once as busy instead of waiting for it, as a busy sandbox's
    /// setup rerun does (`start_tensorlake_add`); a running setup or update is
    /// refused by the busy claim first. The user's confirmation answers now,
    /// and the lock can be held for minutes. Like the rerun's, the refusal
    /// comes before the claim, so a failed earlier run's progress (its
    /// Re-run) and its automatic retry record stay as they were. Only this
    /// manual confirmation refuses; the automatic update
    /// ([`Self::start_automatic_update`]) still waits for the lock.
    pub async fn start_update(
        self: &Arc<Self>,
        host: HostId,
        request: ProvisionRequest,
    ) -> anyhow::Result<RunAccepted> {
        // On a helm-owned task (see `crate::run_owned`): the claim marks the
        // host busy before the run that clears it is spawned, with awaits
        // between, so a request dropped in between (its client gone while an
        // update starts) left the host busy, and refusing every later update,
        // until the helm restarted.
        let service = Arc::clone(self);
        crate::run_owned(async move { service.start_update_owned(host, request).await }).await
    }

    /// Consume manual confirmation without ordering it against automatic policy.
    /// Both paths still share the same busy claim, executor and revalidation.
    async fn start_update_owned(
        self: Arc<Self>,
        host: HostId,
        request: ProvisionRequest,
    ) -> anyhow::Result<RunAccepted> {
        let pending = self.consume_plan(&request.probe_id).await?;
        if !matches!(
            pending.confirmation,
            PendingConfirmation::Update { host: planned, .. } if planned == host
        ) {
            return Err(anyhow::Error::new(ProvisioningRequestError::UnknownPlan));
        }
        // One critical section: a running setup or update still refuses as
        // `Busy`, then the lock (see `start_update`), then the claim, so a
        // refusal leaves nothing to withdraw. `try_host_provision_lock` never
        // waits, so taking it under `memory` cannot invert the
        // lock-then-memory order runs use (`end_run`).
        let (run_id, host_write) = {
            let mut memory = self.memory.lock().await;
            if memory.busy.contains(&host) {
                return Err(anyhow::Error::new(ProvisioningRequestError::Busy));
            }
            let Some(host_write) = self.manager.try_host_provision_lock(host) else {
                return Err(anyhow::Error::new(ProvisioningRequestError::Refused(
                    "this host is busy with another operation; once it finishes, choose Update again"
                        .to_string(),
                )));
            };
            let run_id = Self::claim_run(&mut memory, host, &pending, false, false)?;
            (run_id, host_write)
        };
        self.launch_claimed_run(host, pending, run_id, Some(host_write), None)
            .await
    }

    /// Admit an automatic plan in the same order as durable policy commits.
    /// A manual-only payload source declines before admission, leaving the
    /// plan available for explicit confirmation. Otherwise, None means the policy, the connection,
    /// manual sign-in priority, a failed Uninstall (R-39HEM), or (for a [`AutomaticAdmission::Scan`] only) another host's
    /// automatic update holding the automatic run slot (R-5PK8W), consumed the plan without a run
    /// or failed attempt. An [`AutomaticAdmission::AnsweredSignIn`] that finds the slot taken
    /// starts beside its holder instead, still without an interactive slot.
    /// Admission waits belong to the cancellable listener.
    /// The gate ends at the busy/progress claim; only then does ordinary owned
    /// launch begin, with no suspension between claim and spawning that owner.
    pub(super) async fn start_automatic_update(
        self: &Arc<Self>,
        host: HostId,
        entry_uuid: String,
        incarnation: u64,
        request: ProvisionRequest,
        admission: AutomaticAdmission,
    ) -> anyhow::Result<Option<RunAccepted>> {
        if !self.payloads.allows_automatic_updates() {
            return Ok(None);
        }
        #[cfg(test)]
        {
            let hold = self
                .automatic_admission_gate
                .lock()
                .expect("automatic admission gate mutex poisoned")
                .take();
            if let Some((gate, _drop_witness)) = hold {
                gate.reached.notify_one();
                gate.release.notified().await;
            }
        }
        let policy = self.automatic_update_admission.lock().await;
        let pending = self.consume_plan(&request.probe_id).await?;
        if !matches!(pending.confirmation, PendingConfirmation::Update { host: planned, .. } if planned == host)
        {
            return Err(anyhow::Error::new(ProvisioningRequestError::UnknownPlan));
        }
        if self.store.preferences().await?.auto_update_remote_hosts == Some(false) {
            return Ok(None);
        }
        let (run_id, slot) = {
            let mut memory = self.memory.lock().await;
            // Keep the final connection check adjacent to the busy claim.
            if memory.yields_to_user(host)
                || !self.automatic_connection_matches(host, &entry_uuid, incarnation)
            {
                return Ok(None);
            }
            // The same refusal claim_run gives, checked before the slot is taken:
            // a host found busy here would otherwise take the slot and drop it at
            // once, and the drop wakes the scan for nothing.
            if memory.busy.contains(&host) {
                return Err(anyhow::Error::new(ProvisioningRequestError::Busy));
            }
            // Another host's automatic update holds the one slot. A scan's
            // update declines like a busy host, consuming no attempt: claiming
            // now and waiting for the slot inside the run would keep this host
            // busy and locked behind every update ahead of it (R-5PK8W), and
            // the slot's release wakes the scan, which plans this host again.
            // An update whose sign-in check just succeeded (normally on the
            // user's answer, but also unasked) starts beside the holder instead,
            // while its connection is still signed in (R-R4XDT's exception).
            // Such an update that finds the slot free takes it like any
            // other, so the scan's next update still waits for it to end.
            let events = Arc::clone(self.manager.events());
            let slot = match Arc::clone(&self.automatic_run_slots).try_acquire_owned() {
                Ok(permit) => AutomaticRunSlot::new(permit, events),
                Err(_) => match admission {
                    AutomaticAdmission::Scan => return Ok(None),
                    AutomaticAdmission::AnsweredSignIn => AutomaticRunSlot::beside(events),
                },
            };
            (
                Self::claim_run(&mut memory, host, &pending, false, true)?,
                slot,
            )
        };
        drop(policy);
        let service = Arc::clone(self);
        // run_owned spawns before its first suspension. Keep this direct await
        // adjacent to the synchronous claim so cancellation cannot strand busy.
        crate::run_owned(async move {
            service
                .launch_claimed_run(host, pending, run_id, None, Some(slot))
                .await
                .map(Some)
        })
        .await
    }

    /// Plan removing Farhelm from a remote host and retain the plan behind a
    /// one-use id, changing neither the registry nor the host.
    ///
    /// Unlike UPDATE, the user sees this plan and confirms it: the response
    /// carries the rendered confirmation, and only posting its id back to
    /// [`Self::start_uninstall`] removes anything.
    /// Like discovery and UPDATE planning, this owns the probe through cleanup:
    /// a closed confirmation panel loses the answer, not the probe's SSH helpers.
    pub async fn plan_uninstall(
        self: &Arc<Self>,
        host: HostId,
    ) -> anyhow::Result<HostPlanResponse> {
        let service = Arc::clone(self);
        crate::run_owned(async move { service.plan_uninstall_owned(host).await }).await
    }

    /// Retain the removal proposal on the helm-owned planning task.
    /// This still changes no host files: execution needs the later confirmation.
    async fn plan_uninstall_owned(&self, host: HostId) -> anyhow::Result<HostPlanResponse> {
        let row = self.host_row(host).await?;
        if !row.kind.panel_uninstalls() {
            // The refusal names the remedy for this kind: the local row is
            // removed by `farhelm uninstall` on its machine, a sandbox by
            // deleting it (which the UI offers through the remove remedy).
            return Err(anyhow::Error::new(match row.kind {
                HostKind::Tensorlake => ProvisioningRequestError::RemoveInstead(
                    super::uninstall_refusal::TENSORLAKE_DELETE_INSTEAD.to_string(),
                    None,
                ),
                HostKind::Podman => ProvisioningRequestError::RemoveInstead(
                    "Delete the container to remove its Farhelm installation.".to_string(),
                    None,
                ),
                HostKind::Local | HostKind::Ssh => {
                    ProvisioningRequestError::Refused(LOCAL_UNINSTALL_HANDOFF.to_string())
                }
            }));
        }
        let _slot = self
            .plan_slots
            .acquire()
            .await
            .expect("the provisioning planning semaphore is never closed");
        let _planning = self.lock_ssh_plan(Some(&row)).await?;
        let plan = self.uninstall_plan(host, &row, None).await?;
        let probe_id = uuid::Uuid::new_v4().to_string();
        let confirmation = plan.confirmation();
        self.retain_plan(
            probe_id.clone(),
            PendingPlan {
                plan: plan.clone(),
                confirmation: PendingConfirmation::Uninstall {
                    host,
                    registration: registration_for_row(&row)?,
                },
            },
        )
        .await;
        Ok(HostPlanResponse {
            probe_id,
            steps: plan.steps(),
            plan,
            confirmation,
        })
    }

    /// Select one Tailscale peer for every step that uses `target`, so that a name which moves to another machine
    /// cannot split the work between two (R-HG9BC). Other targets keep resolving their access when commands run.
    ///
    /// Confirmation passes the planned target as `expected`, and any other peer is refused. The peer is the only
    /// evidence in two cases: a first setup has no recorded identity to compare with, and an Uninstall that continues
    /// without a connection has no supervisor to ask.
    async fn pin_tailscale_peer(
        &self,
        target: &mut ProvisioningTarget,
        expected: Option<&ProvisioningTarget>,
        operation: ProvisioningOperation,
    ) -> anyhow::Result<()> {
        if let ProvisioningTarget::Remote {
            route:
                crate::access::RemoteRoute::Ssh {
                    destination,
                    access: crate::ssh::SshAccessKind::Tailscale,
                },
            prepared,
        } = target
        {
            let peer = self
                .backend
                .prepare_tailscale_access(self.helm_state_dir(), destination)
                .await
                .map_err(|error| {
                    let action = match operation {
                        ProvisioningOperation::Add => "setup",
                        ProvisioningOperation::Update => "update",
                        ProvisioningOperation::Uninstall => "uninstall",
                    };
                    BackendFailure::own(
                        format!("Couldn't prepare Tailscale access for {action}"),
                        format!("{error:#}"),
                    )
                })?;
            if let Some(target) = expected
                && !matches!(target.prepared_access(),
                    Some(crate::ssh::SshAccess::Tailscale(earlier)) if earlier.same_peer(&peer))
            {
                return Err(ProvisioningRequestError::Refused(changed_peer(operation)).into());
            }
            *prepared = Some(Box::new(crate::ssh::SshAccess::Tailscale(peer)));
        }
        Ok(())
    }

    /// Planning can hand a sign-in question back to the UI. A confirmed run waits using the verified pin.
    async fn sign_in_for_uninstall(
        &self,
        target: &ProvisioningTarget,
        row: &HostRow,
        confirmed: bool,
    ) -> anyhow::Result<()> {
        if let Some(setup) = &self.setup_sign_in {
            if confirmed {
                setup.establish_for_run(target, row.id).await?;
            } else {
                setup
                    .prepare(target, Some(row), SignInIntent::ManualHostAction)
                    .await?;
            }
        }
        Ok(())
    }

    /// Uninstall can encounter a frozen connection at planning or while
    /// waiting for setup sign-in. Use the reported ID in either case, as
    /// the entry that held it at the failed dial may have lost it since.
    async fn check_uninstall_identity(
        &self,
        host: HostId,
        state: &HostState,
    ) -> anyhow::Result<()> {
        let listed = self.listed_twice(host, state).await?;
        let holder = match &listed {
            Some(ListedTwice::Confirmed { name, .. }) => Some(name.as_str()),
            Some(ListedTwice::Unconfirmed) | None => None,
        };
        if let Some(refusal) = super::uninstall_refusal::unusable_host(state, holder) {
            return Err(refusal.into());
        }
        Ok(())
    }

    /// The setup connection can wait for a code while the sessions actor
    /// reconnects. A replacement entry cannot explain the original plan.
    /// Return the checked snapshot so neither caller samples a second time.
    async fn uninstall_after_sign_in(
        &self,
        host: HostId,
        before: Option<&crate::manager::HostStatus>,
    ) -> anyhow::Result<Option<crate::manager::HostStatus>> {
        let current = self
            .manager
            .status(host)
            .filter(|now| before.is_some_and(|old| old.entry_uuid == now.entry_uuid));
        if let Some(now) = &current
            && matches!(now.state, HostState::Duplicate { .. })
        {
            self.check_uninstall_identity(host, &now.state).await?;
        }
        Ok(current)
    }

    /// Refuse to uninstall from a host that containers or recipe images still
    /// refer to, in the words Remove uses for the same reason. A failed read is
    /// an error of its own, never taken for "nothing there".
    ///
    /// Cleaning up needs the host to answer. When it is not `connected` the
    /// machine may be gone for good, so the refusal also offers Remove, which
    /// can lead to **Forget this host** (R-RZVT2).
    async fn refuse_uninstall_of_referenced_place(
        &self,
        host: HostId,
        connected: bool,
    ) -> anyhow::Result<()> {
        let Some(reason) = self.store.referenced_place_reason(host).await? else {
            return Ok(());
        };
        Err(anyhow::Error::new(if connected {
            ProvisioningRequestError::Refused(reason)
        } else {
            ProvisioningRequestError::RemoveInstead(
                format!(
                    "{reason}{}",
                    crate::environment::podman_probe::GONE_HOST_REMEDY
                ),
                None,
            )
        }))
    }

    /// Decide whether Farhelm may be removed from `row`'s host right now,
    /// and freeze the plan that would do it.
    ///
    /// Shared by planning and by confirmation, which plans again and
    /// requires the same result: every fact the plan rests on (the
    /// connection, the session list, the running binary, which files
    /// remain and where they lead) is then checked twice by one piece of
    /// code instead of being copied into a second list of facts to compare.
    ///
    /// The ordinary path needs the host connected, because only a connected
    /// host can show that none of its sessions are running, and needs the
    /// supervisor it is connected to to be the one the unit runs. There is
    /// one exception, for continuing a run that failed after it removed the
    /// unit file: with no unit file left nothing can start the supervisor
    /// again, so the remaining steps may go ahead without a connection, but
    /// only on positive evidence that no supervisor answers and that systemd
    /// no longer runs its unit. A supervisor that exited while its terminal
    /// hosts survived still passes, with their sessions unchecked. The run
    /// ends them, so the plan's confirmation warns about it (R-C8FF5).
    /// When shell startup output prevents either check, the user needs
    /// the shell diagnosis even though the same removal guards still apply.
    ///
    /// A host whose supervisor answers but cannot be used (another protocol,
    /// an identity problem) is refused outright, because something is
    /// running there and, for an identity problem, the destination may now
    /// reach a different machine.
    ///
    /// A host that containers or recipe images refer to is refused before
    /// anything else is asked of it (R-S6JK2): it could not be forgotten at the
    /// end, which would leave it listed with Farhelm already gone. A host in
    /// one of the broken states above gets that state's refusal instead, which
    /// says what is wrong with it (R-RZVT2).
    async fn uninstall_plan(
        &self,
        host: HostId,
        row: &HostRow,
        expected: Option<&ProvisioningTarget>,
    ) -> anyhow::Result<ProvisioningPlan> {
        let refused =
            |message: String| anyhow::Error::new(ProvisioningRequestError::Refused(message));
        let status = self.manager.status(host);
        let not_connected = || refused(super::uninstall_refusal::not_connected());
        let client = status
            .as_ref()
            .filter(|status| status.state.is_connected())
            .and_then(|status| status.client.clone());
        let mut target = self.probe_target_for_row(row).await?;
        // All three remote checks can lose the connection. Keep SSH
        // startup errors typed so private output never enters the refusal.
        let inspection_error = |failure: BackendFailure| {
            if client.is_none() && !failure.is_startup_failure() {
                refused(format!(
                    "{}\n{}",
                    failure.rendered(),
                    super::uninstall_refusal::not_connected()
                ))
            } else {
                anyhow::Error::new(failure)
            }
        };
        let (dialed, state_dir) = match &client {
            Some(client) => {
                self.refuse_uninstall_of_referenced_place(host, true)
                    .await?;
                self.pin_tailscale_peer(
                    &mut target.transport,
                    expected,
                    ProvisioningOperation::Uninstall,
                )
                .await?;
                require_no_running_sessions(client, &target.transport).await?;
                self.sign_in_for_uninstall(&target.transport, row, expected.is_some())
                    .await?;
                if expected.is_some() && self.setup_sign_in.is_some() {
                    // The sessions connection can keep serving while the setup connection waits for a code.
                    let current = self
                        .uninstall_after_sign_in(host, status.as_ref())
                        .await?
                        .filter(|status| status.state.is_connected())
                        .and_then(|status| status.client)
                        .ok_or_else(not_connected)?;
                    require_no_running_sessions(&current, &target.transport).await?;
                }
                match self
                    .backend
                    .probe(&target)
                    .await
                    .map_err(anyhow::Error::new)?
                {
                    ProbeObservation::Supervisor {
                        host_identity,
                        dial_farhelm,
                        dial_state_dir,
                        ..
                    } => {
                        // The fresh probe dials the destination again, so it
                        // must reach the same install the checked session list
                        // came from: the reported identity has to equal the
                        // recorded one exactly, a missing one included
                        // (R-G0382). Unlike UPDATE planning, a peer that
                        // reports none against a recorded identity is refused,
                        // and so is a peer reporting one for a host with none
                        // on record (the manager serves identityless
                        // supervisors, so such a row can be connected): either
                        // way the machine answering now may not be the one
                        // whose sessions were checked, and uninstall removes
                        // files.
                        if host_identity != row.host_identity {
                            return Err(refused(super::uninstall_refusal::changed_identity()));
                        }
                        (Some(dial_farhelm), dial_state_dir)
                    }
                    ProbeObservation::OwnedSupervisor { owner, .. } => {
                        return Err(refused(owner_refusal(&owner)));
                    }
                    ProbeObservation::SkewedSupervisor { .. } | ProbeObservation::Absent => {
                        return Err(refused(
                            "the supervisor stopped answering while uninstall was checking it; \
                             choose uninstall again"
                                .to_string(),
                        ));
                    }
                }
            }
            None => {
                if let Some(status) = &status
                    && matches!(status.state, HostState::Retired { .. })
                {
                    return Err(refused(format!(
                        "Farhelm stopped trying to connect to this host, so it can't check its sessions. Choose Retry in this host's menu to reconnect, then choose Uninstall again. {REMOVE_INSTEAD}"
                    )));
                }
                if let Some(status) = &status {
                    self.check_uninstall_identity(host, &status.state).await?;
                }
                self.refuse_uninstall_of_referenced_place(host, false)
                    .await?;
                self.pin_tailscale_peer(
                    &mut target.transport,
                    expected,
                    ProvisioningOperation::Uninstall,
                )
                .await
                .map_err(disconnected_error)?;
                self.sign_in_for_uninstall(&target.transport, row, expected.is_some())
                    .await
                    .map_err(disconnected_error)?;
                if expected.is_some() && self.setup_sign_in.is_some() {
                    let current = self.uninstall_after_sign_in(host, status.as_ref()).await?;
                    // Connecting and unreachable can trade places, but a live
                    // sessions connection or an unsafe peer rules out cleanup.
                    let same_disconnected_entry = current.as_ref().is_some_and(|current| {
                        !current.state.is_connected()
                            && !matches!(current.state, HostState::Retired { .. })
                            && super::uninstall_refusal::unusable_host(&current.state, None)
                                .is_none()
                    });
                    if !same_disconnected_entry {
                        return Err(not_connected());
                    }
                }
                match self.backend.probe(&target).await {
                    Ok(ProbeObservation::Absent) => {}
                    Ok(ProbeObservation::OwnedSupervisor { owner, .. }) => {
                        return Err(refused(owner_refusal(&owner)));
                    }
                    Ok(_) => return Err(not_connected()),
                    Err(failure) => return Err(inspection_error(failure)),
                }
                // No running supervisor to ask, so the row's registered
                // paths stand in. Only an absolute binary path says where
                // the install is; a bare name was resolved through the
                // host's PATH and proves nothing about the lib directory.
                (
                    row.remote_farhelm
                        .as_deref()
                        .map(PathBuf::from)
                        .filter(|path| path.is_absolute()),
                    row.remote_state_dir.as_deref().map(PathBuf::from),
                )
            }
        };
        let reach = match self.backend.inspect(&target).await {
            Ok(ReachOutcome::Supported(reach)) => reach,
            Ok(ReachOutcome::MacDesktopApp) => {
                return Err(refused(mac_app_refusal(ProvisioningOperation::Uninstall)));
            }
            Ok(ReachOutcome::Manual(reason)) => return Err(refused(reason)),
            Err(failure) => return Err(inspection_error(failure)),
        };
        let paths = self.layout.uninstall_paths(&reach);
        let state_dir = state_dir.or_else(|| paths.state_dir_override.clone());
        let mut asked = vec![paths.unit_path.as_path(), paths.lib_dir.as_path()];
        asked.extend(state_dir.as_deref());
        asked.extend(dialed.as_deref());
        // Asked last, and split off again before anything reads the rest by
        // position: these are only named in the plan, so no check below may
        // see them, and one that cannot be resolved refuses nothing.
        let hook_places: Vec<(AgentKind, PathBuf, bool)> = AgentKind::ALL
            .iter()
            .filter_map(|kind| {
                let place = kind.persistent_hook_place()?;
                Some((*kind, reach.home.join(place.under_home), place.is_folder))
            })
            .collect();
        asked.extend(hook_places.iter().map(|(_, path, _)| path.as_path()));
        let inspection = self
            .backend
            .inspect_uninstall(
                &target.transport,
                if reach.arch.is_macos() {
                    self.layout.launchd_label()
                } else {
                    &self.layout.unit_name
                },
                reach.launchd_domain.as_deref(),
                &asked,
                &paths.lib_dir,
            )
            .await
            .map_err(inspection_error)?;
        let answered = inspection
            .paths
            .len()
            .checked_sub(hook_places.len())
            .map(|count| inspection.paths.split_at(count));
        let Some(([unit_file, lib_dir, rest @ ..], hooks)) = answered else {
            return Err(anyhow::Error::new(BackendFailure::new(
                "inspecting the installation to remove answered for fewer paths than asked",
                "",
            )));
        };
        let kept_hooks = hook_places
            .iter()
            .zip(hooks)
            .filter(|((_, _, is_folder), found)| found.exists && (!*is_folder || found.dir))
            .map(|((kind, path, _), _)| (*kind, path.clone()))
            .collect();
        // A lib directory that is itself a symlink passes every canonical
        // check below (the binary resolves inside the link's target), yet
        // `rm -rf` of it removes only the link and leaves the installation
        // behind, so it is refused ahead of every other check of the
        // inspection. That includes the resolution check: a dangling link
        // would otherwise get "cannot tell where it leads", without the
        // pointer to Remove, which is what a user with this layout needs.
        // This one refusal is typed so the client can offer Remove without
        // trusting a remote diagnostic's wording as an action signal.
        // The session and identity checks above run before the inspection
        // exists, so such a user may first be asked to stop sessions before
        // hearing that uninstall cannot run on this layout at all.
        // Home normalization in inspect_uninstall can respell the printed
        // target relative to the login home (unlike ls -l's link text).
        // The asked path's -L flag still makes this the first refusal.
        if lib_dir.symlink {
            let link_target = lib_dir.canonical.as_ref().map_or_else(
                || "a target the host cannot resolve".to_string(),
                |target| target.display().to_string(),
            );
            return Err(anyhow::Error::new(ProvisioningRequestError::RemoveInstead(
                format!(
                    "Farhelm's lib directory {} on this host is a symbolic link to {link_target}; removing \
                 it would remove only the link and leave the installation in place, so uninstall \
                 does not run on this layout. To stop using this host without uninstalling, \
                 remove it from the list instead, which leaves the host as it is",
                    lib_dir.path.display()
                ),
                None,
            )));
        }
        let unit = if reach.arch.is_macos() {
            self.layout.launchd_label()
        } else {
            &self.layout.unit_name
        };
        // A gone unit file stops anything from starting the supervisor again,
        // but not one that is still running: a failed run can remove the file
        // and fail before stopping the supervisor, and sessions started after
        // that run ended were never checked. An absent probe does not prove
        // the supervisor gone either, since a registered custom command name
        // (such as `fh`) that no longer resolves reads as absent too. Without
        // a connection to list those sessions, a running unit refuses.
        // The advice can't promise what a stop does to them: until systemd
        // has reloaded without the unit file, a stop leaves the terminal
        // hosts running (R-VFTYR).
        if client.is_none() && inspection.unit_running() {
            if reach.arch.is_macos() {
                return Err(refused(format!(
                    "Farhelm can't uninstall while this host isn't connected. The launchd job {unit} is still loaded and may have sessions Farhelm can't check. Reconnect the host, then choose Uninstall again. {REMOVE_INSTEAD}"
                )));
            }
            // Stopping an installed service would lead straight to the
            // stopped-service refusal below. Only a partial removal can
            // finish without a live connection.
            let stop = if unit_file.exists {
                String::new()
            } else {
                format!(
                    " If you can't, stop the supervisor there (systemctl --user stop {unit}) and choose Uninstall again. Stopping it may end its sessions, and the uninstall ends any that are still running."
                )
            };
            return Err(refused(format!(
                "Farhelm can't uninstall from this host while it isn't connected. Its supervisor ({unit}) is still running there, so it may have sessions Farhelm can't check. Reconnect the host, then choose Uninstall again.{stop} {REMOVE_INSTEAD}"
            )));
        }
        if client.is_none() && unit_file.exists {
            // When nothing answers, Update has only the registration to
            // go on. A command found through PATH gives it no install path
            // (R-NH767). The desktop-app refusal above takes precedence.
            let remedy = if row.remote_farhelm.is_some() && dialed.is_none() {
                "Start the service on the host and reconnect."
            } else {
                "Choose Update in this host's menu to start it, or Re-run if setup or Update failed."
            };
            return Err(refused(format!(
                "Farhelm is installed on this host, but its service isn't running, so Farhelm can't check its sessions. {remedy} Then choose Uninstall again. {REMOVE_INSTEAD}"
            )));
        }
        if client.is_some() && !inspection.unit_running() {
            return Err(refused(format!(
                "The supervisor on this host is not running under {unit}. Farhelm can only uninstall a supervisor set up from the Hosts panel. Stop and remove this supervisor directly on the host. {REMOVE_INSTEAD}"
            )));
        }
        // The "no unit file left" rule and the removal both look at the
        // planned unit path; a unit systemd loads from anywhere else is not
        // provisioning's and could start the supervisor again.
        // inspect_uninstall's home-only normalization accepts the alternate
        // home name, but leaves shared unit folders and hard-linked copies
        // elsewhere distinct. See its full aliasing rationale in backend.rs.
        if let Some(fragment) = &inspection.unit_fragment
            && fragment.canonical.is_some()
            && fragment.canonical != unit_file.canonical
        {
            return Err(refused(format!(
                "{unit} on this host is loaded from {}, not from {}. Farhelm can only uninstall a service \
                 set up from the Hosts panel. Stop and remove the service directly on the host. {REMOVE_INSTEAD}",
                fragment.path.display(),
                unit_file.path.display()
            )));
        }
        let unresolved = |path: &Path| {
            refused(format!(
                "uninstall cannot tell where {} leads on this host, so it cannot check that the \
                 removal leaves the host's data alone",
                path.display()
            ))
        };
        let resolved = |host_path: &super::backend::HostPath| {
            host_path
                .canonical
                .clone()
                .zip(host_path.raw.clone())
                .map(|(canonical, raw)| ResolvedPath {
                    named: host_path.path.clone(),
                    canonical,
                    raw,
                    under_lib: host_path.under_removed,
                })
                .ok_or_else(|| unresolved(&host_path.path))
        };
        let mut rest = rest.iter();
        let state_dir = match state_dir {
            Some(_) => rest.next(),
            None => Some(&inspection.default_state_dir),
        }
        .map(resolved)
        .transpose()?
        .expect("the state directory was asked for or reported by default");
        // The checks above show that some supervisor runs under the service,
        // not that it is the connected one. An account can have both, for
        // example after an Update of a host whose supervisor was started by
        // hand. Uninstall would then stop the service's supervisor, whose
        // sessions nobody checked, and leave the connected one running from
        // deleted files (R-Y1A56).
        if client.is_some() {
            let connected = state_dir.named.display();
            match &inspection.running_state_dir {
                Some(running) if running.canonical.as_ref() == Some(&state_dir.canonical) => {}
                Some(running) if running.canonical.is_some() => {
                    return Err(refused(format!(
                        "The supervisor running under {unit} uses {}, but Farhelm is connected to \
                         the one using {connected}. Uninstalling would stop the wrong supervisor. \
                         {REMOVE_INSTEAD}",
                        running.path.display()
                    )));
                }
                Some(running) => {
                    return Err(refused(format!(
                        "The supervisor running under {unit} uses {}, but Farhelm can't tell where \
                         that folder leads, so it can't confirm it is the connected supervisor \
                         (using {connected}). Fix that folder on the host, then choose Uninstall \
                         again. {REMOVE_INSTEAD}",
                        running.path.display()
                    )));
                }
                // Also a service between two starts, which counts as running
                // but has no process, so this doesn't say that one is there.
                // Nor does it advise waiting: a service file that names no
                // data folder gets here every time.
                None => {
                    return Err(refused(format!(
                        "Farhelm can't tell which data folder {unit} is using, so it can't confirm \
                         it is the connected supervisor (using {connected}). Choose Uninstall again. \
                         {REMOVE_INSTEAD}"
                    )));
                }
            }
        }
        let farhelm = rest.next();
        // A run that failed after removing the lib directory leaves an
        // unconnected host whose registered binary lies in a directory that
        // is gone: there is nothing left to protect, and insisting on
        // resolving it would refuse the retry forever. A connected host
        // keeps the check, since a supervisor is running from somewhere.
        let farhelm = if client.is_none() && !lib_dir.exists {
            None
        } else {
            farhelm.map(resolved).transpose()?
        };
        let lib_dir = lib_dir.exists.then(|| resolved(lib_dir)).transpose()?;
        self.layout.plan_uninstall(
            target.transport,
            &reach,
            &paths,
            &UninstallFacts {
                unit_file: unit_file.exists,
                lib_dir,
                farhelm,
                state_dir,
                mounts: inspection.mounts.clone(),
                sessions_unchecked: client.is_none(),
                kept_hooks,
            },
        )
    }

    /// Consume one host-bound UNINSTALL plan and only then claim the run.
    /// On a helm-owned task for [`Self::start_update`]'s reason: a dropped
    /// request must not leave the host marked busy.
    pub async fn start_uninstall(
        self: &Arc<Self>,
        host: HostId,
        request: ProvisionRequest,
    ) -> anyhow::Result<RunAccepted> {
        let service = Arc::clone(self);
        crate::run_owned(async move {
            let pending = service.consume_plan(&request.probe_id).await?;
            if !matches!(
                pending.confirmation,
                PendingConfirmation::Uninstall { host: planned, .. } if planned == host
            ) {
                return Err(anyhow::Error::new(ProvisioningRequestError::UnknownPlan));
            }
            service.start_run(host, pending, false, None).await
        })
        .await
    }

    pub(super) async fn consume_plan(&self, probe_id: &str) -> anyhow::Result<PendingPlan> {
        let mut memory = self.memory.lock().await;
        let pending = memory
            .plans
            .remove(probe_id)
            .ok_or_else(|| anyhow::Error::new(ProvisioningRequestError::UnknownPlan))?;
        memory.plan_order.retain(|id| id != probe_id);
        Ok(pending)
    }

    async fn retain_plan(&self, probe_id: String, pending: PendingPlan) {
        let mut memory = self.memory.lock().await;
        memory.remember_approval(&probe_id);
        memory.plans.insert(probe_id, pending);
    }

    /// Start a run for `host`. `claimed` says the caller already put `host`
    /// in the busy set (ADD claims and locks an existing row before rewriting it; see
    /// [`Self::start_add`]); otherwise the claim is made here.
    /// Manual starts do not acquire the automatic-policy gate; they share only
    /// the host's ordinary busy claim and executor with automatic updates.
    async fn start_run(
        self: &Arc<Self>,
        host: HostId,
        pending: PendingPlan,
        claimed: bool,
        host_write: Option<ProvisionLockGuard>,
    ) -> anyhow::Result<RunAccepted> {
        let run_id = {
            let mut memory = self.memory.lock().await;
            Self::claim_run(&mut memory, host, &pending, claimed, false)?
        };
        self.launch_claimed_run(host, pending, run_id, host_write, None)
            .await
    }

    /// Publish one admission while the caller holds provisioning memory. This
    /// synchronous boundary lets automatic policy ordering cover the claim
    /// without also serializing host locks or minutes of executor work.
    fn claim_run(
        memory: &mut ProvisioningMemory,
        host: HostId,
        pending: &PendingPlan,
        claimed: bool,
        automatic: bool,
    ) -> anyhow::Result<String> {
        if !claimed && !memory.busy.insert(host) {
            return Err(anyhow::Error::new(ProvisioningRequestError::Busy));
        }
        if !automatic
            && matches!(
                pending.confirmation,
                PendingConfirmation::Update { .. } | PendingConfirmation::Uninstall { .. }
            )
        {
            memory.manual_ssh_handoffs.remove(&host);
        }
        let run_id = uuid::Uuid::new_v4().to_string();
        memory.refused_attach.remove(&host);
        memory.runs.insert(
            host,
            ProvisioningView::for_plan(host, run_id.clone(), &pending.plan),
        );
        if automatic {
            memory.automatic_runs.insert(
                host,
                AutomaticRun {
                    run_id: run_id.clone(),
                    failed_incarnation: None,
                },
            );
        }
        Ok(run_id)
    }

    /// Finish an already-published admission on its owned task. Policy changes
    /// do not cancel this run, and its potentially slow host lock cannot delay
    /// a later opt-out acknowledgement. `host_write` is the host's
    /// provisioning lock when the caller already took it (a manual Update's
    /// confirmation, which refuses rather than waits); `None` waits for it.
    ///
    /// `automatic_slot` is an automatic update's slot, already taken at
    /// admission; every other run passes `None` and waits in its task for
    /// one of the interactive runs' shared slots (R-WWEPC).
    async fn launch_claimed_run(
        self: &Arc<Self>,
        host: HostId,
        pending: PendingPlan,
        run_id: String,
        host_write: Option<ProvisionLockGuard>,
        automatic_slot: Option<AutomaticRunSlot>,
    ) -> anyhow::Result<RunAccepted> {
        // The provisioning lock, not the cache-write lock: the run holds it
        // for minutes, and the host's session list must keep updating
        // meanwhile. See `ActorHandle::provision_lock`.
        let host_write = match host_write {
            Some(host_write) => host_write,
            None => self.manager.host_provision_lock(host).await,
        };
        let current_route = self.host_row(host).await.and_then(|row| {
            if let Some(crate::access::RemoteRoute::Ssh {
                destination,
                access,
            }) = pending.plan.target.route()
            {
                // A new ADD has no existing row lock until registration. Compare the frozen network
                // target even when registration has refreshed the row's proposed configuration.
                if row.destination.as_deref() != Some(destination.as_str()) {
                    return Err(HostStoreError::StaleAttempt { host }.into());
                }
                if row.tailscale != (*access == crate::ssh::SshAccessKind::Tailscale) {
                    return Err(HostStoreError::SshModeChanged(host).into());
                }
            }
            Ok(())
        });
        if let Err(error) = current_route {
            {
                let mut memory = self.memory.lock().await;
                memory.busy.remove(&host);
                memory.runs.remove(&host);
                memory.automatic_runs.remove(&host);
            }
            // The claim's run may already be on a connected GUI (any bump
            // while this waited for the lock re-read it), and the automatic
            // path has no command reply to re-read after, so the withdrawal
            // must bump too or the GUI keeps showing a run that never starts.
            self.manager.events().bump();
            return Err(error);
        }
        self.manager.events().bump();
        let service = Arc::clone(self);
        // Register the handle before the child can purge its own host during
        // uninstall. Purge takes the same memory lock.
        let mut memory = self.memory.lock().await;
        let automatic = memory
            .automatic_runs
            .get(&host)
            .is_some_and(|run| run.run_id == run_id);
        debug_assert_eq!(automatic, automatic_slot.is_some());
        let task = tokio::spawn(async move {
            // An automatic update brought its own slot from admission;
            // interactive runs queue here for the shared budget (R-WWEPC).
            // Either way the task holds it to its end, so an aborted or
            // panicked run still frees it.
            let _interactive_slot = match automatic_slot {
                Some(_) => None,
                None => Some(
                    Arc::clone(&service.run_slots)
                        .acquire_owned()
                        .await
                        .expect("the provisioning semaphore is never closed"),
                ),
            };
            let _automatic_slot = automatic_slot;
            // The run hands the lock back as it publishes its end
            // (`Self::end_run`), not when this task ends.
            service
                .revalidate_and_execute(host, pending, host_write, automatic)
                .await;
        });
        memory.tasks.insert(host, task);
        Ok(RunAccepted {
            host_id: host,
            run_id,
        })
    }

    /// Delete `host`'s registry row and everything this helm keeps for it:
    /// its cached sessions (by cascade), its retained progress, its pending
    /// confirmation ids, its busy marker, its connection actor, its
    /// cache-write lock and its tagged Resume and removal outcomes. Returns
    /// whether an actor was running.
    ///
    /// The caller must already hold the host's provisioning lock. Two
    /// callers share this: the hosts panel's Remove, which takes that lock
    /// itself and aborts any run task (a run that has already published its
    /// end may still be finishing its task; aborting it then cuts off nothing
    /// but its feed bump and slot release), and UNINSTALL's last
    /// step, which runs INSIDE the host's run and so already holds the lock
    /// and must not abort its own task. That is why Remove's own entry
    /// point cannot be reused from the run: it would wait for a lock its
    /// caller holds, or abort the run that called it.
    ///
    /// Reserve the Tailscale destination before taking the cache-write lock. Keep the cache-write lock across
    /// deleting the row, stopping its actor and purging the helm's host memory. Retire the masters after dropping
    /// the cache-write lock, while the destination is still reserved for cleanup. Close the host's localhost tunnels
    /// last.
    /// Detached sign-in checks are cancelled after commit. Discovery can finish on its own schedule because its
    /// registration transaction checks the identity of the host it probed.
    ///
    /// `cleared` is why an environment host may be forgotten: the proof that
    /// its machine is gone, or the user's choice to forget it unconfirmed.
    /// Without one the store refuses
    /// ([`crate::store::HelmStore::remove_host_row`]). `None` for every other
    /// kind.
    pub(crate) async fn delete_registered_host(
        &self,
        host: HostId,
        run_task: RunTask,
        cleared: Option<&crate::environment::Cleared>,
    ) -> anyhow::Result<bool> {
        let row = self.host_row(host).await?;
        let destination = self.lock_tailscale_destination(&row).await?;
        let serialized = self.manager.host_write_lock(host).await;
        match cleared {
            None => self.store.remove_host_row(host, None).await?,
            Some(crate::environment::Cleared::Destroyed(proof)) => {
                self.store.remove_host_row(host, Some(proof)).await?;
            }
            Some(crate::environment::Cleared::Forgotten(choice)) => {
                self.store.forget_host_row(choice).await?;
            }
        }
        let stopped = self.forget_deleted_host_locked(host, run_task).await;
        drop(serialized);
        if let Some(files) = destination {
            self.cleanup_tailscale_route(&row, files, true).await;
        }
        // The tunnel gate comes before any cache-write lock (R-DRTZS), so it
        // is taken only here, where that lock is dropped. It cannot move into
        // `forget_deleted_host_locked`: a configuration import calls that
        // with the gate already held.
        let _mutation = self.tunnels.mutation.lock().await;
        crate::hosts::close_removed_host_locked(&self.tunnels, &self.manager, host).await;
        Ok(stopped)
    }

    /// Forget everything this helm keeps for `host` once its registry row
    /// is gone: a pending sign-in check, its provisioning memory (aborting or
    /// detaching its run task per `run_task`), its connection actor, its
    /// credential delivery state (R-GNCXH), its cache-write lock and its last
    /// tagged Resume outcome. Returns whether an actor was running.
    ///
    /// The one teardown shared by [`Self::delete_registered_host`] and a
    /// configuration import, which deletes every ordinary SSH row in its own
    /// transaction and then tears each one down here. Sharing it is the
    /// point: an import that forgot one of these would leave an actor
    /// dialing, or a delivery warning showing, for a host the registry no
    /// longer has.
    ///
    /// The caller must hold the host's provisioning lock and its cache-write
    /// lock ([`ConnectionManager::host_write_lock`]) and keep them until this
    /// returns, and must already have committed the row's deletion. The
    /// actor is stopped by the committed ID with no registry read (R-74XK6),
    /// so a failing read can never leave one running. Tailscale route cleanup
    /// is not part of this: it must run after the cache-write lock is dropped
    /// ([`Self::cleanup_tailscale_route`]).
    pub(crate) async fn forget_deleted_host_locked(&self, host: HostId, run_task: RunTask) -> bool {
        if let Some(setup) = &self.setup_sign_in {
            setup.cancel_host(host);
        }
        if run_task == RunTask::Abort {
            self.abort_run_task(host).await;
        }
        // Withdraw the actor before progress so a successful uninstall doesn't trigger R-6V03Q. A push can still
        // read hosts before the stop and progress after the purge. The next push removes the host and its mark.
        // Import relies on stop_actor here too (R-Q0EWA).
        let stopped = self.manager.stop_actor(host).await;
        if self.forget_host_memory(host).await {
            self.manager.events().bump();
        }
        self.delivery.forget(host);
        self.manager.forget_cache_lock(host);
        self.manager.forget_wake_outcome(host);
        stopped
    }

    /// What this service is doing right now that a configuration import must
    /// not race, in the helm's own words for the import's busy report; empty
    /// when nothing is.
    ///
    /// The import already holds every registered host's provisioning lock,
    /// which no setup, update, uninstall or removal can run without. This
    /// covers the work that holds no such lock yet: a run claimed for a host
    /// (an environment session launch's fresh host, say), a run still
    /// publishing, and an Add confirmation between its lookup and its claim.
    /// It is a point-in-time check. Work admitted after it can add a row the
    /// import's own transaction then refuses (an Add, a new environment). If
    /// the row comes only after the commit, R-DRTZS says which work is refused
    /// at that point for having begun before it (an ordinary SSH Add is not).
    pub(crate) async fn config_import_activity(&self) -> Vec<String> {
        let mut activity = Vec::new();
        if self.add_confirmations.try_lock().is_err() {
            activity.push("a host being added".to_string());
        }
        let memory = self.memory.lock().await;
        let running = memory
            .runs
            .values()
            .chain(memory.ended_launches.iter())
            .any(|run| run.status == RunStatus::Running);
        if running || !memory.busy.is_empty() {
            activity.push("a host setup, update, uninstall or launch in progress".to_string());
        }
        activity
    }

    /// Test composition and Tensorlake hooks must use this service's backend.
    pub(crate) fn credential_delivery(&self) -> Arc<CredentialDelivery> {
        Arc::clone(&self.delivery)
    }

    /// The one tunnel manager of this helm, for the application state to use.
    pub(crate) fn tunnels(&self) -> Arc<crate::tunnels::TunnelManager> {
        Arc::clone(&self.tunnels)
    }

    /// The same state directory used for provisioning SSH access and the local supervisor.
    pub(crate) fn helm_state_dir(&self) -> &Path {
        &self.layout.local_state_dir
    }

    /// Reserve this Tailscale destination's shared files before the registry edit lets a replacement start using it.
    /// Pending checks can still hold the host's route-read lock. This gate only fences fresh SSH file preparation.
    pub(crate) async fn lock_tailscale_destination(
        &self,
        row: &HostRow,
    ) -> anyhow::Result<Option<crate::ssh::tailscale::DestinationFiles>> {
        let Some(destination) = row.destination.as_deref().filter(|_| row.tailscale) else {
            return Ok(None);
        };
        let directory = crate::ssh::tailscale::known_hosts_dir(self.helm_state_dir(), destination)?;
        Ok(Some(
            crate::ssh::tailscale::lock_destination_files(directory).await,
        ))
    }

    /// Retire a former Tailscale route once the registry has moved and the actor is gone or reconfigured.
    /// Mode changes retire their masters before the edit while the actor is parked, so they pass
    /// `retire_masters: false` here to clean up the pins only. Removal and uninstall share the same teardown.
    pub(crate) async fn cleanup_tailscale_route(
        &self,
        row: &HostRow,
        files: crate::ssh::tailscale::DestinationFiles,
        retire_masters: bool,
    ) {
        let Some(destination) = row.destination.as_deref().filter(|_| row.tailscale) else {
            return;
        };
        let result = async {
            debug_assert_eq!(
                files.directory(),
                crate::ssh::tailscale::known_hosts_dir(self.helm_state_dir(), destination)?
                    .as_path()
            );
            // A new registration can take this destination as soon as the old edit commits.
            let in_use = || async {
                let rows = self.store.list_hosts().await?;
                anyhow::Ok(rows.iter().any(|current| {
                    current.tailscale && current.destination.as_deref() == Some(destination)
                }))
            };
            if in_use().await? {
                return Ok(());
            }
            if retire_masters {
                self.manager
                    .transport()
                    .release_shared_connections(row)
                    .await;
                // The exit commands ran across an await. Preserve the pins of a host registered meanwhile.
                if in_use().await? {
                    return Ok(());
                }
            }
            crate::ssh::tailscale::forget_keys(files).await
        }
        .await;
        if let Err(error) = result {
            tracing::warn!(host = row.id, %error, "could not clean up the former Tailscale route");
        }
    }

    /// A new run can start on the replacement before Adopt returns.
    /// Remember which run belongs to the old installation without
    /// holding the progress lock across the identity change.
    pub(crate) async fn run_before_adopt(&self, host: HostId) -> Option<String> {
        self.memory.lock().await.runs.get(&host)?.run_id.clone()
    }

    /// A failed uninstall protects only the installation the user tried to
    /// remove. Setup and Update can leave advice for the old account in
    /// degraded steps even if a later step failed and no warning was saved.
    /// Retire that advice from Details without losing the failure diagnosis
    /// or touching a replacement run that started during Adopt.
    /// If the run itself reached the newly adopted installation, its
    /// warning still applies there and the steps can be its only copy.
    pub(crate) async fn clear_on_adopt(&self, host: HostId, previous: &str, adopted: &str) {
        let mut memory = self.memory.lock().await;
        let reached_adopted = memory
            .refused_attach
            .get(&host)
            .is_some_and(|answer| answer.run_id == previous && answer.identity == adopted);
        let Some(run) = memory
            .runs
            .get_mut(&host)
            .filter(|run| run.run_id.as_deref() == Some(previous))
        else {
            return;
        };
        if (run.status == RunStatus::Completed
            || (run.status == RunStatus::Failed && !reached_adopted))
            && matches!(
                run.operation,
                Some(ProvisioningOperation::Add | ProvisioningOperation::Update)
            )
        {
            let mut changed = false;
            for step in &mut run.steps {
                if step.status == StepStatus::Degraded {
                    changed |= step.message.take().is_some();
                }
            }
            if changed {
                // A completed summary can contain stale warnings. On failure
                // this field explains what stopped the run.
                if run.status == RunStatus::Completed {
                    run.message = None;
                }
                self.manager.events().bump();
            }
            return;
        }
        if memory.failed_uninstall(host) {
            memory.runs.remove(&host);
            self.manager.events().bump();
        }
    }

    /// Drop process-local progress, pending confirmation ids and the busy
    /// marker after stopping the actor. Detach any remaining handle (an uninstall or a fresh launch cleaning up).
    /// Return whether the progress collection changed and needs a push of its own.
    async fn forget_host_memory(&self, host: HostId) -> bool {
        let mut memory = self.memory.lock().await;
        memory.tasks.remove(&host);
        let removed_run = memory.runs.remove(&host).is_some();
        memory.refused_attach.remove(&host);
        memory.automatic_runs.remove(&host);
        memory.manual_ssh_handoffs.remove(&host);
        memory.busy.remove(&host);
        let removed: std::collections::HashSet<String> = memory
            .plans
            .iter()
            .filter(|(_, pending)| match &pending.confirmation {
                PendingConfirmation::Update { host: planned, .. }
                | PendingConfirmation::Uninstall { host: planned, .. }
                | PendingConfirmation::Add {
                    registration:
                        ProbeRegistration::Ssh {
                            existing_host: Some((planned, _)),
                            ..
                        },
                    ..
                } => *planned == host,
                PendingConfirmation::Add { .. } => false,
            })
            .map(|(id, _)| id.clone())
            .collect();
        memory
            .tensorlake_plans
            .retain(|_, plan| plan.host != Some(host));
        memory.plans.retain(|id, _| !removed.contains(id));
        memory.plan_order.retain(|id| !removed.contains(id));
        removed_run
    }

    /// Wait for the task to drop without holding the memory lock it can need on its way out. Leave the progress
    /// intact so host removal can withdraw the actor first.
    async fn abort_run_task(&self, host: HostId) {
        let task = self.memory.lock().await.tasks.remove(&host);
        if let Some(task) = task {
            task.abort();
            let _ = task.await;
        }
    }

    /// On a test timeout, wait for the installer task to drop before
    /// the fixture starts removing the unit it was installing.
    #[cfg(any(test, feature = "test-seams"))]
    pub async fn abort_run(&self, host: HostId) {
        self.abort_run_task(host).await;
        self.memory.lock().await.busy.remove(&host);
    }

    /// Get the files, then re-probe after confirmation but before the first
    /// mutation. ADD uses an answering supervisor as-is; UPDATE refuses a
    /// changed identity.
    ///
    /// The files come first because a release download can take minutes
    /// (R-FPR86). Afterwards it could leave the last checks stale, and the
    /// sign-in they start with could have expired before the first step that
    /// needs the host. The price is that a failed download ends the run even
    /// where the checks would have refused it or used the host as it is.
    ///
    /// `host_write` is the host's provisioning lock, held from acceptance
    /// through every step; whichever path ends the run gives it up in
    /// [`Self::end_run`].
    async fn revalidate_and_execute(
        &self,
        host: HostId,
        mut pending: PendingPlan,
        host_write: ProvisionLockGuard,
        automatic: bool,
    ) {
        let mut host_write = Some(host_write);
        let Ok(prepared) = self
            .prepare_payloads(host, &pending.plan, 0, &mut host_write)
            .await
        else {
            return;
        };
        let preflight = self.revalidate(host, &mut pending, automatic).await;
        match preflight {
            Ok(Revalidation::DuplicateUninstall(message, duplicate)) => {
                self.finish_preflight_failure(host, message, Some(duplicate), host_write)
                    .await
            }
            Ok(Revalidation::Execute) => {
                self.execute_actions(host, pending.plan, 0, prepared, host_write)
                    .await
            }
            Ok(Revalidation::UseAsIs(message)) => {
                let checked = self
                    .sessions_reach_checked_peer(host, &pending.plan.target)
                    .await;
                match checked {
                    Ok(()) => self.finish_use_as_is(host, message, host_write).await,
                    Err(error) => {
                        let mut message = error.rendered_for_app();
                        if attach_needs_rerun(&error) {
                            message.push('\n');
                            message.push_str(RERUN_ADVICE.trim_start());
                        }
                        self.finish_preflight_failure(host, message, None, host_write)
                            .await
                    }
                }
            }
            Err(error) => {
                self.finish_preflight_failure(host, error.rendered_for_app(), None, host_write)
                    .await
            }
        }
    }

    /// Publish the end of `host`'s run and give up the run's hold on the
    /// host, all in one critical section of provisioning memory.
    ///
    /// `publish` writes the run's final state into its progress view. In the
    /// same section the busy marker goes, and so does `host_write`, the
    /// host's provisioning lock. Removal refuses with a 409 while that lock
    /// is held (see `crate::hosts::remove_host`), so the lock has to be free
    /// before anyone can read or be told that the run ended: a client that
    /// sees "completed" or "failed" and removes the host at once must not be
    /// told the host is busy with a run that is over. The run task used to
    /// keep the lock until the task itself ended, just after publishing, and
    /// on a loaded machine the GPUI app's end-to-end smoke removed its host
    /// in that gap often enough to fail.
    ///
    /// A Tensorlake add that was not started for a session launch hands its
    /// lock to whichever of its steps ends the run (the prepared clone's
    /// attachment, or its inner install plan through
    /// [`Self::prepare_payloads`] or [`Self::execute_actions`]), so it ends
    /// here too. `host_write` is
    /// `None` only for a session launch's setup, whose launch keeps the lock
    /// until its session exists. The gap described above remains in that one
    /// place: should a session launch's setup take the inner install plan
    /// instead of a prepared clone (a fresh launch normally clones; the
    /// install plan is the recovery path for a sandbox whose earlier create
    /// turns up without prepared facts), that plan publishes "completed"
    /// before the launch has created its session, while the launch still
    /// holds the lock. The launch's own end and the add's own failure
    /// release the lock before they publish.
    async fn end_run(
        &self,
        host: HostId,
        host_write: Option<ProvisionLockGuard>,
        publish: impl FnOnce(&mut ProvisioningMemory),
    ) {
        let mut memory = self.memory.lock().await;
        drop(host_write);
        publish(&mut memory);
        memory.busy.remove(&host);
        drop(memory);
        self.manager.events().bump();
        #[cfg(test)]
        self.hold_at_run_end().await;
    }

    /// Park on [`Self::run_end_gate`] when a test armed it; see that field.
    /// Whichever run end comes first takes the gate: [`Self::end_run`], or a
    /// session launch's end in Tensorlake's add.
    #[cfg(test)]
    async fn hold_at_run_end(&self) {
        let gate = self
            .run_end_gate
            .lock()
            .expect("run end gate mutex poisoned")
            .take();
        if let Some(gate) = gate {
            gate.reached.notify_one();
            gate.release.notified().await;
        }
    }

    /// Check a confirmed plan against the host as it is now, before the run changes anything there.
    ///
    /// For a Tailscale host this also replaces the plan's pin with one prepared now for the same peer. The plan's may
    /// be old, and it names the setup connection of its own time; every later step uses the new one.
    async fn revalidate(
        &self,
        host: HostId,
        pending: &mut PendingPlan,
        automatic: bool,
    ) -> Result<Revalidation, BackendFailure> {
        match &mut pending.confirmation {
            PendingConfirmation::Add {
                registration,
                original_target,
            } => {
                let row = self
                    .require_registration_unchanged(host, registration)
                    .await?;
                self.require_provisionable_lifecycle(&row)?;
                if let Some(reason) = self.known_owner_refusal(host) {
                    return Err(BackendFailure::new(reason, ""));
                }
                self.confirm_tailscale_peer(
                    &mut original_target.transport,
                    &mut pending.plan.target,
                    ProvisioningOperation::Add,
                )
                .await?;
                if let Some(setup) = &self.setup_sign_in {
                    setup
                        .establish_for_run(&original_target.transport, host)
                        .await?;
                    // The sessions actor can learn the owner while the setup connection waits for the user.
                    if let Some(reason) = self.known_owner_refusal(host) {
                        return Err(BackendFailure::new(reason, ""));
                    }
                }
                let mut observation = self.backend.probe(original_target).await?;
                let installed_target = ProbeTarget {
                    transport: pending.plan.target.clone(),
                    probe_farhelm: pending.plan.farhelm_path.clone(),
                    probe_state_dir: Some(pending.plan.state_dir.clone()),
                };
                if matches!(observation, ProbeObservation::Absent)
                    && original_target.transport.route().is_some()
                    && (original_target.probe_farhelm != installed_target.probe_farhelm
                        || original_target.probe_state_dir != installed_target.probe_state_dir)
                {
                    observation = self.backend.probe(&installed_target).await?;
                }
                match observation {
                    ProbeObservation::Supervisor {
                        build_version,
                        host_identity,
                        dial_farhelm,
                        dial_state_dir,
                        ..
                    } => {
                        self.register(
                            registration,
                            None,
                            Some(DiscoveredDial {
                                farhelm: dial_farhelm,
                                state_dir: dial_state_dir,
                                identity: host_identity,
                                through_entry: false,
                            }),
                            None,
                        )
                        .await
                        .map_err(|error| {
                            registration_failure(
                                "registering the supervisor found at confirmation",
                                error,
                            )
                        })?;
                        Ok(Revalidation::UseAsIs(format!(
                            "Farhelm found a running supervisor (build {build_version}) and used it without reinstalling."
                        )))
                    }
                    // Same rule for a skewed one: something live owns that
                    // state directory, so executing the ADD install over it
                    // is off the table. Register it (identity unknown) and
                    // point at the action that actually fixes skew.
                    ProbeObservation::SkewedSupervisor {
                        peer_build,
                        dial_farhelm,
                        dial_state_dir,
                        ..
                    } => {
                        self.register(
                            registration,
                            None,
                            Some(DiscoveredDial {
                                farhelm: dial_farhelm,
                                state_dir: dial_state_dir,
                                identity: None,
                                through_entry: false,
                            }),
                            None,
                        )
                        .await
                        .map_err(|error| {
                            BackendFailure::own(
                                "registering the supervisor found at confirmation",
                                format!("{error:#}"),
                            )
                        })?;
                        Ok(Revalidation::UseAsIs(format!(
                            "Farhelm found an incompatible supervisor (build {peer_build}). Choose Update in this host's menu if it says Needs update. If it says Too new, update Farhelm on this computer."
                        )))
                    }
                    ProbeObservation::OwnedSupervisor { owner, .. } => {
                        self.refresh_after_refusal(host, automatic).await;
                        Err(BackendFailure::new(owner_refusal(&owner), ""))
                    }
                    ProbeObservation::Absent => {
                        self.require_unchanged_reach(
                            &pending.plan,
                            original_target,
                            "This host no longer matches what setup checked. It may be another machine, or its user, \
                             folders, system or processor changed. Choose Re-run from this host's menu to try again.",
                        )
                        .await?;
                        if let Some(refusal) = self
                            .silent_downgrade_refusal(original_target, &pending.plan)
                            .await?
                        {
                            return Err(BackendFailure::new(refusal, ""));
                        }
                        Ok(Revalidation::Execute)
                    }
                }
            }
            PendingConfirmation::Update {
                target,
                expected_identity,
                registration,
                ..
            } => {
                let row = self
                    .require_registration_unchanged(host, registration)
                    .await?;
                self.require_provisionable_lifecycle(&row)?;
                self.require_update_trusted(host).await?;
                self.confirm_tailscale_peer(
                    &mut target.transport,
                    &mut pending.plan.target,
                    ProvisioningOperation::Update,
                )
                .await?;
                // An automatic Update has already had its chance to ask during planning. If its master
                // expires while the files download, the same batch probe fails with ordinary progress.
                if !automatic && let Some(setup) = &self.setup_sign_in {
                    setup.establish_for_run(&target.transport, host).await?;
                    self.require_update_trusted(host).await?;
                }
                let observation = self.backend.probe(target).await?;
                let (plan, discovered) = match observation {
                    ProbeObservation::Supervisor {
                        build_version,
                        host_identity,
                        dial_farhelm,
                        dial_state_dir,
                        database_schema,
                    } => {
                        let identity_refusal = self
                            .update_identity_refusal(
                                host,
                                automatic,
                                expected_identity.as_deref(),
                                host_identity.as_deref(),
                            )
                            .await;
                        // Rechecked here: the host may have been updated
                        // by other means between planning and this
                        // confirmation.
                        if let Some(refusal) = downgrade_refusal(
                            FoundBuild::Running,
                            &build_version,
                            &self.helm_build(),
                        )
                        .or_else(|| schema_refusal(database_schema))
                        .or_else(|| {
                            upgrade_floor_refusal(
                                &build_version,
                                self.upgrade_floor,
                                &dial_farhelm,
                                dial_state_dir.as_deref(),
                            )
                        }) {
                            return Err(changed_update_target(refusal));
                        }
                        if let Some(refusal) = identity_refusal {
                            return Err(BackendFailure::new(refusal, ""));
                        }
                        (
                            None,
                            Some(DiscoveredDial {
                                farhelm: dial_farhelm,
                                state_dir: dial_state_dir,
                                identity: host_identity,
                                through_entry: true,
                            }),
                        )
                    }
                    // Still skewed at confirmation — the expected state for
                    // the update that has not run yet. Identity stays
                    // unverifiable for the same reason it was at planning
                    // (R-DMXPN), so the recorded identity is neither
                    // confirmed nor cleared (`register` only writes an
                    // identity when one is reported), and the update proceeds: it is the only
                    // path that ever makes this host verifiable again.
                    ProbeObservation::SkewedSupervisor {
                        peer_build,
                        dial_farhelm,
                        dial_state_dir,
                        database_schema,
                    } => {
                        if let Some(refusal) =
                            downgrade_refusal(FoundBuild::Running, &peer_build, &self.helm_build())
                                .or_else(|| schema_refusal(database_schema))
                                .or_else(|| {
                                    upgrade_floor_refusal(
                                        &peer_build,
                                        self.upgrade_floor,
                                        &dial_farhelm,
                                        dial_state_dir.as_deref(),
                                    )
                                })
                        {
                            return Err(changed_update_target(refusal));
                        }
                        (
                            None,
                            Some(DiscoveredDial {
                                farhelm: dial_farhelm,
                                state_dir: dial_state_dir,
                                identity: None,
                                through_entry: true,
                            }),
                        )
                    }
                    ProbeObservation::OwnedSupervisor { owner, .. } => {
                        self.refresh_after_refusal(host, automatic).await;
                        return Err(BackendFailure::new(owner_refusal(&owner), ""));
                    }
                    ProbeObservation::Absent => {
                        self.require_unchanged_reach(
                            &pending.plan,
                            target,
                            "This host no longer matches what Update checked. It may be another machine, or its user, \
                             folders, system or processor changed. Choose Update from this host's menu to try again.",
                        )
                        .await?;
                        if let Some(refusal) =
                            self.silent_downgrade_refusal(target, &pending.plan).await?
                        {
                            return Err(BackendFailure::new(refusal, ""));
                        }
                        (Some(&pending.plan), None)
                    }
                };
                self.register(registration, plan, discovered, None)
                    .await
                    .map_err(|error| {
                        registration_failure("recording the confirmed UPDATE target", error)
                    })?;
                Ok(Revalidation::Execute)
            }
            // Plan again under the run's lock and require the same plan: the
            // session check, the connection, the running binary and the
            // files that remain are all rechecked by the code that decided
            // them at planning. A refusal now is reported in its own words;
            // a different plan means the host changed under the
            // confirmation, and the user should see the new one first.
            PendingConfirmation::Uninstall { registration, .. } => {
                let row = self
                    .require_registration_unchanged(host, registration)
                    .await?;
                let replanned = match self
                    .uninstall_plan(host, &row, Some(&pending.plan.target))
                    .await
                {
                    Ok(plan) => plan,
                    Err(error) => {
                        // No request is waiting for an HTTP refusal now. Publish
                        // the same evidence with the failed run for Hosts and Copy.
                        if let Some(ProvisioningRequestError::RemoveInstead(
                            message,
                            Some(duplicate),
                        )) = error.downcast_ref()
                        {
                            return Ok(Revalidation::DuplicateUninstall(
                                message.clone(),
                                duplicate.clone(),
                            ));
                        }
                        // Preserve the app-only excerpt on other failures.
                        return Err(error.downcast::<BackendFailure>().unwrap_or_else(|error| {
                            BackendFailure::new(format!("{error:#}"), "")
                        }));
                    }
                };
                if replanned != pending.plan {
                    return Err(BackendFailure::new(
                        "the host changed after the uninstall plan was made; choose uninstall \
                         again to see the new plan",
                        "",
                    ));
                }
                // Asked once more, last: the replan can wait minutes for the
                // user to sign in, and a launch that puts a container on this
                // host meanwhile takes no lock here (R-S6JK2).
                let connected = self
                    .manager
                    .status(host)
                    .is_some_and(|status| status.client.is_some());
                self.refuse_uninstall_of_referenced_place(host, connected)
                    .await
                    .map_err(|error| BackendFailure::new(format!("{error:#}"), ""))?;
                // The confirmed commands must use the peer just verified by this replan.
                pending.plan = replanned;
                Ok(Revalidation::Execute)
            }
        }
    }

    /// Pin the peer again at confirmation for the two targets a setup or Update uses: the one it probes and the one its
    /// steps run on. They are separate values of one machine, and a step that kept the old pin would sign in through
    /// another setup connection.
    async fn confirm_tailscale_peer(
        &self,
        probed: &mut ProvisioningTarget,
        planned: &mut ProvisioningTarget,
        operation: ProvisioningOperation,
    ) -> Result<(), BackendFailure> {
        let expected = probed.clone();
        self.pin_tailscale_peer(probed, Some(&expected), operation)
            .await
            .map_err(|error| {
                error
                    .downcast::<BackendFailure>()
                    .unwrap_or_else(|error| BackendFailure::new(format!("{error:#}"), ""))
            })?;
        *planned = probed.clone();
        Ok(())
    }

    /// Inspect the host of a confirmed setup or Update again when no
    /// supervisor answers there, and refuse unless it still meets the
    /// requirements and still has the facts the plan froze.
    ///
    /// With no supervisor there is no installation identity to compare, so
    /// this is what can notice that the address now leads to another machine
    /// or login (on a Tailscale host, the pinned peer can too, R-HG9BC), or
    /// that the desktop app was installed on a Mac while the question was
    /// open. Nothing on the host has changed yet (R-4G4QQ). It
    /// is not an identity check: another machine with the same processor,
    /// home and service folder passes, and the plan fits that machine as well.
    /// `changed` is the refusal for changed facts; a host that no longer
    /// meets the requirements is refused with the inspection's own reason.
    async fn require_unchanged_reach(
        &self,
        plan: &ProvisioningPlan,
        target: &ProbeTarget,
        changed: &str,
    ) -> Result<(), BackendFailure> {
        match self.backend.inspect(target).await? {
            ReachOutcome::MacDesktopApp => {
                Err(BackendFailure::new(mac_app_refusal(plan.operation), ""))
            }
            ReachOutcome::Manual(reason) => Err(BackendFailure::new(reason, "")),
            ReachOutcome::Supported(reach) => {
                let service_file = self.layout.uninstall_paths(&reach).unit_path;
                if plan.matches_reach(&reach, &service_file) {
                    Ok(())
                } else {
                    Err(BackendFailure::new(changed, ""))
                }
            }
        }
    }

    /// Return the row whose registration still matches the confirmed plan.
    /// State gates can then use its provider binding without a second read
    /// that might describe another registration. Live state is checked after
    /// this identity check and before the backend probe for setup and Update.
    async fn require_registration_unchanged(
        &self,
        host: HostId,
        expected: &ProbeRegistration,
    ) -> Result<HostRow, BackendFailure> {
        let row = self.host_row(host).await.map_err(|error| {
            BackendFailure::own("re-reading the confirmed host row", format!("{error:#}"))
        })?;
        let current = registration_for_row(&row).map_err(|error| {
            BackendFailure::own(
                "reading the confirmed host configuration",
                format!("{error:#}"),
            )
        })?;
        if &current != expected {
            return Err(BackendFailure::new(
                "This host's settings changed after this run was planned. Start it again.",
                "",
            ));
        }
        Ok(row)
    }

    /// Keep provisioning's independent connection out of stopped, suspended, changing and deleting environments.
    /// Check before the probe and again when admitting a confirmed run. A deletion seal remains authoritative even if
    /// the actor reconnects after a failed removal.
    ///
    /// This refuses only on a published state that says one of those four things, and allows every other state.
    /// `OwnedElsewhere` is [`Self::known_owner_refusal`]'s to refuse, and Update's identity questions are
    /// [`Self::require_update_trusted`]'s. `Retired` says that this helm's connection worker stopped, not that the
    /// environment did (R-VHDXM). The states that only say the helm isn't connected, and a host with no worker and so
    /// no published state, are allowed as before.
    ///
    /// The match names every state, so that one added later does not build until someone decides whether setup and
    /// Update are refused in it.
    #[warn(
        clippy::wildcard_enum_match_arm,
        clippy::match_wildcard_for_single_variants
    )]
    fn lifecycle_refusal(&self, row: &HostRow) -> Option<&'static str> {
        // `None` means allowed here, for a host without a connection worker too.
        let state = self.manager.state(row.id)?;
        match state {
            HostState::Deleting { .. } => {
                Some("this host's environment is being deleted, so it cannot be set up or updated")
            }
            HostState::Stopped { .. } => Some(
                "this host's environment is stopped; use Resume before setting it up or updating it",
            ),
            HostState::Suspended { .. } => {
                // Keep refusing even if the registry row no longer carries
                // the environment binding for the actor's published state.
                Some(row.environment_binding().map_or(
                    "this host's environment is suspended, so Farhelm cannot reach it; resume it first, then try again",
                    |binding| binding.handle.suspended_provisioning_refusal(),
                ))
            }
            // A released hold can retain this label until the actor next
            // publishes. Do not let that gap authorize a setup SSH probe.
            HostState::EnvironmentChanging { .. } => Some(
                "this host's environment is changing its running state; wait for that \
                 operation to finish, then try again",
            ),
            HostState::SignInNeeded
            | HostState::Connecting { .. }
            | HostState::Unreachable { .. }
            | HostState::Connected { .. }
            | HostState::VersionSkew { .. }
            | HostState::IdentityMismatch { .. }
            | HostState::OwnedElsewhere { .. }
            | HostState::IdentityUnverified { .. }
            | HostState::Duplicate { .. }
            | HostState::Retired { .. } => None,
        }
    }

    /// Report a lifecycle refusal through the confirmed run's existing failure path.
    fn require_provisionable_lifecycle(&self, row: &HostRow) -> Result<(), BackendFailure> {
        match self.lifecycle_refusal(row) {
            Some(reason) => Err(BackendFailure::new(reason, "")),
            None => Ok(()),
        }
    }

    /// The known owner also protects Setup when the supervisor no longer
    /// answers a probe, including while a confirmed rerun is being admitted.
    ///
    /// Only `OwnedElsewhere` names another owner, so every other state is allowed here, as is a host with no
    /// connection worker. Its callers ask [`Self::lifecycle_refusal`] about stopped, suspended, changing and
    /// deleting environments.
    ///
    /// The match names every state for the reason [`Self::lifecycle_refusal`]'s does.
    #[warn(
        clippy::wildcard_enum_match_arm,
        clippy::match_wildcard_for_single_variants
    )]
    fn known_owner_refusal(&self, host: HostId) -> Option<String> {
        // `None` means allowed here, for a host without a connection worker too.
        let state = self.manager.state(host)?;
        match state {
            HostState::OwnedElsewhere { owner, .. } => Some(owner_refusal(&owner)),
            HostState::SignInNeeded
            | HostState::Connecting { .. }
            | HostState::Unreachable { .. }
            | HostState::Connected { .. }
            | HostState::VersionSkew { .. }
            | HostState::IdentityMismatch { .. }
            | HostState::IdentityUnverified { .. }
            | HostState::Duplicate { .. }
            | HostState::EnvironmentChanging { .. }
            | HostState::Stopped { .. }
            | HostState::Suspended { .. }
            | HostState::Retired { .. }
            | HostState::Deleting { .. } => None,
        }
    }

    /// Check what is installed when no supervisor answers. Setup and Update
    /// both check again at confirmation because the host can have been
    /// updated elsewhere since planning. A failed connection stops the run,
    /// but a missing program is normal on a fresh host.
    ///
    /// An entry with no recorded program is looked up by name, on the host's
    /// PATH first, so that lookup can find another program than the one at
    /// the plan's destination. Both are asked then.
    async fn silent_downgrade_refusal(
        &self,
        target: &ProbeTarget,
        plan: &ProvisioningPlan,
    ) -> Result<Option<String>, BackendFailure> {
        let found = match plan.operation {
            ProvisioningOperation::Add => FoundBuild::InstalledForSetup,
            ProvisioningOperation::Update => FoundBuild::InstalledForUpdate,
            ProvisioningOperation::Uninstall => unreachable!("uninstall installs no program"),
        };
        let destination = plan.farhelm_path.as_path();
        let destination = (destination != target.probe_farhelm).then(|| ProbeTarget {
            probe_farhelm: destination.to_owned(),
            ..target.clone()
        });
        for target in std::iter::once(target).chain(&destination) {
            let installed = self.backend.installed_version(target).await?;
            if let Some(refusal) = installed
                .and_then(|installed| downgrade_refusal(found, &installed, &self.helm_build()))
            {
                return Ok(Some(refusal));
            }
        }
        Ok(None)
    }

    /// Setup or Update can discover a collision before the sessions
    /// connection does. Replace the store error here. Keeping it as a
    /// cause would append its earlier holder to the advice in retained runs.
    async fn registration_collision(&self, host: HostId, identity: &str) -> anyhow::Error {
        match self.duplicate_claim(host, identity).await {
            Ok(listed) => registration_refusal(&shared_identity(&listed, identity)),
            Err(error) => error,
        }
    }

    /// A fresh probe can find a mismatch before the connection notices
    /// a collision. Advise against adoption only for a confirmed match.
    /// A mismatch alone doesn't establish that another entry ever held
    /// this ID, so the historical duplicate message would be misleading.
    async fn claimed_mismatch(&self, host: HostId, reported: &str) -> Option<String> {
        let listed = self.duplicate_claim(host, reported).await.ok()?;
        match listed {
            ListedTwice::Confirmed { .. } => Some(shared_identity(&listed, reported)),
            ListedTwice::Unconfirmed => None,
        }
    }

    /// Resolve a frozen duplicate's holder, returning None for other
    /// connection states. Discovery can call `duplicate_claim` directly.
    async fn listed_twice(
        &self,
        host: HostId,
        state: &HostState,
    ) -> anyhow::Result<Option<ListedTwice>> {
        let HostState::Duplicate { identity, .. } = state else {
            return Ok(None);
        };
        self.duplicate_claim(host, identity).await.map(Some)
    }

    /// Resolve the reported ID again for a duplicate refusal. The entry
    /// named by the frozen connection could have adopted a different ID,
    /// leaving a third entry free to claim this one. Compare raw IDs and
    /// take both kinds and the holder's name from the same registry read.
    /// Only a successful read can establish that the refused entry
    /// itself is gone. That still fails the request.
    async fn duplicate_claim(&self, host: HostId, identity: &str) -> anyhow::Result<ListedTwice> {
        let rows = match self.store.list_hosts().await {
            Ok(rows) => rows,
            Err(error) => {
                tracing::warn!(
                    host,
                    error = %format_args!("{error:#}"),
                    "could not check which entry holds the duplicate Farhelm ID"
                );
                return Ok(ListedTwice::Unconfirmed);
            }
        };
        let refused = rows
            .iter()
            .find(|row| row.id == host)
            .ok_or(HostStoreError::HostNotFound(host))?
            .kind;
        let listed = crate::manager::duplicate_holder_in_rows(&rows, host, identity).map_or(
            ListedTwice::Unconfirmed,
            |(holder, name)| ListedTwice::Confirmed {
                refused,
                holder,
                name,
            },
        );
        Ok(listed)
    }

    /// Check the identity even when the build or schema will refuse Update.
    /// That refusal takes precedence in the reply, but a user who discovered
    /// a replacement should still get an Adopt offer. A missing identity
    /// alone gives the connection no replacement to check.
    async fn update_identity_refusal(
        &self,
        host: HostId,
        automatic: bool,
        expected: Option<&str>,
        reported: Option<&str>,
    ) -> Option<String> {
        let expected = expected?;
        match reported {
            None => Some(update_identity_unverified(expected)),
            Some(reported) if reported != expected => {
                self.refresh_after_refusal(host, automatic).await;
                if let Some(reason) = self.claimed_mismatch(host, reported).await {
                    return Some(format!("Farhelm can't update this host because {reason}."));
                }
                Some(changed_identity_refusal(expected, reported))
            }
            Some(_) => None,
        }
    }

    /// Only the sessions connection can offer Adopt or Take over. When the user's
    /// probe learns of a change first, ask the actor to check for itself (R-89MR5).
    /// An automatic Update must leave a working connection alone.
    async fn refresh_after_refusal(&self, host: HostId, automatic: bool) {
        // The actor may have made an offer during the probe. Keep either
        // offer even if the probe found something else. A retry would
        // withdraw it and could make an Adopt already on its way fail.
        if automatic
            || matches!(
                self.manager.state(host),
                Some(HostState::IdentityMismatch { .. } | HostState::OwnedElsewhere { .. })
            )
        {
            return;
        }
        // Dispatch only, preserving both kinds of sign-in wait. The refusal
        // still explains what stopped the run even if the actor can't restart.
        if let Err(error) = self.manager.retry_for_provisioning(host, false).await {
            tracing::warn!(host, %error, "could not refresh the host connection after a provisioning refusal");
        }
    }

    /// [`Self::untrusted_update_refusal`] as a run's failure, for the check
    /// after confirmation.
    async fn require_update_trusted(&self, host: HostId) -> Result<(), BackendFailure> {
        match self.untrusted_update_refusal(host).await {
            Ok(None) => Ok(()),
            Ok(Some(refusal)) => Err(BackendFailure::new(refusal, "")),
            Err(error) => Err(BackendFailure::new(
                format!("Couldn't read your list of hosts: {error:#}"),
                "",
            )),
        }
    }

    /// Why UPDATE is refused over an open identity or ownership decision, as
    /// one sentence for the user, or `None` when it may go ahead.
    ///
    /// UPDATE cannot resolve an identity decision that the connection
    /// manager has deliberately frozen for the user. Refusing both while
    /// planning and immediately before mutation closes the confirmation
    /// window without treating a software update as implicit adoption.
    ///
    /// This asks only whether an identity or ownership decision is still open. `VersionSkew` is allowed because the
    /// peer may be too old to report an identity, and that is the host Update exists for (R-DMXPN). `Retired`
    /// describes this helm's worker rather than the host (R-VHDXM), and the callers ask
    /// [`Self::lifecycle_refusal`] about stopped, suspended, changing and deleting environments.
    /// `IdentityUnverified` leaves the user nothing to decide: Update probes the host itself, and refuses there if
    /// the supervisor still doesn't confirm the recorded identity. The rest, a host with no connection worker
    /// included, are allowed as before.
    ///
    /// The match names every state for the reason [`Self::lifecycle_refusal`]'s does.
    #[warn(
        clippy::wildcard_enum_match_arm,
        clippy::match_wildcard_for_single_variants
    )]
    async fn untrusted_update_refusal(&self, host: HostId) -> anyhow::Result<Option<String>> {
        let Some(state) = self.manager.state(host) else {
            return Ok(None);
        };
        Ok(match state {
            HostState::IdentityMismatch { recorded, reported } => {
                Some(changed_identity_refusal(&recorded, &reported))
            }
            HostState::Duplicate { ref identity, .. } => {
                self.listed_twice(host, &state).await?.map(|listed| {
                    format!(
                        "Farhelm can't update this host because {}.",
                        shared_identity(&listed, identity)
                    )
                })
            }
            HostState::OwnedElsewhere { owner, .. } => Some(owner_refusal(&owner)),
            HostState::SignInNeeded
            | HostState::Connecting { .. }
            | HostState::Unreachable { .. }
            | HostState::Connected { .. }
            | HostState::VersionSkew { .. }
            | HostState::IdentityUnverified { .. }
            | HostState::EnvironmentChanging { .. }
            | HostState::Stopped { .. }
            | HostState::Suspended { .. }
            | HostState::Retired { .. }
            | HostState::Deleting { .. } => None,
        })
    }

    /// End a setup that found Farhelm already running the way an installing one ends: on a Tailscale host, by checking
    /// which machine the sessions connection reached (R-HG9BC).
    ///
    /// The supervisor that was found may be one this helm refuses, for its protocol version say, and Hosts then offers
    /// what helps. So unlike after an installation, a refusal from the checked machine still ends the run as done. A
    /// connection that never came, or that waits for a sign-in, fails it, since nobody knows yet where it leads.
    async fn sessions_reach_checked_peer(
        &self,
        host: HostId,
        target: &ProvisioningTarget,
    ) -> Result<(), BackendFailure> {
        // No pin, nothing to compare: other hosts end at once, as before.
        if on_checked_peer(None, target) {
            return Ok(());
        }
        self.wait_for_supervisor(host, target, AttachGoal::CheckPeer)
            .await
            .map(|_| ())
    }

    async fn finish_use_as_is(
        &self,
        host: HostId,
        message: String,
        host_write: Option<ProvisionLockGuard>,
    ) {
        self.end_run(host, host_write, |memory| {
            if let Some(run) = memory.runs.get_mut(&host) {
                record_discovery(run, message);
            }
        })
        .await;
    }

    /// Resolve a retained failed ADD when fresh discovery proves the install
    /// is now usable as-is.
    ///
    /// Failure after starting the supervisor but before attachment is the
    /// important case: the next ADD probe correctly discovers a live peer,
    /// yet without this reconciliation the old failed run remains the latest
    /// progress forever and the UI keeps offering a rerun that has already
    /// succeeded. Completed steps stay completed; every unfinished step is
    /// marked skipped because discovery, rather than another executor pass,
    /// established the final state.
    ///
    /// Leaves the host's busy marker alone. The failed run released its own
    /// claim when it failed, so a marker present now belongs to another
    /// operation, such as a rerun confirmed moments ago that has not yet
    /// installed its progress view; clearing it let a second install or
    /// update be accepted beside that one.
    async fn resolve_failed_add_discovery(&self, host: HostId, build_version: &str) {
        let message = format!(
            "Farhelm found a running supervisor (build {build_version}) and skipped installation."
        );
        let mut memory = self.memory.lock().await;
        let Some(run) = memory.runs.get_mut(&host) else {
            return;
        };
        if run.status != RunStatus::Failed || run.operation != Some(ProvisioningOperation::Add) {
            return;
        }
        record_discovery(run, message);
        drop(memory);
        self.manager.events().bump();
    }

    /// Freeze automatic retry suppression before releasing busy and publishing
    /// failure. Installation may have changed the connection during this run;
    /// that is not a fresh connection observed after failure.
    fn remember_automatic_failure(&self, memory: &mut ProvisioningMemory, host: HostId) {
        let run_id = memory.runs.get(&host).and_then(|run| run.run_id.as_ref());
        if let Some(automatic) = memory.automatic_runs.get_mut(&host)
            && run_id == Some(&automatic.run_id)
        {
            automatic.failed_incarnation =
                self.manager.status(host).map(|status| status.incarnation);
        }
    }

    /// Keep pre-execution refusals as failed progress with the same retry
    /// boundary as failures in a concrete installation action. This message
    /// can include host stdout for the app and must stay out of the log.
    async fn finish_preflight_failure(
        &self,
        host: HostId,
        message: String,
        duplicate: Option<farhelm_proto::ui_channel::DuplicateIdentityRefusal>,
        host_write: Option<ProvisionLockGuard>,
    ) {
        self.end_run(host, host_write, |memory| {
            if let Some(run) = memory.runs.get_mut(&host) {
                run.status = RunStatus::Failed;
                run.duplicate_identity = duplicate;
                // No action ran. A failed first step would blame a command we never issued.
                run.message = Some(message);
            }
            self.remember_automatic_failure(memory, host);
        })
        .await;
    }

    /// Consume the plan in order, retaining every completed outcome and
    /// stopping at the first failure without rollback.
    ///
    /// Tensorlake setup discovers the inner plan after creation and splices
    /// its actions after the outer steps. Keep action execution and failure
    /// handling identical to ordinary SSH setup by carrying only an offset.
    /// `prepared` comes from [`Self::prepare_payloads`], which the caller runs
    /// itself because an ordinary run does so before its last checks.
    /// `host_write` goes to [`Self::end_run`], `None` when the caller keeps
    /// the host's provisioning lock past the plan until its own work finishes.
    async fn execute_actions(
        &self,
        host: HostId,
        plan: ProvisioningPlan,
        offset: usize,
        prepared: Option<PreparedPayload>,
        host_write: Option<ProvisionLockGuard>,
    ) {
        // Only degraded steps contribute to the persisted warning. These
        // carry Farhelm's own advice, never SSH output or failure text.
        let mut warnings = Vec::new();
        for (index, action) in plan.actions.iter().enumerate() {
            let index = offset + index;
            self.set_step(host, index, StepStatus::Running, None).await;
            let outcome = self
                .execute_action(host, index, &plan, action, prepared.as_ref())
                .await;
            let (status, message) = match outcome {
                Ok(ActionOutcome::Completed) => (StepStatus::Completed, None),
                Ok(ActionOutcome::Skipped(message)) => (StepStatus::Skipped, Some(message)),
                Ok(ActionOutcome::Degraded(message)) => {
                    warnings.push(message.clone());
                    (StepStatus::Degraded, Some(message))
                }
                Err(error) => {
                    self.fail_action(host, plan.operation, index, action, error, host_write)
                        .await;
                    return;
                }
            };
            self.set_step(host, index, status, message).await;
        }
        let message = (!warnings.is_empty()).then(|| warnings.join("; "));
        self.save_provisioning_warning(host, plan.operation, warnings)
            .await;
        self.end_run(host, host_write, |memory| {
            if let Some(run) = memory.runs.get_mut(&host) {
                run.status = RunStatus::Completed;
                run.message = message;
            }
        })
        .await;
    }

    /// Save before publishing completion so a client that sees the finished
    /// run can already read its warning. A failed write cannot undo the
    /// installation. The individual steps still carry the advice (R-ADE27).
    async fn save_provisioning_warning(
        &self,
        host: HostId,
        operation: ProvisioningOperation,
        warnings: Vec<String>,
    ) {
        if let Err(error) = self
            .store
            .save_provisioning_warning(host, operation, warnings)
            .await
        {
            tracing::warn!(host, ?operation, %error, "could not save host setup warnings");
        }
    }

    /// Resolve and stage the plan's payload before the first plan action
    /// runs, or end the run. A missing release artifact is a
    /// planning/execution boundary failure, not permission to leave newly
    /// created directories on the host; the failure lands on the plan step
    /// the payload belongs to. `None` for a plan that installs nothing.
    ///
    /// Meanwhile that step shows as running, so that a download of minutes
    /// doesn't look stuck (R-CTVMY). It goes back to pending afterwards,
    /// because the last checks and the steps before it still come first.
    ///
    /// `offset` is where the plan's steps start in the run's progress.
    /// `host_write` is taken only when the run ends here ([`Self::end_run`]).
    async fn prepare_payloads(
        &self,
        host: HostId,
        plan: &ProvisioningPlan,
        offset: usize,
        host_write: &mut Option<ProvisionLockGuard>,
    ) -> Result<Option<PreparedPayload>, RunEnded> {
        let Some((index, _)) = super::installation::payload_action(plan) else {
            return Ok(None);
        };
        let download = self
            .payloads
            .installs_own_release()
            .then(|| "Downloading Farhelm".to_string());
        self.set_step(host, offset + index, StepStatus::Running, download)
            .await;
        match super::installation::prepare_payloads(self.payloads.as_ref(), plan).await {
            Ok(prepared) => {
                self.set_step(host, offset + index, StepStatus::Pending, None)
                    .await;
                Ok(prepared)
            }
            Err(error) => {
                self.fail_action(
                    host,
                    plan.operation,
                    offset + index,
                    &plan.actions[index],
                    error,
                    host_write.take(),
                )
                .await;
                Err(RunEnded)
            }
        }
    }

    /// Retain one failed action and release the host claim without undoing
    /// any earlier completed steps. Only ordinary host setup can supply
    /// a stdout excerpt. Agents can see environment failures (R-7WGKD).
    async fn fail_action(
        &self,
        host: HostId,
        operation: ProvisioningOperation,
        index: usize,
        action: &ProvisioningAction,
        error: BackendFailure,
        host_write: Option<ProvisionLockGuard>,
    ) {
        // A failed step and its headline describe one outcome. Publish them
        // together so the row never has to infer the step from the error text.
        let advice = match operation {
            ProvisioningOperation::Uninstall => {
                " Choose Uninstall in this host's menu to try again."
            }
            ProvisioningOperation::Add | ProvisioningOperation::Update
                if matches!(action, ProvisioningAction::AttachSupervisor)
                    && !attach_needs_rerun(&error) =>
            {
                ""
            }
            ProvisioningOperation::Add | ProvisioningOperation::Update => RERUN_ADVICE,
        };
        self.end_run(host, host_write, |memory| {
            if let Some(run) = memory.runs.get_mut(&host) {
                run.status = RunStatus::Failed;
                let detail = error.rendered_for_app();
                if let Some(step) = run.steps.get_mut(index) {
                    step.status = StepStatus::Failed;
                    step.message = Some(detail);
                    run.message = Some(format!("{} failed.{advice}", step.name));
                } else {
                    // Even an incomplete step list must leave a terminal result.
                    run.message = Some(detail);
                }
            }
            self.remember_automatic_failure(memory, host);
        })
        .await;
    }

    /// Dispatch one typed action. Attach is owned here because it joins the
    /// host registry/manager; every host-side action remains in the backend.
    async fn execute_action(
        &self,
        host: HostId,
        index: usize,
        plan: &ProvisioningPlan,
        action: &ProvisioningAction,
        prepared: Option<&PreparedPayload>,
    ) -> Result<ActionOutcome, BackendFailure> {
        match action {
            ProvisioningAction::UploadPayload { .. } => {
                // Keep the watch in the task that owns the step. Once
                // this returns, no report can overwrite its final result.
                let (tx, mut rx) = tokio::sync::watch::channel(None);
                let upload = super::installation::execute_install_action(
                    self.backend.as_ref(),
                    plan,
                    action,
                    prepared,
                    Some(tx),
                );
                tokio::pin!(upload);
                let mut last = None;
                loop {
                    tokio::select! {
                        // Consume a pending report before resuming the
                        // upload. Only that future produces new reports.
                        biased;
                        Ok(()) = rx.changed() => {
                            let Some((received, total)) = *rx.borrow_and_update() else {
                                continue;
                            };
                            let text = upload_amount(received, total);
                            // Every set_step wakes the fleet (R-3FF5Q), even
                            // when two reports round to the same amount.
                            if last.as_ref() != Some(&text) {
                                last = Some(text.clone());
                                self.set_step(host, index, StepStatus::Running, Some(text)).await;
                            }
                        }
                        result = &mut upload => return result,
                    }
                }
            }
            ProvisioningAction::EnsureDirectories { .. }
            | ProvisioningAction::InstallPayload { .. }
            | ProvisioningAction::WriteUnit { .. }
            | ProvisioningAction::DaemonReload
            | ProvisioningAction::EnableSupervisor { .. }
            | ProvisioningAction::EnableLinger { .. } => {
                super::installation::execute_install_action(
                    self.backend.as_ref(),
                    plan,
                    action,
                    prepared,
                    None,
                )
                .await
            }
            ProvisioningAction::WriteLaunchAgent {
                content,
                destination,
                temporary,
            } => {
                self.backend
                    .install_bytes(
                        &plan.target,
                        content.as_bytes(),
                        destination,
                        temporary,
                        0o644,
                    )
                    .await
            }
            ProvisioningAction::StartLaunchAgent {
                domain,
                label,
                plist,
                refresh,
            } => {
                self.backend
                    .launch_agent(&plan.target, domain, label, plist, *refresh)
                    .await
            }
            ProvisioningAction::RemoveLaunchAgent { destination } => {
                self.backend.remove_unit(&plan.target, destination).await
            }
            ProvisioningAction::StopLaunchAgent {
                domain,
                label,
                farhelm_program,
                state_dir,
            } => {
                self.backend
                    .stop_launch_agent(&plan.target, domain, label, farhelm_program, state_dir)
                    .await
            }
            ProvisioningAction::RestartSupervisor { unit } => {
                self.backend.restart(&plan.target, unit).await
            }
            ProvisioningAction::DisableSupervisor { unit } => {
                self.backend.disable(&plan.target, unit).await
            }
            ProvisioningAction::RemoveUnit { destination, .. } => {
                self.backend.remove_unit(&plan.target, destination).await
            }
            ProvisioningAction::StopSupervisor {
                unit,
                farhelm_program,
                state_dir,
            } => {
                self.backend
                    .stop(&plan.target, unit, farhelm_program, state_dir)
                    .await
            }
            ProvisioningAction::RemoveDirectory { path } => {
                self.backend.remove_directory(&plan.target, path).await
            }
            // The run holds the host's provisioning lock, so the row
            // removal must not take it again or abort this task; see
            // `delete_registered_host`. Its progress view goes with the
            // row, which is why the confirming client builds its success
            // notice from the plan it already holds.
            ProvisioningAction::ForgetHost => {
                // Never a Tensorlake host: uninstall refuses those before
                // planning, and the store would refuse to forget one anyway.
                self.delete_registered_host(host, RunTask::Detach, None)
                    .await
                    .map_err(|error| {
                        BackendFailure::new(
                            format!("removing the host from the host list: {error:#}"),
                            "",
                        )
                    })?;
                Ok(ActionOutcome::Completed)
            }
            ProvisioningAction::AttachSupervisor => {
                let attached = self.attach_supervisor(host, &plan.target).await;
                // Asked even when attaching failed: an old supervisor that
                // speaks an older protocol is refused there, with the advice
                // to update it, which is what the user just did.
                if plan.operation == ProvisioningOperation::Update
                    && let Some(failure) = self.old_build_answered(host, &plan.target)
                {
                    return Err(BackendFailure::new(failure, ""));
                }
                attached
            }
        }
    }

    /// Why an Update that reached a supervisor still failed: an older build
    /// than the one just installed is what answered (R-27MHZ). `None` when it
    /// may count as done.
    ///
    /// The attach step accepts any new connection, so without this an Update
    /// reported success while a supervisor started by hand, or by a desktop
    /// app there, kept the state directory from the updated service, and an
    /// automatic one could start again as soon as it finished. A failed one
    /// waits for a new connection (R-ZXJSR). The user has to stop the other
    /// supervisor, because Update doesn't (R-27MHZ). Only the helm's own
    /// release has a known version to compare with, and a connection that is
    /// already gone again says nothing about what answered. Neither does one
    /// that reached another Tailscale peer than `target`, whether it was
    /// accepted or refused: its supervisor is on a machine this run did not
    /// touch, and the attach step's refusal says so.
    fn old_build_answered(&self, host: HostId, target: &ProvisioningTarget) -> Option<String> {
        if !self.payloads.installs_own_release() {
            return None;
        }
        let status = self.manager.status(host)?;
        if !on_checked_peer(status.dialed_peer.as_deref(), target) {
            return None;
        }
        let (HostState::Connected { build_version, .. }
        | HostState::VersionSkew {
            peer_build: build_version,
            ..
        }) = status.state
        else {
            return None;
        };
        let installed = self.helm_build();
        crate::hosts::build_is_older(&build_version, &installed).then(|| {
            format!(
                "Farhelm {} was installed, but the supervisor answering on this host is still \
                 Farhelm {}. Another supervisor on this host (started by hand or by the Farhelm \
                 app) is still running. Stop it, then choose Re-run in this host's menu to try again.",
                peer_text(&installed),
                peer_text(&build_version),
            )
        })
    }

    /// Wait for a new usable connection after setup or a prepared clone's
    /// boot. The caller owns run progress and install-coordinate admission;
    /// attachment retains the same refusal ticket and fresh retry window.
    ///
    /// The sessions connection finds a Tailscale peer for itself, so a name
    /// that moved during the run can lead it to another machine than the one
    /// just installed. A first setup has no recorded identity that would catch
    /// that, so this compares the peers. The entry stays connected to the
    /// machine it reached (R-HG9BC).
    pub(super) async fn attach_supervisor(
        &self,
        host: HostId,
        target: &ProvisioningTarget,
    ) -> Result<ActionOutcome, BackendFailure> {
        self.wait_for_supervisor(host, target, AttachGoal::Connect)
            .await
    }

    /// Decide from the status that ended the wait. A later read can show an
    /// earlier ownership refusal even when this dial stopped at SSH sign-in.
    async fn wait_for_supervisor(
        &self,
        host: HostId,
        target: &ProvisioningTarget,
        goal: AttachGoal,
    ) -> Result<ActionOutcome, BackendFailure> {
        if let Some(outcome) = self.backend.injected_attach(target).await? {
            return Ok(outcome);
        }
        let previous = self.manager.status(host);
        let previous_incarnation = previous.as_ref().map(|status| status.incarnation);
        let interactive = self.setup_sign_in.is_some()
            && super::setup_sign_in::SetupSignIn::destination(target).is_some();
        // A fresh window, not a plain retry: this step runs seconds
        // after starting or restarting the supervisor's own unit, or
        // after a prepared clone booted with that unit enabled,
        // so the host is coming back by our own action — and a
        // single probe would race that start latency, then sit out
        // a full re-probe past this step's own deadline.
        //
        // The ticket separates the helm refusing the supervisor this
        // run just installed from a refusal the host already held
        // before this step, often the very protocol skew an update
        // is fixing: only a refusal from a dial numbered after the
        // ticket stops the wait (see
        // `ConnectionManager::retry_now_with_fresh_window`). `None`
        // (no such host) stops nothing early; the loop below then
        // reports the host as gone, as before.
        let attach_error = |error: anyhow::Error| {
            BackendFailure::own("requesting supervisor attach", error.to_string())
        };
        let (ticket, sign_in_ticket) = if interactive {
            (
                None,
                self.manager
                    .retry_for_provisioning(host, true)
                    .await
                    .map_err(attach_error)?,
            )
        } else {
            (
                self.manager
                    .retry_now_with_fresh_window(host)
                    .await
                    .map_err(attach_error)?,
                None,
            )
        };
        let started = tokio::time::Instant::now();
        loop {
            let status = self.manager.status(host).ok_or_else(|| {
                BackendFailure::new(
                    "stopped waiting for the supervisor because this host is no longer in \
                         your list of hosts",
                    "",
                )
            })?;
            if status.state.is_connected()
                && let Some(client) = &status.client
                && Some(status.incarnation) != previous_incarnation
            {
                if !on_checked_peer(client.tailscale_peer(), target) {
                    return Err(unchecked_sessions_peer());
                }
                return Ok(ActionOutcome::Completed);
            }
            // Check the receipt for refusal first. If the actor acknowledges a
            // frozen dial between reads, its SSH failure must take precedence.
            let refused = ticket.is_some_and(|ticket| status.refusal_attempt > ticket)
                || sign_in_ticket
                    .as_ref()
                    .is_some_and(|ticket| ticket.includes(status.refusal_attempt));
            let sign_in = sign_in_ticket
                .as_ref()
                .and_then(|ticket| ticket.sign_in(&status));
            if matches!(status.state, HostState::SignInNeeded)
                || sign_in == Some(PromptedSignIn::Failed)
            {
                let message = if matches!(status.state, HostState::OwnedElsewhere { .. }) {
                    "Sign-in needed. Choose Retry from this host's menu to sign in again."
                } else {
                    "Sign-in needed. Use Sign in to connect to the supervisor."
                };
                return Err(BackendFailure::new(message, ""));
            }
            if refused {
                if matches!(goal, AttachGoal::CheckPeer)
                    && matches!(
                        status.state,
                        HostState::VersionSkew { .. }
                            | HostState::IdentityMismatch { .. }
                            | HostState::IdentityUnverified { .. }
                            | HostState::Duplicate { .. }
                            | HostState::OwnedElsewhere { .. }
                    )
                    && on_checked_peer(status.dialed_peer.as_deref(), target)
                {
                    return Ok(ActionOutcome::Completed);
                }
                // Only the fresh final dial can tell Adopt where this run's
                // advice belongs. A preliminary check or a different peer
                // could name a machine the run never worked on.
                if matches!(goal, AttachGoal::Connect)
                    && on_checked_peer(status.dialed_peer.as_deref(), target)
                    && let HostState::IdentityMismatch { reported, .. }
                    | HostState::Duplicate {
                        identity: reported, ..
                    }
                    | HostState::OwnedElsewhere {
                        host_identity: reported,
                        ..
                    } = &status.state
                {
                    let mut memory = self.memory.lock().await;
                    if let Some(run_id) = memory.runs.get(&host).and_then(|run| run.run_id.clone())
                    {
                        memory.refused_attach.insert(
                            host,
                            RefusedAttach {
                                run_id,
                                identity: reported.clone(),
                            },
                        );
                    }
                }
                let listed = self.listed_twice(host, &status.state);
                let listed = listed.await.map_err(|error| {
                    BackendFailure::new(format!("Couldn't read your list of hosts: {error:#}"), "")
                })?;
                if let Some(failure) = attach_refusal(&status.state, listed.as_ref()) {
                    // Its advice is about the machine that refused, which need not be the one this run worked on.
                    return Err(if on_checked_peer(status.dialed_peer.as_deref(), target) {
                        failure
                    } else {
                        unchecked_sessions_peer()
                    });
                }
            }
            // R-SWJ9D. Use the actor's clock even when a whole notice fell between
            // polls. Seeing the same completion on another retry buys no more time.
            let since = match sign_in {
                Some(PromptedSignIn::Authenticating) => None,
                Some(PromptedSignIn::Finished(at)) => Some(at),
                _ => Some(started),
            };
            if since.is_some_and(|at| at.elapsed() >= ATTACH_TIMEOUT) {
                return Err(BackendFailure::attach_timeout());
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Retain `view` as its host's run without publishing it, the way admission stores a run before its feed bump;
    /// lets the UI channel's tests start from a run without driving a whole provisioning plan.
    #[cfg(test)]
    pub(crate) async fn insert_run_for_test(&self, view: ProvisioningView) {
        self.memory.lock().await.runs.insert(view.host_id, view);
    }

    /// Wait up to `within` for run `run_id` of `host` to end, as the host-progress listing ([`Self::runs`]) shows
    /// it, and return it; `None` when it has not ended by then. Woken by the fleet feed, which every run transition
    /// bumps, rather than by polling. Matching the run id keeps an earlier run of the host from passing for it.
    #[cfg(test)]
    pub(crate) async fn wait_for_run_end(
        &self,
        host: HostId,
        run_id: &str,
        within: std::time::Duration,
    ) -> Option<ProvisioningView> {
        let mut feed = self.manager.events().subscribe();
        tokio::time::timeout(within, async {
            loop {
                // Marked seen before the read, so a bump after it wakes the wait.
                feed.mark_unchanged();
                let ended = self.runs().await.runs.into_iter().find(|run| {
                    run.host_id == host
                        && run.run_id.as_deref() == Some(run_id)
                        && run.status != RunStatus::Running
                });
                if let Some(run) = ended {
                    return run;
                }
                feed.changed()
                    .await
                    .expect("the fleet feed lives as long as its manager");
            }
        })
        .await
        .ok()
    }

    /// [`Self::set_step`], for tests outside this module: the real progress transition, with its feed bump.
    #[cfg(test)]
    pub(crate) async fn set_step_for_test(
        &self,
        host: HostId,
        index: usize,
        status: StepStatus,
        message: Option<String>,
    ) {
        self.set_step(host, index, status, message).await;
    }

    /// Publish one progress transition through the fleet's no-data feed.
    async fn set_step(
        &self,
        host: HostId,
        index: usize,
        status: StepStatus,
        message: Option<String>,
    ) {
        let mut memory = self.memory.lock().await;
        if let Some(step) = memory
            .runs
            .get_mut(&host)
            .and_then(|run| run.steps.get_mut(index))
        {
            step.status = status;
            step.message = message;
        }
        drop(memory);
        self.manager.events().bump();
    }

    /// Read the retained run, returning an explicit idle view for a valid
    /// host that has never been provisioned by this helm process.
    pub async fn view(&self, host: HostId) -> anyhow::Result<ProvisioningView> {
        let _slot = self
            .progress_read_slots
            .acquire()
            .await
            .expect("the provisioning progress semaphore is never closed");
        self.host_row(host).await?;
        Ok(self
            .memory
            .lock()
            .await
            .runs
            .get(&host)
            .cloned()
            .unwrap_or_else(|| ProvisioningView::idle(host)))
    }

    /// Hosts with Add work still in flight, including a new environment's
    /// first session launch. A container can exist before that launch adds
    /// a cached session, so absence from the cache alone cannot mark it as
    /// leftover. Failed runs and launches interrupted by a helm restart
    /// leave no running Add here.
    pub(crate) async fn hosts_adding(&self) -> HashSet<HostId> {
        self.memory
            .lock()
            .await
            .runs
            .values()
            .filter(|run| {
                run.operation == Some(ProvisioningOperation::Add)
                    && run.status == RunStatus::Running
            })
            .map(|run| run.host_id)
            .collect()
    }

    /// Every run this helm process retains, ordered by host id: the UI channel's host-progress collection.
    ///
    /// Reads only the in-memory runs, so it never waits on a host; every change to them bumps the fleet feed, which
    /// is what makes a connected GUI re-read this. A host with no retained run is left out rather than listed idle.
    /// The runs of failed session launches whose environment is gone are listed too
    /// ([`ProvisioningMemory::ended_launches`]), under the removed host's id, since they carry those launches'
    /// outcomes; while a launch's cleanup is still running, its host's own run is the one listed.
    ///
    /// Unlike [`Self::view`] it takes no progress-read slot. Those bound the per-host reads a feed bump can start all
    /// at once, each with a store read; this is one memory read per connected channel per bump.
    pub(crate) async fn runs(&self) -> ProvisioningRuns {
        let memory = self.memory.lock().await;
        let ended = memory
            .ended_launches
            .iter()
            .filter(|run| !memory.runs.contains_key(&run.host_id));
        let mut runs: Vec<ProvisioningView> = memory.runs.values().chain(ended).cloned().collect();
        runs.sort_by_key(|run| run.host_id);
        ProvisioningRuns { runs }
    }

    /// Planning can open a shared SSH connection before it returns. Keep a
    /// registered plan on the same side of a route edit as its network work.
    async fn lock_ssh_plan(
        &self,
        row: Option<&HostRow>,
    ) -> anyhow::Result<Option<tokio::sync::OwnedRwLockReadGuard<()>>> {
        let Some(row) = row.filter(|row| row.kind == HostKind::Ssh) else {
            return Ok(None);
        };
        let guard = self.manager.ssh_route_lock(row.id).read_owned().await;
        let current = self.host_row(row.id).await?;
        if row.entry_uuid != current.entry_uuid || DialedAs::of(row) != DialedAs::of(&current) {
            return Err(ProvisioningRequestError::SshRouteChanged.into());
        }
        Ok(Some(guard))
    }

    pub(super) async fn host_row(&self, host: HostId) -> anyhow::Result<HostRow> {
        self.store
            .list_hosts()
            .await?
            .into_iter()
            .find(|row| row.id == host)
            .ok_or_else(|| anyhow::Error::new(HostStoreError::HostNotFound(host)))
    }

    /// Resolve execution access afresh for each probe. Installation coordinates
    /// stay those of the admitted host, while its route comes from the store.
    async fn probe_target_for_row(&self, row: &HostRow) -> anyhow::Result<ProbeTarget> {
        Ok(
            match crate::access::resolve_host_access(&self.store, row.id, &self.delivery.places())
                .await?
            {
                crate::access::HostAccess::Local => ProbeTarget {
                    transport: ProvisioningTarget::Local,
                    probe_farhelm: self.local_farhelm.clone(),
                    probe_state_dir: Some(self.layout.local_state_dir.clone()),
                },
                crate::access::HostAccess::Remote(route) => ProbeTarget {
                    transport: ProvisioningTarget::remote(route),
                    probe_farhelm: PathBuf::from(
                        row.remote_farhelm.as_deref().unwrap_or("farhelm"),
                    ),
                    probe_state_dir: row.remote_state_dir.as_deref().map(PathBuf::from),
                },
            },
        )
    }
}

/// Whether a sessions connection that reached `reached` is on the Tailscale peer that `target` is pinned to. A target
/// without a pin names no peer to compare with, so any connection fits it.
fn on_checked_peer(
    reached: Option<&crate::ssh::tailscale::TailscaleSshAccess>,
    target: &ProvisioningTarget,
) -> bool {
    match target.prepared_access() {
        Some(crate::ssh::SshAccess::Tailscale(peer)) => {
            reached.is_some_and(|reached| reached.same_peer(peer))
        }
        _ => true,
    }
}

/// Discovery can finish either a fresh confirmation or a retained failure.
/// Preserve warnings and completed work, but retire any obsolete diagnosis
/// with the step that no longer needs to run.
fn record_discovery(run: &mut ProvisioningView, message: String) {
    run.status = RunStatus::Completed;
    run.message = Some(message);
    for step in &mut run.steps {
        if !matches!(step.status, StepStatus::Completed | StepStatus::Degraded) {
            step.status = StepStatus::Skipped;
            step.message = None;
        }
    }
}

/// The desktop app starts its own supervisor. Even when ownership
/// changes during confirmation, point to the app for the requested action.
pub(super) fn mac_app_refusal(operation: ProvisioningOperation) -> String {
    match operation {
        ProvisioningOperation::Add => "The Farhelm desktop app is installed on that Mac but isn't running. Open Farhelm on that Mac, then try again.".into(),
        ProvisioningOperation::Update => "Farhelm can't update that Mac remotely because the Farhelm desktop app is installed. Open Farhelm on that Mac to start or update it.".into(),
        ProvisioningOperation::Uninstall => format!("Farhelm can't uninstall from that Mac remotely because the Farhelm desktop app is installed. Uninstall Farhelm on that Mac. {REMOVE_INSTEAD}"),
    }
}

/// A sign-in question must reach the client intact. Startup errors also
/// travel separately because the app and the logs get different excerpts.
fn disconnected_error(error: anyhow::Error) -> anyhow::Error {
    if error.is::<super::setup_sign_in::Pending>()
        || error
            .downcast_ref::<BackendFailure>()
            .is_some_and(BackendFailure::is_startup_failure)
    {
        return error;
    }
    let reason = error
        .downcast_ref::<BackendFailure>()
        .map_or_else(|| format!("{error:#}"), BackendFailure::rendered_for_app);
    ProvisioningRequestError::Refused(format!("{reason}\n{REMOVE_INSTEAD}")).into()
}

const RERUN_ADVICE: &str = " Choose Re-run in this host's menu to try again.";

/// Only these attach errors lack their own remedy. Check the timeout flag
/// and Farhelm's own context. Callers without Re-run share the same wait.
fn attach_needs_rerun(error: &BackendFailure) -> bool {
    error.is_timeout()
        || error.context == "requesting supervisor attach"
        || error
            .context
            .starts_with("Couldn't read your list of hosts: ")
}

/// When the registry read fails, Update's refusal check and the Attach
/// refusal text must offer Retry alone. Check the Re-run decision too,
/// since it can add conflicting advice after the refusal is rendered.
#[cfg(test)]
#[farhelm_testtrace::test]
async fn unreadable_duplicate_holder_only_advises_retry() {
    use crate::rest_harness::{FleetBuilder, HostScript};

    let (builder, host) = FleetBuilder::new()
        .await
        .ssh(
            "duplicate.example",
            HostScript {
                identity: Some("shared".into()),
                ..HostScript::default()
            },
        )
        .await;
    let local = builder
        .store()
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.kind.is_reserved_local())
        .unwrap();
    builder
        .store()
        .record_first_contact(local.id, &DialedAs::of(&local), "shared")
        .await
        .unwrap();
    let harness = builder.start().await;
    let state = harness
        .await_state(
            host,
            |state| matches!(state, HostState::Duplicate { twin, .. } if *twin == local.id),
        )
        .await;
    let service = &harness.state.provisioning;

    // Fail the read for the refusal itself. Planning's earlier lookup of
    // the host to update needs a readable registry to get this far.
    harness
        .store
        .connection_for_test()
        .lock()
        .execute(
            "UPDATE hosts SET alias = CAST(X'FF' AS TEXT) WHERE id = ?1",
            [local.id],
        )
        .unwrap();
    assert!(harness.store.list_hosts().await.is_err());
    const REASON: &str = "the reported Farhelm ID (\"shared\") matched another entry, but Farhelm couldn't \
        confirm which entry still has it. Choose Retry from this host's menu in Hosts";
    assert_eq!(
        service.untrusted_update_refusal(host).await.unwrap(),
        Some(format!("Farhelm can't update this host because {REASON}."))
    );
    let listed = service.listed_twice(host, &state).await.unwrap();
    let failure = attach_refusal(&state, listed.as_ref()).unwrap();
    assert_eq!(
        failure.rendered_for_app(),
        format!("the helm refused the supervisor this run installed: {REASON}.")
    );
    assert!(!attach_needs_rerun(&failure));
}

/// Why a setup or Update fails although its own steps went through: the supervisor that answered, or refused, the
/// sessions connection is on another Tailscale peer than the one those steps used (R-HG9BC).
fn unchecked_sessions_peer() -> BackendFailure {
    BackendFailure::new(
        "The connection for sessions doesn't match the Tailscale address, SSH keys, and network path checked for this \
         run, so it may have reached another machine. Check this host's destination in Host settings, then choose \
         Retry to reconnect.",
        "",
    )
}

/// Why confirmed work on a Tailscale host stopped before it changed anything: its name, keys or route now lead
/// elsewhere than when the plan was made. What differs may be only the network path, so a setup or Update says that it
/// *may* be another machine.
fn changed_peer(operation: ProvisioningOperation) -> String {
    let again = match operation {
        ProvisioningOperation::Uninstall => {
            return "The Tailscale peer changed after the uninstall plan was made. Choose Uninstall again to see a \
                    new plan."
                .into();
        }
        ProvisioningOperation::Add => "Choose Re-run to run setup again.",
        ProvisioningOperation::Update => "Choose Update to try again.",
    };
    format!(
        "Tailscale's address, SSH keys, or network path for this host changed after Farhelm checked it, so it may be \
         another machine. {again}"
    )
}

/// Refuse UNINSTALL while the host has any session that has not ended or
/// any live terminal tab, naming them.
///
/// Reads a fresh list through the host's connection, never the helm's
/// cached snapshot: the question is what is running now. A session whose
/// status is unknown counts as running (`agent_known_ended`, not
/// `is_live`), since "could not tell" is not evidence it stopped, and so
/// does a directly integrated agent's Error until the listing shows its
/// agent ended (`agent_ended`); a list the supervisor cut at its cap
/// refuses too, because the sessions it left out are unchecked. Nothing is
/// stopped or killed here or later: the user stops them, as R-3A4GF asks of
/// `farhelm uninstall` too.
///
/// A Stop clears such an Error like any other session once the supervisor
/// lists its agent ended (R-CF6Z6), while the Error and its cause stay on
/// the row (R-K8PV2). A direct agent whose host the supervisor cannot read,
/// or has stopped using for good, is not listed ended, so a Stop leaves the
/// session counted; for a host stopped for good, Stop's refusal names the
/// way out, if there is one.
///
/// A provisional Unknown can also belong to a session the user sees as
/// exited, since the session list keeps the last definite status
/// (R-PR742). Telling them to stop it would help
/// nobody, so the refusal then says what Farhelm is waiting for, and what
/// ends the wait if the agent's host never answers (R-0GZCQ).
async fn require_no_running_sessions(
    client: &crate::client::SupervisorClient,
    target: &ProvisioningTarget,
) -> anyhow::Result<()> {
    let refused = |message: String| anyhow::Error::new(ProvisioningRequestError::Refused(message));
    // The live client's route was selected when its connection opened. Even two identityless
    // supervisors can answer the same destination over time. Only the pinned peer can clear removal.
    if !on_checked_peer(client.tailscale_peer(), target) {
        return Err(refused(
            "The sessions connection reaches a different Tailscale peer. Reconnect the host, then choose Uninstall again."
                .into(),
        ));
    }
    let listing = client.list_sessions().await.map_err(|error| {
        refused(format!(
            "uninstall could not read this host's session list ({error:#}), so it cannot check \
             that none are running; get the host connected first"
        ))
    })?;
    if listing.truncated {
        return Err(refused(
            "uninstall is refused: this host holds more sessions than one list can carry, so \
             Farhelm cannot check that none are running; delete sessions you no longer need first"
                .to_string(),
        ));
    }
    let running: Vec<&farhelm_proto::SessionInfo> = listing
        .sessions
        .iter()
        .filter(|session| !session.agent_known_ended() || !session.tabs.is_empty())
        .collect();
    if running.is_empty() {
        return Ok(());
    }
    let mut named = running
        .iter()
        .take(UNINSTALL_REFUSAL_NAMED_SESSIONS)
        .map(|session| peer_text(&session.title))
        .collect::<Vec<_>>()
        .join(", ");
    if running.len() > UNINSTALL_REFUSAL_NAMED_SESSIONS {
        named.push_str(&format!(
            " and {} more",
            running.len() - UNINSTALL_REFUSAL_NAMED_SESSIONS
        ));
    }
    let advice = if running
        .iter()
        .any(|session| session.has_provisional_unknown_status())
    {
        "Farhelm hasn't finished checking whether every agent on this host has ended, even if a \
         session shows as exited. Stop any session that hasn't ended and close all terminal tabs, \
         wait a moment, then choose uninstall again. If this keeps happening, reboot this \
         host first."
    } else {
        "Stop those sessions and close their tabs, then choose uninstall again"
    };
    Err(refused(format!(
        "uninstall is refused while sessions on this host have not ended or still have terminal \
         tabs open: {named}. {advice}"
    )))
}

/// Refuse, in its provider's words, an environment host whose own setup has not
/// recorded where Farhelm is installed on it. An ordinary host always passes.
///
/// Only the provider's setup run may write those coordinates first. It checks
/// that the machine's image did not bring supervisor state from somewhere
/// else, and the coordinates are what lets the helm dial the host. The generic
/// probe and update can both discover an install and record it, so both ask
/// here before they contact anything (R-HTK3H). A container's stored
/// destination could not be reached anyway (R-EH3SH), and asking here gives the
/// refusal that says its setup is unfinished.
fn require_environment_installed(row: &HostRow) -> anyhow::Result<()> {
    if row.kind.environment_provider().is_none()
        || (row.remote_farhelm.is_some() && row.remote_state_dir.is_some())
    {
        return Ok(());
    }
    let binding = row
        .environment_binding()
        .context("an environment host has no provider binding")?;
    Err(anyhow::Error::new(ProvisioningRequestError::Refused(
        binding.handle.initial_setup_refusal().into(),
    )))
}

fn registration_for_row(row: &HostRow) -> anyhow::Result<ProbeRegistration> {
    match row.kind {
        HostKind::Local => Ok(ProbeRegistration::Local),
        HostKind::Podman => Ok(ProbeRegistration::ExistingEnvironment {
            guard: crate::store::PodmanInstallGuard::of(row)?,
        }),
        // A sandbox's row is converged by its destination like any ssh
        // row's; registration never changes its kind or its binding.
        HostKind::Ssh | HostKind::Tensorlake => Ok(ProbeRegistration::Ssh {
            destination: row
                .destination
                .clone()
                .context("an ssh host row has no destination")?,
            tailscale: row.tailscale,
            remote_farhelm: row.remote_farhelm.clone(),
            remote_state_dir: row.remote_state_dir.clone(),
            existing_host: Some((row.id, row.entry_uuid.clone())),
            new_entry: None,
        }),
    }
}
