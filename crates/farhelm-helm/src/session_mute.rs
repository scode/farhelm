//! End timed mutes on the helm, including when no window is open.
//!
//! The fleet feed already carries every write that can move the earliest
//! deadline. Subscribe before reading that deadline so a new mute cannot
//! land between the query and the wait.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::AppState;
use crate::manager::{HostState, HostStatus, RefreshHealth};
use crate::store::{MuteObservation, SessionKey};

/// Tokio's clock is monotonic. Recheck wall time while a deadline is armed
/// so a clock correction or suspend cannot leave a timed mute on for hours.
const MAX_DEADLINE_WAIT: Duration = Duration::from_secs(60);

/// Endpoints and the timer use one wall-clock unit for persisted deadlines.
pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|time| i64::try_from(time.as_millis()).ok())
        .unwrap_or(0)
}

/// Identity-less hosts carry their observations in memory. A durable
/// observation is read by the store under the mute transition's transaction.
pub(crate) fn live_observation(
    key: &SessionKey,
    status: Option<&HostStatus>,
) -> Option<MuteObservation> {
    status?
        .live_sessions
        .as_deref()?
        .iter()
        .find(|info| info.id == key.session_id)
        .map(MuteObservation::from)
}

/// The mark time a seen write records (R-ZYMSN): `at` (helm Unix seconds)
/// when the session's host is connected and its last session refresh
/// succeeded, and `None`, which keeps whatever mark time is stored, otherwise.
///
/// The mark time tells clients that every activity stamp before it was seen.
/// That holds only while the helm has the host's current activity. A host it
/// cannot reach may hold activity from before the mark that it has not
/// fetched, and so may a connected host whose first refresh after
/// reconnecting has not finished (just after a laptop wakes, say), was
/// discarded (R-7TRZ7), or whose refreshes are failing: the helm is then still
/// serving the old cached list. Activity like that must read as new output
/// once it arrives.
/// The activity stamp half of the mark is still written, since it names
/// activity the helm itself served. Shared by the Mark read route, the manual
/// Unmute and the timed mute expiry (R-5PHKR), so all of them draw the line
/// the same way.
pub(crate) fn seen_mark_time(status: &HostStatus, at: i64) -> Option<i64> {
    matches!(
        status.state,
        HostState::Connected {
            last_refresh: RefreshHealth::Ok { .. },
            ..
        }
    )
    .then_some(at)
}

/// Expire at the latest observed session state. The store rechecks each
/// deadline before it applies the seen stamp, so later choices win a race.
///
/// The seen mark time is the deadline's second, not `now`'s (R-5PHKR): after
/// a suspend or a helm restart the scan can run hours after the mute ended,
/// and dating the mark by the scan would make output from that gap read as
/// seen. For the same reason the store records no activity from after the
/// deadline (`HelmStore::unmute_session`). A host that is not connected gets
/// no mark time at all, for the reason [`seen_mark_time`] gives.
async fn expire(state: &AppState, now: i64) -> anyhow::Result<()> {
    for (key, deadline) in state.store.due_mutes(now).await? {
        let status = state.manager.status(key.host);
        let observed = live_observation(&key, status.as_ref());
        let marked_at = status
            .as_ref()
            .and_then(|status| seen_mark_time(status, deadline.div_euclid(1000)));
        if state
            .store
            .unmute_session(&key, Some(deadline), observed, marked_at)
            .await?
        {
            state.manager.events().bump();
        }
    }
    Ok(())
}

/// Ties the timer's lifetime to the helm's serve loop, including early returns.
pub(crate) struct ExpiryTask(tokio::task::JoinHandle<()>);

impl Drop for ExpiryTask {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl ExpiryTask {
    /// A mute whose deadline passed while the helm was down ends on startup.
    pub(crate) fn start(state: &Arc<AppState>) -> Self {
        let mut revisions = state.manager.events().subscribe();
        let state = Arc::downgrade(state);
        Self(tokio::spawn(async move {
            loop {
                revisions.borrow_and_update();
                let Some(state) = state.upgrade() else { return };
                let scan = async {
                    expire(&state, now_ms()).await?;
                    state.store.next_mute_deadline().await
                }
                .await;
                drop(state);
                let delay = match scan {
                    Ok(Some(deadline)) => Some(
                        Duration::from_millis(deadline.saturating_sub(now_ms()).max(0) as u64)
                            .min(MAX_DEADLINE_WAIT),
                    ),
                    Ok(None) => None,
                    Err(error) => {
                        tracing::warn!(%error, "session mute expiry scan failed");
                        Some(Duration::from_secs(5))
                    }
                };
                tokio::select! {
                    result = revisions.changed() => if result.is_err() { return },
                    () = wait_until_due(delay) => {}
                }
            }
        }))
    }
}

/// An indefinite mute never schedules a timer. Only a fleet revision can
/// wake that scan until a timed mute is stored.
async fn wait_until_due(delay: Option<Duration>) {
    match delay {
        Some(delay) => tokio::time::sleep(delay).await,
        None => std::future::pending::<()>().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rest_harness;

    /// A deadline that passed while the helm was down is settled on
    /// startup, even with no client connected and no new host activity.
    #[farhelm_testtrace::test]
    async fn startup_expires_a_due_mute_without_a_client() {
        let mut info = rest_harness::session("quiet", 1_700_000_000);
        info.last_activity_at = 1_700_000_090;
        let harness = rest_harness::helm_listing(vec![info.clone()]).await;
        let key = SessionKey::new(rest_harness::local_id(&harness.store).await, "quiet");
        let keys = std::slice::from_ref(&key);
        let deadline = now_ms() - 1;
        assert_eq!(
            harness
                .store
                .mute_session(&key, Some(deadline), None)
                .await
                .unwrap(),
            Some(true)
        );
        assert_eq!(
            harness.store.next_mute_deadline().await.unwrap(),
            Some(deadline)
        );
        let mut events = harness.manager.events().subscribe();
        let _task = ExpiryTask::start(&harness.state);
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                events.changed().await.unwrap();
                if harness.store.session_mutes(keys).await.unwrap()[&key]
                    .active()
                    .is_none()
                {
                    break;
                }
            }
        })
        .await
        .expect("the timer should publish the expired mute without an HTTP request");
        assert_eq!(
            harness.store.seen_activity(keys).await.unwrap()[&key],
            info.effective_activity()
        );
        assert_eq!(harness.store.next_mute_deadline().await.unwrap(), None);
    }

    /// Why: a mute that expires while the supervisor still holds back a
    /// working session's latest activity marks the older published stamp
    /// seen. Without a mark time from when the mute ended, the held activity,
    /// sampled before the mute ended and published after, would turn the
    /// session unread at once (R-QCJP5, R-ZYMSN). The mark time must be the
    /// deadline rather than when the timer ran: after a suspend or a helm
    /// restart the scan runs late, and output from that gap was never muted
    /// and never seen.
    ///
    /// Specified: an expiry scan an hour after a timed mute's deadline records
    /// the published stamp with the deadline's second as the mark time.
    #[farhelm_testtrace::test]
    async fn a_timed_expiry_dates_its_mark_by_the_deadline_not_the_scan() {
        let now = now_ms();
        let deadline = now - 3_600_000;
        let published = deadline.div_euclid(1000) - 120;
        let mut info = rest_harness::session("working", published - 600);
        info.last_activity_at = published;
        let harness = rest_harness::helm_listing(vec![info]).await;
        let key = SessionKey::new(rest_harness::local_id(&harness.store).await, "working");
        assert_eq!(
            harness
                .store
                .mute_session(&key, Some(deadline), None)
                .await
                .unwrap(),
            Some(true)
        );

        expire(&harness.state, now).await.unwrap();

        let record = harness
            .store
            .seen_records(std::slice::from_ref(&key))
            .await
            .unwrap()
            .remove(&key)
            .expect("the expiry marks the session seen");
        assert_eq!(
            record,
            crate::store::SeenRecord {
                activity_at: published,
                marked_at: Some(deadline.div_euclid(1000)),
            }
        );
    }

    /// Why: a session that worked on after its timed mute ended, while the
    /// helm's machine slept, looked read once the helm came back: the expiry
    /// marked everything known by then as seen, and the output of those hours
    /// went unnoticed (R-5PHKR).
    ///
    /// Specified, for an expiry scan an hour after the deadline: with
    /// activity dated after the deadline the record holds the deadline's
    /// second for both values, so the session reads unseen; a mark the user
    /// made after that activity is kept, and the session stays seen.
    #[farhelm_testtrace::test]
    async fn a_timed_expiry_leaves_output_after_the_deadline_unseen() {
        let now = now_ms();
        let deadline = now - 3_600_000;
        let ended = deadline.div_euclid(1000);
        let later = ended + 1_200;
        let rows = ["unseen", "marked"].map(|id| {
            let mut info = rest_harness::session(id, ended - 600);
            info.last_activity_at = later;
            info
        });
        let harness = rest_harness::helm_listing(rows.to_vec()).await;
        let local = rest_harness::local_id(&harness.store).await;
        let [unseen, marked] = ["unseen", "marked"].map(|id| SessionKey::new(local, id));
        for key in [&unseen, &marked] {
            assert_eq!(
                harness
                    .store
                    .mute_session(key, Some(deadline), None)
                    .await
                    .unwrap(),
                Some(true)
            );
        }
        harness
            .store
            .mark_seen_at(&marked, later, Some(later + 60))
            .await
            .unwrap();

        expire(&harness.state, now).await.unwrap();

        let records = harness
            .store
            .seen_records(&[unseen.clone(), marked.clone()])
            .await
            .unwrap();
        assert_eq!(
            records[&unseen],
            crate::store::SeenRecord {
                activity_at: ended,
                marked_at: Some(ended),
            }
        );
        assert_eq!(
            records[&marked],
            crate::store::SeenRecord {
                activity_at: later,
                marked_at: Some(later + 60),
            }
        );
        assert_eq!(harness.store.next_mute_deadline().await.unwrap(), None);
    }

    /// Why: a mark time vouches for every activity stamp before it, and a
    /// host the helm cannot reach may hold activity from before the deadline
    /// that has not been fetched yet; it must read as new once it arrives.
    ///
    /// Specified: a timed mute that expires while its host is unreachable
    /// still ends and records the cached stamp, but records no mark time.
    #[farhelm_testtrace::test]
    async fn a_timed_expiry_on_an_unreachable_host_records_no_mark_time() {
        let mut info = rest_harness::session("away", 1_700_000_000);
        info.last_activity_at = 1_700_000_090;
        let (builder, host) = rest_harness::FleetBuilder::new()
            .await
            .ssh(
                "user@breaks",
                rest_harness::HostScript {
                    identity: Some("mute-identity".into()),
                    sessions: vec![info.clone()],
                    ..rest_harness::HostScript::default()
                },
            )
            .await;
        let harness = builder.start().await;
        harness.await_refreshed(host).await;
        harness.fleet.take_down(host);
        harness
            .await_state(host, |state| state.phase() == "unreachable-reprobing")
            .await;
        let key = SessionKey::new(host, "away");
        let now = now_ms();
        assert_eq!(
            harness
                .store
                .mute_session(&key, Some(now - 1), None)
                .await
                .unwrap(),
            Some(true)
        );

        expire(&harness.state, now).await.unwrap();

        assert_eq!(harness.store.next_mute_deadline().await.unwrap(), None);
        assert_eq!(
            harness
                .store
                .seen_records(std::slice::from_ref(&key))
                .await
                .unwrap()
                .remove(&key),
            Some(crate::store::SeenRecord {
                activity_at: info.effective_activity(),
                marked_at: None,
            })
        );
    }
}
