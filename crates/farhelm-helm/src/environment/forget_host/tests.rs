//! Drive **Forget this host** through the production routes: Remove's refusal, the check that follows it and the
//! confirmation. Only the machine behind the host is scripted.
//!
//! Forgetting is the one way to lose a container's record without proof that the container is gone, so most tests here
//! end by looking at everything the registry holds for the host. A refusal must leave all of it, and a success none.

use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::http::StatusCode;
use farhelm_proto::Place;
use farhelm_proto::ui_channel::HelmMarker;
use serde_json::json;
use tokio::sync::Notify;
use tower::ServiceExt as _;

use super::*;
use crate::access::BaseRoute;
use crate::environment::build::DeleteGuard;
use crate::environment::podman_probe::{
    PLACE_IDENTITY_READ, PlaceCommands, Stall, TEST_PLACE_IDENTITY, hanging_login,
    interrupted_command, interrupted_login, login_failing_after_greeting, loud_command,
    silent_login, simulate_verified_place, tests::successful_check,
};
use crate::environment::recipes::Recipe;
use crate::environment::{
    ConnectedResources, CreatedEnvironment, Destroyed, EnvironmentBinding, EnvironmentPlace,
    EnvironmentProvider, EnvironmentStatus, OwnedEnvironment, PreparationProgress,
    PreparedArtifact, StatusUnanswered, lifecycle,
};
use crate::feed::FleetEvents;
use crate::provisioning::CommandResult;
use crate::rest_harness::{FleetBuilder, Harness, HostScript, session};
use crate::store::{HelmStore, SessionKey};

const DESTINATION: &str = "build.example";
/// The machine behind [`TEST_PLACE_IDENTITY`], under another account.
const OTHER_ACCOUNT: &str = "fe001122aabbccddeeff001122aabbcc\n1001\n";
/// The container's resource name, which is not what the hosts list calls it.
const CONTAINER: &str = "farhelm-sess-gone";
const LABEL: &str = "parser work";
/// Longer than the limit on asking the machine, and shorter than the host reply bound.
const CHECK_LIMIT: Duration = Duration::from_secs(11);

/// What the machine does when Farhelm asks whether it is the recorded one.
#[derive(Clone)]
enum Answer {
    /// Runs the production check as this machine and account.
    Machine(&'static str),
    /// SSH itself fails, with this on stderr.
    SshFails(&'static str),
    /// SSH signs in, but the machine opens no session for the command.
    SessionLimit,
    /// The login shell prints a greeting and exits without running the check.
    Greeting,
    /// The greeting arrives, then the login ends with SSH's own failure status.
    GreetingThenSshFailure,
    /// The shell stops after a greeting or after starting the command.
    Hanging(Stall),
    /// SSH failed after the real start marker, with misleading sign-in text.
    DroppedCommand,
    /// The check starts, then stderr runs past the capture limit.
    LoudCommand,
    /// The login shell exits with this success or failure, silently and
    /// without running the check.
    SilentExit(bool),
    /// Never answers.
    Silence,
}

type Hook = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Hold the last successful answer until Forget has withdrawn the check.
/// A timeout or cancellation must not count as delivering the late reply.
struct LateCheck {
    commands: Arc<dyn PlaceCommands>,
    reached: Notify,
    release: Notify,
    returned: AtomicBool,
}

/// The machine at [`DESTINATION`]. Only Forget's questions count towards `asked`.
struct Machine {
    answer: Mutex<Answer>,
    /// How often it was asked which machine it is.
    asked: AtomicUsize,
    /// Runs after it has its answer and before the caller sees it, to change something in between.
    before_reply: Mutex<Option<Hook>>,
    podman: Mutex<Option<Arc<LateCheck>>>,
}

#[async_trait::async_trait]
impl PlaceCommands for Machine {
    async fn run(&self, route: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
        let check = self.podman.lock().unwrap().clone();
        let Some(check) = check else {
            anyhow::bail!("no Podman check is scripted");
        };
        let reply = check.commands.run(route, argv).await?;
        if argv
            .last()
            .is_some_and(|command| command == PLACE_IDENTITY_READ)
        {
            assert_eq!(reply, TEST_PLACE_IDENTITY);
            check.reached.notify_one();
            check.release.notified().await;
            check.returned.store(true, Ordering::Relaxed);
        }
        Ok(reply)
    }

    async fn run_bounded(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        // The check runs a command that does nothing. Anything else is a Podman command.
        anyhow::ensure!(
            argv.last().is_some_and(|last| last == "true"),
            "no Podman command is scripted"
        );
        assert!(
            matches!(route, BaseRoute::Ssh { destination, .. } if destination == DESTINATION),
            "the check asks the saved address"
        );
        self.asked.fetch_add(1, Ordering::Relaxed);
        let answer = self.answer.lock().unwrap().clone();
        let exited = |code, stderr: &str| CommandResult {
            code: Some(code),
            signal: None,
            stdout: Vec::new(),
            stderr: stderr.to_owned(),
        };
        let result = match answer {
            Answer::Machine(identity) => {
                simulate_verified_place(argv, identity, |_| async { Ok(exited(0, "")) }).await?
            }
            Answer::SshFails(stderr) => exited(255, stderr),
            Answer::SessionLimit => {
                return Err(crate::transport::SessionLimitRefusal::at(
                    &crate::access::PlaceName::new(DESTINATION),
                )
                .into());
            }
            Answer::Greeting => {
                return interrupted_login()
                    .run_bounded(route, argv, timeout, proof)
                    .await;
            }
            Answer::GreetingThenSshFailure => {
                return login_failing_after_greeting()
                    .run_bounded(route, argv, timeout, proof)
                    .await;
            }
            Answer::Hanging(stall) => {
                return hanging_login(route, argv, timeout, proof, stall).await;
            }
            Answer::DroppedCommand => {
                return interrupted_command()
                    .run_bounded(route, argv, timeout, proof)
                    .await;
            }
            Answer::LoudCommand => {
                return loud_command()
                    .run_bounded(route, argv, timeout, proof)
                    .await;
            }
            Answer::SilentExit(succeeds) => {
                return silent_login(succeeds)
                    .run_bounded(route, argv, timeout, proof)
                    .await;
            }
            Answer::Silence => std::future::pending().await,
        };
        let hook = self.before_reply.lock().unwrap().take();
        if let Some(hook) = hook {
            hook.await;
        }
        Ok(result)
    }

    /// Only the address-change test asks about an unsaved destination.
    async fn run_on_setup_connection(
        &self,
        route: &BaseRoute,
        argv: &[String],
        timeout: Duration,
        proof: Option<&str>,
    ) -> anyhow::Result<CommandResult> {
        assert!(
            matches!(route, BaseRoute::Ssh { destination, .. } if destination == "new.example")
        );
        assert!(matches!(*self.answer.lock().unwrap(), Answer::Greeting));
        interrupted_login()
            .run_on_setup_connection(route, argv, timeout, proof)
            .await
    }
}

/// Says every container is running, so that a container's row can connect without a real Podman. Forget itself never
/// asks a container provider for anything, which is why most of this must not be called.
struct RunningContainers;

#[async_trait::async_trait]
impl EnvironmentProvider for RunningContainers {
    async fn status(&self, _: &EnvironmentBinding) -> Result<EnvironmentStatus, StatusUnanswered> {
        Ok(EnvironmentStatus::Running)
    }

    async fn connected(
        &self,
        _: &HostRow,
        _: Arc<crate::client::SupervisorClient>,
        _: Arc<FleetEvents>,
    ) -> ConnectedResources {
        ConnectedResources::default()
    }

    /// Finds nothing to clean, which leaves the decision about a recipe with recorded images to the store.
    async fn clean_recipe(&self, _: &str, _: &DeleteGuard) -> anyhow::Result<()> {
        Ok(())
    }

    async fn places(&self) -> anyhow::Result<Vec<EnvironmentPlace>> {
        unreachable!("not part of forgetting a host")
    }

    async fn rebuild_recipe(&self, _: &str, _: Place, _: Arc<FleetEvents>) -> anyhow::Result<()> {
        unreachable!("not part of forgetting a host")
    }

    async fn ensure_prepared(
        &self,
        _: &str,
        _: &Recipe,
        _: Place,
        _: Arc<FleetEvents>,
        _: &dyn PreparationProgress,
    ) -> anyhow::Result<PreparedArtifact> {
        unreachable!("not part of forgetting a host")
    }

    async fn create(
        &self,
        _: &EnvironmentBinding,
        _: Option<PreparedArtifact>,
        _: &dyn PreparationProgress,
    ) -> anyhow::Result<CreatedEnvironment> {
        unreachable!("not part of forgetting a host")
    }

    async fn list_owned(&self, _: Place) -> anyhow::Result<Vec<OwnedEnvironment>> {
        unreachable!("not part of forgetting a host")
    }

    async fn change_lifecycle(&self, _: lifecycle::Change<'_>) -> anyhow::Result<()> {
        unreachable!("not part of forgetting a host")
    }

    async fn destroy(&self, _: &EnvironmentBinding) -> anyhow::Result<Destroyed> {
        unreachable!("forgetting a host deletes nothing on it")
    }
}

/// A container host with one container and a recipe image, and a second container host that must not be affected.
struct Fixture {
    harness: Harness,
    machine: Arc<Machine>,
    host: HostId,
    container: HostId,
    other: HostId,
}

impl Fixture {
    /// The host with its machine and account on record.
    async fn new(answer: Answer) -> Self {
        let fixture = Self::without_claim(answer).await;
        fixture.claim(TEST_PLACE_IDENTITY).await;
        fixture
    }

    /// The same host before Farhelm recorded which machine and account it is.
    async fn without_claim(answer: Answer) -> Self {
        let machine = Arc::new(Machine {
            answer: Mutex::new(answer),
            asked: AtomicUsize::default(),
            before_reply: Mutex::default(),
            podman: Mutex::default(),
        });
        // The identities make Farhelm keep a session cache for each host, which a Forget must drop or spare.
        let script = |id: &str| HostScript {
            identity: Some(format!("identity-of-{id}")),
            sessions: vec![session(id, 1)],
            ..HostScript::default()
        };
        let (builder, host) = FleetBuilder::new()
            .await
            .place_commands(Arc::clone(&machine) as Arc<dyn PlaceCommands>)
            .link_opener(Arc::new(|_| Ok(())))
            .podman(Arc::new(RunningContainers))
            .ssh(DESTINATION, script("host-session"))
            .await;
        let (builder, other) = builder.ssh("other.example", script("other-session")).await;
        let harness = builder.start().await;
        harness.await_refreshed(host).await;
        harness.await_refreshed(other).await;
        let store = &harness.store;
        let container = store
            .register_session_container(crate::store::NewPodmanHost {
                name: CONTAINER.into(),
                recipe: "dev".into(),
                place_host: host,
                user: "ubuntu".into(),
                home: "/home/ubuntu".into(),
                uid: 1000,
            })
            .await
            .unwrap();
        store
            .conn()
            .call("naming the container", move |conn| {
                conn.execute(
                    "UPDATE hosts SET alias = ?2 WHERE id = ?1",
                    rusqlite::params![container, LABEL],
                )?;
                Ok(())
            })
            .await
            .unwrap();
        crate::environment::recipes::tests_support::create(store, "dev").await;
        for place in [host, other] {
            store
                .update_tensorlake_recipe_state("dev", move |_, state| {
                    let images = &mut state.podman.entry(place).or_default().retired_images;
                    images.push(format!("image-at-{place}"));
                })
                .await
                .unwrap()
                .expect("the recipe exists");
        }
        Self {
            harness,
            machine,
            host,
            container,
            other,
        }
    }

    async fn claim(&self, identity: &str) {
        let row = self.row(self.host).await.unwrap();
        claim(&self.harness.store, &row, identity).await;
    }

    fn answers(&self, answer: Answer) {
        *self.machine.answer.lock().unwrap() = answer;
    }

    /// Change something after the machine's next answer and before Farhelm sees it.
    fn before_next_reply(&self, change: impl Future<Output = ()> + Send + 'static) {
        *self.machine.before_reply.lock().unwrap() = Some(Box::pin(change));
    }

    fn asked(&self) -> usize {
        self.machine.asked.load(Ordering::Relaxed)
    }

    /// The same entry the UI channel pushes. Absence of the host is success,
    /// distinct from a host with no published result yet.
    async fn host_view(&self) -> Option<crate::hosts::HostView> {
        crate::hosts::host_views(&self.harness.state)
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == self.host)
    }

    /// Follow the same invalidations as the UI channel. A released lock
    /// alone cannot establish that the waiter published the refusal.
    async fn wait_for_result(&self) -> Option<String> {
        let mut changes = self.harness.manager.events().subscribe();
        tokio::time::timeout(CHECK_LIMIT, async {
            loop {
                let row = self.host_view().await?;
                if let Some(reason) = row.removal_outcome.and_then(|outcome| outcome.reason) {
                    return Some(reason);
                }
                changes.changed().await.unwrap();
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "Forget did not settle, host {:?}, busy: {}",
                self.harness.manager.state(self.host),
                self.harness.manager.host_provision_lock_in_use(self.host)
            )
        })
    }

    async fn row(&self, host: HostId) -> Option<HostRow> {
        let rows = self.harness.store.list_hosts().await.unwrap();
        rows.into_iter().find(|row| row.id == host)
    }

    async fn check(&self) -> Option<ForgetHostOffer> {
        let (status, body) = send(
            &self.harness,
            "POST",
            &format!("/api/hosts/{}/forget-check", self.host),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        serde_json::from_str::<ForgetHostCheck>(&body)
            .unwrap()
            .offer
    }

    async fn forget(&self, shown: &ForgetHostRequest) -> (StatusCode, String) {
        send(
            &self.harness,
            "POST",
            &format!("/api/hosts/{}/forget", self.host),
            Some(serde_json::to_value(shown).unwrap()),
        )
        .await
    }

    /// Everything recorded for the host is still there.
    async fn assert_kept(&self) {
        self.assert_resources_kept().await;
        assert!(
            self.harness
                .store
                .podman_place_identity(self.host)
                .await
                .unwrap()
                .is_some()
        );
    }

    /// A refusal must preserve the same resources even before the first
    /// successful identity check. The fixture rejects any Podman operation.
    async fn assert_resources_kept(&self) {
        let store = &self.harness.store;
        assert!(self.row(self.host).await.is_some());
        assert!(self.row(self.container).await.is_some());
        let references = store.place_references(self.host).await.unwrap();
        assert!(
            references.containers.iter().any(|on| on.name == CONTAINER),
            "{references:?}"
        );
        assert_eq!(references.recipes, ["dev"]);
    }

    /// Confirm `shown`, expect a refusal that contains `reason`, and that nothing went.
    async fn assert_refused(&self, shown: &ForgetHostRequest, reason: &str) {
        let (status, body) = self.forget(shown).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(body.contains(reason), "{reason:?} missing from {body}");
        self.assert_kept().await;
    }
}

async fn claim(store: &HelmStore, row: &HostRow, identity: &str) {
    let (machine, uid) = identity.trim_end().split_once('\n').unwrap();
    let identity = PodmanPlaceIdentity::from_parts(machine, uid.parse().unwrap()).unwrap();
    let claimed = store
        .claim_podman_place(row, identity, None, None)
        .await
        .unwrap();
    assert!(matches!(
        claimed,
        Some(crate::store::PlaceClaim::Owned { .. })
    ));
}

async fn send(
    harness: &Harness,
    method: &str,
    path: &str,
    body: Option<serde_json::Value>,
) -> (StatusCode, String) {
    let (status, _, body) = send_for_headers(harness, method, path, body).await;
    (status, body)
}

async fn send_for_headers(
    harness: &Harness,
    method: &str,
    path: &str,
    body: Option<serde_json::Value>,
) -> (StatusCode, axum::http::HeaderMap, String) {
    let mut request = axum::http::Request::builder()
        .method(method)
        .uri(path)
        .header("host", "127.0.0.1:7433");
    if body.is_some() {
        request = request.header("content-type", "application/json");
    }
    let body = body.map_or_else(Body::empty, |body| Body::from(body.to_string()));
    let response = crate::rest_harness::within_reply_bound(
        harness.router().oneshot(request.body(body).unwrap()),
    )
    .await
    .unwrap();
    let (status, headers) = (response.status(), response.headers().clone());
    let body = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .unwrap();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

/// Remove has to answer at once however long the machine stays silent (R-09A25), so its refusal comes from the
/// registry alone and only points at the check. An agent's removal gets the same reason without the pointer: agents
/// cannot forget a host, and being told of a way would only invite them to look for it (R-S6JK2).
#[farhelm_testtrace::test]
async fn removes_refusal_asks_the_machine_nothing_and_marks_the_way_on() {
    let fixture = Fixture::new(Answer::Silence).await;
    let (status, headers, body) = send_for_headers(
        &fixture.harness,
        "DELETE",
        &format!("/api/hosts/{}", fixture.host),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body.contains(CONTAINER), "{body}");
    assert!(body.contains("remote shell"), "{body}");
    // The refusal joins whole sentences, so a caller that adds its own full stop would double one.
    assert!(!body.contains(".."), "{body}");
    assert!(
        body.contains("choose Remove again to repeat the check."),
        "{body}"
    );
    let (name, value) = HelmMarker::CheckForgetHost.header();
    assert_eq!(headers.get(name).unwrap(), value);

    let agents =
        crate::hosts::remove_host_checked(&fixture.harness.state, fixture.host, |_| Ok(()))
            .await
            .unwrap_err()
            .to_string();
    assert!(agents.contains(CONTAINER), "{agents}");
    assert!(!agents.contains("Remove"), "{agents}");
    assert_eq!(fixture.asked(), 0);
    fixture.assert_kept().await;
}

/// The offer decides whether a user is asked to give up containers, so it must not appear while they can still be
/// deleted, and it must say what was found: "may be switched off" and "may still be running" lead to different answers.
///
/// Specified: each kind of answer gives its finding, with SSH's own words where there are any, and an offer lists the
/// container by resource name and label, the recipe, and the address. Every offer can suggest verifying another
/// address, since this host has a recorded machine. That machine answering gives no offer. Asking changes nothing.
#[farhelm_testtrace::test]
async fn an_offer_follows_only_from_a_machine_that_cannot_prove_itself() {
    let fixture = Fixture::new(Answer::Machine(TEST_PLACE_IDENTITY)).await;
    assert_eq!(fixture.check().await, None);

    let cases = [
        (
            Answer::SshFails("ssh: connect to host build.example port 22: No route to host\n"),
            "no_answer",
            "No route to host",
        ),
        (
            Answer::SshFails("dev@build.example: Permission denied (publickey,password).\n"),
            "sign_in_refused",
            "Permission denied (publickey,password)",
        ),
        (
            Answer::SshFails("Host key verification failed.\n"),
            "sign_in_refused",
            "Host key verification failed",
        ),
        (Answer::Machine(OTHER_ACCOUNT), "unconfirmed", ""),
        (Answer::SessionLimit, "unconfirmed", ""),
    ];
    for (answer, kind, words) in cases {
        fixture.answers(answer);
        let offer = fixture.check().await.expect(kind);
        assert!(offer.can_verify_new_address);
        let finding = serde_json::to_value(&offer.finding).unwrap();
        assert_eq!(finding["kind"], kind);
        let reason = finding["reason"].as_str().unwrap_or_default();
        assert!(reason.contains(words), "{words:?} missing from {reason:?}");
        assert_eq!(offer.destination, DESTINATION);
        assert_eq!(
            offer.containers,
            [ForgottenContainer {
                name: CONTAINER.into(),
                label: LABEL.into(),
            }]
        );
        assert_eq!(offer.recipes, ["dev"]);
    }
    fixture.assert_kept().await;
}

/// A startup file that prevents the identity check still proves the host answered. Without a recorded machine
/// that rules out both an offer and a pending confirmation. With one, the machine is unconfirmed and the reason
/// for refusing a new address must explain how to get the check working.
#[farhelm_testtrace::test]
async fn a_greeting_is_an_answer_but_does_not_confirm_a_machine() {
    let fixture = Fixture::without_claim(Answer::SshFails("No route to host")).await;
    let shown = fixture.check().await.unwrap().request();
    fixture.answers(Answer::Greeting);
    assert_eq!(fixture.check().await, None);
    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("This host answered, so nothing was forgotten"),
        "{body}"
    );
    assert!(fixture.row(fixture.container).await.is_some());

    fixture.claim(TEST_PLACE_IDENTITY).await;
    let offer = fixture.check().await.unwrap();
    assert!(matches!(offer.finding, GoneHostFinding::Unconfirmed));
    let (status, body) = send(
        &fixture.harness,
        "POST",
        &format!("/api/hosts/{}/destination", fixture.host),
        Some(json!({ "ssh": "new.example" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("shell startup") && !body.contains("private-greeting"),
        "{body}"
    );
    assert_eq!(
        fixture
            .row(fixture.host)
            .await
            .unwrap()
            .destination
            .as_deref(),
        Some(DESTINATION)
    );
    fixture.assert_kept().await;
}

/// SSH's own failure status usually means nothing answered, but a greeting
/// before it came from the host's login shell. Offering Forget then would
/// drop the records of containers on a host that is still there.
///
/// Specified: without a recorded machine there is no offer, and a question
/// asked while the host was silent can no longer be confirmed. With one,
/// the machine is unconfirmed, whatever SSH's error says.
#[farhelm_testtrace::test]
async fn a_greeting_before_an_ssh_failure_also_counts_as_an_answer() {
    let fixture = Fixture::without_claim(Answer::SshFails("No route to host")).await;
    let shown = fixture.check().await.unwrap().request();
    fixture.answers(Answer::GreetingThenSshFailure);
    assert_eq!(fixture.check().await, None);
    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("This host answered, so nothing was forgotten"),
        "{body}"
    );
    assert!(fixture.row(fixture.container).await.is_some());

    fixture.claim(TEST_PLACE_IDENTITY).await;
    let offer = fixture.check().await.unwrap();
    assert!(matches!(offer.finding, GoneHostFinding::Unconfirmed));
    fixture.assert_kept().await;
}

/// The identity deadline can cancel a login after a greeting. The
/// answer still rules out Forget without a recorded machine, even
/// when the host was silent at the time of the original question.
#[farhelm_testtrace::test]
async fn a_greeting_before_a_stall_also_counts_as_an_answer() {
    let fixture = Fixture::without_claim(Answer::Silence).await;
    tokio::time::pause();
    let offer = fixture.check().await.unwrap();
    assert!(
        matches!(&offer.finding, GoneHostFinding::NoAnswer { reason } if reason == "timed out")
    );
    tokio::time::resume();

    // Each login pauses the clock at the greeting. Resume before
    // starting the next one so its shell can run in real time.
    fixture.answers(Answer::Hanging(Stall::Greeting));
    assert_eq!(fixture.check().await, None);
    tokio::time::resume();
    let (status, body) = fixture.forget(&offer.request()).await;
    tokio::time::resume();
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("This host answered, so nothing was forgotten"),
        "{body}"
    );
    assert!(fixture.row(fixture.container).await.is_some());

    fixture.claim(TEST_PLACE_IDENTITY).await;
    let offer = fixture.check().await.unwrap();
    tokio::time::resume();
    assert!(matches!(offer.finding, GoneHostFinding::Unconfirmed));
    fixture.assert_kept().await;
}

/// The offer and confirmation each need fresh evidence. A host that was silent
/// can answer either check without finishing, even with no login greeting.
/// Neither a deadline, SSH's sign-in wording nor a flood of stderr after the
/// command started may erase that answer. A shell that exits without running
/// the check can't run the usual cleanup either, so its refusal has to suggest
/// repairing it first.
#[farhelm_testtrace::test]
async fn an_interrupted_check_still_rules_out_forget_without_a_recorded_identity() {
    let fixture = Fixture::without_claim(Answer::SshFails("No route to host")).await;
    let shown = fixture.check().await.unwrap().request();
    for answer in [
        Answer::Hanging(Stall::Command {
            capture_first: true,
        }),
        Answer::Hanging(Stall::Command {
            capture_first: false,
        }),
        Answer::DroppedCommand,
        Answer::LoudCommand,
        Answer::SilentExit(true),
        Answer::SilentExit(false),
        Answer::SessionLimit,
        Answer::Greeting,
    ] {
        let paused = matches!(answer, Answer::Hanging(_));
        fixture.answers(answer);
        assert_eq!(fixture.check().await, None);
        if paused {
            tokio::time::resume();
        }
        let (status, body) = fixture.forget(&shown).await;
        if paused {
            tokio::time::resume();
        }
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(
            body.contains("remote shell") && !body.contains("private"),
            "{body}"
        );
        fixture.assert_resources_kept().await;
        assert!(
            fixture
                .harness
                .store
                .podman_place_identity(fixture.host)
                .await
                .unwrap()
                .is_none()
        );
    }
    // A later attempt starts with no evidence from the preceding command.
    fixture.answers(Answer::SshFails("Permission denied (publickey)."));
    assert!(matches!(
        fixture.check().await.unwrap().finding,
        GoneHostFinding::SignInRefused { .. }
    ));
    // With an identity on record a start marker cannot stand in for proof.
    fixture.claim(TEST_PLACE_IDENTITY).await;
    fixture.answers(Answer::DroppedCommand);
    assert!(matches!(
        fixture.check().await.unwrap().finding,
        GoneHostFinding::SignInRefused { .. }
    ));
    fixture.assert_kept().await;
}

/// A machine that never answers is the case all of this is for, so the check has to end by itself, early enough that
/// its result and not "took too long" reaches the app.
#[farhelm_testtrace::test]
async fn a_silent_machine_is_offered_within_the_limit() {
    let fixture = Fixture::new(Answer::Silence).await;
    tokio::time::pause();
    let started = tokio::time::Instant::now();
    let offer = fixture.check().await.expect("an offer");
    assert!(started.elapsed() <= CHECK_LIMIT, "{:?}", started.elapsed());
    assert!(
        matches!(&offer.finding, GoneHostFinding::NoAnswer { reason } if reason == "timed out"),
        "{offer:?}"
    );
}

/// Farhelm has nothing to compare such a host with. If it answers, its containers can still be deleted there, so there
/// is nothing to offer; if it does not, the user would be stuck with it for ever without an offer.
///
/// Specified: any answer gives no offer, silence gives one without suggesting a change of address, and a host that
/// answers by the time the user confirms is kept.
#[farhelm_testtrace::test]
async fn a_host_without_a_recorded_machine_is_offered_only_when_it_does_not_answer() {
    let fixture = Fixture::without_claim(Answer::Machine(TEST_PLACE_IDENTITY)).await;
    assert_eq!(fixture.check().await, None);
    fixture.answers(Answer::SshFails("connect: No route to host\n"));
    let offer = fixture.check().await.expect("an offer");
    assert!(!offer.can_verify_new_address);
    let shown = offer.request();

    fixture.answers(Answer::Machine(OTHER_ACCOUNT));
    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("as usual") && !body.contains("remote shell"),
        "{body}"
    );
    assert!(
        body.contains("This host answered, so nothing was forgotten"),
        "{body}"
    );
    assert!(fixture.row(fixture.container).await.is_some());

    fixture.answers(Answer::SshFails("connect: No route to host\n"));
    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(fixture.row(fixture.host).await.is_none());
}

/// Whatever Forget left behind would block the user again (a recipe that cannot be deleted, an import refused for a
/// container nobody can see) or outlive its host (an open port, a warning about a container that is not listed).
///
/// Specified: the host, its container, the claim, the recipe's record of that place, the emptied session group, the
/// container's failed-Delete record, both actors and the localhost tunnels of a session on each are gone. The other
/// host, its session and the same recipe's images there are untouched. A recipe whose images were only on the forgotten
/// host could not be deleted before and can be now. The machine and account can be claimed again.
#[farhelm_testtrace::test]
async fn a_confirmed_forget_leaves_nothing_of_the_host() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let (state, store) = (&fixture.harness.state, &fixture.harness.store);
    let key = SessionKey::new(fixture.host, "host-session");
    store
        .create_session_group("Parser".into(), vec![key.clone()])
        .await
        .unwrap();
    store
        .update_preferences(serde_json::from_value(json!({ "tunnel_consent": true })).unwrap())
        .await
        .unwrap();
    // The fixture only recorded the container. Finish its setup on paper and connect it, so that there is an actor and
    // a session to take down. Without the two paths a container is never dialed.
    let container = fixture.container;
    store
        .conn()
        .call("finishing the container's setup", move |conn| {
            conn.execute(
                "UPDATE hosts SET remote_farhelm = '/fixture/farhelm', remote_state_dir = '/fixture/state' WHERE id = ?1",
                [container],
            )?;
            Ok(())
        })
        .await
        .unwrap();
    fixture.harness.fleet.edit(container, |script| {
        script.identity = Some("identity-of-container-session".into());
        script.sessions = vec![session("container-session", 1)];
    });
    state.manager.sync_registry().await.unwrap();
    fixture.harness.await_refreshed(fixture.container).await;
    let inner = SessionKey::new(fixture.container, "container-session");
    for (session, url) in [
        (&key, "http://localhost:4173/"),
        (&inner, "http://localhost:4174/"),
    ] {
        crate::tunnels::open_url(state, session, url).await.unwrap();
        assert_eq!(state.tunnels.list(session).len(), 1);
    }
    for running in [fixture.host, fixture.container] {
        assert!(state.manager.state(running).is_some());
        assert_eq!(store.cached_sessions(running).await.unwrap().len(), 1);
    }
    state.manager.sealed_outcome(
        fixture.container,
        Some("the container host did not answer".into()),
    );
    assert!(state.manager.is_sealed(fixture.container));

    let host = fixture.host;
    crate::environment::recipes::tests_support::create(store, "only-there").await;
    store
        .update_tensorlake_recipe_state("only-there", move |_, state| {
            let images = &mut state.podman.entry(host).or_default().retired_images;
            images.push("image-only-there".into());
        })
        .await
        .unwrap()
        .expect("the recipe exists");
    let only_there = "/api/tensorlake/recipes/only-there";
    let (status, body) = send(&fixture.harness, "DELETE", only_there, None).await;
    assert!(
        !status.is_success(),
        "the premise: its images are out of reach: {body}"
    );
    let row = fixture.row(fixture.host).await.unwrap();

    let shown = fixture.check().await.expect("an offer").request();
    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    assert!(fixture.row(fixture.host).await.is_none());
    assert!(fixture.row(fixture.container).await.is_none());
    assert!(
        store
            .place_references(fixture.host)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store.podman_place_identity(fixture.host).await.unwrap(),
        None
    );
    assert!(!state.manager.is_sealed(fixture.container));
    for session in [&key, &inner] {
        assert!(state.tunnels.list(session).is_empty());
    }
    for gone in [fixture.host, fixture.container] {
        assert!(state.manager.state(gone).is_none(), "an actor still runs");
        assert!(store.cached_sessions(gone).await.unwrap().is_empty());
    }
    let groups: i64 = store
        .conn()
        .call("counting groups", |conn| {
            Ok(conn.query_row("SELECT COUNT(*) FROM session_groups", [], |row| row.get(0))?)
        })
        .await
        .unwrap();
    assert_eq!(groups, 0);

    let (_, recipe) = store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    assert_eq!(
        recipe.podman.keys().copied().collect::<Vec<_>>(),
        [fixture.other]
    );
    assert_eq!(store.cached_sessions(fixture.other).await.unwrap().len(), 1);
    let (status, body) = send(&fixture.harness, "DELETE", only_there, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let again = store
        .add_ssh_host(row.destination.as_deref().unwrap(), None, None)
        .await
        .unwrap();
    let again = fixture.row(again).await.unwrap();
    claim(store, &again, TEST_PLACE_IDENTITY).await;
}

/// The user agreed to lose exactly what the question listed on the machine it described, and minutes can pass before
/// they answer. Anything that changed since makes it a different question.
///
/// Specified: the confirmation is refused, with its own reason and without dropping anything, when the recorded machine
/// answers again, when what the request lists is not what is recorded, and when the host's address, or whether it is
/// reached over Tailscale, changed since.
#[farhelm_testtrace::test]
async fn a_confirmation_covers_only_what_the_question_showed() {
    let gone = Answer::SshFails("connect: No route to host\n");
    let fixture = Fixture::new(gone.clone()).await;
    let shown = fixture.check().await.expect("an offer").request();

    fixture.answers(Answer::Machine(TEST_PLACE_IDENTITY));
    fixture
        .assert_refused(&shown, "This host answered, so nothing was forgotten")
        .await;
    fixture.answers(gone);

    let mut fewer = shown.clone();
    fewer.recipes.clear();
    let asked = fixture.asked();
    fixture
        .assert_refused(&fewer, "has changed since this question was shown")
        .await;

    // Each request differs from the good one in the entry alone, and that only in how the host is reached.
    let row = fixture.row(fixture.host).await.unwrap();
    let store = &fixture.harness.store;
    let identity = store.podman_place_identity(fixture.host).await.unwrap();
    assert_eq!(
        shown.entry,
        entry_token(&row, identity.as_ref()),
        "the premise: nothing else differs"
    );
    let elsewhere = HostRow {
        destination: Some("elsewhere.example".into()),
        ..row.clone()
    };
    let over_tailscale = HostRow {
        tailscale: !row.tailscale,
        ..row
    };
    for shown_as in [elsewhere, over_tailscale] {
        let edited = ForgetHostRequest {
            entry: entry_token(&shown_as, identity.as_ref()),
            ..shown.clone()
        };
        fixture
            .assert_refused(&edited, "has changed since this question was shown")
            .await;
    }
    assert_eq!(
        fixture.asked(),
        asked,
        "a changed list is refused before the machine is asked"
    );
}

/// The last comparison is the one inside the transaction that deletes. Without it, a launch that registers its
/// container while the machine is being asked would lose that container unseen.
///
/// Specified: a container registered, or a machine recorded anew, between the machine's answer and the write refuses
/// the confirmation, and everything recorded stays, the new container included.
#[farhelm_testtrace::test]
async fn a_change_during_the_last_check_is_caught_by_the_write() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let shown = fixture.check().await.expect("an offer").request();

    let (store, host) = (fixture.harness.store.clone(), fixture.host);
    fixture.before_next_reply(async move {
        store
            .conn()
            .call("recording another account", move |conn| {
                conn.execute(
                    "UPDATE podman_place_claims SET uid = uid + 1 WHERE host_id = ?1",
                    [host],
                )?;
                Ok(())
            })
            .await
            .unwrap();
    });
    fixture
        .assert_refused(&shown, "has changed since this question was shown")
        .await;

    let shown = fixture.check().await.expect("an offer").request();
    let store = fixture.harness.store.clone();
    fixture.before_next_reply(async move {
        store
            .register_pending_session_container("farhelm-sess-new".into(), "dev".into(), host, None)
            .await
            .unwrap();
    });
    fixture
        .assert_refused(&shown, "has changed since this question was shown")
        .await;
    let references = fixture.harness.store.place_references(host).await.unwrap();
    assert_eq!(references.containers.len(), 2);
}

/// Work on the container or on a recipe there may be about to record something on the machine, or be the very cleanup
/// the user gave up on. Forget must not pull the records away under it, and must not wait for it either (R-09A25).
///
/// Specified: a busy host, a busy container and a running recipe job each refuse at once and name what is busy, before
/// the machine is asked. Nothing is dropped, and the same answer works once they are done.
#[farhelm_testtrace::test]
async fn work_in_progress_refuses_a_forget_at_once() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let shown = fixture.check().await.expect("an offer").request();
    let asked = fixture.asked();
    let state = &fixture.harness.state;

    let busy = state.manager.host_provision_lock(fixture.host).await;
    fixture
        .assert_refused(&shown, "busy with another operation")
        .await;
    drop(busy);
    let busy = state.manager.host_provision_lock(fixture.container).await;
    fixture
        .assert_refused(&shown, "parser work is busy with another operation")
        .await;
    drop(busy);

    let (finish, finished) = tokio::sync::oneshot::channel::<()>();
    let builds = state.recipe_builds();
    let mut job = builds
        .start_podman(
            "dev",
            fixture.host,
            false,
            builds.import_generation(),
            Arc::clone(state.manager.events()),
            |_, _| async {
                let _ = finished.await;
                anyhow::bail!("the scripted job builds nothing")
            },
        )
        .unwrap();
    fixture
        .assert_refused(&shown, "Work on recipe dev is still running")
        .await;
    assert_eq!(fixture.asked(), asked);
    finish.send(()).unwrap();
    while job.changed().await.is_ok() {}

    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// Half a Forget would be worse than none: a host without its containers' records can be removed as if they had been
/// cleaned up. Specified: with the database refusing the last delete, the reply is a failure and everything is as it
/// was, with the actors still running.
#[farhelm_testtrace::test]
async fn a_failed_write_drops_nothing() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let shown = fixture.check().await.expect("an offer").request();
    let host = fixture.host;
    fixture
        .harness
        .store
        .conn()
        .call("refusing the last delete", move |conn| {
            conn.execute_batch(&format!(
                "CREATE TRIGGER refuse_last_delete BEFORE DELETE ON hosts WHEN OLD.id = {host}
                 BEGIN SELECT RAISE(ABORT, 'scripted failure'); END;"
            ))?;
            Ok(())
        })
        .await
        .unwrap();
    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    fixture.assert_kept().await;
    assert!(fixture.harness.manager.state(host).is_some());
}

/// A machine that does not answer is the normal case here, and an SSH process can take its time to exit afterwards.
/// Neither may hold up work on another host (R-AHFM9).
///
/// Specified: on a Tailscale host, while the confirmation waits for the machine, and again while it waits for the old
/// SSH connection to close, pinning a session on another host completes.
#[farhelm_testtrace::test]
async fn a_slow_forget_holds_up_no_other_host() {
    let fixture = Fixture::without_claim(Answer::SshFails("connect: No route to host\n")).await;
    let (state, store) = (Arc::clone(&fixture.harness.state), &fixture.harness.store);
    let host = fixture.host;
    // Containers keep the setting from changing, so set it as a host added that way has it.
    store
        .conn()
        .call("using Tailscale", move |conn| {
            conn.execute("UPDATE hosts SET tailscale = 1 WHERE id = ?1", [host])?;
            Ok(())
        })
        .await
        .unwrap();
    fixture.claim(TEST_PLACE_IDENTITY).await;
    let shown = fixture.check().await.expect("an offer").request();

    let (asking, asked) = tokio::sync::oneshot::channel::<()>();
    let (reply, replied) = tokio::sync::oneshot::channel::<()>();
    fixture.before_next_reply(async move {
        asking.send(()).unwrap();
        replied.await.unwrap();
    });
    let (closing, close) = fixture.harness.fleet.hold_next_release(host);
    let pin_path = format!(
        "/api/sessions/{}/pin",
        fixture.harness.session_ref(fixture.other, "other-session")
    );
    let pin = |pinned: bool| {
        send(
            &fixture.harness,
            "PUT",
            &pin_path,
            Some(json!({ "pinned": pinned })),
        )
    };
    let elsewhere = async {
        asked.await.unwrap();
        let (status, body) = pin(true).await;
        assert!(status.is_success(), "{status} {body}");
        reply.send(()).unwrap();
        crate::rest_harness::within_reply_bound(closing)
            .await
            .unwrap();
        let (status, body) = pin(false).await;
        assert!(status.is_success(), "{status} {body}");
        close.send(()).unwrap();
    };
    let (forgotten, ()) = tokio::join!(fixture.forget(&shown), elsewhere);
    assert_eq!(forgotten.0, StatusCode::OK, "{}", forgotten.1);
    assert!(state.manager.state(host).is_none());
}

/// Hold the last write past the reply bound. The user still gets to see
/// the result, including the transaction's refusal if another container
/// appeared after the machine check. Neither result belongs in the bell.
#[farhelm_testtrace::test]
async fn a_slow_forget_publishes_progress_then_the_result() {
    for changed in [false, true] {
        let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
        let shown = fixture.check().await.unwrap().request();
        let asked = fixture.asked();
        let host = fixture.host;
        let harness = &fixture.harness;
        let gate = harness.manager.host_write_lock(host).await.unwrap();
        assert!(fixture.host_view().await.unwrap().removal_outcome.is_none());

        tokio::time::pause();
        let start = tokio::time::Instant::now();
        let (status, headers, body) = send_for_headers(
            harness,
            "POST",
            &format!("/api/hosts/{host}/forget?request=confirmed"),
            Some(json!(shown)),
        )
        .await;
        crate::rest_harness::assert_answered_at_reply_bound(start.elapsed(), "Forget");
        tokio::time::resume();
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT, "{body}");
        let (name, value) = HelmMarker::RemovalContinues.header();
        assert_eq!(headers.get(name).unwrap(), value);
        assert_eq!(body, "Forgetting this host is still in progress.");
        assert_eq!(fixture.asked(), asked + 1);
        assert!(harness.manager.host_provision_lock_in_use(host));
        let progress = fixture.host_view().await.unwrap().removal_outcome.unwrap();
        assert_eq!(progress.request, "confirmed");
        assert_eq!(
            progress.action,
            farhelm_proto::ui_channel::RemovalAction::Forget
        );
        assert_eq!(progress.reason, None);
        if changed {
            harness
                .store
                .register_pending_session_container(
                    "farhelm-sess-new".into(),
                    "dev".into(),
                    host,
                    None,
                )
                .await
                .unwrap();
        }
        drop(gate);
        let failure = fixture.wait_for_result().await;
        if changed {
            let reason = failure.unwrap();
            assert!(
                reason.contains("saved for this host changed")
                    && reason.contains("Nothing was forgotten")
                    && reason.contains("Choose Remove again")
                    && !reason.contains("Cancel"),
                "{reason}"
            );
            let failed = fixture.host_view().await.unwrap().removal_outcome.unwrap();
            assert_eq!(failed.request, progress.request);
            assert_eq!(failed.reason, Some(reason));
            fixture.assert_kept().await;
            assert_eq!(
                harness
                    .store
                    .place_references(host)
                    .await
                    .unwrap()
                    .containers
                    .len(),
                2
            );
        } else {
            assert_eq!(failure, None);
            assert!(fixture.row(host).await.is_none());
            assert!(fixture.row(fixture.container).await.is_none());
        }
        assert!(harness.store.notices().await.unwrap().notices.is_empty());
    }
}

/// A caller can disappear during the final check. The helm must still
/// finish what the user approved, including teardown of both entries.
#[farhelm_testtrace::test]
async fn a_forget_survives_the_callers_disconnect() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let shown = fixture.check().await.unwrap().request();
    let (asking, asked) = tokio::sync::oneshot::channel();
    let (release, released) = tokio::sync::oneshot::channel();
    fixture.before_next_reply(async move {
        asking.send(()).unwrap();
        released.await.unwrap();
    });
    tokio::select! {
        result = fixture.forget(&shown) => panic!("answered before the check: {result:?}"),
        result = tokio::time::timeout(CHECK_LIMIT, asked) => result.expect("machine check never started").unwrap(),
    }
    assert!(
        fixture
            .harness
            .manager
            .host_provision_lock_in_use(fixture.host)
    );
    release.send(()).unwrap();
    assert_eq!(fixture.wait_for_result().await, None);
    assert!(fixture.row(fixture.container).await.is_none());
    assert!(fixture.harness.manager.state(fixture.container).is_none());
}

/// Registration precedes even the nonblocking lock attempt. Hold the
/// worker there to prove that a late busy refusal can replace progress
/// without ever owning the provisioning lock.
#[farhelm_testtrace::test]
async fn a_late_refusal_before_the_provisioning_lock_reaches_the_row() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let shown = fixture.check().await.unwrap().request();
    let host = fixture.host;
    let state = Arc::clone(&fixture.harness.state);
    let _busy = state.manager.host_provision_lock(host).await;
    let (removal, failure) = crate::hosts::HostRemoval::new(
        Some("busy".into()),
        farhelm_proto::ui_channel::RemovalAction::Forget,
    );
    let (release, released) = tokio::sync::oneshot::channel();
    tokio::time::pause();
    let reply = crate::rest_harness::within_reply_bound(crate::hosts::bounded_removal(
        Arc::clone(&state),
        host,
        move |_| async move {
            assert!(
                state
                    .manager
                    .snapshots()
                    .into_iter()
                    .find(|row| row.id == host)
                    .unwrap()
                    .removal_outcome
                    .is_none()
            );
            released.await.unwrap();
            forget_reply(state, host, shown, failure).await
        },
        Some(removal),
    ))
    .await;
    tokio::time::resume();
    assert_eq!(reply.status(), StatusCode::GATEWAY_TIMEOUT);
    let progress = fixture.host_view().await.unwrap().removal_outcome.unwrap();
    assert_eq!(progress.request, "busy");
    assert_eq!(progress.reason, None);
    release.send(()).unwrap();
    let reason = fixture.wait_for_result().await.unwrap();
    assert!(reason.contains("busy with another operation"), "{reason}");
    fixture.assert_kept().await;
}

/// The current attempt changes on submission, even if the new request
/// never gets a lock. Deliver the old worker's failure after that refusal
/// and again after another continuing reply. Neither can be overwritten.
#[farhelm_testtrace::test]
async fn a_new_removal_supersedes_both_actions_even_when_busy() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let shown = fixture.check().await.unwrap().request();
    let host = fixture.host;
    let manager = &fixture.harness.manager;
    let _busy = manager.host_provision_lock(host).await;
    for (method, path, body) in [
        ("DELETE", format!("/api/hosts/{host}?request=remove"), None),
        (
            "POST",
            format!("/api/hosts/{host}/forget?request=forget"),
            Some(json!(shown)),
        ),
    ] {
        let first = manager
            .begin_removal(
                host,
                Some("first".into()),
                farhelm_proto::ui_channel::RemovalAction::Remove,
            )
            .unwrap();
        manager.publish_removal(host, &first, None);
        assert_eq!(
            fixture
                .host_view()
                .await
                .unwrap()
                .removal_outcome
                .unwrap()
                .request,
            "first"
        );
        let (status, headers, text) = send_for_headers(&fixture.harness, method, &path, body).await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert!(text.contains("busy with another operation"), "{text}");
        assert!(!headers.contains_key(HelmMarker::RemovalContinues.header().0));
        manager.publish_removal(host, &first, Some("too late".into()));
        assert!(fixture.host_view().await.unwrap().removal_outcome.is_none());
        let last = manager
            .begin_removal(
                host,
                Some("last".into()),
                farhelm_proto::ui_channel::RemovalAction::Remove,
            )
            .unwrap();
        manager.publish_removal(host, &last, None);
        manager.publish_removal(host, &first, Some("too late".into()));
        let progress = fixture.host_view().await.unwrap().removal_outcome.unwrap();
        assert_eq!(progress.request, "last");
        assert_eq!(progress.reason, None);
    }
}

/// A Podman check of the forgotten host may still be running. Its result must not come back as a container host that is
/// no longer there. Specified: with a check in flight, forgetting the host withdraws it: nothing is refreshing and no
/// result or machine claim is kept for that entry even after a successful reply arrives.
#[farhelm_testtrace::test]
async fn a_podman_check_in_flight_is_withdrawn_with_the_host() {
    let fixture = Fixture::new(Answer::SshFails("connect: No route to host\n")).await;
    let shown = fixture.check().await.expect("an offer").request();
    let row = fixture.row(fixture.host).await.unwrap();
    let places = Arc::clone(&fixture.harness.state.podman_places);
    let check = Arc::new(LateCheck {
        commands: successful_check(),
        reached: Notify::new(),
        release: Notify::new(),
        returned: AtomicBool::default(),
    });
    *fixture.machine.podman.lock().unwrap() = Some(Arc::clone(&check));
    let waiting = Arc::clone(&check);
    let route = fixture.harness.state.manager.ssh_route_lock(fixture.host);
    let (checking, checked) = (Arc::clone(&places), row.clone());
    let (store, host) = (fixture.harness.store.clone(), fixture.host);
    fixture.before_next_reply(async move {
        checking.refresh(store, host).await.unwrap();
        tokio::time::timeout(CHECK_LIMIT, waiting.reached.notified())
            .await
            .expect("the probe never reached the identity read");
        assert!(
            checking.view(&checked, &[]).unwrap().refreshing,
            "the premise: a check is in flight"
        );
    });
    let (status, body) = fixture.forget(&shown).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let view = places.view(&row, &[]).unwrap();
    assert!(!view.refreshing);
    assert_eq!(view.checked_at, None);

    // Refresh holds a route reader through its publication decision. The
    // refreshing flag alone stopped telling us about the task at withdrawal.
    assert!(route.try_write().is_err(), "the probe still owns the route");
    check.release.notify_one();
    let _finished = tokio::time::timeout(CHECK_LIMIT, route.write())
        .await
        .expect("the probe did not finish");
    assert!(check.returned.load(Ordering::Relaxed));
    let view = places.view(&row, &[]).unwrap();
    assert!(!view.refreshing);
    assert_eq!(view.checked_at, None);
    assert_eq!(
        fixture
            .harness
            .store
            .podman_place_identity(host)
            .await
            .unwrap(),
        None
    );
}

/// Remove can never apply to the helm's own machine (R-FMHRZ), so neither can this. Specified: both routes refuse the
/// local host and leave it listed.
#[farhelm_testtrace::test]
async fn the_local_host_is_never_offered_or_forgotten() {
    let harness = FleetBuilder::new()
        .await
        .local(HostScript::default())
        .await
        .start()
        .await;
    let local = crate::rest_harness::local_id(&harness.store).await;
    let shown = json!({ "entry": "", "containers": [], "recipes": [] });
    for (route, body) in [("forget-check", None), ("forget", Some(shown))] {
        let path = format!("/api/hosts/{local}/{route}");
        let (status, body) = send(&harness, "POST", &path, body).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
    }
    let rows = harness.store.list_hosts().await.unwrap();
    assert!(rows.iter().any(|row| row.id == local));
}
