//! One lock and one connection hold cover a lifecycle change. Providers
//! validate before withdrawing a usable connection and report whether they
//! changed the machine. Only a confirmed change earns a new attribution.

use crate::{
    AppState,
    manager::{ConnectionManager, HostState, ProvisionLockGuard, unix_millis},
    store::{EnvironmentSuspension, HostId, HostRow},
};
use farhelm_proto::{ErrorKind, LifecycleDirection, SuspendCause};

/// Suspend or Resume refused because another operation holds the host's
/// provisioning lock (setup, an update, removal, an edit, or another Suspend
/// or Resume).
///
/// Typed rather than a plain conflict because it is the one lifecycle refusal
/// a client may answer by retrying: the lock is released when that operation
/// ends. A launch waking its host retries on it alone (R-A4G88). Most other
/// refusals here (not an environment host, no account key) stay true however
/// long the client waits. Resume on a suspending sandbox does not, but the
/// maintainer chose to say so at once rather than have a launch wait for it.
/// `http_error` answers it with 409 and the helm-only
/// [`farhelm_proto::http::HOST_BUSY_HEADER`], so a provider's error text or a
/// remote supervisor's reply can never make a client wait.
#[derive(Debug, thiserror::Error)]
#[error("This host is busy; try again after its current operation finishes")]
pub(crate) struct HostBusy;

/// Take the host's provisioning lock for a lifecycle change, or refuse with
/// [`HostBusy`]. Every provider's Suspend and Resume goes through this, so
/// the busy refusal reads the same and carries the same marker for each.
pub(crate) fn provision_lock_or_busy(
    manager: &crate::manager::ConnectionManager,
    host: HostId,
) -> anyhow::Result<crate::manager::ProvisionLockGuard> {
    manager
        .try_host_provision_lock(host)
        .ok_or_else(|| anyhow::Error::new(HostBusy))
}

/// Keep the initiator attached to the request until the provider confirms it.
/// Resume clears attribution regardless of who requested the original pause.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LifecycleOp {
    Suspend(SuspendCause),
    Resume,
}

/// What the provider established by the time it confirmed the target.
/// Only a repeat can carry an earlier pause's attribution forward.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Transition {
    AlreadyAtTarget,
    Changed,
    /// Another request won the race or the change was already underway.
    ChangedElsewhere,
}

/// A provider can confirm suspension and diagnose a failed resume at
/// the same time. Publish both before the actor's first independent probe.
pub(crate) struct Confirmation {
    pub(crate) transition: Transition,
    pub(crate) resume_failed: Option<String>,
}

/// The HTTP and Stop paths already own the task for the lifetime of the change.
pub(crate) async fn change(state: &AppState, host: HostId, op: LifecycleOp) -> anyhow::Result<()> {
    change_with_manager(&state.manager, host, op).await
}

/// Automatic starts use the same operation from an owned task. The actor
/// must return to its nudge wait before this operation takes its hold.
pub(crate) async fn change_with_manager(
    manager: &ConnectionManager,
    host: HostId,
    op: LifecycleOp,
) -> anyhow::Result<()> {
    let lock = match provision_lock_or_busy(manager, host) {
        Ok(lock) => lock,
        Err(busy) => {
            // Check eligibility before a retryable refusal (R-A4G88).
            // Waiting cannot turn an ordinary host into an environment,
            // enable an absent provider or lift a seal.
            target(manager, host).await?;
            return Err(busy);
        }
    };
    change_locked(manager, host, op, &lock, &|| true).await
}

/// The caller holds this host's provisioning lock through validation, provider
/// I/O and publication. A conditional request can still withdraw permission
/// after async validation, immediately before the actor would lose its client.
pub(crate) async fn change_locked(
    manager: &ConnectionManager,
    host: HostId,
    op: LifecycleOp,
    _lock: &ProvisionLockGuard,
    still_allowed: &(dyn Fn() -> bool + Sync),
) -> anyhow::Result<()> {
    let (row, provider) = target(manager, host).await?;
    provider
        .change_lifecycle(Change {
            manager,
            row: &row,
            op,
            still_allowed,
        })
        .await
}

/// The host kind and the seal decide eligibility (R-865W8). Check both even
/// when busy so a launch won't retry a permanent refusal. Only a locked
/// caller may use the returned binding.
async fn target(
    manager: &ConnectionManager,
    host: HostId,
) -> anyhow::Result<(HostRow, &dyn super::EnvironmentProvider)> {
    let row = manager
        .store()
        .list_hosts()
        .await?
        .into_iter()
        .find(|row| row.id == host)
        .ok_or(crate::store::HostStoreError::HostNotFound(host))?;
    let kind = row.kind.environment_provider().ok_or_else(|| {
        crate::SupervisorError::helm(
            ErrorKind::Conflict,
            "Suspend and Resume are available only for environment hosts".into(),
        )
    })?;
    if manager.is_sealed(host) {
        return Err(crate::SupervisorError::helm(
            ErrorKind::Conflict,
            "You can't suspend or resume a sandbox or container while it's being deleted. \
             If the deletion failed, use Retry in Hosts."
                .into(),
        )
        .into());
    }
    let provider = manager
        .providers()
        .get(kind)
        .map_err(|reason| crate::SupervisorError::helm(ErrorKind::Conflict, reason.0.host))?;
    Ok((row, provider))
}

/// Exercise both providers through the same protected routes. The lock
/// models destruction in progress. After a failed deletion releases it,
/// the seal alone must still refuse both verbs without asking a launch to wait.
#[cfg(test)]
pub(crate) async fn assert_sealed_refusals(harness: &crate::rest_harness::Harness, host: HostId) {
    use tower::ServiceExt as _;
    let manager = &harness.manager;
    assert!(!manager.is_sealed(host));
    let lock = manager.try_host_provision_lock(host).unwrap();
    manager.note_sealed(host);
    let check = async || {
        for verb in ["suspend", "resume"] {
            let request = axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/hosts/{host}/{verb}"))
                .header("host", "127.0.0.1:7433")
                .body(axum::body::Body::empty())
                .unwrap();
            let reply = harness.router().oneshot(request).await.unwrap();
            assert_eq!(reply.status(), axum::http::StatusCode::CONFLICT, "{verb}");
            assert!(
                !reply
                    .headers()
                    .contains_key(farhelm_proto::http::HOST_BUSY_HEADER)
            );
            let body = axum::body::to_bytes(reply.into_body(), 4096).await.unwrap();
            let text = String::from_utf8(body.to_vec()).unwrap();
            assert!(
                text.contains("being deleted") && text.contains("Retry in Hosts"),
                "{verb}: {text}"
            );
        }
    };
    assert!(manager.seal_is_pending(host));
    check().await;
    manager.sealed_outcome(host, Some("deletion failed".into()));
    drop(lock);
    assert!(manager.sealed_failed(host));
    check().await;
}

/// Provider validation and the transition share this locked registry snapshot.
/// Providers supply only their preconditions and the actual machine operation.
pub(crate) struct Change<'a> {
    pub(crate) manager: &'a ConnectionManager,
    pub(crate) row: &'a HostRow,
    op: LifecycleOp,
    still_allowed: &'a (dyn Fn() -> bool + Sync),
}

impl Change<'_> {
    /// Starting a stopped container is a Resume as far as the caller is concerned.
    pub(crate) fn is_resume(&self) -> bool {
        matches!(self.op, LifecycleOp::Resume)
    }

    /// Run after provider validation. The transition must wait for confirmation
    /// and distinguish an existing pause from a new pause observed mid-request.
    /// Every failure after withdrawal releases the hold, including a database
    /// error after a successful provider call.
    pub(crate) async fn perform(
        self,
        starting: bool,
        transition: impl std::future::Future<Output = anyhow::Result<Confirmation>>,
    ) -> anyhow::Result<()> {
        if !(self.still_allowed)() {
            tracing::debug!(host = self.row.id, op = ?self.op, "lifecycle request withdrawn before the connection hold");
            return Ok(());
        }
        let (manager, row, resume) = (self.manager, self.row, self.is_resume());
        let host = row.id;
        // Holding the actor replaces its status. Keep the observation in
        // case this is the same pause a viewer is still looking at.
        let previous = match manager.state(host) {
            Some(HostState::Suspended { observed_at, .. }) => Some(observed_at),
            _ => None,
        };
        let changing = HostState::EnvironmentChanging {
            starting,
            direction: if resume {
                LifecycleDirection::Resuming
            } else {
                LifecycleDirection::Suspending
            },
            requested_at: Some(unix_millis()),
            observed_at: None,
        };
        let held = !resume
            || !manager
                .status(host)
                .is_some_and(|status| status.state.is_connected());
        if held {
            manager.hold_connection(host, changing.clone()).await;
            manager.transport().release_shared_connections(row).await;
        }
        let result = async {
            let confirmed = transition.await?;
            if resume && confirmed.transition != Transition::AlreadyAtTarget && !held {
                // An external suspension may have left a stale client. Only a
                // no-op Resume should keep the current viewers attached.
                manager.hold_connection(host, changing).await;
                manager.transport().release_shared_connections(row).await;
            }
            self.record(confirmed, previous).await
        }
        .await;
        if !resume
            || !manager
                .status(host)
                .is_some_and(|status| status.state.is_connected())
        {
            manager.release_hold(host, result.is_err());
            if resume && result.is_ok() {
                let _ = manager.retry_now_with_fresh_window(host).await?;
            }
        }
        result
    }

    /// Publish the same pair we commit, before letting the actor probe again.
    /// Repeating Suspend cannot take credit for an external pause, or change
    /// the recorded cause of a pause the helm already knows about.
    async fn record(&self, confirmed: Confirmation, previous: Option<i64>) -> anyhow::Result<()> {
        let host = self.row.id;
        let mut observed_at = unix_millis();
        let suspension = match (self.op, confirmed.transition) {
            (LifecycleOp::Resume, _) | (LifecycleOp::Suspend(_), Transition::ChangedElsewhere) => {
                None
            }
            (LifecycleOp::Suspend(cause), Transition::Changed) => Some(EnvironmentSuspension {
                at: observed_at,
                cause,
            }),
            (LifecycleOp::Suspend(_), Transition::AlreadyAtTarget) => {
                // The actor can see Running between the registry read and parking.
                let seen = self.manager.running_seen_at(host);
                if let Some(at) = previous.filter(|&at| seen.is_none_or(|time| at >= time)) {
                    observed_at = at;
                }
                self.row
                    .environment_suspension
                    .filter(|saved| seen.is_none_or(|time| saved.at >= time))
            }
        };
        if !self
            .manager
            .store()
            .set_environment_suspension(host, suspension)
            .await?
        {
            return Err(crate::SupervisorError::helm(
                ErrorKind::Conflict,
                "This host is no longer in your list of hosts".into(),
            )
            .into());
        }
        if !self.is_resume() {
            self.manager
                .hold_connection(
                    host,
                    HostState::Suspended {
                        observed_at,
                        suspension,
                        resume_failed: confirmed
                            .resume_failed
                            .map(|detail| crate::manager::peer_text(&detail)),
                    },
                )
                .await;
        }
        Ok(())
    }
}
