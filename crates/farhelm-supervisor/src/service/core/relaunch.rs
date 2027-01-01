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

use super::{
    ErrorKind, RESTART_CONVERSATION_CHANGED, RequestError, SessionEntry, SessionInfo,
    SessionLaunch, Supervisor, launch_scope_unit,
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
}

/// Proof from the failed start, before any attempt to restore the previous run.
/// Only the host that did the cleanup knows what an ambiguous result must retain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RelaunchDisposition<E = ()> {
    /// No replacement remains, even if its program briefly ran.
    Definitive,
    /// Keep the new generation launching so reload can reconcile it.
    Ambiguous(E),
    /// The chat start propagates a simulated interruption without cleanup.
    /// Terminal crash fixtures use ordinary ambiguous recovery instead.
    #[cfg(any(test, feature = "test-seams"))]
    Interrupted,
}

/// The terminal defers its cleanup obligation until recovery checks for
/// deletion. Chat checks during cleanup itself, before returning evidence.
pub(super) struct RelaunchFailure<E = ()> {
    pub(super) error: anyhow::Error,
    pub(super) disposition: RelaunchDisposition<E>,
    pub(super) scope_cleanup_unconfirmed: bool,
}

impl<E> RelaunchFailure<E> {
    /// Either nothing started or cleanup accounted for every possible starter and child.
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

    /// Leave recovery to reload at the injected interruption point.
    #[cfg(any(test, feature = "test-seams"))]
    pub(super) fn interrupted(error: anyhow::Error) -> Self {
        Self {
            error,
            disposition: RelaunchDisposition::Interrupted,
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

/// What the store did with the verdict. An undo can fail or find no row.
/// Evidence about a possibly live replacement only accompanies a kept launch.
pub(super) enum Recovery<E> {
    Undo(anyhow::Result<bool>),
    Kept {
        evidence: E,
        scope_cleanup_unconfirmed: bool,
    },
}

/// The scan guard travels with a successful start until the session map
/// accounts for it or the supervisor gives it up (R-JNRMR).
pub(super) struct Started<T> {
    pub(super) host: T,
    pub(super) spawning: OwnedRwLockReadGuard<()>,
    pub(super) address: String,
}

/// The parts of Restart that depend on where the old history lives and
/// how the new agent becomes visible. The implementation holds the state
/// that spans steps. Only the start consumes the prepared input.
pub(super) trait Restart: Sized {
    type Input;
    type Host;
    type Published;
    type Evidence;
    /// Preserve the tracing target as well as the diagnostic on a failed write.
    fn unconfirmed(&self, error: &anyhow::Error);

    /// A deleted session cannot be reconnected. Preserve each caller's conflict message.
    fn gone(&self) -> anyhow::Error;

    /// A refused claim may leave a viewer needing its old connection back.
    async fn refused(&self, _sup: &Supervisor) {}

    /// Set up what the list and observers can see before the start (R-1QVQG, R-NEB0H).
    async fn prepare(&mut self, _sup: &Supervisor, _claim: &RelaunchClaim) {}

    /// On failure finish host-specific cleanup before returning its verdict.
    async fn start(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        scope: Option<String>,
        input: Self::Input,
    ) -> Result<Started<Self::Host>, RelaunchFailure<Self::Evidence>>;

    /// Restore visibility according to the actual store result. A lost claim
    /// and an unsaved undo can leave different hosts to read.
    async fn recover(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        recovery: Recovery<Self::Evidence>,
    ) -> anyhow::Error;

    /// The terminal crash fixture can stand in for a failed confirmation write.
    fn before_confirm(&self, _sup: &Supervisor) -> anyhow::Result<()> {
        Ok(())
    }

    /// Tear down the unpublishable replacement and retire any held listing (R-9A5TQ).
    async fn deleted(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: Self::Host,
    ) -> anyhow::Error;

    /// Install under the session lock, respecting an orderly stop already in progress.
    /// Both here and in end_old, confirmed controls diagnostics and a crash
    /// fixture only. A failed write still requires both steps.
    async fn publish(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        host: Self::Host,
        outcome: LastOutcome,
        confirmed: bool,
    ) -> Self::Published;

    /// Only called after publication and release of the scan guard. Each host
    /// retains its own way of reaching the previous process.
    async fn end_old(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        published: &Self::Published,
        confirmed: bool,
    ) -> anyhow::Result<()>;

    /// A terminal returns its publication snapshot. A chat samples the entry now.
    fn reply(&self, published: Self::Published) -> SessionInfo;
}

/// Own the only rollback point. An error from confirmation, old-host
/// cleanup or describing the checkout cannot reach the failed-start arm.
pub(super) async fn run<R: Restart>(
    sup: &Supervisor,
    entry: &SessionEntry,
    opening: Opening<'_>,
    mut restart: R,
    input: R::Input,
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
        Ok(RelaunchDecision::Gone) => return Err(restart.gone()),
        Ok(RelaunchDecision::OfferChanged) => {
            restart.refused(sup).await;
            return Err(
                RequestError::new(ErrorKind::Conflict, RESTART_CONVERSATION_CHANGED).into(),
            );
        }
        Err(error) => {
            restart.refused(sup).await;
            return Err(error.context("opening a new launch generation for this restart"));
        }
    };
    if opening.kept_later {
        claim.prior.keep_later_host();
    }
    restart.prepare(sup, &claim).await;
    sup.detach_for_restart(id).await;

    let generation = claim.generation;
    let scope = launch_scope_unit(id, generation, claim.scoped);
    let Started {
        host,
        spawning,
        address,
    } = match restart.start(sup, &claim, scope, input).await {
        Ok(started) => started,
        Err(failure) => {
            let recovery = match failure.disposition {
                RelaunchDisposition::Definitive => {
                    Recovery::Undo(sup.store.abort_relaunch(id, generation, &claim.prior).await)
                }
                RelaunchDisposition::Ambiguous(evidence) => Recovery::Kept {
                    evidence,
                    scope_cleanup_unconfirmed: failure.scope_cleanup_unconfirmed,
                },
                #[cfg(any(test, feature = "test-seams"))]
                RelaunchDisposition::Interrupted => return Err(failure.error),
            };
            return Err(restart.recover(sup, &claim, failure.error, recovery).await);
        }
    };

    // An exit may have reached the store first. Publish what won, even if
    // the launch never appeared as running to an observer.
    let confirmation = match restart.before_confirm(sup) {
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
            return Err(restart.deleted(sup, &claim, host).await);
        }
        Err(error) => {
            restart.unconfirmed(&error);
            (LastOutcome::Launching, Some(error))
        }
    };
    let published = restart
        .publish(sup, &claim, host, outcome, unsaved.is_none())
        .await;
    // Ending either host can need this lock exclusively.
    drop(spawning);
    restart
        .end_old(sup, &claim, &published, unsaved.is_none())
        .await?;
    if let Some(error) = unsaved {
        return Err(error.context(
            "confirming the relaunch in the database; the agent is running and the \
             session lists as unknown until the next observation",
        ));
    }
    sup.restart_reply(restart.reply(published)).await
}
