//! Drive an address change of a host that containers need through the production routes: the change itself, the
//! setup SSH relay, the question replies and Remove. Only the SSH client and the machines behind it are scripted.
//!
//! Such a change is saved only once the new address has proved to reach the recorded machine and account (R-S6JK2),
//! so every test here ends by looking at the stored address, not just at the reply.

use super::super::setup_sign_in::{Pending, SetupSignIn};
use super::*;
use crate::access::BaseRoute;
use crate::askpass::Questions;
use crate::environment::podman_probe::{
    PlaceCommands, TEST_PLACE_IDENTITY, simulate_verified_place,
};
use crate::ssh::SharedConnection;
use crate::store::PodmanPlaceIdentity;
use farhelm_proto::ui_channel::{
    PendingSshSignIn, SshConnectionPurpose, SshQuestion, SshSignInCompletion, SshSignInOutcome,
};
use std::future::Future;
use std::os::unix::fs::PermissionsExt as _;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};

const STORED: &str = "old-name.example";
const NEW: &str = "new-name.example";
/// The machine behind [`TEST_PLACE_IDENTITY`], under another account.
const OTHER_ACCOUNT: &str = "fe001122aabbccddeeff001122aabbcc\n1001\n";
/// The limit on the whole check, plus slack for the timers that end it. It must stay well inside the host reply
/// bound, or the refusal would lose to "took too long".
const CHECK_LIMIT: Duration = Duration::from_secs(11);

/// What the scripted new address does when it is asked which machine and account it is.
#[derive(Clone)]
enum Answer {
    /// Runs the production check as this machine and account.
    Machine(&'static str),
    /// SSH itself fails, with this on stderr.
    NoConnection(&'static str),
    /// Never answers.
    Silence,
}

/// The machine at [`NEW`]. It answers only on the setup connection, because that is the only one the sign-in opened;
/// anything else Farhelm runs on a host (its ordinary Podman checks) fails without being counted.
struct NewAddress {
    answer: Mutex<Answer>,
    /// Checks that reached this address.
    checks: AtomicUsize,
    /// Runs after a check has its answer and before the caller sees it, to change something in between.
    after_check: Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>,
    /// The helm state directory whose length decides whether SSH can ask questions, when a test makes it too long.
    long_state_dir: Option<PathBuf>,
}

#[async_trait::async_trait]
impl PlaceCommands for NewAddress {
    async fn run(&self, _route: &BaseRoute, _argv: &[String]) -> anyhow::Result<String> {
        anyhow::bail!("no Podman check is scripted")
    }

    async fn run_on_setup_connection(
        &self,
        route: &BaseRoute,
        argv: &[String],
        _timeout: Duration,
        _proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        assert!(
            matches!(route, BaseRoute::Ssh { destination, .. } if destination == NEW),
            "only the typed address is checked over the setup connection"
        );
        self.checks.fetch_add(1, Ordering::Relaxed);
        let answer = self.answer.lock().unwrap().clone();
        let result = match answer {
            Answer::Machine(identity) => {
                simulate_verified_place(argv, identity, |_| async {
                    Ok(CommandResult {
                        code: Some(0),
                        signal: None,
                        stdout: Vec::new(),
                        stderr: String::new(),
                    })
                })
                .await?
            }
            Answer::NoConnection(stderr) => CommandResult {
                code: Some(255),
                signal: None,
                stdout: Vec::new(),
                stderr: stderr.to_owned(),
            },
            Answer::Silence => std::future::pending().await,
        };
        let change = self.after_check.lock().unwrap().take();
        if let Some(change) = change {
            change.await;
        }
        Ok(result)
    }

    fn setup_sign_in_unavailable(&self, _route: &BaseRoute) -> Option<String> {
        crate::ssh::sign_in_unavailable(
            self.long_state_dir.as_deref()?,
            SharedConnection::Provisioning,
        )
    }
}

/// How the helm can sign in to the new address.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SignInSupport {
    /// Through the scripted SSH client, which asks for a code.
    Asks,
    /// The helm's state directory is too long for SSH's shared socket, so SSH cannot ask anything.
    StateDirTooLong,
    /// No interactive sign-in at all, so a test on a paused clock starts no process.
    None,
}

/// One SSH host with a container on it, whose machine and account Farhelm has recorded.
struct Fixture {
    harness: Harness,
    service: Arc<ProvisioningService>,
    address: Arc<NewAddress>,
    questions: Arc<Questions>,
    host: HostId,
    container: HostId,
    root: tempfile::TempDir,
}

impl Fixture {
    async fn new(sign_in: SignInSupport, answer: Answer) -> Self {
        let fixture = Self::without_claim(sign_in, answer).await;
        let row = fixture.row().await.unwrap();
        fixture
            .harness
            .store
            .claim_podman_place(&row, recorded(), None, None)
            .await
            .unwrap()
            .expect("the host is still registered as it was read");
        fixture
    }

    /// The same host before Farhelm ever recorded which machine and account it is.
    async fn without_claim(sign_in: SignInSupport, answer: Answer) -> Self {
        let root = super::super::ssh_stand_in::control_root();
        let long_state_dir = root.path().join("d".repeat(120));
        let address = Arc::new(NewAddress {
            answer: Mutex::new(answer),
            checks: Default::default(),
            after_check: Mutex::default(),
            long_state_dir: (sign_in == SignInSupport::StateDirTooLong)
                .then(|| long_state_dir.clone()),
        });
        let (builder, host) = FleetBuilder::new()
            .await
            .place_commands(Arc::clone(&address) as Arc<dyn PlaceCommands>)
            .ssh(STORED, HostScript::default())
            .await;
        let mut harness = builder.start().await;
        let container = harness
            .store
            .register_session_container(crate::store::NewPodmanHost {
                name: "farhelm-sess-address-change".into(),
                recipe: "dev".into(),
                place_host: host,
                user: "ubuntu".into(),
                home: "/home/ubuntu".into(),
                uid: 1000,
            })
            .await
            .unwrap();
        harness.state._automatic_updates.stop();
        harness.await_state(host, HostState::is_connected).await;

        let program = root.path().join("ssh");
        std::fs::write(&program, SSH).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut service = service(
            &harness,
            FakeBackend::absent(root.path().to_path_buf()),
            root.path(),
        );
        let questions = Arc::new(Questions::default());
        questions.publish_to(Arc::clone(harness.manager.events()));
        let state_dir = match sign_in {
            SignInSupport::StateDirTooLong => long_state_dir,
            SignInSupport::Asks | SignInSupport::None => root.path().to_path_buf(),
        };
        if sign_in != SignInSupport::None {
            let relay = Arc::new(crate::ssh_sign_in::SignIn::new(
                state_dir,
                "/bin/true".into(),
                Arc::clone(&questions),
            ));
            Arc::get_mut(&mut service).unwrap().setup_sign_in =
                Some(Arc::new(SetupSignIn::new(relay, program)));
        }
        let mut state = AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        );
        state.ssh_questions = Arc::clone(&questions);
        state.podman_places = Arc::clone(&harness.state.podman_places);
        harness.state = Arc::new(state);
        Self {
            harness,
            service,
            address,
            questions,
            host,
            container,
            root,
        }
    }

    /// The host's own entry, or `None` once it is removed.
    async fn row(&self) -> Option<HostRow> {
        let rows = self.harness.store.list_hosts().await.unwrap();
        rows.into_iter().find(|row| row.id == self.host)
    }

    async fn post(&self, path: &str, body: serde_json::Value) -> (StatusCode, String) {
        send(
            &self.harness.router(),
            axum::http::Request::builder()
                .method("POST")
                .uri(path)
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
    }

    /// Save `address` the way the host's settings do.
    async fn save(&self, address: &str) -> (StatusCode, String) {
        self.post(
            &format!("/api/hosts/{}/destination", self.host),
            serde_json::json!({ "ssh": address }),
        )
        .await
    }

    /// Save [`NEW`], which needs a sign-in, and wait for the question it opens.
    async fn save_and_be_asked(&self) -> SshQuestion {
        let (status, body) = self.save(NEW).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let pending: PendingSshSignIn = serde_json::from_str(&body).unwrap();
        let question = self
            .wait_for("the setup SSH client to ask", || async {
                self.questions.list().into_iter().next()
            })
            .await;
        assert_eq!(question.attempt, pending.attempt);
        question
    }

    /// Repeat `look` on every change the fleet publishes until it finds something.
    async fn wait_for<T, F>(&self, what: &str, look: impl Fn() -> F) -> T
    where
        F: Future<Output = Option<T>>,
    {
        let mut feed = self.harness.manager.events().subscribe();
        tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                feed.borrow_and_update();
                if let Some(found) = look().await {
                    return found;
                }
                feed.changed().await.unwrap();
            }
        })
        .await
        .unwrap_or_else(|_| panic!("waited too long for {what}"))
    }

    async fn reply(&self, question: &SshQuestion, answer: serde_json::Value) {
        let (status, body) = self
            .post(&format!("/api/ssh-questions/{}", question.id), answer)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    /// How the sign-in the reply named ended.
    async fn completion(&self, attempt: &str) -> SshSignInOutcome {
        self.wait_for("the sign-in to settle", || async {
            let (status, body) = send(
                &self.harness.router(),
                axum::http::Request::builder()
                    .uri("/api/ssh-sign-in-completions")
                    .header("host", "127.0.0.1:7433")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            let body: serde_json::Value = serde_json::from_str(&body).unwrap();
            serde_json::from_value::<Vec<SshSignInCompletion>>(body["completions"].clone())
                .unwrap()
                .into_iter()
                .find(|entry| entry.attempt == attempt)
                .map(|entry| entry.outcome)
        })
        .await
    }

    fn checks(&self) -> usize {
        self.address.checks.load(Ordering::Relaxed)
    }

    /// Nothing moved: the address, the recorded machine and account, and the container's place are what they were.
    async fn assert_unchanged(&self) {
        assert_eq!(
            self.row().await.unwrap().destination.as_deref(),
            Some(STORED)
        );
        self.assert_references(Some(recorded())).await;
    }

    async fn assert_references(&self, claim: Option<PodmanPlaceIdentity>) {
        let store = &self.harness.store;
        assert_eq!(store.podman_place_identity(self.host).await.unwrap(), claim);
        let rows = store.list_hosts().await.unwrap();
        let container = rows.iter().find(|row| row.id == self.container).unwrap();
        assert_eq!(container.podman.as_ref().unwrap().place_host, self.host);
    }

    /// Save [`NEW`], expect a refusal that contains every one of `reasons`, and that nothing changed.
    async fn assert_refused(&self, reasons: &[&str]) {
        let (status, body) = self.save(NEW).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(body.starts_with("The address was not changed."), "{body}");
        for reason in reasons {
            assert!(body.contains(reason), "{reason:?} missing from {body}");
        }
        assert_eq!(
            self.row().await.unwrap().destination.as_deref(),
            Some(STORED)
        );
    }
}

/// The machine and account the fixture's host is recorded as.
fn recorded() -> PodmanPlaceIdentity {
    place_identity(TEST_PLACE_IDENTITY)
}

fn place_identity(text: &str) -> PodmanPlaceIdentity {
    let (machine, uid) = text.trim_end().split_once('\n').unwrap();
    PodmanPlaceIdentity::from_parts(machine, uid.parse().unwrap()).unwrap()
}

/// An SSH client that asks for a code once per address, then leaves a shared connection for later commands. It keeps
/// its files beside itself, which is this test's own directory. A `stall` socket there makes the local check for a
/// shared connection connect to it and then hang.
const SSH: &str = r#"#!/usr/bin/env python3
import os
from pathlib import Path
import socket
import struct
import sys
import time

root = Path(__file__).parent
address = next(arg for arg in sys.argv if arg.endswith(".example"))
master = root / f"master-{address}"
if "-O" in sys.argv:
    if (root / "stall").exists():
        with socket.socket(socket.AF_UNIX) as stalled:
            stalled.connect(str(root / "stall"))
            time.sleep(600)
    sys.exit(0 if master.is_file() else 255)
if "-G" in sys.argv:
    print(f"controlpath {master}")
    sys.exit(0)
assert "BatchMode=no" in sys.argv and sys.argv[-1] == "true"
prompt = b"Verification code:"
with socket.socket(socket.AF_UNIX) as connection:
    connection.connect(os.environ["FARHELM_SSH_ASKPASS_SOCKET"])
    connection.sendall(struct.pack("!BH", 0, len(prompt)) + prompt)
    with connection.makefile("rb") as response:
        size = struct.unpack("!H", response.read(2))[0]
        answer = response.read(size)
        if answer != b"fixture-code":
            print("fixture-rejection " + answer.decode(), file=sys.stderr)
            sys.exit(255)
master.touch()
"#;

/// A machine that got a new name must stay usable without deleting its containers first. The question that comes in
/// between is the only thing standing between "save" and "saved", so it has to say which address it signs in to: the
/// row it appears on still shows the old one.
///
/// Specified: the first save answers 202 and changes nothing, its question names the new address on the host's setup
/// connection, and after the answer the same save succeeds without asking again, keeping the recorded machine, the
/// account and the container.
#[farhelm_testtrace::test]
async fn a_new_address_of_the_same_machine_is_saved_after_its_question() {
    let fixture = Fixture::new(SignInSupport::Asks, Answer::Machine(TEST_PLACE_IDENTITY)).await;

    let question = fixture.save_and_be_asked().await;
    assert_eq!(question.new_address.as_deref(), Some(NEW));
    assert_eq!(question.target.host(), Some(fixture.host));
    assert_eq!(question.purpose, SshConnectionPurpose::Setup);
    assert_eq!(fixture.checks(), 0, "nothing runs before the sign-in");
    fixture.assert_unchanged().await;

    fixture
        .reply(
            &question,
            serde_json::json!({"action": "send", "answer": "fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    let (status, body) = fixture.save(NEW).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(fixture.checks(), 1);
    assert!(fixture.questions.list().is_empty());
    assert_eq!(
        fixture.row().await.unwrap().destination.as_deref(),
        Some(NEW)
    );
    fixture.assert_references(Some(recorded())).await;
}

/// Saving the address the host already has takes it nowhere, so it must not cost a sign-in or fail because the host
/// is down.
#[farhelm_testtrace::test]
async fn saving_the_stored_address_again_checks_nothing() {
    let fixture = Fixture::new(SignInSupport::Asks, Answer::Machine(OTHER_ACCOUNT)).await;
    let (status, body) = fixture.save(STORED).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(fixture.checks(), 0);
    assert!(fixture.questions.list().is_empty());
    fixture.assert_unchanged().await;
}

/// Giving up on the question, in the question itself or by closing the field that asked for it, leaves the host as it
/// was. The second way needs its own route because the field can close before SSH has asked anything.
#[farhelm_testtrace::test]
async fn giving_up_the_sign_in_leaves_the_address_as_it_was() {
    let fixture = Fixture::new(SignInSupport::Asks, Answer::Machine(TEST_PLACE_IDENTITY)).await;

    let question = fixture.save_and_be_asked().await;
    fixture
        .reply(&question, serde_json::json!({"action": "cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    fixture.assert_unchanged().await;

    let question = fixture.save_and_be_asked().await;
    let (status, body) = fixture
        .post(
            &format!("/api/ssh-sign-in-drafts/{}/cancel", question.attempt),
            serde_json::json!({}),
        )
        .await;
    assert!(status.is_success(), "{status} {body}");
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    assert!(fixture.questions.list().is_empty());
    assert_eq!(fixture.checks(), 0);
    fixture.assert_unchanged().await;
}

/// Containers live under one account on one machine. If the address could move to anything else, their Podman commands
/// would run against a different set of containers, and "not found" there would look like "deleted".
///
/// Each refusal has to say which of the three it was, because the user does something different about each: another
/// machine or account, no answer, and a host whose machine Farhelm never recorded. The last one is refused before
/// anything contacts the new address.
#[farhelm_testtrace::test]
async fn an_address_that_cannot_be_confirmed_is_refused_with_the_reason() {
    let fixture = Fixture::new(SignInSupport::None, Answer::Machine(OTHER_ACCOUNT)).await;
    fixture
        .assert_refused(&[
            "could not confirm that the new address reaches the same machine and account",
        ])
        .await;
    *fixture.address.answer.lock().unwrap() = Answer::NoConnection("connect: no route to host\n");
    fixture
        .assert_refused(&[
            "could not check that the new address reaches the same machine and account",
            "connect: no route to host).",
        ])
        .await;
    assert_eq!(fixture.checks(), 2);
    fixture.assert_unchanged().await;

    let fixture =
        Fixture::without_claim(SignInSupport::None, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    fixture
        .assert_refused(&["hasn't recorded which machine and account it uses"])
        .await;
    assert_eq!(fixture.checks(), 0);
    fixture.assert_references(None).await;
}

/// A host that wants a password looks exactly like one that refuses the user when Farhelm cannot show SSH's question.
/// The refusal must name the reason it cannot, which the user can fix, next to what SSH said (R-Q7XMP).
#[farhelm_testtrace::test]
async fn a_state_directory_too_long_to_sign_in_is_named_in_the_refusal() {
    let fixture = Fixture::new(
        SignInSupport::StateDirTooLong,
        Answer::NoConnection("Permission denied (publickey,password).\n"),
    )
    .await;
    fixture
        .assert_refused(&[
            "Permission denied (publickey,password). The SSH socket needs",
            "bytes in the helm's state directory",
            "Farhelm cannot show interactive SSH questions for this connection).",
        ])
        .await;
    assert!(fixture.questions.list().is_empty());
}

/// A setup, update or removal in progress holds the host's lock and can run for minutes. The change must answer at
/// once instead of queueing: by the time it got its turn, nobody would be there to read a refusal (R-MBSGY).
#[farhelm_testtrace::test]
async fn a_host_that_is_busy_refuses_the_change_at_once() {
    let fixture = Fixture::new(SignInSupport::None, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let busy = fixture
        .harness
        .manager
        .host_provision_lock(fixture.host)
        .await;
    let (status, body) = fixture.save(NEW).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body.contains("busy with another operation"), "{body}");
    assert_eq!(fixture.checks(), 0);
    drop(busy);
    fixture.assert_unchanged().await;
}

/// The check runs on another machine, so the host's entry can change before its answer is used. An answer about the
/// machine recorded when the check began must not let the address through for whatever is recorded now.
///
/// Specified: the container is deleted and the host is recorded as another account between the check and the save, and
/// the save is refused.
#[farhelm_testtrace::test]
async fn a_claim_that_changes_during_the_check_refuses_the_save() {
    let fixture = Fixture::new(SignInSupport::None, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let store = fixture.harness.store.clone();
    let row = fixture.row().await.unwrap();
    let container = fixture.container;
    *fixture.address.after_check.lock().unwrap() = Some(Box::pin(async move {
        forget_container(&store, container).await;
        let claim = store
            .claim_podman_place(&row, place_identity(OTHER_ACCOUNT), None, None)
            .await
            .unwrap();
        assert!(matches!(
            claim,
            Some(crate::store::PlaceClaim::Owned { .. })
        ));
    }));

    let (status, body) = fixture.save(NEW).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("This host changed while Farhelm was checking the new address"),
        "{body}"
    );
    assert_eq!(fixture.checks(), 1);
    assert_eq!(
        fixture.row().await.unwrap().destination.as_deref(),
        Some(STORED)
    );
}

/// The app sends its commands in order and gives up on a helm that leaves one unanswered, so neither half of the check
/// may outlast the reply. Both a hung local SSH client and a machine that never answers must end as a refusal that says
/// so, not as "took too long, look at the hosts list".
#[farhelm_testtrace::test]
async fn a_check_that_stalls_is_refused_within_its_limit() {
    let fixture = Fixture::new(SignInSupport::None, Answer::Silence).await;
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    fixture
        .assert_refused(&["could not check that the new address", "(timed out)."])
        .await;
    assert!(started.elapsed() <= CHECK_LIMIT, "{:?}", started.elapsed());
    tokio::time::resume();

    let fixture = Fixture::new(SignInSupport::Asks, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let stall = std::os::unix::net::UnixListener::bind(fixture.root.path().join("stall")).unwrap();
    // While this waits on the blocking pool the paused clock stands still, so the limit can only pass once the SSH
    // client is running and hanging.
    let hanging = tokio::task::spawn_blocking(move || stall.accept().unwrap());
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    fixture
        .assert_refused(&[
            "could not check that the new address",
            "checking the shared SSH socket timed out",
        ])
        .await;
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_secs(10) && waited <= CHECK_LIMIT,
        "{waited:?}"
    );
    hanging.await.unwrap();
    assert_eq!(fixture.checks(), 0);
}

/// The sessions the user wants back are in the containers, and a container's own entry does not change when its host's
/// address does. Without a nudge it would wait for its next background attempt while its host is already back.
///
/// Specified: a container that settled as unreachable starts a new attempt as soon as its host's new address is saved.
/// This harness spaces background attempts an hour apart, so the attempt can only come from the save.
#[farhelm_testtrace::test]
async fn containers_reconnect_as_soon_as_their_host_has_its_new_address() {
    let fixture = Fixture::new(SignInSupport::None, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let store = &fixture.harness.store;
    let id = "a".repeat(64);
    assert!(
        store
            .set_podman_container_id(fixture.container, &id)
            .await
            .unwrap()
    );
    let rows = store.list_hosts().await.unwrap();
    let row = rows.iter().find(|row| row.id == fixture.container).unwrap();
    let guard = crate::store::PodmanInstallGuard::of(row).unwrap();
    assert!(
        store
            .admit_podman_install(guard, "/fixture/farhelm", "/fixture/state")
            .await
            .unwrap()
    );
    let manager = &fixture.harness.manager;
    manager.sync_registry().await.unwrap();
    // No container provider is installed, so every attempt fails.
    fixture
        .harness
        .await_state(fixture.container, |state| {
            matches!(state, HostState::Unreachable { .. })
        })
        .await;

    let retried = manager.wait_for_state(fixture.container, |state| {
        matches!(state, HostState::Connecting { .. })
    });
    let ((status, body), retried) = tokio::join!(
        fixture.save(NEW),
        tokio::time::timeout(Duration::from_secs(5), retried)
    );
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        retried.is_ok_and(|state| state.is_some()),
        "the container was not dialed again"
    );
}

/// Once the machine is confirmed, the save goes ahead whatever it has to wait for, so a late reply must not suggest
/// that the address was refused or that the change waits for a setup. It points at the hosts list, where the result
/// shows (R-MBSGY).
///
/// Specified: with the host's write lock held, the change answers 504 at the host reply bound with that text, and the
/// new address is stored once the lock is free.
#[farhelm_testtrace::test]
async fn a_confirmed_address_that_saves_slowly_says_where_the_result_shows() {
    let fixture = Fixture::new(SignInSupport::None, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let writing = fixture
        .harness
        .manager
        .host_write_lock(fixture.host)
        .await
        .unwrap();
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    let (status, body) = fixture.save(NEW).await;
    crate::rest_harness::assert_answered_at_reply_bound(started.elapsed(), "the address change");
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{body}");
    assert!(
        body.contains("confirmed that the new address reaches the same machine and account"),
        "{body}"
    );
    assert!(body.contains("The hosts list will show"), "{body}");
    assert_eq!(
        fixture.row().await.unwrap().destination.as_deref(),
        Some(STORED)
    );
    tokio::time::resume();

    drop(writing);
    fixture
        .wait_for("the address to be saved", || async {
            (fixture.row().await?.destination.as_deref() == Some(NEW)).then_some(())
        })
        .await;
}

/// Removing the host while its new address is being signed in to must close the question: an answer typed into it
/// would go to a machine nothing refers to any more, and a save repeated afterwards must not bring the host back.
#[farhelm_testtrace::test]
async fn removing_the_host_ends_the_sign_in_and_saves_nothing() {
    let fixture = Fixture::new(SignInSupport::Asks, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let question = fixture.save_and_be_asked().await;
    // Remove refuses while the container is there. It can go while the question waits, since the question holds no
    // lock.
    forget_container(&fixture.harness.store, fixture.container).await;

    let (status, body) = send(
        &fixture.harness.router(),
        axum::http::Request::builder()
            .method("DELETE")
            .uri(format!("/api/hosts/{}", fixture.host))
            .header("host", "127.0.0.1:7433")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    assert!(fixture.questions.list().is_empty());
    assert_eq!(fixture.save(NEW).await.0, StatusCode::NOT_FOUND);
    assert!(fixture.row().await.is_none());
    assert_eq!(fixture.checks(), 0);
}

/// What SSH says after a question can repeat the answer. The user who typed it may see it, but it must not reach the
/// helm's log (R-9AFPY).
#[farhelm_testtrace::test]
async fn a_failed_sign_in_shows_what_ssh_said_and_logs_none_of_it() {
    let events = crate::test_capture::current();
    let fixture = Fixture::new(SignInSupport::Asks, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let question = fixture.save_and_be_asked().await;
    fixture
        .reply(
            &question,
            serde_json::json!({"action": "send", "answer": "refused-code"}),
        )
        .await;
    let SshSignInOutcome::Failed { reason } = fixture.completion(&question.attempt).await else {
        panic!("the fixture refused the submitted code");
    };
    assert!(
        reason.contains("fixture-rejection refused-code"),
        "{reason}"
    );
    fixture.assert_unchanged().await;
    assert!(events.snapshot().unwrap().events().iter().all(|event| {
        event
            .fields
            .values()
            .chain(event.span_fields.values())
            .all(|value| !value.contains("refused-code") && !value.contains("fixture-rejection"))
    }));
}

/// Two windows saving the same address share one question, since both would sign in to the same place for the same
/// host. A check for the host's own stored address never shares it, even when the two addresses are the same text: the
/// unsaved one ends when its field closes, and a setup or update must not end with it.
#[farhelm_testtrace::test]
async fn only_the_same_address_change_shares_the_question() {
    let fixture = Fixture::new(SignInSupport::Asks, Answer::Machine(TEST_PLACE_IDENTITY)).await;
    let question = fixture.save_and_be_asked().await;
    let (status, body) = fixture.save(NEW).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let joined: PendingSshSignIn = serde_json::from_str(&body).unwrap();
    assert_eq!(joined.attempt, question.attempt);
    assert_eq!(fixture.questions.list().len(), 1);

    let mut saved = fixture.row().await.unwrap();
    saved.destination = Some(NEW.into());
    let separate = fixture
        .service
        .sign_in_to_new_address(
            &saved,
            NEW,
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .unwrap_err()
        .downcast::<Pending>()
        .unwrap();
    assert_ne!(separate.attempt.id, question.attempt);
}

/// Delete the fixture's container from the registry, the way a finished container deletion does.
async fn forget_container(store: &HelmStore, container: HostId) {
    let deleted = crate::environment::Destroyed::Podman(
        crate::environment::podman::ContainerDeleted::never_created(container),
    );
    store
        .remove_host_row(container, Some(&deleted))
        .await
        .unwrap();
}
