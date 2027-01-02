//! Policy proofs use an injected clock; outbound proofs use owned loopback
//! servers and request-arrival oracles. No test changes process configuration.

use super::*;
use crate::rest_harness::{FleetBuilder, Harness, HostScript, session};
use axum::{
    body::Body,
    http::{HeaderMap, Request},
};
use farhelm_proto::ntfy::Priority;
use std::sync::Mutex;
use tokio::sync::watch;
use tower::ServiceExt;

const TOPIC: &str = "private-topic-marker";
const TOKEN: &str = "private-token-marker";
const TITLE: &str = "private-title-marker";

/// The session the delivery tests' alerts are about. Only its key matters to the sender; the alert names the title.
const SESSION: &str = "sess-alerted";

/// A waiting spell of [`SESSION`] titled [`TITLE`] that settled just now, for queueing a waiting alert directly.
fn settled_now() -> Settled {
    Settled {
        agent_instance: None,
        id: SESSION.into(),
        title: TITLE.into(),
        since: Instant::now(),
    }
}

/// Pure evidence with a distinct title makes accidental id/body substitution visible.
fn observation(id: &str, status: SessionStatus) -> Observation {
    Observation {
        agent_instance: None,
        launch: farhelm_proto::LaunchOrder::Known(1),
        id: id.into(),
        title: format!("title {id}"),
        status,
    }
}

/// A host chooses its session IDs, and one may hold characters that the log's formatter prints as they are and that
/// change how the rest of the line reads, so that an entry seems to concern another session (R-RJVZX).
///
/// Specified: of the three entries that a waiting session makes (already waiting at the baseline, a wait started, and a
/// wait settled), each shows such an ID with its escape. The alert keeps the ID as the host sent it.
#[farhelm_testtrace::test]
fn waiting_entries_escape_the_session_id() {
    const ID: &str = "alpha\u{202e}beta";
    let events = crate::test_capture::current();
    let now = Instant::now();
    let waiting = [observation(ID, SessionStatus::Waiting)];

    let mut at_baseline = Policy::default();
    assert!(at_baseline.observe(&waiting, now, true).is_empty());

    let mut policy = Policy::default();
    assert!(policy.observe(&[], now, true).is_empty());
    assert!(policy.observe(&waiting, now, true).is_empty());
    let settled = policy.observe(&waiting, now + SETTLE, true);
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0].id, ID);

    for message in [
        "session already waiting at the baseline",
        "waiting spell started",
        "waiting spell settled",
    ] {
        let logged = crate::test_capture::matching(&events, message);
        assert_eq!(logged.len(), 1, "{message}");
        assert_eq!(
            logged[0].field("session"),
            Some(r#""alpha\u{202e}beta""#),
            "{message}"
        );
    }
}

/// A restart/reconnect suppresses sessions already waiting, while a new session
/// first appearing after that baseline still gets one settled alert.
#[farhelm_testtrace::test]
fn baseline_and_new_waiting_session() {
    let now = Instant::now();
    let mut policy = Policy::default();
    let baseline = observation("old", SessionStatus::Waiting);
    assert!(policy.observe(&[baseline], now, true).is_empty());
    assert!(
        policy
            .observe(
                &[observation("old", SessionStatus::Waiting)],
                now + SETTLE,
                true
            )
            .is_empty()
    );
    let list = [
        observation("old", SessionStatus::Waiting),
        observation("new", SessionStatus::Waiting),
    ];
    assert!(policy.observe(&list, now + SETTLE, true).is_empty());
    assert_eq!(
        policy.observe(&list, now + SETTLE * 2, true),
        vec!["title new"]
    );
    assert!(policy.observe(&list, now + SETTLE * 3, true).is_empty());
    assert!(
        Policy::default()
            .observe(&list, now + SETTLE * 4, true)
            .is_empty()
    );
}

/// Flickering readings never alert; settled waiting alerts exactly once, and
/// leaving/re-entering starts a separate spell with its own settle boundary.
#[farhelm_testtrace::test]
fn settle_flicker_and_reentry() {
    let now = Instant::now();
    let mut policy = Policy::default();
    let running = [observation("one", SessionStatus::Running)];
    let waiting = [observation("one", SessionStatus::Waiting)];
    assert!(policy.observe(&running, now, true).is_empty());
    assert!(policy.observe(&waiting, now, true).is_empty());
    assert!(
        policy
            .observe(&waiting, now + SETTLE - Duration::from_nanos(1), true)
            .is_empty()
    );
    assert!(policy.observe(&running, now + SETTLE, true).is_empty());
    assert!(policy.observe(&waiting, now + SETTLE, true).is_empty());
    assert_eq!(
        policy.observe(&waiting, now + SETTLE * 2, true),
        vec!["title one"]
    );
    assert!(policy.observe(&waiting, now + SETTLE * 3, true).is_empty());
    assert!(policy.observe(&running, now + SETTLE * 3, true).is_empty());
    assert!(policy.observe(&waiting, now + SETTLE * 3, true).is_empty());
    assert_eq!(
        policy.observe(&waiting, now + SETTLE * 4, true),
        vec!["title one"]
    );
}

/// The deadline the host loop schedules a refresh for is the earliest pending
/// spell's settling time, and there is none before the baseline, once every
/// spell has alerted, once waiting ends, or while waiting alerts are off. Why
/// it matters: with the backstop poll at thirty seconds, this deadline is what
/// keeps the alert at R-5M4P1's three seconds; a deadline that stayed after its
/// spell was handled, or with alerts off, would make the loop refresh for
/// nothing.
#[farhelm_testtrace::test]
fn next_deadline_is_the_earliest_pending_spell_settling_time() {
    let now = Instant::now();
    let mut policy = Policy::default();
    assert_eq!(policy.next_deadline(), None, "nothing observed yet");
    let baseline = [observation("old", SessionStatus::Waiting)];
    assert!(policy.observe(&baseline, now, true).is_empty());
    assert_eq!(
        policy.next_deadline(),
        None,
        "a baseline spell is already handled"
    );

    let waiting = |id: &str| observation(id, SessionStatus::Waiting);
    assert!(policy.observe(&[waiting("first")], now, true).is_empty());
    let later = now + SETTLE / 3;
    assert!(
        policy
            .observe(&[waiting("first"), waiting("second")], later, true)
            .is_empty()
    );
    assert_eq!(
        policy.next_deadline(),
        Some(now + SETTLE),
        "the earliest spell"
    );

    assert_eq!(
        policy.observe(&[waiting("first"), waiting("second")], now + SETTLE, true),
        vec!["title first"]
    );
    assert_eq!(
        policy.next_deadline(),
        Some(later + SETTLE),
        "the next spell"
    );

    let resolved = [
        waiting("first"),
        observation("second", SessionStatus::Running),
    ];
    assert!(
        policy
            .observe(&resolved, now + SETTLE + Duration::from_secs(1), true)
            .is_empty()
    );
    assert_eq!(
        policy.next_deadline(),
        None,
        "a spell that ended has no deadline"
    );

    // With waiting alerts off the policy keeps no spells, so no deadline
    // wakes the host for an alert that would not be sent.
    let fresh = now + SETTLE * 4;
    assert!(
        policy
            .observe(&[waiting("first"), waiting("third")], fresh, true)
            .is_empty()
    );
    assert!(policy.next_deadline().is_some(), "premise: a pending spell");
    assert!(policy.observe(&[waiting("third")], fresh, false).is_empty());
    assert_eq!(policy.next_deadline(), None, "alerts off: no deadline");
}

/// The host loop arms its wake on the earliest deadline after the refresh it
/// just ran. A spell whose session went on to read Unknown stays pending past
/// its deadline (Unknown adds no evidence), and if that overdue deadline were
/// taken as the minimum and then discarded, a second session's fresh spell
/// would get no wake and its alert would slip to the thirty-second poll.
#[farhelm_testtrace::test]
fn an_overdue_spell_does_not_hide_a_later_deadline() {
    let now = Instant::now();
    let mut policy = Policy::default();
    assert!(policy.observe(&[], now, true).is_empty(), "empty baseline");
    let stuck_since = now + Duration::from_secs(1);
    assert!(
        policy
            .observe(
                &[observation("stuck", SessionStatus::Waiting)],
                stuck_since,
                true
            )
            .is_empty()
    );
    let refreshed = stuck_since + SETTLE + Duration::from_secs(5);
    let fleet = [
        observation("stuck", SessionStatus::Unknown),
        observation("fresh", SessionStatus::Waiting),
    ];
    assert!(policy.observe(&fleet, refreshed, true).is_empty());
    assert_eq!(
        policy.next_deadline(),
        Some(stuck_since + SETTLE),
        "premise: the Unknown session's spell is still pending and overdue"
    );
    assert_eq!(
        policy.next_deadline_after(refreshed),
        Some(refreshed + SETTLE),
        "the fresh spell's deadline is armed despite the overdue one"
    );
    assert_eq!(
        policy.next_deadline_after(refreshed + SETTLE),
        None,
        "a deadline at the bound itself is not after it"
    );
}

/// Unknown is absence of new evidence, including at the settle boundary; exited
/// and removed sessions cancel pending spells rather than leaving delayed work.
#[farhelm_testtrace::test]
fn unknown_exit_and_removal() {
    let now = Instant::now();
    let mut policy = Policy::default();
    policy.observe(&[], now, true);
    policy.observe(&[observation("one", SessionStatus::Waiting)], now, true);
    assert!(
        policy
            .observe(
                &[observation("one", SessionStatus::Unknown)],
                now + SETTLE,
                true
            )
            .is_empty()
    );
    assert_eq!(
        policy.observe(
            &[observation("one", SessionStatus::Waiting)],
            now + SETTLE,
            true
        ),
        vec!["title one"]
    );
    policy.observe(
        &[observation("two", SessionStatus::Waiting)],
        now + SETTLE,
        true,
    );
    policy.observe(
        &[observation(
            "two",
            SessionStatus::Exited { exit_code: Some(0) },
        )],
        now + SETTLE * 2,
        true,
    );
    assert!(
        policy
            .observe(
                &[observation("two", SessionStatus::Waiting)],
                now + SETTLE * 2,
                true
            )
            .is_empty()
    );
    policy.observe(&[], now + SETTLE * 3, true);
    assert!(
        policy
            .observe(
                &[observation("two", SessionStatus::Waiting)],
                now + SETTLE * 4,
                true
            )
            .is_empty()
    );
}

/// With alerts off, spells used to keep settling and be marked handled while the sender dropped their alerts. Off now
/// keeps no evidence, and turning alerts on is a fresh baseline, as after a reconnect (the plan
/// `agent-blocked-notifications`). Specified: a session that waits past the settle time while alerts are off returns
/// nothing; once they are on, the first listing is the baseline (the session still waiting gets no alert for this
/// wait), a session that starts waiting after it alerts once it has waited the settle time, and the first session
/// alerts again after it stops waiting and waits anew.
#[farhelm_testtrace::test]
fn alerts_off_keep_no_evidence_and_turning_them_on_is_a_fresh_baseline() {
    let now = Instant::now();
    let mut policy = Policy::default();
    let waiting = [observation("one", SessionStatus::Waiting)];
    assert!(policy.observe(&[], now, true).is_empty());
    assert!(policy.observe(&waiting, now, false).is_empty());
    assert!(policy.observe(&waiting, now + SETTLE * 2, false).is_empty());
    assert!(policy.observe(&waiting, now + SETTLE * 3, true).is_empty());
    assert!(
        policy.observe(&waiting, now + SETTLE * 5, true).is_empty(),
        "the wait under way when alerts came on is the baseline's"
    );
    let both = [
        observation("one", SessionStatus::Waiting),
        observation("two", SessionStatus::Waiting),
    ];
    assert!(policy.observe(&both, now + SETTLE * 5, true).is_empty());
    assert_eq!(
        policy.observe(&both, now + SETTLE * 6, true),
        vec!["title two"]
    );
    let one_running = [
        observation("one", SessionStatus::Running),
        observation("two", SessionStatus::Waiting),
    ];
    assert!(
        policy
            .observe(&one_running, now + SETTLE * 6, true)
            .is_empty()
    );
    assert!(policy.observe(&both, now + SETTLE * 7, true).is_empty());
    assert_eq!(
        policy.observe(&both, now + SETTLE * 8, true),
        vec!["title one"]
    );
}

/// The fleet window drops excess immediately and carries its count only into
/// the next admitted alert. Both the minute boundary and one-log rule are pinned.
#[farhelm_testtrace::test]
fn fleet_rate_boundary_and_count() {
    let capture = crate::test_capture::current();
    let now = Instant::now();
    let mut window = RateWindow::new(now);
    for _ in 0..PER_MINUTE {
        assert_eq!(window.admit(now), Some(0));
    }
    assert_eq!(window.admit(now), None);
    assert_eq!(window.admit(now + Duration::from_secs(59)), None);
    assert_eq!(
        crate::test_capture::matching(&capture, "rate cap reached").len(),
        1
    );
    assert_eq!(window.admit(now + Duration::from_secs(60)), Some(2));
    for _ in 1..PER_MINUTE {
        assert_eq!(window.admit(now + Duration::from_secs(60)), Some(0));
    }
    assert_eq!(window.admit(now + Duration::from_secs(60)), None);
    assert_eq!(
        crate::test_capture::matching(&capture, "rate cap reached").len(),
        2
    );
}

/// Body fields are free of controls and of the invisible or reordering
/// characters the shared presentation list names, and capped by Unicode
/// characters, not bytes; a folder-derived title is preserved rather than
/// classified as a forbidden path. The bidirectional override matters because
/// an agent sets its own title, and an override in it could make the phone's
/// alert read as if it named another host.
#[farhelm_testtrace::test]
fn titles_are_bounded_without_rewriting_their_meaning() {
    assert_eq!(clean_text("a\n\r\t\u{7f}b"), "ab");
    assert_eq!(clean_text("a\u{202E}b\u{200B}c\u{2066}d"), "abcd");
    assert_eq!(clean_text("café ❤️"), "café ❤️");
    assert_eq!(clean_text(&"界".repeat(300)).chars().count(), 200);
    assert_eq!(clean_text("/project/work"), "/project/work");
}

/// Each request is observed whole before the stand-in decides how to answer.
#[derive(Clone)]
struct Received {
    method: String,
    path: String,
    headers: HeaderMap,
    body: String,
}
#[derive(Clone, Copy)]
/// Response branches distinguish accepted bytes, untrusted refusal bodies,
/// a forbidden redirect, a request whose completion requires timeout, and a
/// first request that stays unanswered until the test releases it.
enum Answer {
    Success,
    Refuse(StatusCode),
    Redirect,
    Hang,
    /// Every request succeeds, the first only once [`StandIn::release`] is notified: a slow send that ends when the
    /// test says so, instead of by waiting out [`SEND_TIMEOUT`]. That timeout still runs, in real time, so a test
    /// checks before the release that the sender has not given up and gone on.
    HoldFirst,
}

/// An owned endpoint with an arrival oracle; Drop aborts the server on failures
/// too, so a refused or stalled send cannot leave a fixture listener behind.
struct StandIn {
    server_url: String,
    received: Arc<Mutex<Vec<Received>>>,
    arrivals: watch::Receiver<usize>,
    /// Lets [`Answer::HoldFirst`]'s first request be answered.
    release: Arc<tokio::sync::Notify>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for StandIn {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl StandIn {
    /// Wait for actual request bytes, rather than treating a completed client
    /// spawn or elapsed delay as proof the server entered its stalled branch.
    async fn arrived(&mut self, count: usize) {
        tokio::time::timeout(
            Duration::from_secs(10),
            self.arrivals.wait_for(|n| *n >= count),
        )
        .await
        .expect("stand-in did not receive request")
        .expect("server arrival channel closed");
        assert!(
            !self.task.is_finished(),
            "stand-in died after recording a request"
        );
    }
}

/// Port 0 isolates the test from other executors. Refusals deliberately contain
/// private text in their body so a failure proof detects accidental body echoing.
async fn stand_in(answer: Answer) -> StandIn {
    let received: Arc<Mutex<Vec<Received>>> = Arc::default();
    let record = received.clone();
    let (arrivals, watch_arrivals) = watch::channel(0usize);
    let release = Arc::new(tokio::sync::Notify::new());
    let released = Arc::clone(&release);
    let app = axum::Router::new().fallback(move |request: axum::extract::Request| {
        let record = record.clone();
        let released = Arc::clone(&released);
        let arrivals = arrivals.clone();
        async move {
            let method = request.method().to_string();
            let path = request.uri().path().to_string();
            let headers = request.headers().clone();
            let body = axum::body::to_bytes(request.into_body(), 8192)
                .await
                .unwrap();
            let count = {
                let mut record = record.lock().unwrap();
                record.push(Received {
                    method,
                    path,
                    headers,
                    body: String::from_utf8(body.to_vec()).unwrap(),
                });
                record.len()
            };
            arrivals.send_replace(count);
            match answer {
                Answer::Success => StatusCode::OK.into_response(),
                Answer::Refuse(status) => {
                    // Echo the actual request, which carries a session title only for background alerts.
                    let echo = String::from_utf8_lossy(&body);
                    (
                        status,
                        format!(
                            "access denied\r\n\u{202e}{TOPIC} {TOKEN} {echo} {}",
                            "x".repeat(10_000)
                        ),
                    )
                        .into_response()
                }
                Answer::Redirect => {
                    (StatusCode::TEMPORARY_REDIRECT, [("location", "/elsewhere")]).into_response()
                }
                Answer::Hang => std::future::pending::<Response>().await,
                Answer::HoldFirst => {
                    if count == 1 {
                        released.notified().await;
                    }
                    StatusCode::OK.into_response()
                }
            }
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    StandIn {
        server_url: format!("http://{addr}/prefix"),
        received,
        arrivals: watch_arrivals,
        release,
        task,
    }
}

/// No proxy or ambient configuration participates in loopback endpoint proofs.
fn client() -> reqwest::Client {
    client_builder().no_proxy().build().unwrap()
}
/// A realistic configuration with distinct private markers; changing only one
/// field lets tests separate saved state from an unsaved request draft.
///
/// No grace period, so an alert goes out as soon as the sender takes it: the
/// delivery tests here wait on a real stand-in server and must not also wait
/// out ten seconds. The grace period has tests of its own.
fn save(server: &str, token: Option<&str>, enabled: bool) -> SaveSettings {
    SaveSettings {
        notify_waiting: Some(true),
        notify_blocked: Some(true),
        custom_blocked_criteria: None,
        ask_agents_when_blocked: None,
        grace_period_secs: Some(0),
        quiet_hours: None,
        enabled,
        server_url: server.into(),
        topic: TOPIC.into(),
        priority: Priority::Urgent,
        token: token.map(str::to_string),
    }
}
/// Offline host actors plus an explicitly injected outbound client keep route
/// proofs independent of any live session or user notification subscription.
async fn helm() -> Harness {
    FleetBuilder::new()
        .await
        .ntfy_client(client())
        .start()
        .await
}
/// Exercise the real protected router with the harness's accepted Host header.
/// JSON bodies are built as values so malformed-field tests vary types safely.
fn request(method: &str, path: &str, body: serde_json::Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}
/// Bound retained API text independently of the server's own body limit.
async fn text(response: Response) -> String {
    String::from_utf8(
        axum::body::to_bytes(response.into_body(), 16384)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

/// The API preserves, replaces and clears a token without ever returning it.
/// Reopening the database proves this is helm configuration, not only memory.
#[farhelm_testtrace::test]
async fn settings_secret_lifecycle_and_persistence() {
    let harness = helm().await;
    let before = text(
        harness
            .router()
            .oneshot(request("GET", "/api/ntfy-alerts", serde_json::Value::Null))
            .await
            .unwrap(),
    )
    .await;
    assert!(before.contains("https://ntfy.sh") && before.contains("\"enabled\":false"));
    for (replacement, present) in [(Some(TOKEN), true), (None, true), (Some(""), false)] {
        let body = serde_json::to_value(save("https://ntfy.sh", replacement, true)).unwrap();
        let response = harness
            .router()
            .oneshot(request("PUT", "/api/ntfy-alerts", body))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = text(response).await;
        assert!(!body.contains(TOKEN));
        assert_eq!(
            serde_json::from_str::<Settings>(&body).unwrap().token_set,
            present
        );
        let config = harness.store.ntfy_config().await.unwrap();
        assert_eq!(
            config.token.as_deref(),
            if present { Some(TOKEN) } else { None }
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("helm.db");
    let store = HelmStore::open(&path).await.unwrap();
    store
        .save_ntfy_config(save("https://ntfy.sh", Some(TOKEN), true))
        .await
        .ok()
        .unwrap();
    drop(store);
    let reopened = HelmStore::open(&path).await.unwrap();
    assert_eq!(
        reopened.ntfy_config().await.unwrap().token.as_deref(),
        Some(TOKEN)
    );
}

/// The host refresh decides whether to track waiting spells from the store's cache, never from the database, so the
/// cache must follow every save and survive a reopen; and a client older than the waiting switch saves without it, which
/// must not turn waiting alerts back on. Specified: a fresh store reads off; saving alerts on with the waiting switch on
/// reads on; the same with the waiting switch off reads off; a save without the switch stores it still off and reads
/// off; on again, then a reopen of the same database reads on before anything else is asked.
#[farhelm_testtrace::test]
async fn the_waiting_cache_follows_saves_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("helm.db");
    let store = HelmStore::open(&path).await.unwrap();
    assert!(!store.waiting_alerts_enabled());
    store
        .save_ntfy_config(save("https://ntfy.sh", None, true))
        .await
        .ok()
        .unwrap();
    assert!(store.waiting_alerts_enabled());
    let mut waiting_off = save("https://ntfy.sh", None, true);
    waiting_off.notify_waiting = Some(false);
    store.save_ntfy_config(waiting_off).await.ok().unwrap();
    assert!(!store.waiting_alerts_enabled());
    let mut older_client = save("https://ntfy.sh", None, true);
    older_client.notify_waiting = None;
    let kept = store.save_ntfy_config(older_client).await.ok().unwrap();
    assert!(
        !kept.notify_waiting && !store.waiting_alerts_enabled(),
        "a save without the switch keeps it off"
    );
    store
        .save_ntfy_config(save("https://ntfy.sh", None, true))
        .await
        .ok()
        .unwrap();
    drop(store);
    let reopened = HelmStore::open(&path).await.unwrap();
    assert!(reopened.waiting_alerts_enabled());
}

/// Custom criteria follow the same save rules as the switches, plus one of their own: emptying the field is how the
/// user goes back to Farhelm's wording, and what is sent to agents is what is stored. Specified: a save with criteria
/// text stores it normalized; a save without the field keeps it; a save with whitespace-only text goes back to the
/// default (none stored); text over the cap is refused with the fixed message and changes nothing, not even the blocked
/// switch the same save turns over.
#[farhelm_testtrace::test]
async fn custom_criteria_save_keep_reset_and_refuse() {
    let dir = tempfile::tempdir().unwrap();
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    let with = |criteria: Option<&str>| SaveSettings {
        custom_blocked_criteria: criteria.map(str::to_owned),
        ..save("https://ntfy.sh", None, true)
    };
    let stored = store
        .save_ntfy_config(with(Some("  the build\n is red ")))
        .await
        .ok()
        .unwrap();
    assert_eq!(
        stored.custom_blocked_criteria.as_deref(),
        Some("the build is red")
    );
    let kept = store.save_ntfy_config(with(None)).await.ok().unwrap();
    assert_eq!(
        kept.custom_blocked_criteria.as_deref(),
        Some("the build is red")
    );
    // The refused save also turns the blocked switch over, so that "changes nothing" covers the rest of the form and
    // not only the criteria it refuses.
    let Err(SaveError::Invalid(reason)) = store
        .save_ntfy_config(SaveSettings {
            notify_blocked: Some(!kept.notify_blocked),
            ..with(Some(
                &"x".repeat(farhelm_proto::ntfy::BLOCKED_CRITERIA_CAP + 1),
            ))
        })
        .await
    else {
        panic!("over-long criteria were saved");
    };
    assert!(reason.contains("1000 characters"), "{reason}");
    let after_refusal = store.ntfy_config().await.unwrap().settings;
    assert_eq!(
        after_refusal.custom_blocked_criteria.as_deref(),
        Some("the build is red"),
        "the refusal kept the stored criteria"
    );
    assert!(
        after_refusal == kept,
        "the refusal changed nothing stored, the blocked switch included"
    );
    let reset = store
        .save_ntfy_config(with(Some(" \n ")))
        .await
        .ok()
        .unwrap();
    assert_eq!(reset.custom_blocked_criteria, None);
}

/// Each create and Restart sends the blocked-agent instruction the saved settings call for at that moment, so a save
/// reaches the next session without touching running ones. Specified: on a helm with blocked alerts off, a launch
/// sends no instructions; after saving them on with custom criteria, it sends `blocked_instructions` of the stored
/// settings, ending with those criteria.
#[farhelm_testtrace::test]
async fn a_launch_sends_the_blocked_instruction_the_saved_settings_call_for() {
    let harness = helm().await;
    let mut off = save("https://ntfy.sh", None, true);
    off.notify_blocked = Some(false);
    harness.store.save_ntfy_config(off).await.ok().unwrap();
    assert_eq!(
        crate::sessions::launch_instructions(&harness.state).await,
        None
    );
    let on = SaveSettings {
        custom_blocked_criteria: Some("the build is red".into()),
        ..save("https://ntfy.sh", None, true)
    };
    let stored = harness.store.save_ntfy_config(on).await.ok().unwrap();
    let sent = crate::sessions::launch_instructions(&harness.state)
        .await
        .expect("instructions while blocked alerts are on");
    assert_eq!(
        Some(sent.clone()),
        farhelm_proto::ntfy::blocked_instructions(&stored)
    );
    assert!(
        sent.ends_with("What counts as blocked: the build is red"),
        "{sent}"
    );
}

/// "Ask agents to notify when blocked" works with or without ntfy, and an upgraded configuration keeps asking exactly
/// when it did before the choice had its own switch. Specified: a configuration saved with ntfy and its blocked switch
/// on but no choice of its own sends the instruction; a save that leaves the choice out keeps it; asking on with ntfy
/// alerts off still sends it; asking off with ntfy's blocked alerts on sends none.
#[farhelm_testtrace::test]
async fn asking_agents_when_blocked_is_independent_of_ntfy() {
    let harness = helm().await;
    let instructions = || crate::sessions::launch_instructions(&harness.state);
    let stored = harness
        .store
        .save_ntfy_config(save("https://ntfy.sh", None, true))
        .await
        .ok()
        .unwrap();
    assert_eq!(
        stored.ask_agents_when_blocked, None,
        "the premise: no choice of its own"
    );
    assert!(
        instructions().await.is_some(),
        "an upgraded configuration keeps asking"
    );

    let ask_without_ntfy = SaveSettings {
        notify_blocked: Some(false),
        ask_agents_when_blocked: Some(true),
        ..save("https://ntfy.sh", None, false)
    };
    harness
        .store
        .save_ntfy_config(ask_without_ntfy)
        .await
        .ok()
        .unwrap();
    assert!(instructions().await.is_some(), "asking does not need ntfy");
    let kept = harness
        .store
        .save_ntfy_config(save("https://ntfy.sh", None, false))
        .await
        .ok()
        .unwrap();
    assert_eq!(
        kept.ask_agents_when_blocked,
        Some(true),
        "a save without the choice keeps it"
    );

    let alert_without_asking = SaveSettings {
        ask_agents_when_blocked: Some(false),
        ..save("https://ntfy.sh", None, true)
    };
    harness
        .store
        .save_ntfy_config(alert_without_asking)
        .await
        .ok()
        .unwrap();
    assert_eq!(
        instructions().await,
        None,
        "blocked alerts alone do not ask"
    );
}

/// Only the URL origin owns a retained token: path/topic edits and equivalent
/// default-port spellings preserve it, while scheme, host or effective-port
/// changes clear it. Explicit replacement and clearing always take precedence.
#[farhelm_testtrace::test]
fn token_preservation_is_limited_to_the_saved_origin() {
    let previous = || {
        Config::saved(
            Config::default(),
            save("https://example.test", Some(TOKEN), true),
        )
        .unwrap()
    };
    for server in [
        "https://example.test",
        "https://example.test:443/prefix",
        "https://EXAMPLE.test/other",
    ] {
        let result = Config::saved(previous(), save(server, None, true)).unwrap();
        assert_eq!(result.token.as_deref(), Some(TOKEN));
    }
    for server in [
        "http://example.test",
        "https://other.test",
        "https://example.test:8443",
    ] {
        let result = Config::saved(previous(), save(server, None, true)).unwrap();
        assert!(result.token.is_none());
        assert!(!result.settings.token_set);
        let replaced = Config::saved(previous(), save(server, Some("replacement"), true)).unwrap();
        assert_eq!(replaced.token.as_deref(), Some("replacement"));
        let cleared = Config::saved(previous(), save(server, Some(""), true)).unwrap();
        assert!(cleared.token.is_none());
    }
}

/// A stale form has never seen the saved secret, yet can change the server.
/// Drive the real protected save and send routes against two live listeners:
/// the first must receive its token, and the second must receive the same
/// test alert without it after either an omitted or null token submission.
/// This pins the database save rule, not just the form's advisory warning.
#[farhelm_testtrace::test]
async fn changing_server_from_a_stale_form_never_forwards_the_saved_token() {
    let mut first = stand_in(Answer::Success).await;
    let mut second = stand_in(Answer::Success).await;
    let harness = helm().await;
    for (index, omit) in [false, true].into_iter().enumerate() {
        // Capture a token-free draft before a later save stores a secret.
        let mut stale = serde_json::to_value(save(&second.server_url, None, false)).unwrap();
        if omit {
            stale.as_object_mut().unwrap().remove("token");
        }
        harness
            .store
            .save_ntfy_config(save(&first.server_url, Some(TOKEN), false))
            .await
            .ok()
            .unwrap();
        assert!(
            harness
                .store
                .ntfy_config()
                .await
                .unwrap()
                .settings
                .token_set
        );
        assert!(!first.task.is_finished() && !second.task.is_finished());
        assert!(harness.state.ntfy.test().await.is_ok());
        first.arrived(index + 1).await;
        assert_eq!(
            first.received.lock().unwrap()[index].headers["authorization"],
            format!("Bearer {TOKEN}")
        );

        let response = harness
            .router()
            .oneshot(request("PUT", "/api/ntfy-alerts", stale))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let saved = text(response).await;
        assert!(!saved.contains(TOKEN));
        assert!(!serde_json::from_str::<Settings>(&saved).unwrap().token_set);
        assert!(harness.store.ntfy_config().await.unwrap().token.is_none());
        let response = harness
            .router()
            .oneshot(request(
                "POST",
                "/api/ntfy-alerts/test",
                serde_json::Value::Null,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        second.arrived(index + 1).await;
        let received = second.received.lock().unwrap()[index].clone();
        assert_eq!(received.body, "Farhelm ntfy alerts are working");
        assert!(!received.headers.contains_key("authorization"));
    }
}

/// Pasted spaces do not count against either field's limit. Save returns the
/// normalized values so Settings can use its ordinary saved-form comparison.
#[farhelm_testtrace::test]
fn save_trims_the_server_url_and_topic_before_validation() {
    let base = "https://example.test/";
    let url = format!("{base}{}", "a".repeat(2048 - base.len()));
    let mut draft = save(&format!("  {url}\t"), None, true);
    draft.topic = format!("\n{}  ", "b".repeat(64));
    let saved = Config::saved(Config::default(), draft).unwrap();
    assert_eq!(saved.settings.server_url, url);
    assert_eq!(saved.settings.topic, "b".repeat(64));
    let mut empty = save(&url, None, true);
    empty.topic = " \t ".into();
    assert_eq!(
        Config::saved(saved, empty).err(),
        Some("enter a topic before enabling ntfy alerts")
    );
}

/// A URL that fits only before percent encoding would make the saved
/// configuration impossible to import. Refuse it on the first save.
#[farhelm_testtrace::test]
fn server_url_must_fit_after_encoding() {
    let base = "https://example.test/";
    let url = format!("{base}{}é ", "a".repeat(2048 - base.len() - "é".len()));
    assert_eq!(url.trim().len(), 2048);
    let parsed = reqwest::Url::parse(url.trim()).unwrap();
    assert!(parsed.as_str().len() > 2048);
    assert!(Config::saved(Config::default(), save(&url, None, true)).is_err());
}

/// A bare host with a port can parse as a URL with an unknown scheme.
/// Both forms of missing scheme need the same hint, without echoing the input.
#[farhelm_testtrace::test]
fn server_url_refusals_distinguish_a_missing_scheme_from_forbidden_parts() {
    let refusal = |url: &str| Config::saved(Config::default(), save(url, None, true)).err();
    for url in [
        "ntfy.example.com",
        "ntfy.example.com:8080",
        "ftp://x",
        "https://",
    ] {
        assert_eq!(
            refusal(url),
            Some("enter a valid server URL starting with https:// or http://")
        );
    }
    for url in [
        "https://user@example.test",
        "https://example.test?token=x",
        "https://example.test#x",
        &"a".repeat(2049),
    ] {
        assert_eq!(
            refusal(url),
            Some("use an http or https server URL without credentials, query or fragment")
        );
    }
}

/// A reverse proxy may use a path that happens to be the topic. The Settings
/// warning must leave that configuration portable, including the topic when
/// the user opts into exporting credentials.
#[farhelm_testtrace::test]
async fn a_server_path_ending_in_the_topic_survives_configuration_import() {
    let source = helm().await;
    let url = format!("https://example.test/prefix/{TOPIC}");
    source
        .store
        .save_ntfy_config(save(&url, None, true))
        .await
        .ok()
        .unwrap();
    let bundle = source
        .store
        .export_config_bundle(farhelm_proto::gui_api::config_bundle::ExportConfigRequest {
            include_credentials: true,
            ..Default::default()
        })
        .await
        .unwrap();
    let destination = FleetBuilder::new()
        .await
        .local(HostScript {
            identity: Some("destination".into()),
            ..Default::default()
        })
        .await
        .start()
        .await;
    let store = &destination.store;
    let local = crate::rest_harness::local_id(store).await;
    destination
        .await_refreshed_as(local, "destination", 0)
        .await;
    assert!(store.ntfy_config().await.unwrap().settings.topic.is_empty());
    let loaded = store
        .load_config_bundle(bundle.bytes, Some(bundle.sha256))
        .await
        .unwrap();
    store
        .apply_config_bundle(loaded, false, Default::default(), Vec::new())
        .await
        .unwrap();
    let imported = store.ntfy_config().await.unwrap();
    assert_eq!(imported.settings.server_url, url);
    assert_eq!(imported.settings.topic, TOPIC);
}

/// Validation and malformed JSON use fixed refusals even when a secret was
/// submitted where serde expects another type. No failed save changes settings.
#[farhelm_testtrace::test]
async fn validation_never_echoes_values_or_changes_saved_settings() {
    let harness = helm().await;
    let mut cases = Vec::new();
    for url in [
        "bad URL",
        "file:///secret",
        "https://user:password@example.invalid",
        "https://example.invalid/?token=secret",
    ] {
        cases.push(serde_json::to_value(save(url, Some(TOKEN), true)).unwrap());
    }
    for topic in ["bad/topic".to_string(), "x".repeat(65), String::new()] {
        let mut value = serde_json::to_value(save("https://ntfy.sh", Some(TOKEN), true)).unwrap();
        value["topic"] = topic.into();
        cases.push(value);
    }
    for (key, value) in [
        ("priority", serde_json::json!(TOKEN)),
        ("enabled", serde_json::json!(TOKEN)),
        ("token", serde_json::json!({"secret":TOKEN})),
    ] {
        let mut body = serde_json::to_value(save("https://ntfy.sh", None, false)).unwrap();
        body[key] = value;
        cases.push(body);
    }
    cases.push(serde_json::to_value(save("https://ntfy.sh", Some("bad\ntoken"), false)).unwrap());
    for body in cases {
        let response = harness
            .router()
            .oneshot(request("PUT", "/api/ntfy-alerts", body))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = text(response).await;
        assert!(!body.contains(TOKEN) && !body.contains(TOPIC));
        assert!(!harness.store.ntfy_config().await.unwrap().settings.enabled);
    }
}

/// Send test uses the saved settings, succeeds while the switch is off, and
/// sends the expected method/path/headers/body without returning the token.
#[farhelm_testtrace::test]
async fn test_send_request_shape_and_saved_secret() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    harness
        .store
        .save_ntfy_config(save(&server.server_url, Some(TOKEN), false))
        .await
        .ok()
        .unwrap();
    let response = harness
        .router()
        .oneshot(request(
            "POST",
            "/api/ntfy-alerts/test",
            serde_json::Value::Null,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    server.arrived(1).await;
    let received = server.received.lock().unwrap()[0].clone();
    assert_eq!(received.method, "POST");
    assert_eq!(received.path, format!("/prefix/{TOPIC}"));
    assert_eq!(received.headers["title"], "Farhelm");
    assert_eq!(received.headers["priority"], "urgent");
    assert_eq!(received.headers["authorization"], format!("Bearer {TOKEN}"));
    assert_eq!(received.body, "Farhelm ntfy alerts are working");
    harness
        .store
        .save_ntfy_config(save(&server.server_url, Some(""), false))
        .await
        .ok()
        .unwrap();
    assert!(harness.state.ntfy.test().await.is_ok());
    server.arrived(2).await;
    assert!(
        !server.received.lock().unwrap()[1]
            .headers
            .contains_key("authorization")
    );
}

/// Send test carries status-specific advice and a bounded, masked explanation
/// for Settings to escape. The same refusal of a background alert logs only
/// the status, since the server echoes titles.
/// Neither request gets retried or redirected.
#[farhelm_testtrace::test]
async fn refusal_and_redirect_do_not_leak_or_retry() {
    let capture = crate::test_capture::current();
    for (code, advice) in [
        (401, "Check the access token and topic."),
        (403, "Check the access token and topic."),
        (404, "Check the server URL."),
        (429, "Wait and try again."),
        (500, "The ntfy server refused the alert (HTTP 500)"),
        (
            307,
            "Farhelm does not follow redirects. Check the server URL.",
        ),
    ] {
        let answer = if code == 307 {
            Answer::Redirect
        } else {
            Answer::Refuse(StatusCode::from_u16(code).unwrap())
        };
        let mut server = stand_in(answer).await;
        let harness = helm().await;
        harness
            .store
            .save_ntfy_config(save(&server.server_url, Some(TOKEN), true))
            .await
            .ok()
            .unwrap();
        let response = harness
            .router()
            .oneshot(request(
                "POST",
                "/api/ntfy-alerts/test",
                serde_json::Value::Null,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        let status = format!("The ntfy server refused the alert (HTTP {code})");
        let reply = text(response).await;
        assert!(reply.contains(&format!("(HTTP {code})")), "{reply}");
        assert!(reply.contains(advice), "{reply}");
        if code == 307 {
            assert!(reply.contains("https:// instead of http://"));
        } else {
            // The masks and whitespace collapse shorten the original window. Never refill it.
            let echo = "Farhelm ntfy alerts are working";
            let source = format!("access denied\r\n\u{202e}{TOPIC} {TOKEN} {echo} ");
            let padding = "x".repeat(512 - source.chars().count());
            assert!(reply.ends_with(&format!(
                "access denied \u{202e}[redacted] [redacted] {echo} {padding}"
            )));
            assert!(!reply.contains(TOKEN) && !reply.contains(TOPIC));
        }
        server.arrived(1).await;
        assert_eq!(server.received.lock().unwrap().len(), 1);
        let host = harness.store.list_hosts().await.unwrap()[0].id;
        harness.state.ntfy.enqueue(host, settled_now());
        taken(&harness, 1).await;
        let log = crate::test_capture::matching(&capture, "ntfy alert failed");
        assert_eq!(log.last().unwrap().field("reason"), Some(status.as_str()));
        let requests = server.received.lock().unwrap();
        assert_eq!(requests.len(), 2);
        assert!(requests[1].body.contains(TITLE));
    }
    assert!(
        capture
            .matching_events(
                |event| event
                    .fields
                    .values()
                    .chain(event.span_fields.values())
                    .any(|value| [TOKEN, TOPIC, TITLE]
                        .iter()
                        .any(|secret| value.contains(secret)))
            )
            .expect("complete trace evidence")
            .is_empty()
    );
}

/// Dropping a redirect or an HTML page after reading it would still make the
/// user wait on a body we never use. Polling any of these bodies fails the test.
#[farhelm_testtrace::test]
async fn redirects_and_html_skip_the_body_entirely() {
    for (code, mime) in [
        (301, "text/plain"),
        (400, "Text/HTML; charset=utf-8"),
        (502, "application/xhtml+xml"),
    ] {
        let stream = futures_util::stream::poll_fn::<Result<&str, std::io::Error>, _>(|_| {
            panic!("unexpected body read")
        });
        let response = axum::http::Response::builder()
            .status(code)
            .header("Content-Type", mime)
            .body(reqwest::Body::wrap_stream(stream))
            .unwrap();
        assert_eq!(test_refusal(response.into(), &Config::default()).await, "");
    }
}

/// Feed the same bounded reader as the network path without needing a server
/// for each combination of reply format and secret length.
async fn excerpt(body: String, config: &Config) -> String {
    let response = axum::http::Response::builder()
        .status(400)
        .body(reqwest::Body::from(body))
        .unwrap();
    test_refusal(response.into(), config).await
}

/// ntfy wraps its explanation in JSON. A proxy may return plain text instead.
/// Both must mask overlapping secrets and leave bidi characters for Settings.
#[farhelm_testtrace::test]
async fn json_and_plain_refusals_mask_before_collapsing_whitespace() {
    let mut config =
        Config::saved(Config::default(), save("https://x", Some(TOKEN), true)).unwrap();
    config.settings.topic = "private".into();
    let raw = format!(" \t denied\r\n  {TOKEN}\t \u{202e} \n");
    let json = serde_json::json!({"error":raw, "code":400}).to_string();
    for body in [raw, json] {
        assert_eq!(excerpt(body, &config).await, "denied [redacted] \u{202e}");
    }
    let other = r#"{"error":42}"#;
    assert_eq!(excerpt(other.into(), &config).await, other);
    config.settings.topic = "x".into();
    assert_eq!(
        excerpt("x".repeat(600), &config).await,
        format!("{}[r", "[redacted]".repeat(51))
    );
}

/// A collapse before the window cut could expose a prefix of a token that
/// doesn't fit under the byte cap. A token starting at scalar 512 does fit
/// and its first byte must already be masked.
#[farhelm_testtrace::test]
async fn whitespace_never_pulls_a_partial_token_into_view() {
    let token = "X".repeat(4096);
    let config = Config::saved(Config::default(), save("https://x", Some(&token), true)).unwrap();
    let body = format!("denied{}{token}", "\n".repeat(4000));
    assert!(body.len() > 6 * 1024);
    assert_eq!(excerpt(body, &config).await, "denied");
    let prefix = "\u{10000}".repeat(511);
    assert_eq!(
        excerpt(format!("{prefix}{token}"), &config).await,
        format!("{prefix}[")
    );
}

/// A transport error can reach either destination. A newline must reach the
/// app literally but must never start a second log line.
#[farhelm_testtrace::test]
fn only_the_background_log_escapes_the_masked_cause() {
    let capture = crate::test_capture::current();
    let cause = diagnostic("cause\n\u{202e}", &Config::default(), None);
    assert_eq!(cause, "cause\n\u{202e}");
    log_alert_failure(&cause);
    let log = crate::test_capture::matching(&capture, "ntfy alert failed");
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].field("reason"), Some("cause<U+000A><U+202E>"));
}

/// A reserved but non-listening port proves a connect refusal, not a server
/// response. URL-bearing reqwest errors never expose the private topic.
#[farhelm_testtrace::test]
async fn connection_failure_is_secret_safe() {
    let socket = tokio::net::TcpSocket::new_v4().unwrap();
    socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let server = format!("http://{}", socket.local_addr().unwrap());
    let harness = helm().await;
    harness
        .store
        .save_ntfy_config(save(&server, Some(TOKEN), true))
        .await
        .ok()
        .unwrap();
    let reason = harness.state.ntfy.test().await.unwrap_err();
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.state.ntfy.enqueue(host, settled_now());
    taken(&harness, 1).await;
    let log = crate::test_capture::matching(&crate::test_capture::current(), "ntfy alert failed");
    assert_eq!(log.len(), 1);
    for detail in [&reason[..], log[0].field("reason").unwrap()] {
        assert!(detail.to_ascii_lowercase().contains("refused"), "{detail}");
        for secret in [TOKEN, TOPIC, TITLE, &server] {
            assert!(!detail.contains(secret), "{detail}");
        }
    }
    drop(socket);
}

/// An interrupted refusal can leave an unrecognizable token prefix.
/// Only the masked read cause belongs beside the status already received.
#[farhelm_testtrace::test]
async fn interrupted_refusal_discards_the_partial_echo() {
    let config = Config::saved(
        Config::default(),
        save("https://example.test", Some(TOKEN), true),
    )
    .unwrap();
    let stream = futures_util::stream::iter([
        Ok("partial private-token"),
        Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            format!("read stalled\n\u{202e} {TOKEN} {TOPIC}"),
        )),
    ]);
    let response = axum::http::Response::builder()
        .status(403)
        .body(reqwest::Body::wrap_stream(stream))
        .unwrap();
    let detail = test_refusal(response.into(), &config).await;
    assert!(
        detail.contains("read stalled\n\u{202e} [redacted] [redacted]"),
        "{detail}"
    );
    for unexpected in ["partial", "private-token", TOPIC, "ntfy server"] {
        assert!(!detail.contains(unexpected), "{detail}");
    }
}

/// A topic inside a token must not leave the token's suffix readable.
/// The last match starts inside the display limit but ends outside it.
#[farhelm_testtrace::test]
fn overlapping_secrets_are_masked_before_truncation() {
    let mut config = Config {
        token: Some(TOKEN.into()),
        ..Config::default()
    };
    config.settings.topic = "private".into();
    let prefix = "界".repeat(509);
    assert_eq!(
        diagnostic(&format!("{TOKEN} {TITLE}"), &config, Some(TITLE)),
        "[redacted] [redacted]"
    );
    assert_eq!(
        diagnostic(&format!("{prefix}{TOKEN}"), &config, None),
        format!("{prefix}[re")
    );
}

/// A blocked alert is the agent's own request to reach the user, so it goes out only under its own switch, and says
/// why. The sender handles the queue in order, so a waiting alert queued after an unsent blocked one is the next arrival
/// whether or not the blocked one was dropped; the arrival count tells them apart. Specified: with the blocked switch
/// off, a queued blocked alert is dropped and the waiting alert after it is the first and only arrival; with it on,
/// the next blocked alert arrives with the body "<title> on this machine is blocked: <reason>".
#[farhelm_testtrace::test]
async fn blocked_alerts_follow_their_switch_and_carry_the_reason() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    let mut blocked_off = save(&server.server_url, Some(TOKEN), true);
    blocked_off.notify_blocked = Some(false);
    harness
        .store
        .save_ntfy_config(blocked_off)
        .await
        .ok()
        .unwrap();
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.state.ntfy.enqueue_blocked(
        SessionKey::new(host, SESSION),
        None,
        TITLE.into(),
        "deploy: no credentials".into(),
        Instant::now(),
    );
    harness.state.ntfy.enqueue(host, settled_now());
    server.arrived(1).await;
    assert_eq!(
        server
            .received
            .lock()
            .unwrap()
            .iter()
            .map(|request| request.body.clone())
            .collect::<Vec<_>>(),
        [format!("{TITLE} on this machine is waiting for you")]
    );
    harness
        .store
        .save_ntfy_config(save(&server.server_url, Some(TOKEN), true))
        .await
        .ok()
        .unwrap();
    harness.state.ntfy.enqueue_blocked(
        SessionKey::new(host, SESSION),
        None,
        TITLE.into(),
        "deploy: no credentials".into(),
        Instant::now(),
    );
    server.arrived(2).await;
    assert_eq!(
        server.received.lock().unwrap()[1].body,
        format!("{TITLE} on this machine is blocked: deploy: no credentials")
    );
}

/// A slow server cannot block enqueue or permit unbounded pending work. The
/// request-arrival oracle establishes the sender is stalled before filling the
/// queue; an injected Tokio clock then exercises the production short timeout.
#[farhelm_testtrace::test]
async fn stalled_sender_queue_bound_and_timeout() {
    let capture = crate::test_capture::current();
    let mut server = stand_in(Answer::Hang).await;
    let harness = helm().await;
    harness
        .store
        .save_ntfy_config(save(&server.server_url, Some(TOKEN), true))
        .await
        .ok()
        .unwrap();
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.state.ntfy.enqueue(host, settled_now());
    server.arrived(1).await;
    assert_eq!(
        server.received.lock().unwrap()[0].body,
        format!("{TITLE} on this machine is waiting for you")
    );
    for _ in 0..QUEUE_CAPACITY {
        harness.state.ntfy.enqueue(host, settled_now());
    }
    assert_eq!(harness.state.ntfy.0.queue.capacity(), 0);
    harness.state.ntfy.enqueue(host, settled_now());
    assert_eq!(
        crate::test_capture::matching(&capture, "queue unavailable or full").len(),
        1
    );
    let direct = harness.state.ntfy.clone();
    let send = tokio::spawn(async move { direct.test().await });
    server.arrived(2).await;
    tokio::time::pause();
    tokio::time::advance(SEND_TIMEOUT + Duration::from_secs(1)).await;
    let reason = send.await.unwrap().unwrap_err();
    assert!(
        reason.starts_with("The ntfy server did not answer in time: "),
        "{reason}"
    );
    assert!(reason.contains("timed out"), "{reason}");
    tokio::time::resume();
    assert!(
        capture
            .matching_events(
                |event| event
                    .fields
                    .values()
                    .chain(event.span_fields.values())
                    .any(|value| [TOKEN, TOPIC, TITLE]
                        .iter()
                        .any(|secret| value.contains(secret)))
            )
            .expect("complete trace evidence")
            .is_empty()
    );
}

/// A session that becomes waiting and stays waiting gets its alert once its
/// settling time is up, with nothing else refreshing the host: no further
/// hint, no explicit refresh, and the harness's backstop poll an hour away. Why
/// it matters: this is R-5M4P1's 3-second promise, which
/// since the poll became thirty seconds only the refresh the host loop
/// schedules at the spell's deadline keeps; a test that only counted
/// refreshes could not tell an alert from a refresh that came too early to
/// settle the spell.
#[farhelm_testtrace::test]
async fn a_waiting_session_is_alerted_at_its_deadline_without_another_refresh() {
    let mut server = stand_in(Answer::Success).await;
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("deadline-host".to_string()),
            sessions: vec![session("one", 1)],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.await_refreshed(host).await;
    harness
        .store
        .save_ntfy_config(save(&server.server_url, None, true))
        .await
        .ok()
        .unwrap();
    // The first listing after alerts come on is the waiting baseline; take it
    // while the session is not waiting, so the wait below is a fresh spell.
    harness.refresh_to_completion(host).await;
    let status = |status: SessionStatus| {
        harness.fleet.edit(host, |script| {
            script.sessions[0].status = status;
        })
    };
    // Read before the spell can start, so the premise check below errs on
    // the safe side: the spell starts on the real clock, and the jump is only
    // meaningful while its deadline is still ahead.
    let before_spell = std::time::Instant::now();
    status(SessionStatus::Waiting);
    harness.refresh_to_completion(host).await;
    // The helper proves a refresh completed by starting its successor, whose
    // reply is already drained. Were that reply Waiting, it could settle the
    // spell itself during the clock jump below, and the test would pass
    // without the deadline's wake; make it Unknown, which keeps the spell
    // pending without settling it.
    status(SessionStatus::Unknown);
    harness.refresh_to_completion(host).await;
    assert!(
        server.received.lock().unwrap().is_empty(),
        "the premise: nothing is sent when the spell begins"
    );
    // Only a listing drained after this edit carries the title, so the
    // alert's text proves which refresh settled the spell.
    harness.fleet.edit(host, |script| {
        script.sessions[0].status = SessionStatus::Waiting;
        script.sessions[0].title = "deadline waiting".into();
    });

    assert!(
        before_spell.elapsed() < SETTLE,
        "the premise: the spell's deadline is still ahead on the real clock \
         before the jump (this run was too slow to test the deadline)"
    );
    // Only the deadline can refresh the host now (the harness polls hourly):
    // jump past the settling time and let the actor run.
    tokio::time::pause();
    tokio::time::advance(SETTLE + Duration::from_millis(100)).await;
    tokio::time::resume();
    server.arrived(1).await;
    assert_eq!(
        server.received.lock().unwrap()[0].body,
        "deadline waiting on this machine is waiting for you"
    );
}

/// A save that turns waiting alerts on refreshes every serving host at once,
/// with no hint and the harness's backstop poll an hour away. Why it matters:
/// the first listing after alerts come on is each host's waiting baseline, so
/// a session that starts waiting before that listing is baselined and never
/// alerts for that wait; with the poll at thirty seconds that window would be
/// up to half a minute instead of one round trip.
#[farhelm_testtrace::test]
async fn turning_waiting_alerts_on_refreshes_every_host_at_once() {
    let server = stand_in(Answer::Success).await;
    let (builder, remote) = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("baseline-local".to_string()),
            sessions: vec![session("one", 1)],
            ..HostScript::default()
        })
        .await
        .ssh(
            "baseline-remote.example",
            HostScript {
                identity: Some("baseline-remote".to_string()),
                sessions: vec![session("two", 2)],
                ..HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = crate::rest_harness::local_id(&harness.store).await;
    for host in [local, remote] {
        harness.await_refreshed(host).await;
    }
    assert!(
        !harness.store.waiting_alerts_enabled(),
        "the premise: waiting alerts start off"
    );

    let before = [local, remote].map(|host| harness.fleet.host_requests(host));
    let body = serde_json::to_value(save(&server.server_url, None, true)).unwrap();
    let response = harness
        .router()
        .oneshot(request("PUT", "/api/ntfy-alerts", body))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        harness.store.waiting_alerts_enabled(),
        "the premise: the save turned them on"
    );
    for (host, before) in [local, remote].into_iter().zip(before) {
        tokio::time::timeout(
            Duration::from_secs(10),
            harness.fleet.await_host_requests(host, before + 1),
        )
        .await
        .unwrap_or_else(|_| panic!("the save refreshes host {host} without waiting for the poll"));
    }
}

/// A real host actor feeds accepted lists to the policy for both durable and
/// identity-less hosts. Waiting settles on refresh evidence, not the durable
/// cache; flicker cancels it, Unknown cannot finish it, and one spell posts once.
#[farhelm_testtrace::test]
async fn manager_observations_settle_without_flicker_or_unknown_alerts() {
    for identity in [Some("ntfy-host".to_string()), None] {
        let mut server = stand_in(Answer::Success).await;
        let harness = FleetBuilder::new()
            .await
            .ntfy_client(client())
            .local(HostScript {
                identity: identity.clone(),
                sessions: vec![session("one", 1)],
                ..HostScript::default()
            })
            .await
            .start()
            .await;
        let host = harness.store.list_hosts().await.unwrap()[0].id;
        harness.await_refreshed(host).await;
        harness
            .store
            .save_ntfy_config(save(&server.server_url, None, true))
            .await
            .ok()
            .unwrap();
        // The first listing after alerts come on is the waiting baseline, which
        // never alerts. Take it while the session is not waiting, so the flicker
        // below is a spell of its own that could alert.
        harness.refresh_to_completion(host).await;
        let change = |status: SessionStatus| {
            harness.fleet.edit(host, |script| {
                script.sessions[0].status = status;
            })
        };
        change(SessionStatus::Waiting);
        harness.refresh_to_completion(host).await;
        change(SessionStatus::Running);
        harness.refresh_to_completion(host).await;
        tokio::time::pause();
        tokio::time::advance(SETTLE).await;
        tokio::time::resume();
        harness.refresh_to_completion(host).await;
        // Only a waiting look sends an alert, so a flicker kept by mistake is
        // sent on the next one, where it has long settled. This new wait has not.
        // The alert is posted in the background and can still be on its way at
        // this check; the last part of the test reads the first one to arrive.
        change(SessionStatus::Waiting);
        harness.refresh_to_completion(host).await;
        assert!(
            server.received.lock().unwrap().is_empty(),
            "flickering spell sent an alert"
        );
        // The helper proves a prior refresh completed by starting its successor.
        // Make that successor Unknown before advancing time: an already-drained
        // Waiting reply would otherwise legitimately settle during the clock jump.
        change(SessionStatus::Unknown);
        harness.refresh_to_completion(host).await;
        tokio::time::pause();
        tokio::time::advance(SETTLE).await;
        tokio::time::resume();
        harness.refresh_to_completion(host).await;
        assert!(
            server.received.lock().unwrap().is_empty(),
            "retained cache status fabricated Waiting evidence"
        );
        change(SessionStatus::Waiting);
        // A forbidden earlier enqueue must not masquerade as this allowed send.
        // The single sender preserves FIFO, and titles are captured at enqueue.
        harness.fleet.edit(host, |script| {
            script.sessions[0].title = "allowed final waiting".into()
        });
        harness.refresh_to_completion(host).await;
        server.arrived(1).await;
        assert_eq!(
            server.received.lock().unwrap()[0].body,
            "allowed final waiting on this machine is waiting for you"
        );
        harness.refresh_to_completion(host).await;
        assert_eq!(server.received.lock().unwrap().len(), 1);
    }
}

/// The blocked alert is the one place the user reads which session `farhelm agent notify` came from, so it must name
/// the session by the title they know it by, and a session the helm has not listed yet (one that has only just
/// started) must still be named somehow. Specified: with blocked alerts on, a Notify from the listed session
/// `local-live` titled "Build console" sends "Build console on this machine is blocked: <reason>", and one from
/// `never-listed`, which the helm has not cached, sends "never-listed on this machine is blocked: <reason>".
#[farhelm_testtrace::test]
async fn a_blocked_alert_names_the_session_by_its_cached_title_or_else_its_id() {
    use crate::agent_requests::{AgentOrigin, AgentRequestHandler, HelmAgentRequests};
    use farhelm_proto::{AgentOutcome, AgentVerb};

    let mut server = stand_in(Answer::Success).await;
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![SessionInfo {
                title: "Build console".into(),
                ..session("local-live", 30)
            }],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = crate::rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(host).await;
    harness
        .store
        .save_ntfy_config(save(&server.server_url, Some(TOKEN), true))
        .await
        .ok()
        .unwrap();
    let connection = harness
        .manager
        .status(host)
        .and_then(|status| status.client)
        .expect("the premise: the local host is connected")
        .connection_id();
    let handler: std::sync::Arc<dyn AgentRequestHandler> =
        HelmAgentRequests::for_state(&harness.state);
    for session_id in ["local-live", "never-listed"] {
        let outcome = handler
            .handle(
                AgentOrigin {
                    host,
                    connection,
                    agent_instance: None,
                    generation: 0,
                },
                session_id,
                AgentVerb::Notify {
                    reason: "deploy: no credentials".into(),
                },
            )
            .await;
        assert!(matches!(outcome, AgentOutcome::Ok { .. }), "{outcome:?}");
    }
    server.arrived(2).await;
    assert_eq!(
        server
            .received
            .lock()
            .unwrap()
            .iter()
            .map(|request| request.body.clone())
            .collect::<Vec<_>>(),
        [
            "Build console on this machine is blocked: deploy: no credentials",
            "never-listed on this machine is blocked: deploy: no credentials",
        ]
    );
}

/// A notify from a session id the helm cannot represent must leave no trace: the supervisor names the asking session,
/// so a broken or hostile host could otherwise store a blocked mark, and send an alert titled by that raw id, for a
/// session every other verb refuses. Specified: with blocked alerts on, a Notify from each of an empty id, an id with a
/// control character, a dot segment and an id past the helm's length cap is refused as an invalid request and marks
/// nothing; a Notify from the listed `local-live` sent after them is then the only alert the stand-in receives, so none
/// of the refused ones was queued (the sender takes alerts in order, and this grace period sends each at once).
#[farhelm_testtrace::test]
async fn a_notify_from_an_unrepresentable_session_id_marks_nothing_and_sends_no_alert() {
    use crate::agent_requests::{AgentOrigin, AgentRequestHandler, HelmAgentRequests};
    use farhelm_proto::{AgentOutcome, AgentVerb, ErrorKind};

    let mut server = stand_in(Answer::Success).await;
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("identity-local".to_string()),
            sessions: vec![SessionInfo {
                title: "Build console".into(),
                ..session("local-live", 30)
            }],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = crate::rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(host).await;
    harness
        .store
        .save_ntfy_config(save(&server.server_url, Some(TOKEN), true))
        .await
        .ok()
        .unwrap();
    let connection = harness
        .manager
        .status(host)
        .and_then(|status| status.client)
        .expect("the premise: the local host is connected")
        .connection_id();
    let handler: std::sync::Arc<dyn AgentRequestHandler> =
        HelmAgentRequests::for_state(&harness.state);
    let notify = |session_id: String| {
        let handler = std::sync::Arc::clone(&handler);
        async move {
            handler
                .handle(
                    AgentOrigin {
                        host,
                        connection,
                        agent_instance: None,
                        generation: 0,
                    },
                    &session_id,
                    AgentVerb::Notify {
                        reason: "deploy: no credentials".into(),
                    },
                )
                .await
        }
    };

    let past_the_cap = "x".repeat(farhelm_proto::session_ref::MAX_BARE_SESSION_ID_BYTES + 1);
    let refused_ids = [
        String::new(),
        "bad\u{7}id".to_string(),
        "..".to_string(),
        past_the_cap,
    ];
    for session_id in &refused_ids {
        assert!(
            farhelm_proto::session_ref::bare_session_id_problem(session_id).is_some(),
            "the premise: {session_id:?} is an id the helm refuses"
        );
        let outcome = notify(session_id.clone()).await;
        assert!(
            matches!(
                outcome,
                AgentOutcome::Err {
                    kind: ErrorKind::InvalidRequest,
                    ..
                }
            ),
            "{session_id:?}: {outcome:?}"
        );
    }
    let refused_keys: Vec<SessionKey> = refused_ids
        .iter()
        .map(|session_id| SessionKey::new(host, session_id))
        .collect();
    assert!(
        harness
            .store
            .blocked_sessions(&refused_keys)
            .await
            .unwrap()
            .is_empty(),
        "a refused Notify marks nothing"
    );

    let outcome = notify("local-live".to_string()).await;
    assert!(matches!(outcome, AgentOutcome::Ok { .. }), "{outcome:?}");
    server.arrived(1).await;
    assert_eq!(
        server
            .received
            .lock()
            .unwrap()
            .iter()
            .map(|request| request.body.clone())
            .collect::<Vec<_>>(),
        ["Build console on this machine is blocked: deploy: no credentials"],
        "only the admissible session's alert was queued"
    );
}

/// A replacement can get as far as asking for help while the helm still sees its predecessor. The first
/// report must replace the old mark and alert. An old listing, a late report, a Stop reply or a delayed
/// clear from typing or switching to the old agent must leave both alone.
#[farhelm_testtrace::test]
async fn a_replacement_can_notify_before_the_host_lists_it() {
    use crate::agent_requests::{AgentOrigin, HelmAgentRequests};
    use farhelm_proto::{AgentOutcome, AgentVerb, ErrorKind, LaunchOrder};

    let server = stand_in(Answer::Success).await;
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("identity-local".into()),
            sessions: vec![SessionInfo {
                launch_order: LaunchOrder::Known(1),
                ..session(SESSION, 30)
            }],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = crate::rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(host).await;
    save_grace(&harness, &server, unreachable_grace()).await;
    let key = SessionKey::new(host, SESSION);
    let old = AgentOrigin {
        host,
        connection: harness
            .manager
            .status(host)
            .unwrap()
            .client
            .unwrap()
            .connection_id(),
        agent_instance: None,
        generation: 1,
    };
    let successor = AgentOrigin {
        agent_instance: Some("00000000-0000-4000-8000-000000000002"),
        generation: 2,
        ..old
    };
    let handler = HelmAgentRequests::for_state(&harness.state);
    let notify = || AgentVerb::Notify {
        reason: "need a decision".into(),
    };
    let held_agent = || {
        harness.state.ntfy.attention().held[&(key.clone(), Kind::Blocked)]
            .alert
            .agent_instance
            .clone()
    };
    let report = async |origin: AgentOrigin<'_>, count| {
        let outcome = handler.handle(origin, SESSION, notify()).await;
        assert!(matches!(outcome, AgentOutcome::Ok { .. }), "{outcome:?}");
        taken(&harness, count).await;
        assert_eq!(held_agent().as_deref(), origin.agent_instance);
    };
    report(old, 1).await;
    // Hold the input task's clear across Replace. The switch took place on the same
    // row, but its request hasn't even reached the helm yet.
    let input = harness.store.input_clear(&key).unwrap();
    let path = format!(
        "/api/sessions/{}/attention",
        harness.session_ref(host, SESSION)
    );
    let switch = |agent: Option<&str>| {
        let body = serde_json::json!({"kind": "switch", "agent_instance": agent});
        harness.router().oneshot(request("POST", &path, body))
    };
    report(successor, 2).await;
    assert!(
        !crate::attention::clear(
            &harness.store,
            harness.manager.events(),
            &harness.state.ntfy,
            &key,
            input,
        )
        .await
        .unwrap()
    );
    assert_eq!(
        switch(old.agent_instance).await.unwrap().status(),
        StatusCode::OK
    );
    assert_eq!(held_agent().as_deref(), successor.agent_instance);
    harness.fleet.edit(host, |script| {
        script.sessions[0].status = SessionStatus::Exited { exit_code: Some(0) };
    });
    harness.refresh_to_completion(host).await;
    let listed = harness
        .store
        .cached_session(host, SESSION)
        .await
        .unwrap()
        .unwrap();
    assert!(listed.status.has_ended() && listed.agent_instance.is_none());
    crate::attention::clear_stopped_agent(&harness.state, &key, None).await;
    let outcome = handler.handle(old, SESSION, notify()).await;
    assert!(
        matches!(
            outcome,
            AgentOutcome::Err {
                kind: ErrorKind::Conflict,
                ..
            }
        ),
        "{outcome:?}"
    );
    let marks = harness
        .store
        .blocked_agents(std::slice::from_ref(&key))
        .await
        .unwrap();
    assert_eq!(marks[&key].as_deref(), successor.agent_instance);
    assert_eq!(held_agent().as_deref(), successor.agent_instance);
    assert_eq!(
        switch(successor.agent_instance).await.unwrap().status(),
        StatusCode::OK
    );
    assert!(!harness.store.may_be_blocked(&key));
    assert!(!holds(&harness, host, SESSION, Kind::Blocked));
    nothing_sent(&server);
}

/// A notify whose answer is dropped while its mark is being written must still finish the report. The helm's relay
/// client cancels a non-mutating verb's answer when the supervisor connection is withdrawn, and the mark's transaction
/// commits on the blocking pool regardless; when the steps after it ran inline, that drop left the mark stored with no
/// client woken, the alert of a mark the per-host cap evicted still held, and the report's own alert never queued, and a
/// retry woke nobody either because the mark was already there (R-S6GA7). Specified: with blocked alerts on and a grace
/// period no test outlives, `victim` holds a blocked alert and the host's other 499 marks are newer than any report, so
/// the next mark evicts `victim`'s. A Notify from `fresh`, run while the test holds the database until it waits on the
/// mark's write (pending, the premise) and then dropped, still, once the database is free, queues `fresh`'s alert,
/// withdraws `victim`'s, marks `fresh` blocked and not `victim`, and raises the fleet-events revision.
#[farhelm_testtrace::test]
async fn a_notify_dropped_while_its_mark_is_written_still_finishes_the_report() {
    use crate::agent_requests::{AgentOrigin, AgentRequestHandler, HelmAgentRequests};
    use farhelm_proto::{AgentOutcome, AgentVerb, LIST_SESSIONS_CAP};
    use futures_util::FutureExt;

    let server = stand_in(Answer::Success).await;
    // Both reporting sessions are listed, so no refresh can clear their marks as unlisted while the test runs.
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("notify-dropped".to_string()),
            sessions: vec![session("victim", 30), session("fresh", 30)],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = crate::rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(host).await;
    save_grace(&harness, &server, unreachable_grace()).await;
    let connection = harness
        .manager
        .status(host)
        .and_then(|status| status.client)
        .expect("the premise: the local host is connected")
        .connection_id();
    let origin = AgentOrigin {
        host,
        connection,
        agent_instance: None,
        generation: 0,
    };
    let handler: std::sync::Arc<dyn AgentRequestHandler> =
        HelmAgentRequests::for_state(&harness.state);
    let notify = || AgentVerb::Notify {
        reason: "deploy: no credentials".into(),
    };

    let outcome = handler.handle(origin, "victim", notify()).await;
    assert!(matches!(outcome, AgentOutcome::Ok { .. }), "{outcome:?}");
    taken(&harness, 1).await;
    assert!(
        holds(&harness, host, "victim", Kind::Blocked),
        "the premise: victim's alert is held"
    );
    // Fill the host's marks up to the cap with marks dated far ahead of any report, so the next mark makes the host one
    // over and the oldest, victim's, is the one evicted. Written straight to the table: only how many there are and
    // their order matter.
    {
        let db = harness.store.connection_for_test();
        let conn = db.lock();
        let far_ahead_ms: i64 = 4_102_444_800_000;
        for n in 0..LIST_SESSIONS_CAP - 1 {
            conn.execute(
                "INSERT INTO session_blocked (host_id, session_id, blocked_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![host, format!("seeded-{n}"), far_ahead_ms],
            )
            .unwrap();
        }
    }
    let revision = harness.manager.events().revision();

    // Hold the store's connection on a blocking thread, so no lock guard lives across this task's awaits and the mark's
    // own blocking task waits on it: that wait is the moment a withdrawn connection drops the answer.
    let db = harness.store.connection_for_test();
    let (held_tx, held_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let holder = tokio::task::spawn_blocking(move || {
        let _held = db.lock();
        let _ = held_tx.send(());
        let _ = release_rx.recv();
    });
    held_rx.await.expect("the holder takes the connection");
    let mut report = Box::pin(handler.handle(origin, "fresh", notify()));
    assert!(report.as_mut().now_or_never().is_none());
    // This test runs on a current-thread runtime, where work the report hands to a task of its own runs only while this
    // task yields. A few turns let that work reach the mark's database write and wait there, so the drop below lands
    // mid-write whether the report's steps run inline or on their own task.
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    assert!(
        report.as_mut().now_or_never().is_none(),
        "the premise: the report waits on the held database"
    );
    drop(report);
    release_tx.send(()).unwrap();
    holder.await.unwrap();

    taken(&harness, 2).await;
    assert!(
        holds(&harness, host, "fresh", Kind::Blocked),
        "the report's own alert was queued"
    );
    assert!(
        !holds(&harness, host, "victim", Kind::Blocked),
        "the evicted mark's alert was withdrawn"
    );
    let keys = [
        SessionKey::new(host, "fresh"),
        SessionKey::new(host, "victim"),
    ];
    assert_eq!(
        harness.store.blocked_sessions(&keys).await.unwrap(),
        std::collections::HashSet::from([SessionKey::new(host, "fresh")]),
        "fresh is marked and victim's mark was evicted"
    );
    assert!(
        harness.manager.events().revision() > revision,
        "the report woke clients (the new mark and the eviction each wake them)"
    );
}

// ---- The grace period ------------------------------------------------------------------------------------------------
//
// The rules are pinned on `Attention` alone with injected times, where every edge (exactly at the start, one
// millisecond before the due time) can be named. The sender's own use of them, which reads the clock, is pinned
// against the stand-in server on a paused clock, and the withdrawals' wiring (a cleared mark, a disconnect, a host
// entry's removal) against a real helm.

/// The grace period the rule tests hold alerts for.
const GRACE: Duration = Duration::from_secs(10);

/// An alert of `kind` about `id` on `host`, begun at `started_at`, titled "title <id>" so the alerts a test takes back
/// say which they were.
fn alert(host: HostId, id: &str, kind: AlertKind, started_at: Instant) -> Alert {
    Alert {
        agent_instance: None,
        key: SessionKey::new(host, id),
        title: format!("title {id}"),
        kind,
        started_at,
    }
}

/// A waiting alert about `id` on host 1.
fn waiting(id: &str, started_at: Instant) -> Alert {
    alert(1, id, AlertKind::Waiting, started_at)
}

/// A blocked alert about `id` on host 1, for `reason`.
fn blocked(id: &str, reason: &str, started_at: Instant) -> Alert {
    alert(
        1,
        id,
        AlertKind::Blocked {
            reason: reason.into(),
        },
        started_at,
    )
}

/// The alerts' texts as the sender would send them on host "h", so a test reads which alerts, of which kind, came back.
fn bodies(alerts: Vec<Alert>) -> Vec<String> {
    alerts
        .into_iter()
        .map(|alert| alert.kind.body(&alert.title, "h"))
        .collect()
}

/// The texts of every alert due at `now`, taken one by one the way the sender takes them, so in the order they would be
/// sent if nothing were withdrawn in between.
fn due_bodies(attention: &mut Attention, now: Instant) -> Vec<String> {
    bodies(std::iter::from_fn(|| attention.take_due(now)).collect())
}

/// A session can change agents without ever leaving Waiting. Even if the replacement first reads Unknown,
/// end the old spell immediately and settle the new agent's wait from its own first Waiting reading.
#[farhelm_testtrace::test]
fn replacement_starts_a_fresh_waiting_spell() {
    for first in [SessionStatus::Unknown, SessionStatus::Waiting] {
        let now = Instant::now();
        let mut policy = Policy::default();
        let old = [observation("s", SessionStatus::Waiting)];
        assert!(policy.observe(&old, now, true).is_empty(), "baseline");
        let mut next = observation("s", first);
        next.agent_instance = Some("next".into());
        let arrived = now + SETTLE;
        assert!(
            policy
                .observe(std::slice::from_ref(&next), arrived, true)
                .is_empty()
        );
        assert_eq!(policy.take_ended(), [("s".into(), None)]);
        let start = if next.status == SessionStatus::Waiting {
            arrived
        } else {
            arrived + SETTLE
        };
        next.status = SessionStatus::Waiting;
        let list = [next];
        assert!(policy.observe(&list, start, true).is_empty());
        let settled = policy.observe(&list, start + SETTLE, true);
        assert_eq!(settled.len(), 1);
        assert_eq!(settled[0].agent_instance.as_deref(), Some("next"));
        assert_eq!(settled[0].since, start);
        assert!(policy.take_ended().is_empty());
    }
}

/// The mark or spell can change hands before the old withdrawal arrives. The new alert gets its own
/// grace period, and a queued copy of the old alert cannot displace it after the withdrawal.
#[farhelm_testtrace::test]
fn a_late_withdrawal_preserves_the_replacement_alert_and_deadline() {
    let start = Instant::now();
    let later = start + Duration::from_secs(1);
    let key = SessionKey::new(1, "s");
    for kind in [Kind::Blocked, Kind::Waiting] {
        let report = |at| match kind {
            Kind::Blocked => blocked("s", "help", at),
            Kind::Waiting => waiting("s", at),
        };
        let mut attention = Attention::default();
        assert!(attention.admit(report(start), start, GRACE).is_none());
        assert_eq!(attention.next_due(), Some(start + GRACE));
        let mut next = report(later);
        next.agent_instance = Some("next".into());
        assert!(attention.admit(next, later, GRACE).is_none());
        assert_eq!(attention.next_due(), Some(later + GRACE));
        attention.cancel(&key, kind, None, later);
        assert!(attention.admit(report(start), later, GRACE).is_none());
        let survivor = attention.take_due(later + GRACE).unwrap();
        assert_eq!(survivor.agent_instance.as_deref(), Some("next"));
        assert_eq!(survivor.started_at, later);
        assert!(attention.next_due().is_none());
    }
}

/// The grace period exists so an alert the user would not need is never sent, which only works if it is really held
/// until its time and then really sent. Specified: an alert taken at `t` under a 10-second grace period is held, due
/// at `t + 10 s`; nothing is due a millisecond before that; at the due time it comes back once, and nothing is held
/// after.
#[farhelm_testtrace::test]
fn an_alert_is_held_until_its_grace_period_ends() {
    let start = Instant::now();
    let taken = start + SETTLE;
    let mut attention = Attention::default();
    assert!(attention.admit(waiting("a", start), taken, GRACE).is_none());
    let due = taken + GRACE;
    assert_eq!(attention.next_due(), Some(due));
    assert!(attention.take_due(due - Duration::from_millis(1)).is_none());
    assert_eq!(
        due_bodies(&mut attention, due),
        ["title a on h is waiting for you"]
    );
    assert_eq!(attention.next_due(), None);
}

/// A grace period of zero is how a user keeps the old behavior, so it must not hold anything. Specified: under a zero
/// grace period an alert comes back to be sent at once and nothing is held.
#[farhelm_testtrace::test]
fn a_zero_grace_period_sends_at_once() {
    let start = Instant::now();
    let mut attention = Attention::default();
    let sent = attention.admit(blocked("a", "stuck", start), start, Duration::ZERO);
    assert_eq!(
        bodies(sent.into_iter().collect()),
        ["title a on h is blocked: stuck"]
    );
    assert_eq!(attention.next_due(), None);
}

/// Attention is the evidence that the user already knows, so it must withdraw an alert whether the alert is held or
/// still on its way: the waiting spell settles three seconds after it begins, and a user who switched to the session
/// meanwhile must not be told about it ten seconds later. Specified: attention after a held alert began withdraws it;
/// attention during the settling time, before the alert is even taken, drops it when it is; attention at the very
/// moment an alert began counts; and attention withdraws both kinds for that session and nothing for another.
#[farhelm_testtrace::test]
fn attention_since_an_alert_began_withdraws_it() {
    let start = Instant::now();
    let second = Duration::from_secs(1);
    let mut attention = Attention::default();
    assert!(
        attention
            .admit(waiting("a", start), start + SETTLE, GRACE)
            .is_none()
    );
    assert!(
        attention
            .admit(blocked("a", "stuck", start), start + SETTLE, GRACE)
            .is_none()
    );
    assert!(
        attention
            .admit(waiting("b", start), start + SETTLE, GRACE)
            .is_none()
    );
    attention.note_aware(&SessionKey::new(1, "a"), start + SETTLE + second);
    assert_eq!(
        due_bodies(&mut attention, start + SETTLE * 10 + GRACE),
        ["title b on h is waiting for you"],
        "a's held alerts were withdrawn, b's was not"
    );

    let mut attention = Attention::default();
    attention.note_aware(&SessionKey::new(1, "a"), start + second);
    assert!(
        attention
            .admit(waiting("a", start), start + SETTLE, GRACE)
            .is_none()
    );
    assert_eq!(
        attention.next_due(),
        None,
        "attention during the settling time dropped the alert"
    );

    let mut attention = Attention::default();
    attention.note_aware(&SessionKey::new(1, "a"), start);
    assert!(
        attention
            .admit(waiting("a", start), start + SETTLE, GRACE)
            .is_none()
    );
    assert_eq!(attention.next_due(), None, "attention at the start counts");
}

/// A delayed signal reports when the user acted, and the alerts must take that time, not the arrival's: an alert that
/// began after the interaction but before its signal arrived is not something the user saw. Specified: with two
/// alerts held, one begun before the interaction and one after it, attention noted at the interaction's time
/// withdraws only the first; a delayed record older than the session's latest one does not move that record back.
#[farhelm_testtrace::test]
fn attention_dated_in_the_past_withdraws_only_what_began_by_then() {
    let start = Instant::now();
    let acted = start + Duration::from_secs(1);
    let arrived = acted + Duration::from_secs(2);
    let mut attention = Attention::default();
    assert!(
        attention
            .admit(waiting("a", start), arrived, GRACE)
            .is_none()
    );
    let begun_after = acted + Duration::from_millis(500);
    assert!(
        attention
            .admit(blocked("a", "stuck", begun_after), arrived, GRACE)
            .is_none()
    );
    attention.note_aware(&SessionKey::new(1, "a"), acted);
    assert_eq!(
        due_bodies(&mut attention, arrived + GRACE),
        ["title a on h is blocked: stuck"],
        "the alert begun between the interaction and its signal stays"
    );
    attention.note_aware(&SessionKey::new(1, "a"), arrived);
    attention.note_aware(&SessionKey::new(1, "a"), acted);
    assert_eq!(
        attention.last_aware.get(&SessionKey::new(1, "a")),
        Some(&arrived),
        "an older record does not replace a newer one"
    );
}

/// Attention is about what the user has seen, so attention before something began cannot mean they saw it: the user
/// who typed into a session a minute ago must still hear that it now waits. Specified: attention one second before an
/// alert began leaves it held, and it is sent at its due time.
#[farhelm_testtrace::test]
fn attention_before_an_alert_began_does_not_withdraw_it() {
    let aware = Instant::now();
    let start = aware + Duration::from_secs(1);
    let mut attention = Attention::default();
    attention.note_aware(&SessionKey::new(1, "a"), aware);
    assert!(
        attention
            .admit(waiting("a", start), start + SETTLE, GRACE)
            .is_none()
    );
    assert_eq!(
        due_bodies(&mut attention, start + SETTLE + GRACE),
        ["title a on h is waiting for you"]
    );
}

/// An alert about something that is over would be a false alarm, and the withdrawal may reach the sender before the
/// alert does. Specified: withdrawing a session's waiting alert leaves its blocked one, and the other way round;
/// withdrawing a host's alerts leaves another host's, and withdrawing only its waiting alerts (a connection's end)
/// leaves its blocked ones, held or queued; a withdrawal recorded before an alert is taken drops that alert
/// when it began before the withdrawal, and holds it when it began after (the session's next wait, the host's next
/// connection).
#[farhelm_testtrace::test]
fn withdrawals_cancel_their_own_alerts_held_or_queued() {
    let start = Instant::now();
    let later = start + Duration::from_secs(1);
    let far = start + SETTLE * 10 + GRACE * 10;
    let key = SessionKey::new(1, "a");

    let mut attention = Attention::default();
    assert!(attention.admit(waiting("a", start), start, GRACE).is_none());
    assert!(
        attention
            .admit(blocked("a", "stuck", start), start, GRACE)
            .is_none()
    );
    attention.cancel(&key, Kind::Waiting, None, later);
    assert_eq!(
        due_bodies(&mut attention, far),
        ["title a on h is blocked: stuck"],
        "leaving Waiting withdraws only the waiting alert"
    );

    let mut attention = Attention::default();
    assert!(attention.admit(waiting("a", start), start, GRACE).is_none());
    assert!(
        attention
            .admit(blocked("a", "stuck", start), start, GRACE)
            .is_none()
    );
    attention.cancel(&key, Kind::Blocked, None, later);
    assert_eq!(
        due_bodies(&mut attention, far),
        ["title a on h is waiting for you"],
        "a cleared mark withdraws only the blocked alert"
    );

    let mut attention = Attention::default();
    assert!(attention.admit(waiting("a", start), start, GRACE).is_none());
    assert!(
        attention
            .admit(alert(2, "z", AlertKind::Waiting, start), start, GRACE)
            .is_none()
    );
    attention.cancel_host(1, &[Kind::Waiting, Kind::Blocked], later);
    assert_eq!(
        due_bodies(&mut attention, far),
        ["title z on h is waiting for you"],
        "a host's withdrawal leaves another host's alerts"
    );

    let mut attention = Attention::default();
    assert!(attention.admit(waiting("a", start), start, GRACE).is_none());
    assert!(
        attention
            .admit(blocked("a", "stuck", start), start, GRACE)
            .is_none()
    );
    attention.cancel_host(1, &[Kind::Waiting], later);
    assert!(
        attention
            .admit(blocked("b", "queued", start), later, GRACE)
            .is_none()
    );
    let mut sent = due_bodies(&mut attention, far);
    sent.sort();
    assert_eq!(
        sent,
        [
            "title a on h is blocked: stuck",
            "title b on h is blocked: queued"
        ],
        "a connection's end withdraws only waiting alerts, held or queued"
    );

    let mut attention = Attention::default();
    attention.cancel(&key, Kind::Blocked, None, later);
    attention.cancel_host(2, &[Kind::Waiting, Kind::Blocked], later);
    assert!(
        attention
            .admit(blocked("a", "stuck", start), later, GRACE)
            .is_none()
    );
    assert!(
        attention
            .admit(alert(2, "z", AlertKind::Waiting, start), later, GRACE)
            .is_none()
    );
    assert_eq!(
        attention.next_due(),
        None,
        "both were withdrawn in the queue"
    );
    let next = later + Duration::from_secs(1);
    assert!(
        attention
            .admit(blocked("a", "again", next), next, GRACE)
            .is_none()
    );
    assert!(
        attention
            .admit(alert(2, "z", AlertKind::Waiting, next), next, GRACE)
            .is_none()
    );
    assert_eq!(
        due_bodies(&mut attention, far).len(),
        2,
        "what began after the withdrawals is held as usual"
    );
}

/// An agent can report blocked several times in a row; each report must not restart the wait or send twice.
/// Specified: a second blocked alert for a session already holding one keeps the first's due time and replaces its
/// reason, and only one comes back; one taken after the grace period was turned off goes at once and leaves nothing
/// held.
#[farhelm_testtrace::test]
fn a_repeated_alert_keeps_its_due_time_and_sends_once() {
    let start = Instant::now();
    let mut attention = Attention::default();
    assert!(
        attention
            .admit(blocked("a", "first", start), start, GRACE)
            .is_none()
    );
    let again = start + Duration::from_secs(5);
    assert!(
        attention
            .admit(blocked("a", "second", again), again, GRACE)
            .is_none()
    );
    assert_eq!(attention.next_due(), Some(start + GRACE));
    assert_eq!(
        due_bodies(&mut attention, start + GRACE),
        ["title a on h is blocked: second"]
    );

    assert!(
        attention
            .admit(blocked("a", "held", start), start, GRACE)
            .is_none()
    );
    assert!(
        attention
            .admit(blocked("a", "now", again), again, Duration::ZERO)
            .is_some()
    );
    assert_eq!(
        attention.next_due(),
        None,
        "sent at once after the grace period was turned off, it replaces the held one"
    );
}

/// Sending an alert can take seconds, and only an alert that is still held can be withdrawn, so the sender must not
/// take more than the one it is about to send. Specified: with three alerts due, taking one gives the earliest; one
/// withdrawn after that is never given out; the next take gives the one left, and then nothing is held.
#[farhelm_testtrace::test]
fn alerts_due_together_are_taken_one_at_a_time() {
    let start = Instant::now();
    let second = Duration::from_secs(1);
    let far = start + GRACE * 2;
    let mut attention = Attention::default();
    // Held in another order than they fall due, so the order is the due times' and not the insertion's.
    for (id, taken) in [
        ("c", start + second * 2),
        ("a", start),
        ("b", start + second),
    ] {
        assert!(attention.admit(waiting(id, start), taken, GRACE).is_none());
    }
    assert_eq!(
        bodies(attention.take_due(far).into_iter().collect()),
        ["title a on h is waiting for you"]
    );
    attention.cancel(
        &SessionKey::new(1, "b"),
        Kind::Waiting,
        None,
        start + second * 3,
    );
    assert_eq!(
        bodies(attention.take_due(far).into_iter().collect()),
        ["title c on h is waiting for you"],
        "b was withdrawn before its turn"
    );
    assert!(attention.take_due(far).is_none());
    assert_eq!(attention.next_due(), None);
}

/// Every session the user ever attends to would otherwise leave a record for the helm's whole life. Specified: past
/// the prune threshold, records older than the horizon go and the fresh one stays; under the threshold, old records
/// stay; a prune that frees nothing doubles the threshold, so a keystroke does not scan every fresh record.
#[farhelm_testtrace::test]
fn withdrawal_records_are_bounded() {
    let start = Instant::now();
    let mut attention = Attention::default();
    for n in 0..RECORDS_PRUNE_AT {
        attention.note_aware(&SessionKey::new(1, format!("s{n}")), start);
    }
    assert_eq!(
        attention.last_aware.len(),
        RECORDS_PRUNE_AT,
        "nothing is pruned at the threshold"
    );
    let fresh = SessionKey::new(1, "fresh");
    let now = start + RECORD_HORIZON;
    attention.note_aware(&fresh, now);
    assert_eq!(attention.last_aware.keys().collect::<Vec<_>>(), [&fresh]);

    // A prune that frees nothing moves the threshold up, so the next records do not each scan them all again.
    for n in 0..RECORDS_PRUNE_AT {
        attention.note_aware(&SessionKey::new(1, format!("t{n}")), now);
    }
    assert_eq!(attention.records(), RECORDS_PRUNE_AT + 1);
    assert_eq!(attention.prune_at, (RECORDS_PRUNE_AT + 1) * 2);
}

/// The host refresh withdraws a held waiting alert from what the policy reports as ended, so every way a spell ends
/// must be reported. Specified: a spell ends when its session reads as something other than Waiting or Unknown, when
/// it leaves the listing, and when waiting alerts are turned off; an Unknown reading ends nothing; each end is
/// reported once.
#[farhelm_testtrace::test]
fn the_policy_reports_every_spell_that_ended() {
    let now = Instant::now();
    let mut policy = Policy::default();
    assert!(policy.observe(&[], now, true).is_empty());
    let list = [
        observation("a", SessionStatus::Waiting),
        observation("b", SessionStatus::Waiting),
        observation("c", SessionStatus::Waiting),
    ];
    assert!(policy.observe(&list, now, true).is_empty());
    assert!(policy.take_ended().is_empty());
    let next = [
        observation("a", SessionStatus::Running),
        observation("c", SessionStatus::Unknown),
    ];
    assert!(policy.observe(&next, now + SETTLE, true).is_empty());
    let mut ended = policy.take_ended();
    ended.sort();
    assert_eq!(
        ended,
        [("a".into(), None), ("b".into(), None)],
        "a left Waiting and b left the listing"
    );
    assert!(policy.take_ended().is_empty(), "reported once");
    assert!(policy.observe(&next, now + SETTLE, false).is_empty());
    assert_eq!(
        policy.take_ended(),
        [("c".into(), None)],
        "turning alerts off ends c's spell"
    );
}

/// The grace period is a stored setting with a bound, and an older client's save must not reset it. Specified: a save
/// naming 600 seconds stores it; one naming 601 is refused with a fixed message; a save that leaves it out keeps the
/// stored one; a configuration that never chose one reads as the 10-second default.
#[farhelm_testtrace::test]
fn the_grace_period_saves_within_its_bound() {
    let previous = Config {
        settings: Settings::default(),
        token: None,
    };
    assert_eq!(
        previous.settings.grace_period_secs,
        farhelm_proto::ntfy::DEFAULT_GRACE_PERIOD_SECS
    );
    let with = |secs: Option<u32>| SaveSettings {
        grace_period_secs: secs,
        ..save("https://ntfy.sh", None, true)
    };
    let saved = Config::saved(previous.clone(), with(Some(600))).unwrap();
    assert_eq!(saved.settings.grace_period_secs, 600);
    assert_eq!(
        Config::saved(previous.clone(), with(Some(601))).err(),
        Some("the grace period must be at most 600 seconds")
    );
    let kept = Config::saved(saved, with(None)).unwrap();
    assert_eq!(kept.settings.grace_period_secs, 600);
}

/// The stored grace period must survive the database and come back through the route, or the Settings card would
/// show and resend a value the helm does not hold. Specified: saving 45 seconds through `PUT /api/ntfy-alerts` answers
/// 45, and the next `GET` answers 45; a `PUT` naming 601 is refused with 400 and leaves 45 stored.
#[farhelm_testtrace::test]
async fn the_grace_period_round_trips_through_the_route() {
    let harness = helm().await;
    let mut body = serde_json::to_value(save("https://ntfy.sh", None, true)).unwrap();
    body["grace_period_secs"] = 45.into();
    let response = harness
        .router()
        .oneshot(request("PUT", "/api/ntfy-alerts", body.clone()))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let answered: serde_json::Value = serde_json::from_str(&text(response).await).unwrap();
    assert_eq!(answered["grace_period_secs"], 45);
    body["grace_period_secs"] = 601.into();
    let response = harness
        .router()
        .oneshot(request("PUT", "/api/ntfy-alerts", body))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let response = harness
        .router()
        .oneshot(request("GET", "/api/ntfy-alerts", serde_json::Value::Null))
        .await
        .unwrap();
    let read: serde_json::Value = serde_json::from_str(&text(response).await).unwrap();
    assert_eq!(read["grace_period_secs"], 45);
}

/// Save `grace` as the grace period on the stand-in at `server`, with every alert switched on.
async fn save_grace(harness: &Harness, server: &StandIn, grace: Duration) {
    let config = SaveSettings {
        grace_period_secs: Some(u32::try_from(grace.as_secs()).unwrap()),
        ..save(&server.server_url, Some(TOKEN), true)
    };
    harness.store.save_ntfy_config(config).await.ok().unwrap();
}

/// Wait until the sender has taken and decided `count` alerts in all, so a test acts on a held alert only once it is
/// held. Real time: the sender reads the settings from the database before deciding.
async fn taken(harness: &Harness, count: u64) {
    let mut taken = harness.state.ntfy.0.taken.clone();
    tokio::time::timeout(Duration::from_secs(10), taken.wait_for(|n| *n >= count))
        .await
        .expect("the sender did not take the alert")
        .expect("the sender is gone");
}

/// Whether the sender holds an alert of `kind` for `id` on `host` now.
fn holds(harness: &Harness, host: HostId, id: &str, kind: Kind) -> bool {
    harness
        .state
        .ntfy
        .attention()
        .held
        .contains_key(&(SessionKey::new(host, id), kind))
}

/// A grace period no wiring test can live through: an alert that leaves the held map during one was withdrawn, not
/// sent, which the stand-in receiving nothing confirms.
fn unreachable_grace() -> Duration {
    Duration::from_secs(u64::from(farhelm_proto::ntfy::MAX_GRACE_PERIOD_SECS))
}

/// Assert the stand-in received no alert at all.
fn nothing_sent(server: &StandIn) {
    assert_eq!(
        server
            .received
            .lock()
            .unwrap()
            .iter()
            .map(|request| request.body.clone())
            .collect::<Vec<_>>(),
        Vec::<String>::new(),
        "an alert was sent"
    );
}

/// The sender must really sleep until a held alert is due and then send it, with nothing else waking it: the user
/// relies on the alert arriving even when nothing else happens in the fleet. Specified, on a paused clock: a waiting
/// alert queued under a 10-second grace period is held and unsent; nine seconds on it is still held; past ten it is
/// sent, with the usual text.
#[farhelm_testtrace::test]
async fn the_sender_sends_a_held_alert_when_it_is_due() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    save_grace(&harness, &server, GRACE).await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.state.ntfy.enqueue(host, settled_now());
    taken(&harness, 1).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting),
        "the premise: it is held"
    );
    tokio::time::pause();
    tokio::time::advance(GRACE - Duration::from_secs(1)).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting) && server.received.lock().unwrap().is_empty(),
        "still held a second before its due time"
    );
    tokio::time::advance(Duration::from_secs(2)).await;
    tokio::time::resume();
    server.arrived(1).await;
    assert_eq!(
        server.received.lock().unwrap()[0].body,
        format!("{TITLE} on this machine is waiting for you")
    );
}

/// Forwarding a manual compaction withdraws a waiting alert even if the supervisor later refuses the request.
/// A waiting alert isolates the attention hook since clearing a blocked mark can also withdraw a blocked alert.
/// The sender handles the queue in order, so seeing the later alert first proves the withdrawn one never went out.
#[farhelm_testtrace::test]
async fn attention_keeps_a_held_alert_from_being_sent() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    save_grace(&harness, &server, GRACE).await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.state.ntfy.enqueue(host, settled_now());
    taken(&harness, 1).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting),
        "the premise: it is held"
    );
    crate::attention::terminal_input(
        &harness.state,
        &SessionKey::new(host, SESSION),
        farhelm_proto::StreamKind::DirectAgent,
        &crate::attention::compact_request().encode().unwrap(),
    );
    assert!(!holds(&harness, host, SESSION, Kind::Waiting));
    tokio::time::pause();
    tokio::time::advance(GRACE * 2).await;
    tokio::time::resume();
    save_grace(&harness, &server, Duration::ZERO).await;
    harness.state.ntfy.enqueue(
        host,
        Settled {
            agent_instance: None,
            id: "other".into(),
            title: "other title".into(),
            since: Instant::now(),
        },
    );
    server.arrived(1).await;
    assert_eq!(
        server
            .received
            .lock()
            .unwrap()
            .iter()
            .map(|request| request.body.clone())
            .collect::<Vec<_>>(),
        ["other title on this machine is waiting for you"]
    );
}

/// A cleared blocked mark means the agent's report is over, whichever path cleared it, so its alert must be withdrawn
/// through the one exit every clear takes. Specified: an agent's report on a session marks it and holds its blocked
/// alert; clearing the mark through `attention::clear` withdraws it, and nothing was sent.
#[farhelm_testtrace::test]
async fn a_cleared_mark_withdraws_its_held_blocked_alert() {
    let server = stand_in(Answer::Success).await;
    let harness = helm().await;
    save_grace(&harness, &server, unreachable_grace()).await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    let key = SessionKey::new(host, SESSION);
    harness.store.mark_blocked(&key).await.unwrap();
    harness.state.ntfy.enqueue_blocked(
        key.clone(),
        None,
        TITLE.into(),
        "stuck".into(),
        Instant::now(),
    );
    taken(&harness, 1).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Blocked),
        "the premise: it is held"
    );
    assert!(
        crate::attention::clear(
            &harness.store,
            harness.manager.events(),
            &harness.state.ntfy,
            &key,
            crate::store::ClearBlock::Session,
        )
        .await
        .unwrap(),
        "the premise: the mark was there"
    );
    assert!(!holds(&harness, host, SESSION, Kind::Blocked));
    nothing_sent(&server);
}

/// A host whose connection ended can no longer say whether its sessions still wait, and the next connection starts a
/// fresh baseline, so nothing would ever end a spell the old connection settled. A blocked mark is durable, though, and
/// the agent is still blocked, so a connection blip must not cost the user that alert. Specified: with a held waiting
/// alert and a held blocked alert for a session on a connected host, once its connection drops and the host has
/// reconnected, the waiting alert is withdrawn, the blocked one is still held, and nothing was sent.
#[farhelm_testtrace::test]
async fn a_disconnect_withdraws_only_its_hosts_held_waiting_alerts() {
    let server = stand_in(Answer::Success).await;
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("grace-local".to_string()),
            sessions: vec![session(SESSION, 1)],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.await_refreshed(host).await;
    let incarnation = harness.manager.status(host).unwrap().incarnation;
    save_grace(&harness, &server, unreachable_grace()).await;
    let key = SessionKey::new(host, SESSION);
    harness.store.mark_blocked(&key).await.unwrap();
    harness.state.ntfy.enqueue(host, settled_now());
    harness
        .state
        .ntfy
        .enqueue_blocked(key, None, TITLE.into(), "stuck".into(), Instant::now());
    taken(&harness, 2).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting)
            && holds(&harness, host, SESSION, Kind::Blocked),
        "the premise: both are held"
    );
    harness.fleet.kill_connection(host);
    harness.await_refreshed_after(host, incarnation).await;
    assert!(!holds(&harness, host, SESSION, Kind::Waiting));
    assert!(
        holds(&harness, host, SESSION, Kind::Blocked),
        "the blocked alert outlives the connection"
    );
    nothing_sent(&server);
}

/// The host refresh withdraws a held waiting alert once the session stops waiting, through the spells the waiting
/// policy reports as ended; a refactor that moved that step out of the observation would leave such alerts to go out.
/// Specified: with waiting alerts on and a session already waiting at the baseline, a held waiting alert for it is
/// withdrawn by the refresh that reads it running, and nothing was sent.
#[farhelm_testtrace::test]
async fn a_refresh_that_reads_a_session_no_longer_waiting_withdraws_its_alert() {
    let server = stand_in(Answer::Success).await;
    let mut waiting_session = session(SESSION, 1);
    waiting_session.status = SessionStatus::Waiting;
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("grace-refresh".to_string()),
            sessions: vec![waiting_session],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.await_refreshed(host).await;
    save_grace(&harness, &server, unreachable_grace()).await;
    // The first listing after alerts come on is the waiting baseline; the session is in it, waiting, so the policy
    // tracks it and reports its spell's end.
    harness.refresh_to_completion(host).await;
    harness.state.ntfy.enqueue(host, settled_now());
    taken(&harness, 1).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting),
        "the premise: it is held"
    );
    harness.fleet.edit(host, |script| {
        script.sessions[0].status = SessionStatus::Running;
    });
    harness.refresh_to_completion(host).await;
    assert!(!holds(&harness, host, SESSION, Kind::Waiting));
    nothing_sent(&server);
}

/// Removing a host entry aborts its connection without its own teardown, and its blocked marks go by the database's
/// cascade rather than through `attention::cleared_marks`, so the removal must withdraw the host's alerts itself.
/// Specified: a held alert for a session on an ssh host is withdrawn when the host's entry is removed, a held alert on
/// another host stays, and nothing was sent.
#[farhelm_testtrace::test]
async fn removing_a_host_withdraws_its_held_alerts() {
    let server = stand_in(Answer::Success).await;
    let (builder, remote) = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .ssh(
            "grace-remote.example",
            HostScript {
                identity: Some("grace-remote".to_string()),
                sessions: vec![session(SESSION, 1)],
                ..HostScript::default()
            },
        )
        .await;
    let harness = builder.start().await;
    let local = crate::rest_harness::local_id(&harness.store).await;
    harness.await_refreshed(remote).await;
    save_grace(&harness, &server, unreachable_grace()).await;
    harness.state.ntfy.enqueue(remote, settled_now());
    harness.state.ntfy.enqueue(local, settled_now());
    taken(&harness, 2).await;
    assert!(
        holds(&harness, remote, SESSION, Kind::Waiting)
            && holds(&harness, local, SESSION, Kind::Waiting),
        "the premise: both are held"
    );
    let response = crate::hosts::remove_host(
        axum::extract::State(Arc::clone(&harness.state)),
        axum::extract::Path(remote),
        axum::extract::Query(Default::default()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(!holds(&harness, remote, SESSION, Kind::Waiting));
    assert!(
        holds(&harness, local, SESSION, Kind::Waiting),
        "another host's alert stays"
    );
    nothing_sent(&server);
}

/// The attention route dates an interaction by the age the desktop app reports, so a delayed signal withdraws only
/// what began before the user acted, and refuses an age no honest client sends. Specified: with a waiting alert held
/// for a listed session, an interaction aged 30 seconds (before the alert began) leaves it held; one aged over a
/// minute is refused with 400 and leaves it held; one with no age withdraws it; nothing was sent.
#[farhelm_testtrace::test]
async fn an_aged_interaction_withdraws_only_what_began_before_it() {
    let server = stand_in(Answer::Success).await;
    let harness = FleetBuilder::new()
        .await
        .ntfy_client(client())
        .local(HostScript {
            identity: Some("grace-aged".to_string()),
            sessions: vec![session(SESSION, 1)],
            ..HostScript::default()
        })
        .await
        .start()
        .await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.await_refreshed(host).await;
    save_grace(&harness, &server, unreachable_grace()).await;
    harness.state.ntfy.enqueue(host, settled_now());
    taken(&harness, 1).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting),
        "the premise: it is held"
    );
    let path = format!(
        "/api/sessions/{}/attention",
        harness.session_ref(host, SESSION)
    );
    let post = |body: serde_json::Value| harness.router().oneshot(request("POST", &path, body));
    let response = post(serde_json::json!({"kind": "interaction", "age_ms": 30_000}))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting),
        "attention from before the alert began withdraws nothing"
    );
    let response = post(serde_json::json!({
        "kind": "interaction",
        "age_ms": farhelm_proto::MAX_ATTENTION_AGE_MS + 1
    }))
    .await
    .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(holds(&harness, host, SESSION, Kind::Waiting));
    let response = post(serde_json::json!({"kind": "interaction"}))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(!holds(&harness, host, SESSION, Kind::Waiting));
    nothing_sent(&server);
}

// Quiet hours: the save's rules, the priority a sent alert goes out at, Off dropping alerts before the rate cap, and
// what Send test does and reports. The local hour is the sender's test cell (`Alerts::set_local_hour_for_test`), never
// the machine's clock or zone.

/// The quiet hours this section saves: 22:00 to 07:00 at `priority`, on.
fn quiet(priority: Option<Priority>) -> farhelm_proto::ntfy::QuietHours {
    farhelm_proto::ntfy::QuietHours {
        enabled: true,
        start_hour: 22,
        end_hour: 7,
        priority,
    }
}

/// Save every alert switched on with no grace period, at the saved priority Urgent, and `quiet` as the quiet hours,
/// on the stand-in at `server`.
async fn save_quiet(
    harness: &Harness,
    server: &StandIn,
    quiet_hours: farhelm_proto::ntfy::QuietHours,
) {
    let config = SaveSettings {
        quiet_hours: Some(quiet_hours),
        ..save(&server.server_url, Some(TOKEN), true)
    };
    harness.store.save_ntfy_config(config).await.ok().unwrap();
}

/// The priority header of the `index`th request the stand-in received.
fn priority_header(server: &StandIn, index: usize) -> String {
    server.received.lock().unwrap()[index].headers["priority"]
        .to_str()
        .unwrap()
        .to_string()
}

/// A stored range quiet hours could never match would silence nothing while the form showed it on, and an older
/// client's save must not drop the user's quiet hours. Specified: a range that wraps past midnight saves; whether or not
/// quiet hours are on, an hour of 24 or more is refused with the hours message and a start equal to the end with the
/// different-hours message; a save without quiet hours keeps the stored ones, Off included.
#[farhelm_testtrace::test]
fn quiet_hours_save_within_their_rules() {
    let previous = Config {
        settings: Settings::default(),
        token: None,
    };
    let with = |quiet_hours| SaveSettings {
        quiet_hours,
        ..save("https://ntfy.sh", None, true)
    };
    let saved = Config::saved(previous.clone(), with(Some(quiet(None)))).unwrap();
    assert_eq!(saved.settings.quiet_hours, quiet(None));
    for enabled in [true, false] {
        for (start_hour, end_hour) in [(24, 7), (22, 24), (255, 0)] {
            assert_eq!(
                Config::saved(
                    previous.clone(),
                    with(Some(farhelm_proto::ntfy::QuietHours {
                        enabled,
                        start_hour,
                        end_hour,
                        ..quiet(None)
                    }))
                )
                .err(),
                Some("quiet hours must start and end on an hour from 00:00 to 23:00"),
                "{start_hour} to {end_hour}, enabled: {enabled}"
            );
        }
    }
    for enabled in [true, false] {
        assert_eq!(
            Config::saved(
                previous.clone(),
                with(Some(farhelm_proto::ntfy::QuietHours {
                    enabled,
                    start_hour: 8,
                    end_hour: 8,
                    ..quiet(None)
                }))
            )
            .err(),
            Some("quiet hours must start and end at different hours"),
            "enabled: {enabled}"
        );
    }
    let kept = Config::saved(saved, with(None)).unwrap();
    assert_eq!(kept.settings.quiet_hours, quiet(None));
}

/// The stored quiet hours must survive the database and come back through the route, Off as Off, or the form would
/// show and resend a choice the helm does not hold. Specified: a `PUT /api/ntfy-alerts` with quiet hours 21 to 6 at
/// Off answers them with a null priority and the next `GET` answers the same; a `PUT` with equal hours is refused with
/// 400 and the fixed message, and leaves them stored.
#[farhelm_testtrace::test]
async fn quiet_hours_round_trip_through_the_route() {
    let harness = helm().await;
    let mut body = serde_json::to_value(save("https://ntfy.sh", None, true)).unwrap();
    body["quiet_hours"] =
        serde_json::json!({"enabled": true, "start_hour": 21, "end_hour": 6, "priority": null});
    let response = harness
        .router()
        .oneshot(request("PUT", "/api/ntfy-alerts", body.clone()))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let answered: serde_json::Value = serde_json::from_str(&text(response).await).unwrap();
    assert_eq!(answered["quiet_hours"], body["quiet_hours"]);
    let mut equal = body.clone();
    equal["quiet_hours"]["end_hour"] = 21.into();
    let response = harness
        .router()
        .oneshot(request("PUT", "/api/ntfy-alerts", equal))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        text(response).await,
        "quiet hours must start and end at different hours"
    );
    let response = harness
        .router()
        .oneshot(request("GET", "/api/ntfy-alerts", serde_json::Value::Null))
        .await
        .unwrap();
    let read: serde_json::Value = serde_json::from_str(&text(response).await).unwrap();
    assert_eq!(read["quiet_hours"], body["quiet_hours"]);
}

/// Quiet hours exist to make alerts quieter at night, so the alert actually sent must carry their priority then and
/// the saved one otherwise, judged when it is sent. Specified: with quiet hours 22:00 to 07:00 at Min and the saved
/// priority Urgent, a waiting alert sent at 23:00 goes out at `min`, and a blocked alert sent at 12:00 at `urgent`.
#[farhelm_testtrace::test]
async fn quiet_hours_set_a_sent_alerts_priority() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    save_quiet(&harness, &server, quiet(Some(Priority::Min))).await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.state.ntfy.set_local_hour_for_test(23);
    harness.state.ntfy.enqueue(host, settled_now());
    server.arrived(1).await;
    assert_eq!(priority_header(&server, 0), "min");
    harness.state.ntfy.set_local_hour_for_test(12);
    harness.state.ntfy.enqueue_blocked(
        SessionKey::new(host, SESSION),
        None,
        TITLE.into(),
        "deploy: no credentials".into(),
        Instant::now(),
    );
    server.arrived(2).await;
    assert_eq!(priority_header(&server, 1), "urgent");
    assert!(
        server.received.lock().unwrap()[1]
            .body
            .contains("is blocked")
    );
}

/// Quiet hours set to Off must send nothing, and an alert they drop must not count against the five-a-minute cap, or
/// a quiet night would swallow the first alerts of the morning. The sender takes the queue in order, so the second
/// batch arriving shows the first was decided before it. Specified: at 03:00 with quiet hours at Off, five waiting
/// alerts for five sessions send nothing; at 12:00 five more for five other sessions all arrive at `urgent`, with no
/// "more" count, and none of the first five arrives.
#[farhelm_testtrace::test]
async fn quiet_hours_set_to_off_drop_alerts_without_using_the_rate_cap() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    save_quiet(&harness, &server, quiet(None)).await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    let settled = |name: String| Settled {
        agent_instance: None,
        id: name.clone(),
        title: name,
        since: Instant::now(),
    };
    harness.state.ntfy.set_local_hour_for_test(3);
    for n in 0..PER_MINUTE {
        harness
            .state
            .ntfy
            .enqueue(host, settled(format!("quiet-{n}")));
    }
    taken(&harness, u64::try_from(PER_MINUTE).unwrap()).await;
    // The premise: quiet hours at Off sent none of them. `taken` counts an at-once alert once it is delivered or
    // dropped, so nothing of the first five is still on its way.
    nothing_sent(&server);
    harness.state.ntfy.set_local_hour_for_test(12);
    for n in 0..PER_MINUTE {
        harness
            .state
            .ntfy
            .enqueue(host, settled(format!("day-{n}")));
    }
    server.arrived(PER_MINUTE).await;
    let received = server.received.lock().unwrap().clone();
    let bodies: Vec<String> = received.iter().map(|r| r.body.clone()).collect();
    let expected: Vec<String> = (0..PER_MINUTE)
        .map(|n| format!("day-{n} on this machine is waiting for you"))
        .collect();
    assert_eq!(bodies, expected);
    assert!(received.iter().all(|r| r.headers["priority"] == "urgent"));
}

/// Send test must say what priority it went at and why, and must still go out during quiet hours that silence
/// alerts, since checking the connection is its job (R-YAFDH). Specified, with the saved
/// priority Urgent and quiet hours 22:00 to 07:00: at 12:00 at Min it answers 200 with `urgent` and `inactive` and is
/// sent at `urgent`; at 23:00 at Min, `min` and `active`, sent at `min`; at 23:00 at Off, `urgent` and `silenced`, sent
/// at `urgent`.
#[farhelm_testtrace::test]
async fn send_test_reports_the_priority_quiet_hours_give_it() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    let cases = [
        (Some(Priority::Min), 12, "urgent", "inactive"),
        (Some(Priority::Min), 23, "min", "active"),
        (None, 23, "urgent", "silenced"),
    ];
    for (index, (priority, hour, sent, quiet_hours)) in cases.into_iter().enumerate() {
        save_quiet(&harness, &server, quiet(priority)).await;
        harness.state.ntfy.set_local_hour_for_test(hour);
        let response = harness
            .router()
            .oneshot(request(
                "POST",
                "/api/ntfy-alerts/test",
                serde_json::Value::Null,
            ))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "case {index}");
        let answered: serde_json::Value = serde_json::from_str(&text(response).await).unwrap();
        assert_eq!(
            answered,
            serde_json::json!({"priority": sent, "quiet_hours": quiet_hours}),
            "case {index}"
        );
        server.arrived(index + 1).await;
        assert_eq!(priority_header(&server, index), sent, "case {index}");
    }
}

/// Quiet hours must be judged when a held alert is finally sent, not when it was queued: an alert queued at 21:59 and
/// held through the grace period goes out after quiet hours began, and must be quiet. Judging at the queue would pass
/// every other test here, which send at once. Specified, on a paused clock: with a 10-second grace period and quiet
/// hours 22:00 to 07:00 at Min, a waiting alert queued at 12:00 is held; the hour then turns 23:00 and the clock passes
/// the grace period, and the alert arrives at `min`.
#[farhelm_testtrace::test]
async fn quiet_hours_are_decided_when_a_held_alert_is_sent() {
    let mut server = stand_in(Answer::Success).await;
    let harness = helm().await;
    let config = SaveSettings {
        grace_period_secs: Some(u32::try_from(GRACE.as_secs()).unwrap()),
        quiet_hours: Some(quiet(Some(Priority::Min))),
        ..save(&server.server_url, Some(TOKEN), true)
    };
    harness.store.save_ntfy_config(config).await.ok().unwrap();
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    harness.state.ntfy.set_local_hour_for_test(12);
    harness.state.ntfy.enqueue(host, settled_now());
    taken(&harness, 1).await;
    assert!(
        holds(&harness, host, SESSION, Kind::Waiting),
        "the premise: it is held, unsent"
    );
    nothing_sent(&server);
    harness.state.ntfy.set_local_hour_for_test(23);
    tokio::time::pause();
    tokio::time::advance(GRACE + Duration::from_secs(1)).await;
    tokio::time::resume();
    server.arrived(1).await;
    assert_eq!(priority_header(&server, 0), "min");
}

/// Hold a waiting alert for each of `ids` on `host` until the sender has decided them all, then let every grace period
/// end together. The alerts fall due in the order of `ids`, since each is taken before the next is queued.
///
/// The clock is Tokio's, paused only to jump past [`GRACE`]; the sends that follow run in real time.
async fn hold_until_due_together(harness: &Harness, host: HostId, ids: &[&str]) {
    for (n, id) in (1..).zip(ids) {
        harness.state.ntfy.enqueue(
            host,
            Settled {
                agent_instance: None,
                id: (*id).into(),
                title: format!("title {id}"),
                since: Instant::now(),
            },
        );
        taken(harness, n).await;
        assert!(
            holds(harness, host, id, Kind::Waiting),
            "the premise: {id} is held"
        );
    }
    tokio::time::pause();
    tokio::time::advance(GRACE + Duration::from_secs(1)).await;
    tokio::time::resume();
}

/// Alerts that fell due while a slow one was being sent used to go out whatever happened meanwhile: the user came back
/// and answered the second session, and the phone still buzzed about it. Specified: three alerts fall due together and
/// the server does not answer the first; the second session's wait ends meanwhile; once the first send finishes, the
/// third alert is sent and the second never is.
#[farhelm_testtrace::test]
async fn a_wait_that_ends_during_a_slow_send_is_not_sent() {
    let mut server = stand_in(Answer::HoldFirst).await;
    let harness = helm().await;
    save_grace(&harness, &server, GRACE).await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    hold_until_due_together(&harness, host, &["a", "b", "c"]).await;
    server.arrived(1).await;
    harness
        .state
        .ntfy
        .cancel_waiting(&SessionKey::new(host, "b"), None);
    assert!(
        holds(&harness, host, "c", Kind::Waiting),
        "the premise: the first send has not timed out, so the others still wait their turn"
    );
    server.release.notify_one();
    server.arrived(2).await;
    let sent: Vec<String> = server
        .received
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.body.clone())
        .collect();
    // The third going out proves the second's turn has passed, so nothing more can arrive for it.
    assert_eq!(
        sent,
        [
            "title a on this machine is waiting for you",
            "title c on this machine is waiting for you"
        ]
    );
}

/// Switching alerts off is how a user stops a burst, so it must reach alerts that are due but not yet sent; the
/// settings used to be read once for all of them. Specified: two alerts fall due together and the server does not
/// answer the first; alerts are switched off meanwhile; once the first send finishes, the second is dropped and the
/// server has received one request.
#[farhelm_testtrace::test]
async fn switching_alerts_off_during_a_slow_send_stops_the_rest() {
    let mut server = stand_in(Answer::HoldFirst).await;
    let harness = helm().await;
    save_grace(&harness, &server, GRACE).await;
    let host = harness.store.list_hosts().await.unwrap()[0].id;
    hold_until_due_together(&harness, host, &["a", "b"]).await;
    server.arrived(1).await;
    harness
        .store
        .save_ntfy_config(save(&server.server_url, Some(TOKEN), false))
        .await
        .ok()
        .unwrap();
    assert!(
        holds(&harness, host, "b", Kind::Waiting),
        "the premise: the first send has not timed out, so b still waits its turn"
    );
    server.release.notify_one();
    // Absence needs a point after which nothing can arrive. The sender takes the second alert out of the held map at
    // its turn, and counts an alert queued after that only when that turn is over.
    tokio::time::timeout(Duration::from_secs(10), async {
        while holds(&harness, host, "b", Kind::Waiting) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the sender did not reach the second alert");
    harness.state.ntfy.enqueue(host, settled_now());
    taken(&harness, 3).await;
    assert_eq!(server.received.lock().unwrap().len(), 1);
}
