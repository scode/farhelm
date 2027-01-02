//! Restart from the first durable change to the launch through the reply.
//!
//! 1. Record the launch before starting anything. Prepare the listing and
//!    any notice, then detach the viewer. A refusal before the claim can
//!    still require reconnecting a chat to its old host.
//! 2. Start in a new host. Only a definitive failure permits undo. Restoring
//!    an exit over a possibly live agent would hide it from reload.
//! 3. Confirm the address. Publish the saved outcome (even an early exit)
//!    or, on a write error, publish as launching so the agent stays
//!    reachable. A deleted row instead requires teardown without publication.
//! 4. Release the scan guard before teardown or ending the old host. Either
//!    can need the same lock exclusively (R-JNRMR). Keep the old host's
//!    history until publication, even when the write failed (R-5S878).
//! 5. Report the failed write or describe the published session. Neither
//!    error can undo the restart (R-C0AHZ).
//!
//! The two starts supply evidence, not a common recipe for shutdown.
//! A terminal can fail before it starts anything, or stop cleanup before
//! sweeping because a starter may remain. A chat may finish its sweep
//! with the host still unaccounted for. Neither the presence nor the
//! success of a sweep alone decides whether to undo (R-C0AHZ, R-BQ832).

use std::sync::Arc;

use super::{
    ErrorKind, RESTART_CONVERSATION_CHANGED, RequestError, SessionEntry, SessionInfo,
    SessionLaunch, SimulatedCrash, Supervisor, launch_scope_unit,
};
use crate::store::{
    LastOutcome, OfferBasis, RelaunchClaim, RelaunchDecision, TerminalKind, Transition,
};
use tokio::sync::OwnedRwLockReadGuard;

/// What the caller checked before stopping, and the launch records it found.
/// A later host can survive a restored backup. Even an undo must leave that
/// host discoverable rather than restoring a stale address (R-H47Y8).
pub(super) struct Opening<'a> {
    pub(super) basis: OfferBasis,
    pub(super) scoped: bool,
    pub(super) clear_capture: bool,
    pub(super) kind: TerminalKind,
    pub(super) replacement: Option<&'a SessionLaunch>,
    pub(super) highest: Option<i64>,
    pub(super) kept_later: bool,
    /// Restart may clear a Claude conversation when starting fresh. The
    /// transaction determines which conversation the notice should name.
    pub(super) fresh_start: Option<&'a SessionLaunch>,
}

/// Proof from the failed start, before any attempt to restore the previous run.
/// Only the host that did the cleanup knows what an ambiguous result must retain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RelaunchDisposition<E = ()> {
    /// The start failed before any host could be launched. Undo is safe,
    /// but this cannot exercise recovery after a failed host launch.
    BeforeSpawn,
    /// Cleanup accounted for every possible starter and child.
    Definitive,
    /// Keep the new generation launching so reload can reconcile it.
    Ambiguous(E),
}

/// The terminal defers its cleanup obligation until recovery checks for
/// deletion. Chat checks during cleanup itself, before returning evidence.
pub(super) struct RelaunchFailure<E = ()> {
    pub(super) error: anyhow::Error,
    pub(super) disposition: RelaunchDisposition<E>,
    pub(super) scope_cleanup_unconfirmed: bool,
}

impl<E> RelaunchFailure<E> {
    /// A failed host start has been unwound. A test can now interrupt
    /// the relaunch before the store restores the previous run.
    pub(super) fn definitive(error: anyhow::Error) -> Self {
        Self {
            error,
            disposition: RelaunchDisposition::Definitive,
            scope_cleanup_unconfirmed: false,
        }
    }

    /// Carry evidence needed to make a retry safe without restoring the old launch.
    pub(super) fn uncertain(error: anyhow::Error, evidence: E) -> Self {
        Self {
            error,
            disposition: RelaunchDisposition::Ambiguous(evidence),
            scope_cleanup_unconfirmed: false,
        }
    }

    /// A credential or spec error says nothing about host cleanup.
    pub(super) fn before_spawn(error: anyhow::Error) -> Self {
        Self {
            error,
            disposition: RelaunchDisposition::BeforeSpawn,
            scope_cleanup_unconfirmed: false,
        }
    }
}

impl RelaunchFailure {
    /// Terminal recovery finds the host by its durable launch record.
    pub(super) fn ambiguous(error: anyhow::Error) -> Self {
        Self::uncertain(error, ())
    }
}

/// The scan guard travels with a successful start until the session map
/// accounts for it or the supervisor gives it up (R-JNRMR).
pub(super) struct Started<T> {
    pub(super) host: T,
    pub(super) spawning: OwnedRwLockReadGuard<()>,
    pub(super) address: String,
}

/// The previous host owns the history and any listing held while
/// attachments are unavailable. None of these steps needs the new host.
pub(super) trait OldAgent {
    /// A deleted session cannot be reconnected. Preserve each caller's conflict message.
    fn gone(&self) -> anyhow::Error;

    /// A refused claim may leave a viewer needing its old connection back.
    async fn refused(&self, _sup: &Supervisor) {}

    /// Keep the session visible while the new agent starts.
    async fn prepare(&self, _sup: &Supervisor, _original: &SessionEntry) {}

    /// An undo can fail or find no row. Only the old agent knows what
    /// can still be read in each case.
    async fn restore(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        undo: anyhow::Result<bool>,
    ) -> anyhow::Error;

    /// A deleted session can leave an old terminal host to end. A chat
    /// leaves its old host running, with the agent already stopped.
    async fn tear_down(&self, _sup: &Supervisor, _teardown: &mut Vec<String>) {}

    /// Give up the old runtime when recovery cannot reuse it.
    fn abandon(&self) {}

    /// Release any remaining listing after recovery or deletion, including
    /// when there was no publication to take over the tabs.
    async fn finish_failure(&self, _sup: &Supervisor) {}

    /// Publication makes it safe to retire the old host. At an injected
    /// crash leave the host for reload and release only local state.
    async fn end_old(&self, sup: &Supervisor, claim: &RelaunchClaim, interrupted: bool);
}

/// A new agent supplies its own evidence about what survived a failed
/// start. The old agent never needs to interpret that evidence.
pub(super) trait NewAgent {
    type Input;
    type Host;
    type Published;
    /// At an injected crash no cleanup ran, so there is no evidence
    /// from a sweep. Reload can still find the launch by its record.
    type Evidence: Default;

    /// Preserve the tracing target as well as the diagnostic on a failed write.
    fn unconfirmed(&self, error: &anyhow::Error);

    /// On failure finish host-specific cleanup before returning its verdict.
    async fn start(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        scope: Option<String>,
        input: Self::Input,
    ) -> Result<Started<Self::Host>, RelaunchFailure<Self::Evidence>>;

    /// Simulate losing the supervisor connection while leaving the host alive.
    fn interrupt(&self, host: Self::Host);

    /// Publish what remains of a possibly live launch without restoring
    /// the previous run over it.
    async fn ambiguous(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        evidence: Self::Evidence,
        scope_cleanup_unconfirmed: bool,
    ) -> anyhow::Error;

    /// Stop the new host before the old one. Report any cleanup that could
    /// not be confirmed in the deletion error (R-9A5TQ).
    async fn tear_down(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: &Self::Host,
    ) -> Vec<String>;

    /// Finish removing launch files after both hosts have been dealt with.
    async fn deleted(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: Self::Host,
        teardown: Vec<String>,
    ) -> anyhow::Error;

    /// Install under the session lock, respecting an orderly stop already in progress.
    /// A failed confirmation write still requires publication.
    async fn publish(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: Self::Host,
        outcome: LastOutcome,
        confirmed: bool,
    ) -> Self::Published;

    /// Chat sends its hint once the scan guard is released.
    fn published(&self, _sup: &Supervisor, _published: &Self::Published) {}

    /// A terminal returns its publication snapshot. A chat samples the entry now.
    fn reply(&self, published: Self::Published) -> SessionInfo;
}

/// Own the only rollback point. An error from confirmation, old-host
/// cleanup or describing the checkout cannot reach the failed-start arm.
pub(super) async fn run<N: NewAgent>(
    sup: &Supervisor,
    entry: &SessionEntry,
    opening: Opening<'_>,
    old: impl OldAgent,
    new: N,
    input: N::Input,
) -> anyhow::Result<SessionInfo> {
    let id = &entry.info.id;
    let mut claim = match sup
        .store
        .begin_relaunch_named(
            id,
            opening.basis,
            opening.scoped,
            opening.clear_capture,
            Some(opening.kind),
            opening.replacement,
            opening.highest,
        )
        .await
    {
        Ok(RelaunchDecision::Claimed(claim)) => claim,
        Ok(RelaunchDecision::Gone) => return Err(old.gone()),
        Ok(RelaunchDecision::OfferChanged) => {
            old.refused(sup).await;
            return Err(
                RequestError::new(ErrorKind::Conflict, RESTART_CONVERSATION_CHANGED).into(),
            );
        }
        Err(error) => {
            old.refused(sup).await;
            return Err(error.context("opening a new launch generation for this restart"));
        }
    };
    if opening.kept_later {
        claim.prior.keep_later_host();
    }
    old.prepare(sup, entry).await;
    // Only the transaction can say which conversation it actually cleared.
    // Record the notice before the start, since an orderly stop needn't wait for publication.
    let dropped = opening.fresh_start.and_then(|launch| {
        let (conversation, ..) = claim.prior.cleared_capture.as_ref()?;
        Some((
            launch,
            crate::agent_kind::claude::session_id(conversation.as_deref()?)?,
        ))
    });
    if let Some((launch, conversation)) = &dropped {
        sup.notify_conversation_dropped(id, claim.generation, launch, conversation)
            .await;
    }

    if let Some(gate) = sup.seams.faults.restart_window_gate() {
        gate().await;
    }
    sup.detach_for_restart(id).await;

    let generation = claim.generation;
    let scope = launch_scope_unit(id, generation, claim.scoped);
    let finish_failure = async |restored: bool| {
        if dropped.is_some() {
            if restored {
                sup.withdraw_conversation_dropped(id, generation).await;
            }
            sup.reload_notification_cell(id).await;
        }
        old.finish_failure(sup).await;
    };

    // At a simulated crash neither host is ended. Drop the scan guard
    // before recovery, as on an ordinary failure inside start.
    let result = match sup.host_restart_fault(HostRestartStage::GenerationClaimed) {
        Ok(()) => new.start(sup, &claim, scope, input).await,
        Err(crash) => Err(RelaunchFailure::uncertain(crash, Default::default())),
    }
    .and_then(|started| {
        if let Err(crash) = sup.host_restart_fault(HostRestartStage::ReplacementStarted) {
            new.interrupt(started.host);
            return Err(RelaunchFailure::uncertain(crash, Default::default()));
        }
        Ok(started)
    });
    let Started {
        host,
        spawning,
        address,
    } = match result {
        Ok(started) => started,
        Err(mut failure) => {
            if matches!(failure.disposition, RelaunchDisposition::Definitive)
                && let Err(crash) = sup.host_restart_fault(HostRestartStage::ReplacementUnwound)
            {
                failure = RelaunchFailure::uncertain(crash, Default::default());
            }
            let (error, restored) = match failure.disposition {
                RelaunchDisposition::BeforeSpawn | RelaunchDisposition::Definitive => {
                    let undo = sup.store.abort_relaunch(id, generation, &claim.prior).await;
                    let restored = matches!(undo, Ok(true));
                    (
                        old.restore(sup, &claim, failure.error, undo).await,
                        restored,
                    )
                }
                RelaunchDisposition::Ambiguous(evidence) => {
                    old.abandon();
                    (
                        new.ambiguous(
                            sup,
                            &claim,
                            failure.error,
                            evidence,
                            failure.scope_cleanup_unconfirmed,
                        )
                        .await,
                        false,
                    )
                }
            };
            finish_failure(restored).await;
            return Err(error);
        }
    };

    // An exit may have reached the store first. Publish what won, even if
    // the launch never appeared as running to an observer.
    let confirmation = match sup.host_restart_fault(HostRestartStage::Confirmation) {
        Ok(()) => {
            sup.store
                .transition(id, generation, Transition::ConfirmRunning { address })
                .await
        }
        Err(error) => Err(error),
    };
    let (outcome, unsaved) = match confirmation {
        Ok(Some(outcome)) => (outcome, None),
        Ok(None) => {
            drop(spawning);
            let mut teardown = new.tear_down(sup, &claim, &host).await;
            old.tear_down(sup, &mut teardown).await;
            old.abandon();
            let error = new.deleted(sup, &claim, host, teardown).await;
            finish_failure(false).await;
            return Err(error);
        }
        Err(error) => {
            new.unconfirmed(&error);
            (LastOutcome::Launching, Some(error))
        }
    };
    let published = new
        .publish(sup, &claim, host, outcome, unsaved.is_none())
        .await;
    // Ending either host can need this lock exclusively.
    drop(spawning);
    new.published(sup, &published);
    let result = if unsaved.is_none() {
        sup.host_restart_fault(HostRestartStage::BeforeOldHostEnded)
    } else {
        Ok(())
    };
    old.end_old(sup, &claim, result.is_err()).await;
    result?;
    if let Some(error) = unsaved {
        return Err(error.context(
            "confirming the relaunch in the database; the agent is running and the \
             session lists as unknown until the next observation",
        ));
    }
    sup.restart_reply(new.reply(published)).await
}

impl Supervisor {
    /// Called under the sessions lock when the new entry takes over the
    /// tabs or a deletion leaves them with no owner. The held row can
    /// outlive this handoff because it also protects the old socket.
    pub(super) fn release_relaunch_tabs(&self, id: &str) -> Option<super::HostTabs> {
        self.restarting_tabs
            .lock()
            .expect("restarting-tabs mutex poisoned")
            .remove(id)
    }

    /// The installed [`HostRestartFault`]'s answer for `stage`, as a
    /// simulated crash's (or, at [`HostRestartStage::Confirmation`], a failed
    /// write's) error, or `Ok` when none is installed (always in
    /// production).
    fn host_restart_fault(&self, stage: HostRestartStage) -> anyhow::Result<()> {
        match self.seams.faults.host_restart_fault() {
            Some(fault) => fault(stage).map_err(|error| match stage {
                HostRestartStage::Confirmation => error,
                HostRestartStage::GenerationClaimed
                | HostRestartStage::ReplacementStarted
                | HostRestartStage::ReplacementUnwound
                | HostRestartStage::BeforeOldHostEnded => error.context(SimulatedCrash),
            }),
            None => Ok(()),
        }
    }
}

/// Failure points shared by terminal and chat restarts ([`HostRestartFault`]).
///
/// All but [`Self::Confirmation`] are points where a real supervisor crash
/// leaves both generations' state in a shape the next startup must converge
/// from (the plan's interruptions at replacement and at the old host's
/// shutdown, and the reviews' claim window).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRestartStage {
    /// The generation is claimed (the row is `Launching` at the new generation
    /// with no `terminal_address`), and nothing of the new launch exists yet:
    /// no spec, no launch record.
    GenerationClaimed,
    /// The new host runs and is adopted, its launch record written; the row
    /// is still `Launching` for the new generation with no `terminal_address`.
    ReplacementStarted,
    /// Not a crash: an error here stands for the confirmation's database
    /// write failing, and the restart goes on as it does then.
    Confirmation,
    /// A failed host launch has been unwound and the previous run's
    /// record has yet to be restored. Earlier failures reading the
    /// credential or writing the spec skip this stage.
    ReplacementUnwound,
    /// The new launch is confirmed (the row names the new host's socket)
    /// and published; the old host still runs.
    BeforeOldHostEnded,
}

/// A failure injected at one of [`HostRestartStage`]'s points, for tests.
///
/// At a crash stage, returning an error makes the restart return at once
/// with no cleanup, as a supervisor killed there would: before publication
/// the failure is ambiguous (nothing durable is restored, both hosts keep
/// running), after it the restart reports a published failure and leaves the
/// old host running. A test then drops the supervisor and starts the next one
/// on the same state directory. At [`HostRestartStage::Confirmation`] the
/// error is the confirmation write's. Returning `Ok` lets the restart go on,
/// which a test uses to do something at that point instead, such as deleting
/// the session's row to race a Delete. Production installs none.
pub type HostRestartFault = Arc<dyn Fn(HostRestartStage) -> anyhow::Result<()> + Send + Sync>;
