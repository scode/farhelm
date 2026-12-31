//! Interactive preflight on the setup master, before any batch provisioning command.
//!
//! Planning may have to answer its request before SSH can finish asking questions. The pending reply
//! carries the id of the attempt that owns the question. Manual and automatic planning can join a registered
//! host's check. The automatic listener holds its outcome independently of the bounded desktop completion history.
//! An accepted run already owns its task and awaits the same SSH relay directly.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use axum::Json;
use axum::extract::{Path as ApiPath, State};
use axum::http::StatusCode;
use farhelm_proto::ui_channel::{SshSignInCompletion, SshSignInOutcome};
use tokio::sync::{oneshot, watch};
use tokio::time::Instant;

use super::backend::BackendFailure;
use super::http::{ProvisioningView, RunStatus};
use super::plan::{ProvisioningOperation, ProvisioningTarget};
use super::service::{ProvisioningMemory, ProvisioningService};
use crate::AppState;
use crate::access::RemoteRoute;
use crate::diagnostic::{CommandFailure, display_line};
use crate::ssh::{SharedConnection, SshAccessKind};
use crate::ssh_sign_in::{
    Attempt, BeforeQuestion, SignIn, SignInAccess, SignInCancelled, SignInNeeded,
};
use crate::store::{HostId, HostRow};

const CONNECT: Duration = Duration::from_secs(15);
const RETAIN: Duration = Duration::from_secs(180);
const MAX_COMPLETIONS: usize = 128;

/// This job has passed planning's local checks but has not launched anything. Activate it only from the response
/// that actually reaches the caller, since the existing reply bound can leave a late planning task to finish.
#[derive(Clone, Debug, thiserror::Error)]
#[error("SSH setup sign-in is pending")]
pub(super) struct Pending {
    pub(super) attempt: Attempt,
    route: SetupRoute,
    /// A check observed by prepare may settle before the caller accepts the pending result.
    existing: Option<SetupOutcome>,
    /// Give this explicit host action priority if its reply joins a new check.
    prefers_manual: bool,
}

/// The exact registered entry and SSH settings that may share a setup sign-in. Drafts are always independent.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SetupRoute {
    destination: String,
    access: SshAccessKind,
    entry: Option<SetupEntry>,
}

/// The registry entry a setup sign-in is for, as it stood when the check began.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SetupEntry {
    host: HostId,
    uuid: String,
    /// The entry's own address, which the row must still hold when the check starts. It differs from the route's
    /// destination only while an address the user typed is being checked. Comparing both keeps a check of a typed
    /// address and one of the stored address apart, so neither can stand in for the other (R-B4PFN).
    stored: Option<String>,
}

impl SetupRoute {
    /// Whether this signs in to an address typed for a registered host and not saved. Such a check belongs to the
    /// field it was typed in as well as to its host: closing or editing that field ends it, as closing Add ends a
    /// draft's.
    fn is_unsaved_address(&self) -> bool {
        self.entry
            .as_ref()
            .is_some_and(|entry| entry.stored.as_deref() != Some(self.destination.as_str()))
    }

    /// A fresh attempt for this route, whose questions go where the user asked for it.
    fn attempt(&self) -> Attempt {
        match &self.entry {
            Some(entry) if self.is_unsaved_address() => {
                Attempt::for_new_address(entry.host, &self.destination)
            }
            Some(entry) => Attempt::for_host(entry.host, SharedConnection::Provisioning),
            None => Attempt::for_draft(),
        }
    }
}

/// Releasing an automatic check preserves the retry opportunity. The user's Cancel consumes it,
/// even when a manual caller shares the check and gets a quiet cancellation.
/// The listener logs failures, so it gets only the public explanation. SSH can echo an answer
/// in the GUI completion's reason (R-9AFPY).
#[derive(Clone, Debug)]
pub(super) enum SetupSettlement {
    Ready,
    Failed(String),
    /// The UI receives Ready, but the listener must give up this continuation.
    ReadyForManualAction,
    Released,
}

/// The planning caller determines whether an existing automatic check must reserve its Ready answer.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SignInIntent {
    /// Setup's discovery probe. It joins or starts a check like any caller but never reserves the answer.
    Discovery,
    /// Planning for an automatic update. Its interest is what an explicit action's reservation fences.
    AutomaticUpdate,
    /// An explicit Update or Uninstall. Finding a pending automatic check, it reserves first use of a Ready answer.
    ManualHostAction,
}

type SetupOutcome = watch::Receiver<Option<SetupSettlement>>;

struct Completion {
    view: SshSignInCompletion,
    at: Instant,
}

/// An automatic check without a manual caller has no dialog waiting
/// for its completion. Its failure belongs in Update progress (R-6WP69).
struct AutomaticProgress {
    incarnation: u64,
    /// Busy alone misses a newer operation that already finished.
    previous_run: Option<String>,
}

impl AutomaticProgress {
    /// Publish only a view. No plan or run was admitted, and the listener
    /// still owns retry policy (R-ZXJSR). The caller holds provisioning
    /// memory from this check through publication.
    fn publish_failure(
        self,
        service: &ProvisioningService,
        memory: &mut ProvisioningMemory,
        check: &ActiveAttempt,
        reason: &str,
    ) {
        let Some(SetupEntry { host, uuid, .. }) = &check.route.entry else {
            return;
        };
        if memory.busy.contains(host)
            || memory.runs.get(host).and_then(|run| run.run_id.as_ref())
                != self.previous_run.as_ref()
            || !service.automatic_connection_matches(*host, uuid, self.incarnation)
        {
            return;
        }
        memory.runs.insert(
            *host,
            ProvisioningView {
                host_id: *host,
                run_id: Some(check.attempt.id.clone()),
                operation: Some(ProvisioningOperation::Update),
                status: RunStatus::Failed,
                steps: Vec::new(),
                message: Some(reason.to_owned()),
                outcome_unknown: false,
                duplicate_identity: None,
            },
        );
    }
}

/// A detached preflight can need cancellation before its first SSH question exists.
struct ActiveAttempt {
    attempt: Attempt,
    route: SetupRoute,
    cancel: oneshot::Sender<()>,
    outcome: watch::Sender<Option<SetupSettlement>>,
    /// Publishing the pending reply gives it manual ownership and keeps the question alive on opt-out.
    manual: bool,
    /// An automatic update has joined this check. Only a check that is both automatic and preferred by a manual
    /// action starts the manual handoff when it settles Ready.
    automatic: bool,
    /// Planning can reserve Ready before publication without keeping an unowned child alive.
    prefers_manual: bool,
}

impl ActiveAttempt {
    /// Keep both attachments until settlement. Discovery has no priority to reserve.
    fn attach(&mut self, manual: bool, prefers_manual: bool) {
        self.manual |= manual;
        self.automatic |= !manual;
        self.prefers_manual |= manual && prefers_manual;
    }

    /// Reuse both the question id and the result even if settlement overtakes the caller's reply.
    fn pending(&self, prefers_manual: bool) -> Pending {
        Pending {
            attempt: self.attempt.clone(),
            route: self.route.clone(),
            existing: Some(self.outcome.subscribe()),
            prefers_manual,
        }
    }

    /// Host removal can cancel every registered route check. An Add draft has no host to remove.
    fn host(&self) -> Option<HostId> {
        self.route.entry.as_ref().map(|entry| entry.host)
    }

    /// Publish the policy cancellation while this check is still covered by the active lock.
    /// A manual caller that prepared earlier can then distinguish it from an ordinary settlement.
    fn release(self) {
        self.outcome.send_replace(Some(SetupSettlement::Released));
        let _ = self.cancel.send(());
    }
}

/// An automatic listener's interest in a detached sign-in. Dropping it ends an auto-only check, including
/// before its first question. A delivered manual request can keep the check alive on its own.
pub(super) struct AutomaticSignIn {
    attempt: String,
    outcome: SetupOutcome,
    setup: Weak<SetupSignIn>,
}

impl AutomaticSignIn {
    /// A fleet revision follows settlement. The watch keeps the result even when many other checks finish.
    pub(super) fn outcome(&self) -> Option<SetupSettlement> {
        let closed = self.outcome.has_changed().is_err();
        self.outcome.borrow().clone().or_else(|| {
            closed.then(|| {
                SetupSettlement::Failed("The SSH sign-in check ended without a result".into())
            })
        })
    }

    /// Await the same result as the listener without borrowing or owning its check.
    /// A successful authentication dispatches this continuation only when no explicit host action took priority.
    pub(super) fn wait_ready(&self) -> impl Future<Output = bool> + Send + 'static {
        let mut outcome = self.outcome.clone();
        async move {
            outcome
                .wait_for(Option::is_some)
                .await
                .is_ok_and(|settled| matches!(&*settled, Some(SetupSettlement::Ready)))
        }
    }

    /// Release the automatic update's interest in this check, and report whether the check is still alive.
    ///
    /// Not a pure predicate: it cancels the automatic side first. While this host is ineligible, an owned manual check
    /// can still fail and consume the automatic attempt. Decide whether to release it under the same lock that attaches
    /// the owner.
    pub(super) fn retain_while_ineligible(&self) -> bool {
        if let Some(setup) = self.setup.upgrade() {
            setup.cancel_automatic(&self.attempt);
        }
        !matches!(&*self.outcome.borrow(), Some(SetupSettlement::Released))
    }
}

impl Drop for AutomaticSignIn {
    fn drop(&mut self) {
        if let Some(setup) = self.setup.upgrade() {
            setup.cancel_automatic(&self.attempt);
        }
    }
}

pub(super) struct SetupSignIn {
    relay: Arc<SignIn>,
    program: PathBuf,
    connect_timeout: Duration,
    completed: Mutex<VecDeque<Completion>>,
    /// Cancel by attempt or by removed host. The same lock also arbitrates concurrent starts for a route.
    ///
    /// Lock order: the provisioning service's `memory` lock comes before this one. The completion task takes `memory`
    /// first because an automatic scan can drop its interest, and so take this lock, while holding `memory`; a path
    /// that took `memory` while holding this lock would deadlock against it.
    active: Mutex<HashMap<String, ActiveAttempt>>,
}

impl SetupSignIn {
    pub(super) fn new(relay: Arc<SignIn>, program: PathBuf) -> Self {
        Self {
            relay,
            program,
            connect_timeout: CONNECT,
            completed: Mutex::default(),
            active: Mutex::default(),
        }
    }

    /// Keep the real child deadline in the test while replacing the production time budget.
    #[cfg(test)]
    pub(super) fn with_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// Setup sign-in uses the same SSH access policy as the first batch command, including its master.
    pub(super) fn destination(transport: &ProvisioningTarget) -> Option<(&str, SshAccessKind)> {
        match transport.route() {
            Some(RemoteRoute::Ssh {
                destination,
                access,
            }) => access.asks_user().then_some((destination, *access)),
            Some(RemoteRoute::PodmanExec { .. }) | None => None,
        }
    }

    /// Return pending when the setup master needs a new connection. The caller can finish its normal planning
    /// on a successful reissue, rechecking all admission and confirmation facts then.
    pub(super) async fn prepare(
        &self,
        transport: &ProvisioningTarget,
        host: Option<&HostRow>,
        intent: SignInIntent,
    ) -> anyhow::Result<()> {
        let Some((destination, access)) = Self::destination(transport) else {
            return Ok(());
        };
        let route = SetupRoute {
            destination: destination.to_owned(),
            access,
            entry: host.map(|row| SetupEntry {
                host: row.id,
                uuid: row.entry_uuid.clone(),
                stored: Some(destination.to_owned()),
            }),
        };
        let access = transport
            .prepared_access()
            .map_or(SignInAccess::Resolve(access), SignInAccess::Prepared);
        self.prepare_route(route, access, intent, Instant::now() + self.connect_timeout)
            .await
    }

    /// [`Self::prepare`] for an address typed for the registered `host` and not saved, checked with the host's own
    /// Tailscale setting. The attempt stays apart from any check of the stored address, dies with the host's entry,
    /// and can be cancelled by its id the way an Add draft's can.
    ///
    /// The caller answers a command, so its `deadline` caps the local preparation. The user's answer is not part of
    /// it: that comes after the pending reply.
    pub(super) async fn prepare_new_address(
        &self,
        host: &HostRow,
        destination: &str,
        deadline: Instant,
    ) -> anyhow::Result<()> {
        let Some(access) = host.ssh_access().filter(|access| access.asks_user()) else {
            return Ok(());
        };
        let route = SetupRoute {
            destination: destination.to_owned(),
            access,
            entry: Some(SetupEntry {
                host: host.id,
                uuid: host.entry_uuid.clone(),
                stored: host.destination.clone(),
            }),
        };
        self.prepare_route(
            route,
            SignInAccess::Resolve(access),
            SignInIntent::Discovery,
            deadline.min(Instant::now() + self.connect_timeout),
        )
        .await
    }

    /// Join the route's running check, find its setup connection already signed in, or hand back a check to start.
    async fn prepare_route(
        &self,
        route: SetupRoute,
        access: SignInAccess<'_>,
        intent: SignInIntent,
        deadline: Instant,
    ) -> anyhow::Result<()> {
        let prefers_manual = intent == SignInIntent::ManualHostAction;
        if route.entry.is_some()
            && let Some(active) = self
                .active
                .lock()
                .expect("SSH setup active mutex")
                .values_mut()
                .find(|active| active.route == route)
        {
            // Ready can arrive before the command finalizes its 202. Reserve the handoff
            // while finding the live check. Finalizing the reply still owns its lifetime.
            active.prefers_manual |= prefers_manual;
            active.automatic |= intent == SignInIntent::AutomaticUpdate;
            return Err(active.pending(prefers_manual).into());
        }
        if self
            .relay
            .setup_ready(&self.program, &route.destination, access, deadline)
            .await?
        {
            return Ok(());
        }
        Err(Pending {
            attempt: route.attempt(),
            route,
            existing: None,
            prefers_manual,
        }
        .into())
    }

    /// Activate the check once the pending HTTP reply wins its deadline. A racing winner's id is also the
    /// desktop's focus correlation, so give the caller the id of the running check.
    pub(super) fn start_manual(
        self: &Arc<Self>,
        pending: Pending,
        service: &Arc<ProvisioningService>,
    ) -> String {
        self.start(pending, service, None).0
    }

    /// Activate an eligible automatic check. Its lifetime belongs to the scan's pending state.
    pub(super) fn start_automatic(
        self: &Arc<Self>,
        pending: Pending,
        service: &Arc<ProvisioningService>,
        incarnation: u64,
        memory: &ProvisioningMemory,
    ) -> AutomaticSignIn {
        let previous_run = pending
            .route
            .entry
            .as_ref()
            .and_then(|entry| memory.runs.get(&entry.host))
            .and_then(|view| view.run_id.clone());
        let (attempt, outcome) = self.start(
            pending,
            service,
            Some(AutomaticProgress {
                incarnation,
                previous_run,
            }),
        );
        AutomaticSignIn {
            attempt,
            outcome,
            setup: Arc::downgrade(self),
        }
    }

    /// Decide who owns the prompt atomically across callers that both passed prepare before either one started.
    /// Publish cancellation before the task reads the row, so Remove can cancel it or make that lookup fail.
    fn start(
        self: &Arc<Self>,
        pending: Pending,
        service: &Arc<ProvisioningService>,
        automatic: Option<AutomaticProgress>,
    ) -> (String, SetupOutcome) {
        let manual = automatic.is_none();
        let Pending {
            mut attempt,
            route,
            existing,
            prefers_manual,
        } = pending;
        let mut active = self.active.lock().expect("SSH setup active mutex");
        if let Some(outcome) = existing {
            if let Some(joined) = active.get_mut(&attempt.id) {
                joined.attach(manual, prefers_manual);
            }
            if !matches!(*outcome.borrow(), Some(SetupSettlement::Released)) {
                return (attempt.id, outcome);
            }
            if route.entry.is_some() {
                attempt = route.attempt();
            }
        }
        if route.entry.is_some()
            && let Some(joined) = active.values_mut().find(|active| active.route == route)
        {
            joined.attach(manual, prefers_manual);
            return (joined.attempt.id.clone(), joined.outcome.subscribe());
        }

        let setup = Arc::clone(self);
        let service = Arc::clone(service);
        let (send, cancel) = oneshot::channel();
        let (settled, outcome) = watch::channel(None);
        let id = attempt.id.clone();
        active.insert(
            id.clone(),
            ActiveAttempt {
                attempt: attempt.clone(),
                route: route.clone(),
                cancel: send,
                outcome: settled.clone(),
                manual,
                automatic: !manual,
                prefers_manual: manual && prefers_manual,
            },
        );
        drop(active);
        tokio::spawn(async move {
            let wait = async {
                // The route guard keeps a Tailscale mode edit from overtaking this SSH process.
                let _guard = if let Some(entry) = &route.entry {
                    let lookup = || async {
                        service.host_row(entry.host).await.map_err(|error| {
                            BackendFailure::own(
                                "Could not read the host for SSH sign-in",
                                error.to_string(),
                            )
                        })
                    };
                    lookup().await?;
                    let guard = service
                        .manager
                        .ssh_route_lock(entry.host)
                        .read_owned()
                        .await;
                    let row = lookup().await?;
                    if row.entry_uuid != entry.uuid
                        || row.destination != entry.stored
                        || row.ssh_access() != Some(route.access)
                    {
                        anyhow::bail!("{}", super::http::ProvisioningRequestError::SshRouteChanged);
                    }
                    Some(guard)
                } else {
                    None
                };
                setup
                    .wait(
                        &route.destination,
                        SignInAccess::Resolve(route.access),
                        &attempt,
                    )
                    .await
            };
            let result = tokio::select! {
                biased;
                _ = cancel => Err(anyhow::anyhow!("SSH sign-in was cancelled")),
                result = wait => result,
            };
            // Only the relay can prove a live Cancel stopped SSH without connecting.
            // Drafts and unsaved addresses keep their own failure reporting.
            let cancelled = result
                .as_ref()
                .is_err_and(|error| error.is::<SignInCancelled>())
                && route.entry.is_some()
                && !route.is_unsaved_address();
            let (mut outcome, settlement) = match result {
                Ok(()) => (SshSignInOutcome::Ready, SetupSettlement::Ready),
                Err(error) => (
                    SshSignInOutcome::Failed {
                        reason: gui_reason(&error),
                    },
                    SetupSettlement::Failed(log_reason(&error)),
                ),
            };
            let handoff = {
                // A caller must be able to join until the completion is already readable.
                // Take memory first: an automatic scan can drop its interest while holding it.
                let mut memory = service.memory.lock().await;
                let mut active = setup.active.lock().expect("SSH setup active mutex");
                let check = active.get(&attempt.id);
                // A manual caller can join right up to settlement. Only the window gets
                // the quiet outcome. A shared check still consumes the automatic attempt.
                if cancelled
                    && check.is_some_and(|check| check.manual)
                    && let SshSignInOutcome::Failed { reason } = outcome
                {
                    outcome = SshSignInOutcome::Cancelled { reason };
                }
                let mut completed = setup.completed.lock().expect("SSH setup completion mutex");
                let now = Instant::now();
                // A released attempt is already absent. Only a delivered
                // manual request has a reader for the completion. A priority
                // reservation during planning alone doesn't give it one.
                if let Some(progress) = automatic
                    && let Some(check) = check
                    && !check.manual
                    && let SshSignInOutcome::Failed { reason } = &outcome
                {
                    progress.publish_failure(&service, &mut memory, check, reason);
                }
                let manual_host = check
                    .filter(|active| active.automatic && active.prefers_manual)
                    .and_then(ActiveAttempt::host)
                    .filter(|_| matches!(&outcome, SshSignInOutcome::Ready));
                // Record priority before either the UI or the automatic listener can observe settlement.
                let handoff = manual_host.and_then(|host| {
                    memory
                        .begin_manual_ssh_handoff(host, now)
                        .map(|deadline| (host, deadline))
                });
                completed.retain(|entry| now - entry.at < RETAIN);
                if completed.len() == MAX_COMPLETIONS {
                    completed.pop_front();
                }
                completed.push_back(Completion {
                    at: now,
                    view: SshSignInCompletion {
                        attempt: attempt.id.clone(),
                        outcome,
                    },
                });
                settled.send_if_modified(|state| {
                    if state.is_some() {
                        return false;
                    }
                    *state = Some(if manual_host.is_some() {
                        SetupSettlement::ReadyForManualAction
                    } else {
                        settlement
                    });
                    true
                });
                active.remove(&attempt.id);
                handoff
            };
            if let Some((host, deadline)) = handoff {
                service.wake_after_manual_ssh_handoff(host, deadline);
            }
            service.manager.events().bump();
        });
        (id, outcome)
    }

    /// Closing Add can abandon its own draft even before a question id exists, and so can dropping an address typed
    /// for a registered host. Another window that saved the same address may have joined that sign-in, which then ends
    /// there too; nothing was saved, and saving again starts a new one. A check of a host's stored address belongs to
    /// the host, because an automatic update may have joined it.
    fn cancel_draft(&self, attempt: &str) {
        let mut active = self.active.lock().expect("SSH setup active mutex");
        if active
            .get(attempt)
            .is_some_and(|active| active.route.entry.is_none() || active.route.is_unsaved_address())
            && let Some(active) = active.remove(attempt)
        {
            let _ = active.cancel.send(());
        }
    }

    /// Retire automatic-only preflights at the committed opt-out, even if fleet wakes coalesce.
    pub(super) fn cancel_automatic_checks(&self) {
        self.release_automatic_checks(|_| true);
    }

    /// A route edit only retires checks without a manual owner on that same host.
    pub(super) fn cancel_automatic_host(&self, host: HostId) {
        self.release_automatic_checks(|attempt| attempt.host() == Some(host));
    }

    /// Detach the matching attempts while ownership is still protected from a racing manual reply.
    fn release_automatic_checks(&self, applies: impl Fn(&ActiveAttempt) -> bool) {
        let mut active = self.active.lock().expect("SSH setup active mutex");
        for (_, attempt) in active.extract_if(|_, attempt| !attempt.manual && applies(attempt)) {
            attempt.release();
        }
    }

    /// A manual owner keeps the check. A settled result still matters after leaving the active map.
    fn cancel_automatic(&self, attempt: &str) {
        let mut active = self.active.lock().expect("SSH setup active mutex");
        if active.get(attempt).is_some_and(|active| !active.manual)
            && let Some(active) = active.remove(attempt)
        {
            active.release();
        }
    }

    /// Cancel the removed host's detached checks after its row is gone. Dropping their waits closes the questions
    /// and ends the SSH processes. Accepted provisioning runs own their lock and wait on their own tasks.
    pub(super) fn cancel_host(&self, host: HostId) {
        let mut active = self.active.lock().expect("SSH setup active mutex");
        for (_, attempt) in active.extract_if(|_, attempt| attempt.host() == Some(host)) {
            let _ = attempt.cancel.send(());
        }
    }

    /// Confirmed manual runs report failures directly through in-memory GUI progress.
    /// The error can contain an SSH echo and must stay out of logs. Automatic Update
    /// only asks during planning, where the listener gets a separate summary.
    pub(super) async fn establish_for_run(
        &self,
        transport: &ProvisioningTarget,
        host: i64,
    ) -> Result<(), BackendFailure> {
        let Some((destination, access)) = Self::destination(transport) else {
            return Ok(());
        };
        let access = transport
            .prepared_access()
            .map_or(SignInAccess::Resolve(access), SignInAccess::Prepared);
        self.wait(
            destination,
            access,
            &Attempt::for_host(host, SharedConnection::Provisioning),
        )
        .await
        .map_err(|error| BackendFailure::new(gui_reason(&error), ""))
    }

    /// Leave command evidence attached until the caller knows whether
    /// the recipient is the GUI or the automatic update listener.
    async fn wait(
        &self,
        destination: &str,
        access: SignInAccess<'_>,
        attempt: &Attempt,
    ) -> anyhow::Result<()> {
        self.relay
            .establish(
                self.program.as_path(),
                destination,
                access,
                attempt,
                self.connect_timeout,
                &mut |_| {},
            )
            .await
    }

    fn list(&self) -> Vec<SshSignInCompletion> {
        let now = Instant::now();
        self.completed
            .lock()
            .expect("SSH setup completion mutex")
            .iter()
            .filter(|entry| now - entry.at < RETAIN)
            .map(|entry| entry.view.clone())
            .collect()
    }
}

/// Hosts shows a separate status and remedy beside the sign-in card.
/// Setup has one message for both, including when SSH says nothing.
fn classification(error: &anyhow::Error) -> Option<&'static str> {
    if error.is::<SignInNeeded>() {
        Some("SSH sign-in stopped before the host was connected. Try again.")
    } else {
        error.downcast_ref::<BeforeQuestion>().map(|failure| {
            if failure.timed_out {
                "SSH sign-in timed out"
            } else {
                "SSH could not connect or log in to the host"
            }
        })
    }
}

/// Only BeforeQuestion proves the tail predates any answer. The GUI card
/// can include an echo, even when the same attempt also has a safe summary.
fn log_reason(error: &anyhow::Error) -> String {
    let Some(summary) = classification(error) else {
        return format!("{error:#}");
    };
    let Some(failure) = error.downcast_ref::<BeforeQuestion>() else {
        return summary.to_owned();
    };
    let (stderr, truncated) = failure.snapshot.diagnostic_stderr();
    let mut tail = String::from_utf8_lossy(&stderr).into_owned();
    if truncated {
        tail.push_str(" [truncated]");
    }
    let mut reason = BackendFailure::new(summary, tail).rendered();
    failure.append_offline_hint(&mut reason);
    reason
}

/// Setup can appear outside Hosts. Use the same bounded, escaped text as
/// the sign-in card so the command line can't reveal an aliased destination.
/// Here the card sits inside a sentence, sometimes as a step's context.
fn gui_reason(error: &anyhow::Error) -> String {
    let card = error
        .downcast_ref::<CommandFailure>()
        .and_then(|failure| failure.clone().into_sign_in_view().sign_in)
        .map(|text| text.replace('\n', " · "));
    let mut reason = match (classification(error), card) {
        (Some(_), Some(card)) if error.is::<SignInNeeded>() => {
            format!("SSH sign-in stopped before the host was connected ({card}). Try again.")
        }
        // A timeout already names the diagnosis in the step itself. SSH
        // output can precede it, so inspecting the prefix can't tell us.
        (Some(_), Some(card))
            if error
                .downcast_ref::<BeforeQuestion>()
                .is_some_and(|e| e.timed_out) =>
        {
            card
        }
        (Some(summary), Some(card)) => format!("{summary} ({card})"),
        (Some(summary), None) => summary.to_owned(),
        (None, Some(card)) => card,
        (None, None) => display_line(&format!("{error:#}")),
    };
    if let Some(failure) = error.downcast_ref::<BeforeQuestion>() {
        failure.append_offline_hint(&mut reason);
    }
    reason
}

pub(crate) async fn list(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let completions = state
        .provisioning
        .setup_sign_in
        .as_ref()
        .map_or_else(Vec::new, |setup| setup.list());
    Json(serde_json::json!({ "completions": completions }))
}

/// Closing Add must also stop a still-silent SSH process, and so must dropping a typed address in Host settings.
/// The attempt id is already known from its 202.
pub(crate) async fn cancel(
    State(state): State<Arc<AppState>>,
    ApiPath(attempt): ApiPath<String>,
) -> StatusCode {
    if let Some(setup) = &state.provisioning.setup_sign_in {
        setup.cancel_draft(&attempt);
    }
    StatusCode::NO_CONTENT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An offline report can be stale enough for SSH to answer. Both the setup dialog
    /// and the automatic update log need that answer first, even on a timeout.
    #[farhelm_testtrace::test]
    fn setup_keeps_ssh_evidence_ahead_of_the_offline_hint() {
        let stderr = b"Permission denied\n";
        let observation = crate::transport::SshObservation::new();
        observation.observe_chunk(stderr);
        let hint = "Tailscale reports the host as offline.";
        for timed_out in [false, true] {
            for tailscale_offline in [false, true] {
                let error = anyhow::Error::new(BeforeQuestion {
                    snapshot: observation.snapshot(),
                    timed_out,
                    tailscale_offline,
                })
                .context(CommandFailure::new(
                    if timed_out {
                        "SSH sign-in timed out"
                    } else {
                        "SSH sign-in"
                    },
                    true,
                    std::ffi::OsStr::new("ssh"),
                    &[],
                    None,
                    stderr,
                    &[],
                ));
                for reason in [gui_reason(&error), log_reason(&error)] {
                    assert!(reason.contains("Permission denied"), "{reason}");
                    assert_eq!(
                        reason.matches("SSH sign-in timed out").count(),
                        usize::from(timed_out),
                        "{reason}"
                    );
                    assert_eq!(
                        reason.matches(hint).count(),
                        usize::from(tailscale_offline),
                        "{reason}"
                    );
                    assert_eq!(reason.ends_with(hint), tailscale_offline, "{reason}");
                }
            }
        }
    }

    /// Setup puts the sign-in evidence inside one sentence. A timeout
    /// already supplies its own explanation, even after a line of stderr.
    /// Neither form may disclose the command from behind an alias.
    #[farhelm_testtrace::test]
    fn setup_includes_the_diagnosis_once_with_or_without_a_question() {
        let evidence = |step| {
            CommandFailure::new(
                step,
                true,
                std::ffi::OsStr::new("ssh"),
                &["private.example".into()],
                None,
                b"closed\r\n",
                &[],
            )
        };
        let timed_out = anyhow::Error::new(BeforeQuestion {
            snapshot: Default::default(),
            timed_out: true,
            tailscale_offline: false,
        })
        .context(evidence("SSH sign-in timed out"));
        assert_eq!(
            gui_reason(&timed_out),
            "stderr: \"closed\" · SSH sign-in timed out · SSH started: yes"
        );
        let stopped = anyhow::Error::new(SignInNeeded).context(evidence("SSH sign-in"));
        assert_eq!(
            gui_reason(&stopped),
            "SSH sign-in stopped before the host was connected (stderr: \"closed\" · SSH sign-in · SSH started: yes). Try again."
        );
    }
}
