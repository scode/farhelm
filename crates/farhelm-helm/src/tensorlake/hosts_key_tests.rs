//! What the helm knows about a sandbox after the API key changes or goes
//! away, and when it may offer to forget the sandbox.
//!
//! [`KEY`] made the sandbox. [`SECOND`] is another key of the same account,
//! [`OTHER`] belongs to an account that has a different sandbox of the same
//! name, and [`REVOKED`] to none, so Tensorlake refuses it.

use super::*;
use crate::environment::recipes::now_secs;
use crate::tensorlake::accounts::{Accounts, break_account, save_key};
use crate::tensorlake::reach::{KeyFingerprint, fingerprint_of};
use axum::http::StatusCode;
use farhelm_proto::http::TENSORLAKE_FORGET_HEADER;

const SECOND: &str = "tl_second_key";
const OTHER: &str = "tl_other_account";
const REVOKED: &str = "tl_revoked_key";
const SANDBOX: &str = "farhelm-host-k7q2-gpu-dev-m3x9";

/// The two accounts, each with a running sandbox named [`SANDBOX`].
struct Two {
    /// Holds the recorded sandbox, `sbx-1`, and a snapshot of it.
    own: FakeApi,
    /// Holds `sbx-other`.
    other: FakeApi,
}

impl Two {
    fn new() -> Self {
        Self {
            own: FakeApi::default()
                .with_sandbox("sbx-1", SANDBOX, SandboxStatus::Running)
                .with_snapshot("snap-a", "sbx-1"),
            other: FakeApi::default().with_sandbox("sbx-other", SANDBOX, SandboxStatus::Running),
        }
    }

    fn api(&self) -> Arc<Accounts> {
        Arc::new(
            Accounts::default()
                .with(&[KEY, SECOND], KEY, Arc::new(self.own.clone()))
                .with(&[OTHER], KEY, Arc::new(self.other.clone())),
        )
    }

    /// A service over both, with the host recorded as [`KEY`] made it.
    async fn service(&self) -> (tempfile::TempDir, HelmStore, Tensorlake, HostId) {
        let (dir, store, tensorlake) = service(&self.own).await;
        let host = plant(&store, "gpu dev", SANDBOX, "rust", Some("sbx-1")).await;
        (dir, store, tensorlake.with_api(self.api()), host)
    }

    /// A whole helm over both, whose connection attempts ask them too. The
    /// host counts as set up when `installed`; `key` is the one saved.
    async fn helm(
        &self,
        key: Option<&str>,
        installed: bool,
    ) -> (crate::rest_harness::Harness, HostId) {
        let builder = crate::rest_harness::FleetBuilder::new().await;
        let checks = Tensorlake::detached(builder.store().clone()).with_api(self.api());
        let harness = builder
            .tensorlake_api(self.api())
            .sandboxes(Arc::new(checks))
            .start()
            .await;
        save_key(&harness.store, key).await;
        let host = plant(&harness.store, "gpu dev", SANDBOX, "rust", Some("sbx-1")).await;
        if installed {
            harness
                .store
                .admit_tensorlake_install(host, "/fixture/farhelm", "/fixture/state")
                .await
                .unwrap();
        }
        harness.manager.sync_registry().await.unwrap();
        (harness, host)
    }

    /// Lose the recorded sandbox, as when it is deleted outside Farhelm.
    fn lose_own(&self) {
        self.own.0.lock().unwrap().sandboxes.clear();
    }

    fn status_of(fake: &FakeApi) -> Option<SandboxStatus> {
        fake.0.lock().unwrap().sandboxes.first().map(|s| s.2)
    }
}

/// Rewrite how the host's sandbox is recorded: by ID or as a create sent at
/// `sent`, made with `key` or, as before Farhelm kept fingerprints, unknown.
async fn record(
    store: &HelmStore,
    host: HostId,
    id: Option<&'static str>,
    sent: Option<i64>,
    key: Option<&str>,
) {
    let key = key.map(|key| fingerprint_of(key).as_str().to_string());
    store
        .conn()
        .call("record the sandbox fixture", move |conn| {
            conn.execute(
                "UPDATE hosts SET tensorlake_sandbox_id = ?2, tensorlake_pending_create_at = ?3, \
                 tensorlake_key_fingerprint = ?4 WHERE id = ?1",
                rusqlite::params![host, id, sent, key],
            )?;
            Ok(())
        })
        .await
        .unwrap();
}

/// The fingerprint kept with the host's sandbox.
async fn recorded_key(store: &HelmStore, host: HostId) -> Option<KeyFingerprint> {
    row(store, host).await.tensorlake.unwrap().key
}

fn outage() -> TensorlakeError {
    TensorlakeError::Status {
        status: 500,
        message: "try later".into(),
    }
}

/// `DELETE /api/hosts/{id}`, with the headers the app reads.
async fn remove(
    harness: &crate::rest_harness::Harness,
    host: HostId,
    query: &str,
) -> (StatusCode, bool, String) {
    delete(harness, &format!("/api/hosts/{host}{query}")).await
}

/// Host and recipe Delete share the header that authorizes asking about Forget.
async fn delete(harness: &crate::rest_harness::Harness, path: &str) -> (StatusCode, bool, String) {
    use tower::ServiceExt as _;
    let request = axum::http::Request::builder()
        .method("DELETE")
        .uri(path)
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let status = response.status();
    let offered = response.headers().contains_key(TENSORLAKE_FORGET_HEADER);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let body = String::from_utf8(bytes.to_vec()).unwrap();
    (status, offered, body)
}

/// Read the client's evidence from the hosts response. The actor's failure
/// message alone can't tell us which remedy the window will show.
async fn environment_view(
    harness: &crate::rest_harness::Harness,
    host: HostId,
) -> farhelm_proto::EnvironmentHostView {
    use tower::ServiceExt as _;
    let request = axum::http::Request::builder()
        .uri("/api/hosts")
        .header("host", "127.0.0.1:7433")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let hosts: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let hosts = hosts.as_array().or(hosts["hosts"].as_array()).unwrap();
    let host = hosts.iter().find(|view| view["id"] == host).unwrap();
    serde_json::from_value(host["environment"].clone())
        .unwrap_or_else(|error| panic!("invalid environment: {error}: {host}"))
}

/// What setup and a host's status say to do about a sandbox the saved key can't see (R-BPR6W).
const SAVE_ITS_KEY: &str = "Save the key this sandbox was created with, or another key that can see it, in Settings → \
                            Tensorlake, or delete this host";

/// What follows the reason of an unconfirmed deletion wherever nothing can be asked.
const ELSEWHERE: &str = "To delete this sandbox, save a key that can see it in Settings → Tensorlake and try again. To \
                         forget it without confirming deletion, use Delete sandbox in Hosts.";

async fn listed(harness: &crate::rest_harness::Harness, host: HostId) -> bool {
    let rows = harness.store.list_hosts().await.unwrap();
    rows.iter().any(|row| row.id == host)
}

/// Spec: without a key that reaches the sandbox, its deletion ends as
/// unconfirmed, whether Tensorlake says "not found", refuses the key, or there
/// is none. The host keeps its record and its key, and neither account loses a
/// sandbox. Another key of the first account then deletes it without a
/// question.
///
/// Why: "not found" used to count as deleted under any key. After a switch to
/// another account's key, Delete dropped the host while its sandbox went on
/// costing money. The same name in the other account must not vouch for it.
#[farhelm_testtrace::test]
async fn a_deletion_no_saved_key_can_confirm_keeps_the_host() {
    for (key, reason) in [
        (
            Some(OTHER),
            format!("The saved Tensorlake API key can't see sandbox {SANDBOX}"),
        ),
        (
            Some(REVOKED),
            "Tensorlake rejected the API key saved in Settings → Tensorlake (HTTP 403)".into(),
        ),
        (None, "No Tensorlake API key is saved".into()),
    ] {
        let two = Two::new();
        let (_dir, store, tensorlake, host) = two.service().await;
        save_key(&store, key).await;
        let error = tensorlake
            .delete_sandbox(&row(&store, host).await)
            .await
            .expect_err("nothing confirms the deletion");
        let unconfirmed = error
            .downcast_ref::<DeletionUnconfirmed>()
            .unwrap_or_else(|| panic!("{key:?}: {error:#}"));
        assert_eq!(unconfirmed.reason(), reason);
        assert_eq!(error.to_string(), format!("{reason}. {ELSEWHERE}"));
        assert_eq!(
            recorded_key(&store, host).await,
            Some(fingerprint_of(KEY)),
            "{key:?} does not count as reaching it"
        );
        assert!(two.own.calls().is_empty(), "{key:?} leads elsewhere");
        for account in [&two.own, &two.other] {
            assert_eq!(Two::status_of(account), Some(SandboxStatus::Running));
        }

        save_key(&store, Some(SECOND)).await;
        tensorlake
            .delete_sandbox(&row(&store, host).await)
            .await
            .expect("another key of the same account needs no question");
        assert_eq!(Two::status_of(&two.own), Some(SandboxStatus::Terminated));
        assert!(two.own.snapshot_ids().is_empty());
        assert_eq!(Two::status_of(&two.other), Some(SandboxStatus::Running));
    }
}

/// Spec: every message that quotes Tensorlake and then goes on keeps the quoted
/// words and shows one period between the two, whether or not the quote ends
/// with one: a setup and a launch that fail, a setup under a rejected key, a
/// deletion that no key can confirm, a deletion that fails before or after the
/// sandbox is gone, and the cleanup of a recipe.
///
/// Why: these are the texts that tell the user what may go on costing money.
/// Tensorlake words the reason, so nothing else in the tests shows both forms.
#[farhelm_testtrace::test]
fn a_quoted_reason_joins_the_next_sentence_with_one_period() {
    for reason in ["Key revoked", "Key revoked."] {
        let rejected = || TensorlakeError::from_status(401, reason.into());
        let why = Unconfirmed::Rejected(rejected());
        let terminated = || FailedWithNextStep {
            what: format!("Tensorlake terminated this sandbox: {reason}"),
            next: "Delete this host and add a new one",
        };
        let quoted = "Tensorlake rejected the API key saved in Settings → Tensorlake (HTTP 401): Key revoked.";
        for (message, expected) in [
            (
                terminated().to_string(),
                "Tensorlake terminated this sandbox: Key revoked. Delete this host and add a new one".to_string(),
            ),
            (
                during_launch(terminated().into()).to_string(),
                "Tensorlake terminated this sandbox: Key revoked. Launch again".into(),
            ),
            (
                unsettled_setup(SANDBOX, Unsettled::Unconfirmed(why.clone())).to_string(),
                format!("{quoted} {SAVE_ITS_KEY}"),
            ),
            (
                DeletionUnconfirmed::error(7, SANDBOX, &why).to_string(),
                format!("{quoted} {ELSEWHERE}"),
            ),
            (
                api_failure("terminate", SANDBOX, rejected()).to_string(),
                format!(
                    "Farhelm could not terminate sandbox {SANDBOX}: {quoted} The host stays in the list until its \
                     sandbox is deleted. To try again, use Delete sandbox in Hosts."
                ),
            ),
            (
                snapshot_left(SANDBOX, "snap-a", &rejected()).to_string(),
                format!(
                    "Farhelm terminated sandbox {SANDBOX} but could not delete its snapshot snap-a: {quoted} To \
                     finish, use Delete sandbox in Hosts."
                ),
            ),
            (
                crate::environment::recipes::RecipeCleanupUnconfirmed {
                    reason: why.reason("this recipe's snapshot"),
                    entries: Vec::new(),
                }
                .to_string(),
                format!(
                    "{quoted} Farhelm couldn't confirm that all of this recipe's Tensorlake sandboxes and snapshots \
                     were deleted"
                ),
            ),
        ] {
            assert_eq!(message, expected, "{reason}");
        }
    }
}

/// Once Tensorlake has refused creation, ordinary Delete removes the host and
/// releases its recipe even if the user has since cleared the key. Requiring
/// a key here used to leave the user unable to delete an unused recipe.
/// The reserved name alone gives Delete no authority over a sandbox.
#[farhelm_testtrace::test]
async fn delete_after_definite_refusal_removes_only_the_entry_with_or_without_a_key() {
    use crate::environment::recipes::Refusal;
    use crate::tensorlake::api::SandboxSource;

    for clear in [true, false] {
        let api =
            FakeApi::default().failing("create", TensorlakeError::from_status(401, String::new()));
        let (h, host) = unconfirmed_sandbox_helm(&api, None).await;
        tests_support::create(&h.store, "rust").await;
        let binding = row(&h.store, host).await.environment_binding().unwrap();
        let error = h
            .state
            .tensorlake
            .create_recorded(
                &binding,
                Some(SandboxSource::Snapshot("source".into())),
                None,
                None,
                &NoProgress,
                None,
            )
            .await
            .unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<TensorlakeError>(),
                Some(TensorlakeError::Auth { status: 401, .. })
            ),
            "{error:#}"
        );
        let failed = row(&h.store, host).await.tensorlake.unwrap();
        assert!(failed.sandbox_id.is_none() && failed.pending_create_at.is_none());
        if clear {
            save_key(&h.store, None).await;
        }
        let config = h.store.tensorlake_config().await.unwrap();
        assert_eq!(config.api_key().is_none(), clear);
        let refusal = h.store.recipe_delete_refusal("rust".into()).await.unwrap();
        assert!(
            matches!(refusal, Some(Refusal::InUse(users)) if users.len() == 1 && users[0].id == host)
        );

        // The actor has its own status fake. From here on even a lookup
        // in this log would be a request made by Delete.
        let api = api
            .with_sandbox("unrelated", &failed.sandbox, SandboxStatus::Running)
            .with_snapshot("snap-a", "unrelated");
        let before = api.calls();
        assert_eq!(
            before,
            [
                format!("get {UNCONFIRMED_SANDBOX}"),
                format!("create {UNCONFIRMED_SANDBOX}")
            ]
        );
        assert!(h.manager.status(host).is_some());
        let (status, offered, body) = remove(&h, host, "").await;
        assert_eq!(
            (status, offered),
            (StatusCode::OK, false),
            "clear={clear}: {body}"
        );
        assert_eq!(api.calls(), before);
        assert_eq!(Two::status_of(&api), Some(SandboxStatus::Running));
        assert_eq!(api.snapshot_ids(), ["snap-a"]);
        assert!(h.manager.status(host).is_none());

        // Read through a fresh connection to check what a restart would see.
        let reopened = HelmStore::open_existing_current_schema_read_only(h.store.database_path())
            .await
            .unwrap();
        assert!(
            reopened
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .all(|r| r.id != host)
        );
        assert_eq!(
            reopened.recipe_delete_refusal("rust".into()).await.unwrap(),
            None
        );
        let (status, offered, body) = delete(&h, "/api/tensorlake/recipes/rust").await;
        assert_eq!((status, offered), (StatusCode::OK, false), "{body}");
        assert!(!reopened.tensorlake_recipe_exists("rust").await.unwrap());
    }
}

/// A create can still appear during the settle window. Afterward its age
/// alone cannot establish absence either, but Hosts may then offer Forget.
#[farhelm_testtrace::test]
async fn a_pending_create_of_any_age_blocks_keyless_deletion() {
    for (sent, eligible) in [(now_secs(), false), (1, true)] {
        let api = FakeApi::default();
        let (h, host) = unconfirmed_sandbox_helm(&api, Some(sent)).await;
        save_key(&h.store, None).await;
        let config = h.store.tensorlake_config().await.unwrap();
        assert!(config.api_key().is_none());
        let original = row(&h.store, host).await.tensorlake.unwrap();
        let (status, offered, body) = remove(&h, host, "").await;
        assert_eq!(
            (status, offered),
            (StatusCode::CONFLICT, eligible),
            "{body}"
        );
        assert_eq!(row(&h.store, host).await.tensorlake.unwrap(), original);
        let (status, _, body) = remove(&h, host, "?forget_tensorlake=true").await;
        assert_eq!(
            status,
            if eligible {
                StatusCode::OK
            } else {
                StatusCode::CONFLICT
            },
            "{body}"
        );
        assert_eq!(listed(&h, host).await, !eligible);
        assert!(api.calls().is_empty());
    }
}

/// A server error or unreadable settings must never offer Forget. Even a
/// host with neither record needs a successful settings read. A create
/// within its 15 minutes cannot be forgotten under any key.
///
/// Why: an unconfirmed deletion leads to the offer to forget the sandbox. In
/// each of these cases trying again can still delete it, or show that there is
/// nothing to delete.
#[farhelm_testtrace::test]
async fn an_ordinary_failure_never_offers_to_forget() {
    let recent = Some(now_secs());
    for (what, id, sent, key) in [
        ("outage", Some("sbx-1"), None, Some(OTHER)),
        ("unreadable account", Some("sbx-1"), None, Some(OTHER)),
        ("recent create, other key", None, recent, Some(OTHER)),
        ("recent create, refused key", None, recent, Some(REVOKED)),
        ("recent create, no key", None, recent, None),
        ("unreadable account", None, None, None),
    ] {
        let two = Two::new();
        // Nothing has the name, so a lookup finds nothing either.
        two.other.0.lock().unwrap().sandboxes.clear();
        let (_dir, store, tensorlake, host) = two.service().await;
        record(&store, host, id, sent, Some(KEY)).await;
        save_key(&store, key).await;
        match what {
            "outage" => {
                let _ = two.other.clone().failing("terminate", outage());
            }
            "unreadable account" => break_account(&store).await,
            _ => {}
        }
        let error = tensorlake
            .delete_sandbox(&row(&store, host).await)
            .await
            .expect_err(what);
        assert!(!error.is::<DeletionUnconfirmed>(), "{what}: {error:#}");
        let next = match what {
            "unreadable account" => "could not read",
            // Nothing can be asked before the create is settled, so the words
            // have to name the way on.
            "recent create, no key" => {
                "needs a Tensorlake API key to delete this sandbox. Save one in Settings → Tensorlake, then use Delete \
                 sandbox in Hosts to try again."
            }
            _ => continue,
        };
        assert!(error.to_string().contains(next), "{what}: {error}");
    }
}

/// Spec: once its 15 minutes are over, a create without an answer is settled
/// as absent only by the key that sent it. Another account's key, and any key
/// if the sender is unknown, leave it unconfirmed.
///
/// Why: this is the case where nothing but the name is recorded. A sandbox
/// that did start would otherwise be forgotten by the first key that cannot
/// see it.
#[farhelm_testtrace::test]
async fn only_the_key_that_sent_a_create_settles_it_as_absent() {
    for (sent_with, asked_with, settled) in [
        (Some(KEY), KEY, true),
        (Some(KEY), OTHER, false),
        (None, KEY, false),
    ] {
        let two = Two::new();
        two.lose_own();
        two.other.0.lock().unwrap().sandboxes.clear();
        let (_dir, store, tensorlake, host) = two.service().await;
        record(&store, host, None, Some(1), sent_with).await;
        save_key(&store, Some(asked_with)).await;
        let outcome = tensorlake.delete_sandbox(&row(&store, host).await).await;
        assert_eq!(outcome.is_ok(), settled, "{sent_with:?}, {asked_with}");
        if let Err(error) = outcome {
            assert!(error.is::<DeletionUnconfirmed>(), "{error:#}");
        }
    }
}

/// Spec: a sandbox recorded before Farhelm kept fingerprints is not deleted by
/// a "not found". The first answer about it records the key, even if a later
/// step of the deletion fails, and "not found" then counts.
///
/// Why: without the record, a deletion that fails after the termination could
/// never finish: the sandbox is gone by then, and the retry could not tell
/// that from a key that never saw it.
#[farhelm_testtrace::test]
async fn an_unknown_key_is_recorded_by_the_first_answer() {
    let two = Two::new();
    let (_dir, store, tensorlake, host) = two.service().await;
    record(&store, host, Some("sbx-1"), None, None).await;
    let deletion = async || {
        tensorlake
            .delete_sandbox(&row(&store, host).await)
            .await
            .map(drop)
    };
    save_key(&store, Some(OTHER)).await;
    assert!(deletion().await.unwrap_err().is::<DeletionUnconfirmed>());
    assert_eq!(recorded_key(&store, host).await, None);

    save_key(&store, Some(KEY)).await;
    let _ = two.own.clone().failing("list-snapshots", outage());
    let error = deletion().await.unwrap_err();
    assert!(!error.is::<DeletionUnconfirmed>(), "{error:#}");
    assert_eq!(recorded_key(&store, host).await, Some(fingerprint_of(KEY)));
    two.lose_own();
    deletion()
        .await
        .expect("this key reached it, so it is gone");
    assert!(two.own.snapshot_ids().is_empty());
}

/// Spec: the status check takes an answer only for the recorded sandbox, and
/// "not found" only under a key known to reach it. The first answer under a
/// new key records that key, whose "not found" then counts. A host with
/// neither an ID nor a create keeps showing what the name answers, and records
/// no key.
///
/// Why: a sandbox still running in another account would otherwise show as
/// gone and leave the count of what may be costing money.
#[farhelm_testtrace::test]
async fn the_status_check_reads_not_found_by_the_key() {
    let two = Two::new();
    let (_dir, store, tensorlake, host) = two.service().await;
    let check = async |key: &str| {
        save_key(&store, Some(key)).await;
        let binding = row(&store, host).await.tensorlake.unwrap();
        tensorlake.check_sandbox(host, &binding).await
    };
    let running = Ok(EnvironmentStatus::Running);
    let unseen = |answer: &Result<_, StatusUnanswered>, again: AskAgain| match answer {
        Err(StatusUnanswered(reason, _, asked)) => {
            *asked == again && reason.host.contains("can't see") && reason.host.contains(SANDBOX)
        }
        Ok(_) => false,
    };

    assert_eq!(check(KEY).await, running);
    let answer = check(OTHER).await;
    assert!(unseen(&answer, AskAgain::Later), "another ID: {answer:?}");
    two.other.0.lock().unwrap().sandboxes.clear();
    let answer = check(OTHER).await;
    assert!(unseen(&answer, AskAgain::WithAnotherKey), "{answer:?}");
    assert_eq!(recorded_key(&store, host).await, Some(fingerprint_of(KEY)));

    assert_eq!(check(SECOND).await, running);
    assert_eq!(
        recorded_key(&store, host).await,
        Some(fingerprint_of(SECOND))
    );
    two.lose_own();
    assert_eq!(check(SECOND).await, Ok(super::super::not_found(SANDBOX)));

    record(&store, host, None, None, None).await;
    let _ = two
        .own
        .clone()
        .with_sandbox("sbx-1", SANDBOX, SandboxStatus::Suspended);
    assert_eq!(
        check(KEY).await,
        Ok(EnvironmentStatus::Suspended {
            resume_failed: None
        })
    );
    assert_eq!(recorded_key(&store, host).await, None);
    two.lose_own();
    let answer = check(KEY).await;
    assert!(unseen(&answer, AskAgain::Later), "{answer:?}");
}

/// Spec: with a key that cannot see the sandbox, a host that is set up is
/// still dialed. A host whose setup never finished is not. It shows that the key
/// it was created with is needed and counts as possibly running, for a recorded
/// sandbox and for a create alike. Only the matching key and a saved ID
/// together establish absence, even before setup can admit a connection.
///
/// Why: a status that cannot be read must neither hide a machine that works
/// nor promise that nothing is billed. Running setup again under this key
/// could only end at the same point.
#[farhelm_testtrace::test]
async fn a_sandbox_out_of_sight_stays_uncertain() {
    use farhelm_proto::EnvironmentRunningState::{NotRunning, Uncertain};
    let two = Two::new();
    two.other.0.lock().unwrap().sandboxes.clear();
    let (harness, host) = two.helm(Some(OTHER), true).await;
    harness
        .await_state(host, |state| matches!(state, HostState::Connected { .. }))
        .await;
    assert!(harness.fleet.dials(host) > 0);

    let sent = Some(now_secs());
    for (id, sent, key, expected, state, missing) in [
        (Some("sbx-1"), None, OTHER, SAVE_ITS_KEY, Uncertain, false),
        (None, sent, OTHER, SAVE_ITS_KEY, Uncertain, false),
        (None, sent, KEY, "Run setup again", Uncertain, false),
        (
            Some("sbx-1"),
            None,
            KEY,
            "Delete this host",
            NotRunning,
            true,
        ),
    ] {
        let two = Two::new();
        two.lose_own();
        two.other.0.lock().unwrap().sandboxes.clear();
        let (harness, host) = two.helm(None, false).await;
        record(&harness.store, host, id, sent, Some(KEY)).await;
        save_key(&harness.store, Some(key)).await;
        harness.manager.sync_registry().await.unwrap();
        let (status, body) = lifecycle_host(&harness, host, "retry").await;
        assert!(status.is_success(), "{body}");
        harness
            .await_state(host, |state| {
                matches!(state, HostState::Unreachable { last_error, .. }
                    | HostState::Connecting { last_error: Some(last_error), .. }
                    if last_error.contains(expected))
            })
            .await;
        assert_eq!(harness.fleet.dials(host), 0, "{id:?} {key}");
        let view = environment_view(&harness, host).await;
        assert_eq!(view.running_state, state, "{id:?} {key}");
        assert_eq!(view.confirmed_missing, missing, "{id:?} {key}");
        assert!(view.setup_unfinished);
    }
}

/// A terminated sandbox with the recorded ID is gone, even on a session's
/// own host. The hosts read can see a different binding before another
/// check runs. That reading must never inherit the old deletion advice.
#[farhelm_testtrace::test]
async fn a_terminated_sandbox_reports_absence_only_for_the_checked_binding() {
    let api = FakeApi::default().with_sandbox(
        "sbx-1",
        "farhelm-sess-k7q2-owned-abcd",
        SandboxStatus::Terminated,
    );
    let builder = crate::rest_harness::FleetBuilder::new().await;
    let checks = Tensorlake::detached(builder.store().clone()).with_api(Arc::new(api));
    let harness = builder.sandboxes(Arc::new(checks)).start().await;
    let host = register_owned_sandbox(&harness.store).await;
    harness.manager.sync_registry().await.unwrap();
    harness
        .await_state(host, |state| matches!(state, HostState::Unreachable { .. }))
        .await;
    assert!(harness.manager.status(host).unwrap().is_session_owned);
    assert!(environment_view(&harness, host).await.confirmed_missing);

    // Leave the actor idle with its old answer while the hosts read sees
    // the replacement. The next Retry then checks the same name under a
    // different ID, which cannot confirm the new sandbox's absence either.
    record(&harness.store, host, Some("sbx-2"), None, Some(KEY)).await;
    assert!(!environment_view(&harness, host).await.confirmed_missing);
    assert!(harness.manager.retry_now(host).await.unwrap());
    harness.await_state(host, |state| matches!(state, HostState::Unreachable {last_error, ..} if last_error.contains("Run setup again"))).await;
    assert!(!environment_view(&harness, host).await.confirmed_missing);
    assert_eq!(harness.fleet.dials(host), 0);
}

/// Spec: Delete sandbox under a key that cannot see the sandbox answers 409
/// with the marker and only the reason, and the host stays, however often it
/// is pressed. With the user's consent the host goes and the sandbox is left
/// alone.
///
/// Why: this is the one way out for a sandbox in an account the user no longer
/// has a key for. It must take a second, explicit answer.
#[farhelm_testtrace::test]
async fn hosts_offers_to_forget_a_sandbox_and_does_it_on_consent() {
    let two = Two::new();
    let (harness, host) = two.helm(Some(OTHER), true).await;
    for query in ["", "?forget_tensorlake=false"] {
        let (status, offered, body) = remove(&harness, host, query).await;
        assert_eq!((status, offered), (StatusCode::CONFLICT, true), "{body}");
        assert_eq!(
            body,
            format!("The saved Tensorlake API key can't see sandbox {SANDBOX}")
        );
        assert!(listed(&harness, host).await);
        assert!(harness.manager.status(host).is_some(), "the actor stays");
    }
    let (status, _, body) = remove(&harness, host, "?forget_tensorlake=true").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(!listed(&harness, host).await);
    assert!(harness.manager.status(host).is_none());
    for account in [&two.own, &two.other] {
        assert_eq!(Two::status_of(account), Some(SandboxStatus::Running));
    }
}

/// A timely refusal in Hosts supplies only the reason because the app can
/// ask about forgetting the sandbox. The 504 should point to the bell without
/// mentioning a container host. After a 504 the notice must also tell
/// the user where to get that question, and the host must still be listed.
#[farhelm_testtrace::test]
async fn a_late_unconfirmed_sandbox_deletion_points_back_to_hosts() {
    use farhelm_proto::notices::NoticeContent;

    let api = FakeApi::default()
        .with_sandbox("sbx-1", SANDBOX, SandboxStatus::Running)
        .failing(
            "terminate",
            TensorlakeError::Auth {
                status: 403,
                message: String::new(),
            },
        );
    let (h, host) = helm_with_sandbox_host(&api).await;
    // Both the route and each API call have 20 seconds. Recover the ID by
    // name first so termination still has time to answer after the 504.
    record(&h.store, host, None, Some(now_secs()), Some(KEY)).await;
    h.manager.sync_registry().await.unwrap();
    let binding = row(&h.store, host).await.tensorlake.unwrap();
    assert!(binding.sandbox_id.is_none() && binding.pending_create_at.is_some());
    assert!(!h.manager.is_sealed(host));
    let gate = Arc::new(Gate::default());
    {
        let mut state = api.0.lock().unwrap();
        state.get_delay = Some(Duration::from_secs(5));
        state.terminate_gate = Some(gate.clone());
    }

    tokio::time::pause();
    let started = tokio::time::Instant::now();
    let ((status, offered, body), entered) = tokio::join!(
        crate::rest_harness::within_reply_bound(remove(&h, host, "")),
        tokio::time::timeout(Duration::from_secs(15), gate.entered.notified()),
    );
    entered.expect("the provider reached termination before the reply deadline");
    crate::rest_harness::assert_answered_at_reply_bound(started.elapsed(), "Delete sandbox");
    assert_eq!(
        (status, offered),
        (StatusCode::GATEWAY_TIMEOUT, false),
        "{body}"
    );
    assert_eq!(
        body,
        "Deleting the sandbox didn't finish within 20 seconds. It's still in progress. \
         If it fails, check Notifications or Hosts for the reason."
    );
    assert!(h.manager.try_host_provision_lock(host).is_none());
    gate.release.notify_one();
    tokio::time::resume();

    // The removal hands its lock to the notice writer. Reacquiring it
    // waits for both the provider's refusal and the commit to the bell.
    let _finished =
        tokio::time::timeout(Duration::from_secs(10), h.manager.host_provision_lock(host))
            .await
            .expect("the held termination did not finish after release");
    assert!(listed(&h, host).await);
    let notices = h.store.notices().await.unwrap().notices;
    let [notice] = notices.as_slice() else {
        panic!("{notices:?}")
    };
    assert_eq!(notice.host, Some(host));
    let NoticeContent::LateEnvironmentDeleteFailed { provider, detail } = &notice.content else {
        panic!("{notice:?}")
    };
    assert_eq!(*provider, farhelm_proto::ProviderKind::Tensorlake);
    assert!(
        detail
            .contains("Tensorlake rejected the API key saved in Settings → Tensorlake (HTTP 403)"),
        "{detail}"
    );
    assert!(detail.ends_with(ELSEWHERE), "{detail}");
}

/// Spec: consent to forget still tries the deletion first. If a key that works
/// was saved in the meantime, the sandbox is deleted. If the deletion fails in
/// an ordinary way, the host stays, without a new offer.
///
/// Why: the user agreed to forget what cannot be confirmed. Neither an outage
/// nor a sandbox that can be deleted after all is that.
#[farhelm_testtrace::test]
async fn consent_forgets_only_what_is_still_unconfirmed() {
    let consent = "?forget_tensorlake=true";
    let two = Two::new();
    let (harness, host) = two.helm(None, true).await;
    let (status, offered, body) = remove(&harness, host, "").await;
    assert_eq!((status, offered), (StatusCode::CONFLICT, true), "{body}");
    assert_eq!(body, "No Tensorlake API key is saved");
    assert!(listed(&harness, host).await);

    save_key(&harness.store, Some(KEY)).await;
    let _ = two.own.clone().failing("terminate", outage());
    let (status, offered, body) = remove(&harness, host, consent).await;
    assert_eq!(
        (status, offered),
        (StatusCode::SERVICE_UNAVAILABLE, false),
        "{body}"
    );
    assert!(listed(&harness, host).await);

    let (status, _, body) = remove(&harness, host, consent).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(Two::status_of(&two.own), Some(SandboxStatus::Terminated));
    assert!(two.own.snapshot_ids().is_empty());
}

/// Spec: a deletion that starts anywhere but at **Delete sandbox** in Hosts
/// carries no marker when it cannot be confirmed. Its reason names that button
/// instead, for a session's Delete (which a bulk Delete sends too), for a
/// sealed deletion at startup, and for **Retry**. The sandbox and its sessions
/// stay listed, and Hosts can then forget them.
///
/// Why: those places have no question to ask, and "delete it again" from there
/// would only repeat the same refusal.
#[farhelm_testtrace::test]
async fn deletions_from_elsewhere_send_the_user_to_hosts() {
    const POINTER: &str = "use Delete sandbox in Hosts";
    let refused = || TensorlakeError::Auth {
        status: 401,
        message: String::new(),
    };
    let api = || {
        FakeApi::default().with_sandbox(
            "sbx-1",
            "farhelm-sess-k7q2-owned-abcd",
            SandboxStatus::Suspended,
        )
    };

    let session = api().failing("terminate", refused());
    let (harness, host) = suspended_session_sandbox(&session).await;
    let (status, text) = delete_sandbox_session(&harness, host, "?delete_sandbox=true").await;
    assert_eq!(status, StatusCode::CONFLICT, "{text}");
    assert!(text.contains(POINTER), "{text}");
    assert_eq!(harness.store.cached_sessions(host).await.unwrap().len(), 2);

    let sealed = (0..4).fold(api(), |api, _| api.failing("terminate", refused()));
    let (harness, host) = start_with_remembered_sandbox_seal(&sealed).await;
    let finisher = crate::sessions::spawn_seal_finisher(Arc::clone(&harness.state));
    wait_for_sealed_sandbox(&harness, host, |state| {
        matches!(state, Some(HostState::Deleting { failure: Some(reason) }) if reason.contains(POINTER))
    })
    .await;
    // The failure is published before the finisher releases the lock.
    finisher.abort();
    let _ = finisher.await;
    let (status, headers, text) = lifecycle_host_with_headers(&harness, host, "retry-delete").await;
    assert_eq!(status, StatusCode::CONFLICT, "{text}");
    assert!(text.contains(POINTER), "{text}");
    assert!(!headers.contains_key(TENSORLAKE_FORGET_HEADER));

    let (status, offered, body) = remove(&harness, host, "").await;
    assert_eq!((status, offered), (StatusCode::CONFLICT, true), "{body}");
    let (status, _, body) = remove(&harness, host, "?forget_tensorlake=true").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(!listed(&harness, host).await);
}

/// Spec: the choice to forget a sandbox removes the host it was made for and no
/// other, and never a container host.
///
/// Why: the row is the only record of the sandbox. A choice that reached
/// another row would drop a sandbox nobody was asked about, which then goes on
/// costing money unseen. A container's record ends with its container or with
/// consent of its own (R-ZSN74).
#[farhelm_testtrace::test]
async fn the_choice_to_forget_holds_for_one_tensorlake_host() {
    let choice = |host| {
        let ended = DeletionUnconfirmed::error(host, SANDBOX, &Unconfirmed::NoKey);
        crate::environment::ForgottenByUser::after(ended.downcast_ref().unwrap())
    };
    let (_dir, store, _tensorlake, chosen) = Two::new().service().await;
    let kept = plant(
        &store,
        "second",
        "farhelm-host-other",
        "rust",
        Some("sbx-2"),
    )
    .await;
    let container = plant(&store, "third", "farhelm-sess-container", "rust", None).await;
    store
        .conn()
        .call("make the third host a container", move |conn| {
            conn.execute(
                "UPDATE hosts SET environment_provider = 'podman', session_owned = 1,
                     place_host = (SELECT id FROM hosts WHERE kind = 'local') WHERE id = ?1",
                [container],
            )?;
            Ok(())
        })
        .await
        .unwrap();

    store.forget_host_row(&choice(chosen)).await.unwrap();
    let refused = store.forget_host_row(&choice(container)).await.unwrap_err();
    assert!(
        matches!(
            refused.downcast_ref::<crate::store::HostStoreError>(),
            Some(crate::store::HostStoreError::SandboxNotDeleted(host)) if *host == container
        ),
        "{refused:#}"
    );
    let left: Vec<HostId> = store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .filter(|row| row.kind != crate::store::HostKind::Local)
        .map(|row| row.id)
        .collect();
    assert_eq!(left, [kept, container]);
}

/// After key rotation a positive lookup by name still identifies an unanswered create.
/// Requiring the sending key here would strand the sandbox and its billable snapshot (R-2GEDF).
#[farhelm_testtrace::test]
async fn delete_recovers_a_pending_create_after_key_rotation() {
    let two = Two::new();
    let (_dir, store, tensorlake, host) = two.service().await;
    record(&store, host, None, Some(now_secs()), Some(KEY)).await;
    save_key(&store, Some(SECOND)).await;

    let pending = row(&store, host).await;
    let binding = pending.tensorlake.as_ref().unwrap();
    assert!(binding.sandbox_id.is_none() && binding.pending_create_at.is_some());
    assert_eq!(binding.key, Some(fingerprint_of(KEY)));
    tensorlake.delete_sandbox(&pending).await.unwrap();
    assert_eq!(two.own.calls()[0], format!("get {SANDBOX}"));
    let binding = row(&store, host).await.tensorlake.unwrap();
    assert_eq!(binding.sandbox_id.as_deref(), Some("sbx-1"));
    assert_eq!(binding.key, Some(fingerprint_of(SECOND)));
    assert_eq!(Two::status_of(&two.own), Some(SandboxStatus::Terminated));
    assert!(two.own.snapshot_ids().is_empty());
    assert_eq!(Two::status_of(&two.other), Some(SandboxStatus::Running));
}

/// Spec: a Suspend that finds the sandbox of an unanswered create by name
/// records the key it asked with, not the key that sent the create.
///
/// Why: the ID it saves was found by this key, so only this key's "not found"
/// is known to mean that the sandbox is gone.
#[farhelm_testtrace::test]
async fn a_suspend_that_recovers_the_id_records_its_own_key() {
    let two = Two::new();
    let (harness, host) = two.helm(None, true).await;
    record(&harness.store, host, None, Some(now_secs()), Some(KEY)).await;
    save_key(&harness.store, Some(SECOND)).await;
    harness.manager.sync_registry().await.unwrap();
    let (status, body) = lifecycle_host(&harness, host, "suspend").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let binding = row(&harness.store, host).await.tensorlake.unwrap();
    assert_eq!(binding.sandbox_id.as_deref(), Some("sbx-1"));
    assert_eq!(binding.key, Some(fingerprint_of(SECOND)));
}
