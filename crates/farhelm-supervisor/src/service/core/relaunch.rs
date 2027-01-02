//! Restart and in-place Replace from the first durable change through the reply.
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
//!    error can undo the launch (R-C0AHZ).
//!
//! A Restart can still read the same agent's host when saving the undo
//! failed. An in-place Replace must stay with the new agent everywhere
//! unless the undo committed. Neither host has to know the other's kind.
//!
//! The two starts supply evidence, not a common recipe for shutdown.
//! A terminal can fail before it starts anything, or stop cleanup before
//! sweeping because a starter may remain. A chat may finish its sweep
//! with the host still unaccounted for. Neither the presence nor the
//! success of a sweep alone decides whether to undo (R-C0AHZ, R-BQ832).

use std::sync::Arc;

use super::{
    SessionEntry, SessionInfo, SessionLaunch, SimulatedCrash, Supervisor, launch_scope_unit,
};
use crate::store::{
    LastOutcome, OfferBasis, RelaunchClaim, RelaunchDecision, Replacement, TerminalKind, Transition,
};
use tokio::sync::OwnedRwLockReadGuard;

/// Isolate the capture from late writes to the old run's cell. Everything
/// else here still describes that run, including its host and history.
pub(super) fn with_capture(
    entry: &SessionEntry,
    capture: super::CaptureState,
) -> Arc<SessionEntry> {
    Arc::new(SessionEntry {
        info: entry.info.clone(),
        terminal: entry.terminal.clone(),
        direct: entry.direct.clone(),
        run: super::RunCells {
            capture: Arc::new(std::sync::Mutex::new(capture)),
            ..entry.run.clone()
        },
        session: entry.session.clone(),
        snapshot: entry.snapshot.clone(),
        canonical_cwd: entry.canonical_cwd.clone(),
        generation: entry.generation,
        agent_instance: entry.agent_instance.clone(),
        scope: entry.scope.clone(),
    })
}

/// Restore exactly what the claim withdrew. A chat's last conversation
/// can be newer than the one it was safe to record, or the claim can
/// have found the capture withdrawn while a clear was in progress.
pub(super) fn restored_entry(
    entry: &Arc<SessionEntry>,
    claim: &RelaunchClaim,
) -> Arc<SessionEntry> {
    let Some((conversation, _, ownership_version)) = claim.prior.cleared_capture.as_ref() else {
        return Arc::clone(entry);
    };
    let capture = match conversation {
        Some(id) => super::CaptureState::Reported {
            conversation: id.clone(),
            ownership_version: *ownership_version,
        },
        None => super::CaptureState::Unclaimed,
    };
    with_capture(entry, capture)
}

/// What the caller checked before stopping, and the launch records it found.
/// A later host can survive a restored backup. Even an undo must leave that
/// host discoverable rather than restoring a stale address (R-H47Y8).
pub(super) struct Opening<'a> {
    /// The stop found a live agent of this session. Sweeping leftover
    /// jobs alone doesn't justify telling the user we stopped the agent.
    pub(super) stopped_agent: bool,
    /// A chat Restart can skip the post-publication profile cleanup
    /// only when it found neither a profile record nor a terminal launch.
    /// Terminal Restart and changing agents always run it.
    pub(super) retire_profiles: bool,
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

/// A new agent has no Restart offer to compare. The transaction checks
/// the launch number and agent ID the caller saw instead.
pub(super) struct ReplaceOpening {
    /// Covers the notice's conversation lookup and the claim that
    /// clears it. Release before reconnecting or starting either host.
    pub(super) capture: super::KeyedGuard,
    pub(super) replacement: Replacement,
    pub(super) scoped: bool,
    pub(super) highest: Option<i64>,
    pub(super) kept_later: bool,
}

/// What remains of the old record after a confirmed stop. The caller
/// samples the Restart offer once recovery has finished publishing.
#[derive(Debug, thiserror::Error)]
#[error("{error:#}")]
pub(crate) struct OldRecord {
    error: anyhow::Error,
    pub(super) deleted: bool,
    pub(super) restart_offered: bool,
}

impl From<anyhow::Error> for OldRecord {
    fn from(error: anyhow::Error) -> Self {
        Self {
            error,
            deleted: false,
            restart_offered: false,
        }
    }
}

/// How far Replace got. A failed reply alone says nothing about whether
/// retrying would stop an agent that just started.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ReplaceFailure {
    /// Settlement can already have ended a starter, even though we
    /// refused to stop the session's agent.
    #[error("{0:#}")]
    Refused(#[from] anyhow::Error),
    /// The sweep failed. A new launch is ruled out on this path.
    #[error("{0:#}")]
    StopUnclear(anyhow::Error),
    #[error("{0}")]
    Stopped(OldRecord),
    #[error(
        "The old agent was stopped. Farhelm restored its record because the new agent failed to start. {0:#}"
    )]
    Restored(OldRecord),
    /// The flag records proof of deletion. An unsuccessful undo alone
    /// can't distinguish deletion from a stale launch or a write error.
    #[error(
        "The old agent was stopped. Farhelm couldn't restore its record after the new agent failed to start. {0:#}"
    )]
    NotRestored(anyhow::Error, bool),
    /// Even a confirmed deletion (the flag) doesn't rule out a start
    /// before we lost the row at confirmation.
    #[error(
        "The old agent was stopped. Farhelm couldn't confirm whether the new agent started. {0:#}"
    )]
    Unclear(anyhow::Error, bool),
    #[error(
        "The old agent was stopped. The new agent started but Farhelm couldn't save that it started. {0:#}"
    )]
    RunningUnsaved(anyhow::Error),
    /// The session is the one to return even though a later step failed.
    #[error("The old agent was stopped and the new agent started. {0:#}")]
    Published(anyhow::Error, Box<SessionInfo>),
    /// A panic or cancellation can precede even the first consent check.
    #[error(
        "Farhelm couldn't tell whether the old agent stopped or the new one started. Check the session before trying again."
    )]
    TaskFailed(#[from] tokio::task::JoinError),
}

impl ReplaceFailure {
    /// A completed sweep is enough to report the stop. Host cleanup
    /// can still fail afterward.
    pub(super) fn stopped(error: anyhow::Error) -> Self {
        Self::Stopped(error.into())
    }

    /// The wire carries the evidence separately from the underlying
    /// cause. In particular, a successful publication can have a warning.
    pub(crate) fn into_outcome(self) -> farhelm_proto::ReplaceOutcome {
        use farhelm_proto::ReplaceOutcome as Outcome;
        match self {
            Self::Refused(error) => Outcome::Refused {
                kind: super::error_kind(&error),
                needs_unknown_consent: error.is::<super::replace::NeedsUnknownConsent>(),
                message: format!("{error:#}"),
            },
            Self::StopUnclear(error) => Outcome::StopUnclear {
                message: format!("{error:#}"),
            },
            Self::Stopped(record) => Outcome::Stopped {
                message: record.to_string(),
                deleted: record.deleted,
                restart_offered: record.restart_offered,
            },
            Self::Restored(record) => Outcome::Restored {
                message: record.to_string(),
                restart_offered: record.restart_offered,
            },
            Self::NotRestored(error, deleted) => Outcome::NotRestored {
                message: format!("{error:#}"),
                deleted,
            },
            Self::Unclear(error, deleted) => Outcome::Unclear {
                message: format!("{error:#}"),
                deleted,
            },
            Self::RunningUnsaved(error) => Outcome::RunningUnsaved {
                message: format!("{error:#}"),
            },
            Self::Published(error, session) => Outcome::Started {
                session,
                notice: Some(format!("{error:#}")),
            },
            Self::TaskFailed(_) => Outcome::TaskFailed {
                message: self.to_string(),
            },
        }
    }

    /// Preserve Restart's original error chain, including typed refusals
    /// inspected by the handler and simulated crashes inspected by tests.
    fn restart_error(
        self,
        stopped_agent: bool,
        kind: TerminalKind,
        restart_with: bool,
    ) -> anyhow::Error {
        match self {
            Self::Restored(e) if stopped_agent => {
                // Even a fresh start with no saved conversation can
                // restore the terminal. Don't promise a resume.
                let kept = match kind {
                    TerminalKind::AgentHost => "chat",
                    TerminalKind::Host => "terminal",
                };
                // Plain Restart would use the previous conversation,
                // which may differ from the one the user just chose.
                let retry = if restart_with {
                    "Use Restart with… to choose the settings and conversation again"
                } else {
                    "Try Restart again after fixing the start error"
                };
                e.error.context(format!(
                    "The old agent was stopped. Farhelm kept the {kept}. {retry}"
                ))
            }
            Self::Unclear(e, _) if stopped_agent => {
                e.context("The old agent was stopped. Farhelm couldn't confirm the restart")
            }
            Self::NotRestored(e, _) if stopped_agent => {
                e.context("The old agent was stopped. Restart failed")
            }
            Self::Stopped(record) | Self::Restored(record) => record.error,
            Self::Refused(e)
            | Self::StopUnclear(e)
            | Self::NotRestored(e, _)
            | Self::Unclear(e, _)
            | Self::RunningUnsaved(e)
            | Self::Published(e, _) => e,
            Self::TaskFailed(error) => error.into(),
        }
    }
}

/// The old agent is gone and no new launch has been recorded. Keep
/// the original error in the chain so the caller still gets its kind.
pub(super) fn before_start_failed(error: anyhow::Error, stopped_agent: bool) -> anyhow::Error {
    if stopped_agent {
        error.context("The old agent was stopped. Farhelm couldn't prepare the restart")
    } else {
        error
    }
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

    /// Use the generation returned by the undo for every restored writer.
    /// Only a Restart may reuse the old host when the undo didn't stick.
    async fn restore(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        undo: anyhow::Result<Option<i64>>,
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
    async fn end_old(&self, sup: &Supervisor, interrupted: bool);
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

/// A change of settings can still continue the same agent. That is
/// what makes its old host usable even when the undo couldn't be saved.
pub(super) async fn restart<N: NewAgent>(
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
        Ok(RelaunchDecision::Gone) => {
            return Err(before_start_failed(old.gone(), opening.stopped_agent));
        }
        Ok(RelaunchDecision::OfferChanged) => {
            old.refused(sup).await;
            return Err(super::restart_conversation_changed(
                opening.stopped_agent,
                opening.replacement.is_some(),
            )
            .into());
        }
        Err(error) => {
            old.refused(sup).await;
            return Err(before_start_failed(
                error.context("opening a new launch generation for this restart"),
                opening.stopped_agent,
            ));
        }
    };
    if opening.kept_later {
        claim.prior.keep_later_host();
    }
    let policy = Policy {
        same_agent: true,
        retire_profiles: opening.retire_profiles,
        fresh_start: opening.fresh_start,
    };
    run(sup, entry, claim, policy, old, new, input)
        .await
        .map_err(|error| {
            error.restart_error(
                opening.stopped_agent,
                opening.kind,
                opening.replacement.is_some(),
            )
        })
}

/// The old agent is already stopped. A failed claim can still reconnect
/// its host. After a claim only a successful undo permits that.
pub(super) async fn replace<N: NewAgent>(
    sup: &Supervisor,
    entry: &SessionEntry,
    opening: ReplaceOpening,
    old: impl OldAgent,
    new: N,
    input: N::Input,
) -> Result<SessionInfo, ReplaceFailure> {
    let id = &entry.info.id;
    let decision = sup
        .store
        .begin_replacement(id, opening.replacement, opening.scoped, opening.highest)
        .await;
    drop(opening.capture);
    let mut claim = match decision {
        Ok(RelaunchDecision::Claimed(claim)) => claim,
        Ok(RelaunchDecision::Gone) => {
            let error = remove_deleted(sup, entry, &old, anyhow::anyhow!(
                "The old agent was stopped, but the session was deleted before the new agent could start."
            )).await;
            return Err(ReplaceFailure::Stopped(OldRecord {
                deleted: true,
                ..error.into()
            }));
        }
        Ok(RelaunchDecision::OfferChanged) => {
            old.refused(sup).await;
            return Err(ReplaceFailure::stopped(anyhow::anyhow!(
                "The old agent was stopped, but the session's launch changed before the new agent could start."
            )));
        }
        Err(error) => {
            old.refused(sup).await;
            return Err(ReplaceFailure::stopped(error.context(
                "The old agent was stopped, but Farhelm couldn't record the new launch.",
            )));
        }
    };
    if opening.kept_later {
        claim.prior.keep_later_host();
    }
    let policy = Policy {
        same_agent: false,
        retire_profiles: true,
        fresh_start: None,
    };
    run(sup, entry, claim, policy, old, new, input).await
}

/// What is still valid across the claim, independently of either host's
/// kind. Only restarting the same agent can drop a Claude conversation.
struct Policy<'a> {
    same_agent: bool,
    retire_profiles: bool,
    fresh_start: Option<&'a SessionLaunch>,
}

/// A terminal was taken off the map. A chat stayed there while the new
/// agent started. Never remove an entry someone else has since installed.
async fn remove_old_entry(sup: &Supervisor, entry: &SessionEntry) {
    let mut sessions = sup.sessions.lock().await;
    let id = &entry.info.id;
    if sessions
        .get(id)
        .is_some_and(|current| std::ptr::eq(current.as_ref(), entry))
    {
        sessions.remove(id);
        sup.hint_sessions_changed();
    }
}

/// A deleted row has no use for the previous history even when the
/// replacement never started. Keep the socket protected through teardown.
async fn remove_deleted(
    sup: &Supervisor,
    entry: &SessionEntry,
    old: &impl OldAgent,
    mut error: anyhow::Error,
) -> anyhow::Error {
    let mut teardown = Vec::new();
    old.tear_down(sup, &mut teardown).await;
    old.abandon();
    remove_old_entry(sup, entry).await;
    if !teardown.is_empty() {
        error = error.context(format!(
            "Farhelm couldn't finish cleanup of {}",
            teardown.join(", ")
        ));
    }
    error
}

/// Own the only rollback point. An error from confirmation, old-host
/// cleanup or describing the checkout cannot reach the failed-start arm.
async fn run<N: NewAgent>(
    sup: &Supervisor,
    entry: &SessionEntry,
    claim: RelaunchClaim,
    policy: Policy<'_>,
    old: impl OldAgent,
    new: N,
    input: N::Input,
) -> Result<SessionInfo, ReplaceFailure> {
    let id = &entry.info.id;
    old.prepare(sup, entry).await;
    // Only the transaction can say which conversation it actually cleared.
    // Record the notice before the start, since an orderly stop needn't wait for publication.
    let dropped = policy.fresh_start.and_then(|launch| {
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
        if dropped.is_some() || !policy.same_agent {
            if restored && dropped.is_some() {
                sup.withdraw_conversation_dropped(id, generation).await;
            }
            if sup.reload_notification_cell(id).await && !policy.same_agent {
                sup.hint_sessions_changed();
            }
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
            let error = recover(sup, entry, &claim, &policy, &old, &new, failure).await;
            finish_failure(matches!(error, ReplaceFailure::Restored(_))).await;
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
            if !policy.same_agent {
                remove_old_entry(sup, entry).await;
            }
            finish_failure(false).await;
            let deleted = !policy.same_agent && matches!(sup.store.session(id).await, Ok(None));
            return Err(ReplaceFailure::Unclear(error, deleted));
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
    // The claim's notification can no longer be withdrawn. A list may
    // already have consumed the publication hint before this read.
    if !policy.same_agent && sup.reload_notification_cell(id).await {
        sup.hint_sessions_changed();
    }
    let result = if unsaved.is_none() {
        sup.host_restart_fault(HostRestartStage::BeforeOldHostEnded)
    } else {
        Ok(())
    };
    old.end_old(sup, result.is_err()).await;
    if let Err(error) = result {
        return Err(ReplaceFailure::Published(
            error,
            Box::new(new.reply(published)),
        ));
    }
    if policy.retire_profiles {
        crate::service::launch_artifacts::retire_superseded_profiles(
            &sup.state_dir,
            id,
            generation,
        )
        .await;
    }
    if let Some(error) = unsaved {
        if !policy.same_agent {
            return Err(ReplaceFailure::RunningUnsaved(error));
        }
        return Err(ReplaceFailure::RunningUnsaved(error.context(
            "confirming the relaunch in the database; the agent is running and the \
             session lists as unknown until the next observation",
        )));
    }
    let info = new.reply(published);
    if policy.same_agent {
        return sup
            .restart_reply(info.clone())
            .await
            .map_err(|error| ReplaceFailure::Published(error, Box::new(info)));
    }
    sup.with_checkout_metadata(info.clone())
        .await
        .map_err(|error| {
            ReplaceFailure::Published(
                error.context("Farhelm couldn't describe the session's checkout"),
                Box::new(info),
            )
        })
}

/// Proof that the new agent is gone permits an undo. For a change of
/// agent it takes a second proof, a committed undo, to show the old host.
/// Keep the failed generation for any cleanup owed to that launch.
async fn recover<N: NewAgent>(
    sup: &Supervisor,
    entry: &SessionEntry,
    claim: &RelaunchClaim,
    policy: &Policy<'_>,
    old: &impl OldAgent,
    new: &N,
    failure: RelaunchFailure<N::Evidence>,
) -> ReplaceFailure {
    let id = &entry.info.id;
    let generation = claim.generation;
    let mut error = failure.error;
    let (evidence, outcome): (_, fn(anyhow::Error, bool) -> ReplaceFailure) =
        match failure.disposition {
            RelaunchDisposition::BeforeSpawn | RelaunchDisposition::Definitive => {
                let undo = sup
                    .store
                    .abort_relaunch_generation(id, generation, &claim.prior)
                    .await;
                match undo {
                    Ok(Some(_)) => {
                        return ReplaceFailure::Restored(
                            old.restore(sup, claim, error, undo).await.into(),
                        );
                    }
                    _ if policy.same_agent => {
                        return ReplaceFailure::NotRestored(
                            old.restore(sup, claim, error, undo).await,
                            false,
                        );
                    }
                    Ok(None) => error = error.context("The session no longer holds this launch."),
                    Err(why) => {
                        error = error.context(format!("Saving the previous launch failed. {why:#}"))
                    }
                }
                // Nothing survived the start. Publish the new settings with
                // no host and, for a chat, only its carried undelivered list.
                (N::Evidence::default(), ReplaceFailure::NotRestored)
            }
            RelaunchDisposition::Ambiguous(evidence) => (evidence, ReplaceFailure::Unclear),
        };

    // A missed update compares the generation too. Only a successful
    // lookup finding no row proves deletion (R-9A5TQ).
    if !policy.same_agent && matches!(sup.store.session(id).await, Ok(None)) {
        if failure.scope_cleanup_unconfirmed
            && let Err(why) = sup.store.record_pending_scope_cleanup(id, generation).await
        {
            error = error.context(format!("Saving cleanup for the next start failed. {why:#}"));
        }
        return outcome(
            remove_deleted(sup, entry, old, error.context("The session was deleted.")).await,
            true,
        );
    }
    old.abandon();
    outcome(
        new.ambiguous(
            sup,
            claim,
            error,
            evidence,
            failure.scope_cleanup_unconfirmed,
        )
        .await,
        false,
    )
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
