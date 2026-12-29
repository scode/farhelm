//! Suspend quiet hosts whose provider opts in via [`ProviderKind::auto_suspend_when_idle`].
//! See R-AM9XZ for why the helm needs its own timer.
//! Time a quiet spell here, where the helm sees input, approvals and mutations.
//! A deadline authorizes one fresh read. Only that read can authorize Suspend.

use super::lifecycle::{self, LifecycleOp};
use crate::AppState;
use crate::manager::{self, HostState, HostStatus, RefreshHealth};
use crate::store::{CachedRow, HostId};
use farhelm_proto::{ProviderKind, SessionInfo, SuspendCause};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::{Id, JoinSet};
use tokio::time::{self, Instant};
use tracing::{debug, info, warn};

/// Known work or uncertainty keeps the whole host awake. This includes
/// children still running or unaccounted for while their parent waits, and
/// shell sessions. Typing in extra tabs resets the timer separately.
/// Jobs there can freeze, even a command running in the foreground
/// (R-AM9XZ, R-0AT2H).
///
/// Both the ordinary refresh and the final read use the supervisor's own
/// statuses. Unknown can inherit an old Idle in the cache, and the GUI
/// may show a blocked Running session as waiting.
pub(crate) fn sessions_block_idle<'a>(sessions: impl IntoIterator<Item = &'a SessionInfo>) -> bool {
    sessions
        .into_iter()
        .any(|session| session.reports_work() || session.activity_uncertain())
}

/// Keep evidence of every Off even when two preference saves share a feed
/// wake. The timer snapshots both counters together before queuing checks.
/// The duration itself still lives only in the preference row.
#[derive(Default)]
pub(crate) struct Policy(Mutex<Revision>);

#[derive(Clone, Copy, Default)]
struct Revision {
    saves: u64,
    resets: u64,
}

impl Policy {
    /// Publish the validated patch value after commit. Clearing the preference
    /// selects the default duration and leaves already elapsed time intact.
    pub(crate) fn saved(&self, minutes: Option<i64>) {
        let mut revision = self.0.lock().unwrap();
        revision.saves += 1;
        if minutes == Some(0) {
            revision.resets += 1;
        }
    }

    fn revision(&self) -> Revision {
        *self.0.lock().unwrap()
    }
}

/// Off is distinct from an unset preference. A failed read must never
/// substitute the default, since the saved choice might be Off.
async fn timeout(state: &AppState) -> anyhow::Result<Option<Duration>> {
    let minutes = state
        .store
        .preferences()
        .await?
        .idle_auto_suspend_minutes
        .unwrap_or(farhelm_proto::DEFAULT_IDLE_AUTO_SUSPEND_MINUTES);
    Ok((minutes != 0).then(|| Duration::from_secs(u64::from(minutes) * 60)))
}

/// Only a connected host whose latest refresh succeeded in full can accrue idle time.
/// A connected host can still be serving stale rows or a partial list.
/// In particular, a first refresh in flight cannot prove zero sessions.
fn healthy(state: &HostState, truncated: bool) -> bool {
    !truncated
        && matches!(
            state,
            HostState::Connected {
                last_refresh: RefreshHealth::Ok { .. },
                ..
            }
        )
}

/// The connection and activity generation bind a check to the quiet
/// spell that expired, even across a fast reconnect or a short mutation.
#[derive(Clone, Copy)]
struct Idle {
    host: HostId,
    revision: u64,
    incarnation: u64,
    generation: u64,
    since: Instant,
}

impl Idle {
    /// Re-read local state after any wait which might have let work start.
    /// Never wait on a terminal, or take its input lock while asking a host.
    fn current(&self, state: &AppState) -> Option<HostStatus> {
        let status = state.manager.status(self.host)?;
        let activity = state.manager.activity().snapshot(self.host);
        (status.incarnation == self.incarnation
            && status
                .kind
                .environment_provider()
                .is_some_and(ProviderKind::auto_suspend_when_idle)
            && healthy(&status.state, status.list_truncated)
            && !activity.listing_blocked
            && activity.in_flight == 0
            && activity.generation == self.generation
            && activity.last_activity.is_none_or(|at| at <= self.since)
            && !state.approvals.has_pending_for_host(self.host))
        .then_some(status)
    }

    /// Hold the ordinary provisioning lock across both the live read and
    /// the lifecycle operation, so the read cannot authorize a different
    /// machine. A competing operation wins without queuing a later Suspend.
    async fn check(self, state: &AppState) -> anyhow::Result<()> {
        let host = self.host;
        let manager = &state.manager;
        let Some(lock) = manager.try_host_provision_lock_for_idle(host) else {
            debug!(host, "host busy at idle expiry");
            return Ok(());
        };
        let due = |duration: Option<Duration>| duration.is_some_and(|d| self.since.elapsed() >= d);
        if state.idle_policy.revision().saves != self.revision || !due(timeout(state).await?) {
            return Ok(());
        }
        let Some(client) = self.current(state).and_then(|s| s.client) else {
            return Ok(());
        };
        let listing = time::timeout(
            manager::REFRESH_TIMEOUT,
            manager::drain_sessions(&client, host),
        )
        .await;
        if !matches!(&listing, Ok(Ok(rows)) if !rows.truncated && !rows.sealed
            && !sessions_block_idle(rows.sessions.iter().map(CachedRow::info)))
        {
            // The actor may still remember Idle. Require it to see a clean
            // list again before counting time, even if its cache won't change.
            if manager
                .status(host)
                .is_some_and(|s| s.incarnation == self.incarnation)
            {
                manager.activity().observe_listing(host, true);
            }
            listing??;
            debug!(host, "live listing did not confirm idle");
            return Ok(());
        }
        // Checking once after ListSessions still leaves the binding and
        // account-key reads. Repeat the synchronous part immediately before
        // the provider withdraws the connection. Only an idle preference
        // write invalidates this read, never activity on unrelated hosts.
        let still_allowed =
            || state.idle_policy.revision().saves == self.revision && self.current(state).is_some();
        if due(timeout(state).await?) && still_allowed() {
            info!(host, "requesting idle suspension");
            lifecycle::change_locked(
                manager,
                host,
                LifecycleOp::Suspend(SuspendCause::Idle),
                &lock,
                &still_allowed,
            )
            .await?;
        } else {
            debug!(host, "idle suspension cancelled during recheck");
        }
        Ok(())
    }
}

/// A refusal still finishes this host's attempt and starts its backoff.
type CheckResult = (HostId, anyhow::Result<()>);

/// Track each eligible host's quiet spell and allow at most one check per host.
/// Keep the old clock through a check in case a duration edit supersedes
/// it. All other attempts, including provider refusals, start fresh.
#[derive(Default)]
struct Timers {
    since: HashMap<HostId, Instant>,
    checking: HashMap<HostId, (Id, u64)>,
    resets: u64,
}

impl Timers {
    /// A panicking worker must not leave its host permanently excluded.
    fn finished(&mut self, state: &AppState, result: Result<CheckResult, tokio::task::JoinError>) {
        match result {
            Ok((host, outcome)) => {
                let (_, revision) = self.checking.remove(&host).expect("registered idle worker");
                // Off and activity have their own resets in schedule. If
                // only the duration changed, recompute the deadline there.
                if outcome.is_err() || state.idle_policy.revision().saves == revision {
                    self.since.remove(&host);
                }
                if let Err(error) = outcome {
                    warn!(host, error = %manager::peer_text(&format!("{error:#}")), "idle suspension failed");
                }
            }
            Err(error) => {
                warn!(%error, "idle suspension task failed");
                self.checking.retain(|host, (id, _)| {
                    if *id == error.id() {
                        self.since.remove(host);
                        false
                    } else {
                        true
                    }
                });
            }
        }
    }

    /// Keep elapsed time across changes of duration. Off discards it.
    /// Input only moves a deadline later, so the old wake is early enough.
    fn schedule(
        &mut self,
        state: &Arc<AppState>,
        revision: Revision,
        duration: Option<Duration>,
        checks: &mut JoinSet<CheckResult>,
    ) -> Option<Instant> {
        let snapshots = state.manager.snapshots();
        let registered: HashSet<_> = snapshots.iter().map(|s| s.id).collect();
        state.manager.activity().prune(&registered);
        if self.resets != revision.resets {
            self.since.clear();
            self.resets = revision.resets;
        }
        self.since.retain(|id, _| registered.contains(id));
        let Some(duration) = duration else {
            self.since.clear();
            return None;
        };
        let now = Instant::now();
        let mut next: Option<Instant> = None;
        for snapshot in snapshots {
            let host = snapshot.id;
            if self.checking.contains_key(&host)
                || !snapshot
                    .kind
                    .environment_provider()
                    .is_some_and(ProviderKind::auto_suspend_when_idle)
            {
                continue;
            }
            let activity = state.manager.activity().snapshot(host);
            if !healthy(&snapshot.state, snapshot.list_truncated)
                || activity.listing_blocked
                || activity.in_flight != 0
                || state.approvals.has_pending_for_host(host)
            {
                self.since.remove(&host);
                continue;
            }
            let since = self.since.entry(host).or_insert(now);
            if let Some(at) = activity.last_activity {
                *since = (*since).max(at);
            }
            let deadline = *since + duration;
            if deadline > now {
                next = Some(next.map_or(deadline, |t| t.min(deadline)));
                continue;
            }

            let idle = Idle {
                host,
                revision: revision.saves,
                since: *since,
                incarnation: snapshot.incarnation,
                generation: activity.generation,
            };
            let state = Arc::clone(state);
            let task = checks.spawn(async move { (host, idle.check(&state).await) });
            self.checking.insert(host, (task.id(), revision.saves));
        }
        next
    }
}

/// The serving loop owns the workers and cancels and joins them on quit.
/// Subscribe before the first scan. The feed coalesces changes, and the
/// activity tracker separately wakes us when invisible work ends.
pub(crate) async fn run(state: &Arc<AppState>, checks: &mut JoinSet<CheckResult>) {
    let mut revisions = state.manager.events().subscribe();
    let mut timers = Timers::default();
    loop {
        revisions.borrow_and_update();
        // Bind even a queued worker to the policy before this read. A
        // concurrent save invalidates the worker and wakes the next scan.
        let revision = state.idle_policy.revision();
        let next = match timeout(state).await {
            Ok(duration) => timers.schedule(state, revision, duration, checks),
            Err(error) => {
                warn!(%error, "could not read idle timeout");
                Some(Instant::now() + Duration::from_secs(60))
            }
        };
        tokio::select! {
            _ = revisions.changed() => {}
            _ = state.manager.activity().changed() => {}
            _ = async { time::sleep_until(next.expect("armed deadline")).await }, if next.is_some() => {}
            Some(result) = checks.join_next(), if !checks.is_empty() => timers.finished(state, result),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rest_harness::{Harness, session};
    use crate::tensorlake::hosts::test_support::{add_second_sandbox, running_sandbox};
    use farhelm_proto::{SessionStatus, TabInfo};

    const DEFAULT: Duration = Duration::from_secs(30 * 60);

    /// Plain Stop on a standalone sandbox doesn't exempt it from idle
    /// suspension. A container, even a session-owned one, stays up.
    #[farhelm_testtrace::test]
    fn idle_eligibility_is_a_provider_decision() {
        assert!(ProviderKind::Tensorlake.auto_suspend_when_idle());
        assert!(!ProviderKind::Podman.auto_suspend_when_idle());
    }

    /// A missing key makes the provider refuse before withdrawing the
    /// client. Even without a reconnect to reset it, the timer must back off.
    #[farhelm_testtrace::test]
    async fn a_provider_refusal_rearms_a_full_interval() {
        let (helm, host) = running_sandbox().await;
        helm.store
            .save_tensorlake_config(farhelm_proto::tensorlake::SaveSettings {
                clear_api_key: true,
                ..Default::default()
            })
            .await
            .map_err(|_| "could not clear fixture key")
            .unwrap();
        let mut checks = JoinSet::new();
        let mut timers = Timers::default();
        expire(&helm, &mut timers, &mut checks).await;
        let error = completed(&helm, host, &mut checks).await.unwrap_err();
        assert!(
            format!("{error:#}").contains("No Tensorlake API key"),
            "{error:#}"
        );
        timers.finished(&helm.state, Ok((host, Err(error))));
        assert_eq!(helm.fleet.host_requests(host), 2);
        assert!(helm.manager.state(host).unwrap().is_connected());
        time::pause();
        assert_eq!(
            timers.schedule(
                &helm.state,
                helm.state.idle_policy.revision(),
                Some(DEFAULT),
                &mut checks
            ),
            Some(Instant::now() + DEFAULT)
        );
        assert!(checks.is_empty());
        time::resume();
    }

    /// Exercise the real scheduler with virtual time only between scans.
    /// Running the database and transport under an auto-advancing clock
    /// could expire an RPC while its blocking work is still queued.
    async fn expire(helm: &Harness, timers: &mut Timers, checks: &mut JoinSet<CheckResult>) {
        let duration = timeout(&helm.state).await.unwrap();
        assert_eq!(duration, Some(DEFAULT));
        time::pause();
        let deadline = timers.schedule(
            &helm.state,
            helm.state.idle_policy.revision(),
            duration,
            checks,
        );
        assert_eq!(deadline, Some(Instant::now() + DEFAULT));
        assert!(checks.is_empty());
        time::advance(DEFAULT).await;
        timers.schedule(
            &helm.state,
            helm.state.idle_policy.revision(),
            duration,
            checks,
        );
        time::resume();
        assert!(
            !checks.is_empty(),
            "no checks spawned at expiry: {:?}",
            helm.manager.snapshots()
        );
    }

    /// Observe the worker's own decision. A failed check and a successful
    /// cancellation can both leave a connected host with no new attribution.
    async fn completed(
        helm: &Harness,
        host: HostId,
        checks: &mut JoinSet<CheckResult>,
    ) -> anyhow::Result<()> {
        let (finished, result) = time::timeout(Duration::from_secs(10), checks.join_next())
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "idle check for {host} stalled: {:?}",
                    helm.manager.state(host)
                )
            })
            .expect("no outstanding idle check")
            .expect("idle check panicked");
        assert_eq!(finished, host);
        result
    }

    /// The harness refreshes once at connection. Its next ListSessions
    /// belongs to the idle check, so the hold exposes the pre-Suspend gap.
    async fn await_recheck(helm: &Harness, host: HostId) {
        time::timeout(
            Duration::from_secs(10),
            helm.fleet.await_host_requests(host, 2),
        )
        .await
        .unwrap_or_else(|_| {
            panic!(
                "no live check for {host}: {:?}",
                helm.manager.status(host).map(|s| s.state)
            )
        });
        assert!(helm.manager.host_provision_lock_in_use(host));
    }

    /// A slow host cannot hold another's deadline. A zero-session host
    /// must still suspend, and shutdown must drop the other lock without
    /// waiting for its peer or issuing a second Suspend.
    #[farhelm_testtrace::test]
    async fn an_idle_host_suspends_while_another_check_waits_until_shutdown() {
        let (helm, slow) = running_sandbox().await;
        let other = add_second_sandbox(&helm).await;
        assert_eq!(helm.fleet.host_requests(slow), 1);
        let held = helm.fleet.hold_next_list(slow);
        let mut checks = JoinSet::new();
        expire(&helm, &mut Timers::default(), &mut checks).await;
        await_recheck(&helm, slow).await;
        completed(&helm, other, &mut checks).await.unwrap();
        let row = helm
            .store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|r| r.id == other)
            .unwrap();
        assert_eq!(
            row.environment_suspension.unwrap().cause,
            SuspendCause::Idle
        );
        assert!(matches!(
            helm.manager.state(other),
            Some(HostState::Suspended { .. })
        ));
        checks.shutdown().await;
        assert!(!helm.manager.host_provision_lock_in_use(slow));
        assert!(helm.manager.state(slow).unwrap().is_connected());
        drop(held);
    }

    /// A quiet parent doesn't prove its children are idle. A gap alone
    /// vetoes suspension until the driver can account for them again.
    #[farhelm_testtrace::test]
    fn background_work_and_gaps_each_veto_idle_suspend() {
        let mut row = session("parent", 100);
        row.status = SessionStatus::Waiting;
        assert!(!sessions_block_idle([&row]));
        row.has_background_work = true;
        assert!(sessions_block_idle([&row]));
        row.has_background_work = false;
        row.background_work_unknown = true;
        assert!(sessions_block_idle([&row]));
        row.status = SessionStatus::Idle;
        assert!(sessions_block_idle([&row]));
    }

    /// The cache still shows an empty host. Only a fresh, complete list
    /// can authorize suspension. A second Running or Unknown session must
    /// veto it even when the first is waiting with an extra shell tab.
    #[farhelm_testtrace::test]
    async fn the_live_listing_decides_whether_to_freeze_the_host() {
        for (status, truncated, eligible) in [
            (SessionStatus::Running, false, false),
            (SessionStatus::Unknown, false, false),
            (SessionStatus::Idle, false, true),
            (SessionStatus::Waiting, true, false),
            (SessionStatus::Waiting, false, true),
            (SessionStatus::Exited { exit_code: Some(0) }, false, true),
            (
                SessionStatus::Error {
                    detail: "failed".into(),
                    failed_run: None,
                    agent_ended: false,
                },
                false,
                true,
            ),
            (SessionStatus::Interrupted, false, true),
        ] {
            // A second half-hour on one fixture would also wake the
            // harness's hourly refresh, racing the deliberate stale cache.
            let (helm, host) = running_sandbox().await;
            let requests = helm.fleet.host_requests(host);
            helm.fleet.edit(host, |script| {
                let mut waiting = session("waiting", 100);
                waiting.status = SessionStatus::Waiting;
                waiting.tabs.push(TabInfo {
                    id: "shell".into(),
                    number: None,
                });
                let mut other = session("other", 101);
                other.status = status.clone();
                script.sessions = vec![waiting, other];
                script.truncated = truncated;
            });
            let mut checks = JoinSet::new();
            expire(&helm, &mut Timers::default(), &mut checks).await;
            completed(&helm, host, &mut checks).await.unwrap();
            assert_eq!(helm.fleet.host_requests(host), requests + 1);
            assert_eq!(
                matches!(helm.manager.state(host), Some(HostState::Suspended { .. })),
                eligible,
                "live listing with {status:?}, truncated={truncated}"
            );
        }
    }

    /// A veto seen only on the expiry read must outlast the worker. The
    /// actor still remembers an empty host and sees the same empty list
    /// after work ends, so there needn't be a cache change to restart time.
    #[farhelm_testtrace::test]
    async fn a_live_veto_waits_for_a_clean_refresh_before_counting_again() {
        for case in ["running", "truncated", "sealed", "duplicate"] {
            let (helm, host) = running_sandbox().await;
            helm.fleet.edit(host, |script| match case {
                "running" => {
                    let mut agent = session("active", 1);
                    agent.status = SessionStatus::Running;
                    script.sessions.push(agent);
                }
                "truncated" => script.truncated = true,
                "sealed" => script.sealed = true,
                _ => script.sessions = vec![session("duplicate", 1), session("duplicate", 1)],
            });
            let mut timers = Timers::default();
            let mut checks = JoinSet::new();
            expire(&helm, &mut timers, &mut checks).await;
            let result = completed(&helm, host, &mut checks).await;
            assert_eq!(result.is_err(), case == "duplicate", "{case}: {result:?}");
            timers.finished(&helm.state, Ok((host, result)));
            assert!(
                helm.manager.activity().snapshot(host).listing_blocked,
                "{case}"
            );
            assert_eq!(
                timers.schedule(
                    &helm.state,
                    helm.state.idle_policy.revision(),
                    Some(DEFAULT),
                    &mut checks
                ),
                None
            );
            time::pause();
            time::advance(Duration::from_secs(20)).await;
            time::resume();
            helm.fleet.edit(host, |script| {
                script.sessions.clear();
                script.truncated = false;
                script.sealed = false;
            });
            time::timeout(Duration::from_secs(10), helm.refresh_to_completion(host))
                .await
                .unwrap_or_else(|_| {
                    panic!("refresh stalled for {host}: {:?}", helm.manager.state(host))
                });
            assert!(!helm.manager.activity().snapshot(host).listing_blocked);
            time::pause();
            assert_eq!(
                timers.schedule(
                    &helm.state,
                    helm.state.idle_policy.revision(),
                    Some(DEFAULT),
                    &mut checks
                ),
                Some(Instant::now() + DEFAULT)
            );
            time::resume();
            assert!(checks.is_empty());
        }
    }

    /// Use the real PUT for both write paths so a test cannot bypass
    /// revision publication by changing only the backing store.
    async fn save_minutes(helm: &Harness, minutes: u32, consent: bool) {
        use tower::ServiceExt;
        let mut patch = serde_json::json!({"idle_auto_suspend_minutes": minutes});
        if consent {
            patch["tunnel_consent"] = false.into();
        }
        let request = axum::http::Request::builder()
            .method("PUT")
            .uri("/api/preferences")
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(patch.to_string()))
            .unwrap();
        let response = helm.router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::NO_CONTENT);
    }

    /// A mutation that both starts and finishes while the list is out is
    /// just as important as one still outstanding. Input has no fleet wake,
    /// but must still restart the full idle interval. Turning the feature
    /// off must also revoke the pending decision.
    #[farhelm_testtrace::test]
    async fn late_activity_or_disabling_cancels_a_clean_listing() {
        for action in ["input", "mutation", "off", "raised", "lowered"] {
            let (helm, host) = running_sandbox().await;
            let held = helm.fleet.hold_next_list(host);
            let mut checks = JoinSet::new();
            let mut timers = Timers::default();
            expire(&helm, &mut timers, &mut checks).await;
            let start = timers.since[&host];
            await_recheck(&helm, host).await;
            match action {
                "input" => helm.manager.activity().record(host),
                "mutation" => drop(helm.manager.activity().mutation(host)),
                "raised" => save_minutes(&helm, 60, false).await,
                "lowered" => save_minutes(&helm, 15, false).await,
                _ => save_minutes(&helm, 0, false).await,
            }
            held.send(()).unwrap();
            completed(&helm, host, &mut checks).await.unwrap();
            timers.finished(&helm.state, Ok((host, Ok(()))));
            assert!(helm.manager.state(host).unwrap().is_connected(), "{action}");
            assert!(!helm.manager.host_provision_lock_in_use(host));
            // A changed duration supersedes the check, not the elapsed time.
            let duration = timeout(&helm.state).await.unwrap();
            let next = timers.schedule(
                &helm.state,
                helm.state.idle_policy.revision(),
                duration,
                &mut checks,
            );
            match action {
                "input" => {
                    let input_at = helm
                        .manager
                        .activity()
                        .snapshot(host)
                        .last_activity
                        .unwrap();
                    assert!(input_at > start);
                    assert!(next.unwrap() >= input_at + DEFAULT);
                }
                "raised" => assert_eq!(next, Some(start + DEFAULT * 2)),
                "lowered" => {
                    assert_eq!(checks.len(), 1);
                    completed(&helm, host, &mut checks).await.unwrap();
                    assert!(matches!(
                        helm.manager.state(host),
                        Some(HostState::Suspended { .. })
                    ));
                }
                _ => assert!(checks.is_empty()),
            }
        }
    }

    /// Even a clean live listing goes stale during provider validation.
    /// Exercise both preference save paths. The timer has already read
    /// the duration for the last time, so only the revision can stop it.
    #[farhelm_testtrace::test]
    async fn activity_or_a_completed_save_still_cancels_during_validation() {
        for action in ["input", "off", "off with consent"] {
            let (helm, host) = running_sandbox().await;
            let provider = helm.manager.providers().tensorlake_test.as_ref().unwrap();
            let entered = provider.hold_validation();
            let mut checks = JoinSet::new();
            expire(&helm, &mut Timers::default(), &mut checks).await;
            let release = time::timeout(Duration::from_secs(10), entered)
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "validation never started for {host}: {:?}",
                        helm.manager.state(host)
                    )
                })
                .expect("provider dropped the validation gate");
            assert!(helm.manager.host_provision_lock_in_use(host));
            assert!(helm.manager.state(host).unwrap().is_connected());
            if action == "input" {
                helm.manager.activity().record(host);
            } else {
                save_minutes(&helm, 0, action == "off with consent").await;
                assert_eq!(timeout(&helm.state).await.unwrap(), None);
            }
            release.send(()).unwrap();
            completed(&helm, host, &mut checks).await.unwrap();
            assert!(helm.manager.state(host).unwrap().is_connected(), "{action}");
            assert!(!helm.manager.host_provision_lock_in_use(host));
        }
    }

    /// Both saves can precede the next fleet wake. Even a worker using a
    /// preference read from before them must lose its old authorization.
    #[farhelm_testtrace::test]
    async fn off_then_enabled_invalidates_a_queued_expiry_between_scans() {
        for consent in [false, true] {
            let (helm, host) = running_sandbox().await;
            let mut timers = Timers::default();
            let mut checks = JoinSet::new();
            let old = helm.state.idle_policy.revision();
            let deadline = timers
                .schedule(&helm.state, old, Some(DEFAULT), &mut checks)
                .unwrap();
            time::pause();
            time::advance(DEFAULT).await;
            time::resume();
            assert!(deadline <= Instant::now());
            save_minutes(&helm, 0, consent).await;
            save_minutes(&helm, 15, false).await;
            timers.schedule(&helm.state, old, Some(DEFAULT), &mut checks);
            assert_eq!(checks.len(), 1);
            completed(&helm, host, &mut checks).await.unwrap();
            timers.finished(&helm.state, Ok((host, Ok(()))));
            assert_eq!(helm.fleet.host_requests(host), 1);
            assert!(helm.manager.state(host).unwrap().is_connected());
            let duration = timeout(&helm.state).await.unwrap();
            assert_eq!(duration, Some(DEFAULT / 2));
            time::pause();
            assert_eq!(
                timers.schedule(
                    &helm.state,
                    helm.state.idle_policy.revision(),
                    duration,
                    &mut checks
                ),
                Some(Instant::now() + DEFAULT / 2)
            );
            time::resume();
            assert!(checks.is_empty());
        }
    }

    /// Changing the timeout moves the deadline relative to the same
    /// quiet spell. Off clears it, so enabling it again starts afresh.
    #[farhelm_testtrace::test]
    async fn duration_changes_reuse_elapsed_time_until_turned_off() {
        let (helm, _) = running_sandbox().await;
        let mut checks = JoinSet::new();
        let mut timers = Timers::default();
        time::pause();
        let start = Instant::now();
        assert_eq!(
            timers.schedule(
                &helm.state,
                helm.state.idle_policy.revision(),
                Some(DEFAULT),
                &mut checks
            ),
            Some(start + DEFAULT)
        );
        time::advance(Duration::from_secs(120)).await;
        for duration in [DEFAULT * 2, DEFAULT / 2] {
            assert_eq!(
                timers.schedule(
                    &helm.state,
                    helm.state.idle_policy.revision(),
                    Some(duration),
                    &mut checks
                ),
                Some(start + duration)
            );
        }
        assert_eq!(
            timers.schedule(
                &helm.state,
                helm.state.idle_policy.revision(),
                None,
                &mut checks
            ),
            None
        );
        assert_eq!(
            timers.schedule(
                &helm.state,
                helm.state.idle_policy.revision(),
                Some(DEFAULT),
                &mut checks
            ),
            Some(Instant::now() + DEFAULT)
        );
        assert!(checks.is_empty());
        time::resume();
    }
}
