//! Drive automatic Update through the production listener, setup SSH relay and reply routes.
//! Only the transport peers and remote provisioning actions are scripted.

use super::super::setup_sign_in::{Pending, SetupSettlement, SignInIntent};
use super::*;
use crate::askpass::Questions;
use crate::transport::{HostTransport, TransportConnection};
use farhelm_proto::ui_channel::{
    PendingSshSignIn, SshConnectionPurpose, SshQuestion, SshSignInOutcome,
};
use std::future::Future;
use std::os::unix::fs::PermissionsExt as _;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};

const AUTH_DESTINATION: &str = "auth-update.example";
const BATCH_DESTINATION: &str = "batch-update.example";

/// Change only the Sessions preflight, so a host can lose sign-in and then reach the same old supervisor on Retry.
struct SessionsGate {
    fleet: Arc<crate::rest_harness::ScriptedFleet>,
    host: HostId,
    ready: AtomicBool,
}

impl HostTransport for SessionsGate {
    fn sign_in<'a>(
        &'a self,
        row: &'a HostRow,
        _deadline: Duration,
        _startup: bool,
        _question: &'a mut (dyn FnMut(bool) + Send),
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<()>> + Send + 'a>> {
        Box::pin(std::future::ready(
            if row.id == self.host && !self.ready.load(Ordering::Relaxed) {
                Err(crate::ssh_sign_in::SignInNeeded.into())
            } else {
                Ok(())
            },
        ))
    }

    fn connect<'a>(
        &'a self,
        row: &'a HostRow,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<TransportConnection>> + Send + 'a>> {
        self.fleet.connect(row)
    }
}

struct Fixture {
    harness: Harness,
    service: Arc<ProvisioningService>,
    backend: Arc<FakeBackend>,
    payloads: Arc<HeldPayloads>,
    questions: Arc<Questions>,
    sessions: Arc<SessionsGate>,
    host: HostId,
    batch_host: Option<HostId>,
    root: tempfile::TempDir,
}

impl Fixture {
    /// Both hosts need an update. Only the first needs the setup master to authenticate.
    /// Keep automatic updates off until the test subscribes and asserts the starting state.
    async fn new(skewed: bool, with_batch_host: bool) -> Self {
        let old = || HostScript {
            build: "1.0.0".into(),
            identity: None,
            ..Default::default()
        };
        let root = super::super::ssh_stand_in::control_root();
        let farhelm = root.path().join("farhelm");
        let state = root.path().join("state");
        let (builder, host) = FleetBuilder::new()
            .await
            .ssh_at(
                AUTH_DESTINATION,
                farhelm.to_str(),
                state.to_str(),
                HostScript {
                    protocol: farhelm_proto::PROTOCOL_VERSION - u32::from(skewed),
                    ..old()
                },
            )
            .await;
        let (builder, batch_host) = if with_batch_host {
            let (builder, batch_host) = builder
                .ssh_at(BATCH_DESTINATION, farhelm.to_str(), state.to_str(), old())
                .await;
            (builder, Some(batch_host))
        } else {
            (builder, None)
        };
        if skewed {
            // It never lets this helm in, and without a record of an earlier connection the scan
            // would skip it before anything these tests are about (R-39HEM).
            record_manager(builder.store(), host, KnownManager::ThisFarhelm).await;
        }
        let mut harness = builder.start().await;
        harness.state._automatic_updates.stop();
        harness.manager.shutdown();
        let sessions = Arc::new(SessionsGate {
            fleet: Arc::clone(&harness.fleet),
            host,
            ready: AtomicBool::new(true),
        });
        harness.manager = ConnectionManager::start(
            harness.store.clone(),
            sessions.clone(),
            crate::manager::Cadence::default(),
        )
        .await
        .unwrap();
        harness
            .await_state(host, |state| {
                if skewed {
                    matches!(state, HostState::VersionSkew { .. })
                } else {
                    state.is_connected()
                }
            })
            .await;
        if let Some(batch_host) = batch_host {
            harness
                .await_state(batch_host, HostState::is_connected)
                .await;
        }
        harness
            .store
            .update_preferences(crate::store::PreferencePatch {
                auto_update_remote_hosts: Some(Some(false)),
                ..Default::default()
            })
            .await
            .unwrap();

        let program = root.path().join("ssh");
        // The files belong to this one test. Each askpass client leaves a launch receipt even if cancelled.
        std::fs::write(
            &program,
            r#"#!/usr/bin/env python3
import os
from pathlib import Path
import socket
import struct
import sys

root = Path(__file__).parent
master = root / "setup-master"
assert any(arg.startswith('ControlPath="') and arg.endswith('/p%C"') for arg in sys.argv)
if "-O" in sys.argv:
    sys.exit(0 if "batch-update.example" in sys.argv or master.is_file() else 255)
if "-G" in sys.argv:
    print(f"controlpath {master}")
    sys.exit(0)
assert "auth-update.example" in sys.argv
assert "BatchMode=no" in sys.argv and sys.argv[-1] == "true"
with (root / "launches").open("a") as launches:
    launches.write(f"{os.getpid()}\n")
if (root / "offline").exists():
    print("fixture-network\x1b unreachable", file=sys.stderr)
    sys.exit(255)
if (root / "unprompted").exists():
    # Stand in for a key becoming usable after the scan found no master.
    # The test releases the lock once the other update is running.
    import fcntl
    with (root / "unprompted").open() as gate:
        fcntl.flock(gate, fcntl.LOCK_SH)
    master.touch()
    sys.exit(0)
notice = (root / "notice").exists()
prompt = b"Touch the key" if notice else b"Verification code:"
with socket.socket(socket.AF_UNIX) as connection:
    connection.connect(os.environ["FARHELM_SSH_ASKPASS_SOCKET"])
    connection.sendall(struct.pack("!BH", int(notice), len(prompt)) + prompt)
    with connection.makefile("rb") as response:
        size = struct.unpack("!H", response.read(2))[0]
        answer = response.read(size)
        if answer != b"fixture-code":
            print("fixture-rejection\x1b " + answer.decode() + "x" * 200, file=sys.stderr)
            sys.exit(255)
master.touch()
"#,
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let backend = FakeBackend::absent(root.path().to_path_buf());
        *backend.probe.lock().unwrap() = None;
        *backend.repeat_probe.lock().unwrap() = Some(RepeatProbe {
            identity: None,
            dial_farhelm: farhelm,
            dial_state_dir: Some(state),
        });
        let (mut service, payloads) =
            service_with_held_payloads(&harness, Arc::clone(&backend), root.path());
        *service.helm_build_override.lock().unwrap() = Some("2.0.0".into());
        let questions = Arc::new(Questions::default());
        questions.publish_to(Arc::clone(harness.manager.events()));
        let relay = Arc::new(crate::ssh_sign_in::SignIn::new(
            root.path().into(),
            "/bin/true".into(),
            Arc::clone(&questions),
        ));
        Arc::get_mut(&mut service).unwrap().setup_sign_in = Some(Arc::new(
            super::super::setup_sign_in::SetupSignIn::new(relay, program),
        ));
        let mut state = AppState::with_provisioning(
            Arc::clone(&harness.manager),
            harness.store.clone(),
            Arc::clone(&service),
        );
        state.ssh_questions = Arc::clone(&questions);
        harness.state = Arc::new(state);
        Self {
            harness,
            service,
            backend,
            payloads,
            questions,
            sessions,
            host,
            batch_host,
            root,
        }
    }

    /// Use the same preference commit and fleet wake a desktop switch sends.
    async fn enabled(&self, enabled: bool) {
        let response = crate::preferences::put_preferences(
            State(Arc::clone(&self.harness.state)),
            axum::Json(
                serde_json::from_value(serde_json::json!({"auto_update_remote_hosts": enabled}))
                    .unwrap(),
            ),
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    /// Wait for an actual question lease on the setup connection. A pending result alone proves no child asked.
    async fn question(&self) -> SshQuestion {
        let mut feed = self.harness.manager.events().subscribe();
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Some(question) = self.questions.list().into_iter().find(|question| {
                    question.target.host() == Some(self.host)
                        && question.purpose == SshConnectionPurpose::Setup
                }) {
                    return question;
                }
                feed.changed().await.unwrap();
            }
        })
        .await
        .expect("the setup SSH client should be asking")
    }

    /// Answer or cancel only a question whose SSH child still holds its lease.
    async fn reply(&self, question: &SshQuestion, answer: serde_json::Value) {
        assert!(
            self.questions
                .list()
                .iter()
                .any(|entry| entry.id == question.id)
        );
        let (status, body) = send(
            &self.harness.router(),
            axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/ssh-questions/{}", question.id))
                .header("host", "127.0.0.1:7433")
                .header("content-type", "application/json")
                .body(Body::from(answer.to_string()))
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    /// Wait until the task publishes the exact attempt's terminal result, after releasing the question.
    async fn completion(&self, attempt: &str) -> SshSignInOutcome {
        let mut feed = self.harness.manager.events().subscribe();
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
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
                let completions: Vec<farhelm_proto::ui_channel::SshSignInCompletion> =
                    serde_json::from_value(body["completions"].clone()).unwrap();
                if let Some(entry) = completions
                    .into_iter()
                    .find(|entry| entry.attempt == attempt)
                {
                    return entry.outcome;
                }
                feed.changed().await.unwrap();
            }
        })
        .await
        .expect("the setup check must settle")
    }

    /// Count actual interactive children. Repeated control-socket checks do not create receipts.
    fn launches(&self) -> usize {
        std::fs::read_to_string(self.root.path().join("launches"))
            .unwrap_or_default()
            .lines()
            .count()
    }

    /// Separate planning from reply activation to put a second caller or policy commit between them.
    async fn prepare(&self) -> Pending {
        self.service
            .plan_update_for_ui(self.host)
            .await
            .unwrap_err()
            .downcast::<Pending>()
            .unwrap()
    }

    /// Only a pending reply that won the host reply deadline can start or join an interactive check.
    async fn activate(&self, pending: Pending) -> PendingSshSignIn {
        let reply = activate_pending_sign_in(&self.service, provisioning_error(pending.into()));
        assert_eq!(reply.status(), StatusCode::ACCEPTED);
        let body = to_bytes(reply.into_body(), 4096).await.unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    /// Tests that race manual planning with automatic activation hold the
    /// same progress lock as the listener when they attach its interest.
    async fn activate_automatic(
        &self,
        pending: Pending,
    ) -> super::super::setup_sign_in::AutomaticSignIn {
        let memory = self.service.memory.lock().await;
        let incarnation = self.harness.manager.status(self.host).unwrap().incarnation;
        self.service
            .setup_sign_in
            .as_ref()
            .unwrap()
            .start_automatic(pending, &self.service, incarnation, &memory)
    }

    /// Exercise the same POST used by manual planning, confirmation and mode edits.
    async fn host_post(
        &self,
        action: &str,
        payload: Option<serde_json::Value>,
    ) -> (StatusCode, String) {
        let request = axum::http::Request::builder()
            .method("POST")
            .uri(format!("/api/hosts/{}/{action}", self.host))
            .header("host", "127.0.0.1:7433");
        let request = if let Some(payload) = payload {
            request
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
        } else {
            request.body(Body::empty())
        };
        send(&self.harness.router(), request.unwrap()).await
    }

    /// The pending reply and warning row must name the already-open question, whose SSH child stays alive.
    async fn join_question(&self, action: &str, question: &SshQuestion) {
        let (status, body) = self.host_post(action, None).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let pending: PendingSshSignIn = serde_json::from_str(&body).unwrap();
        assert_eq!(pending.attempt, question.attempt);
        assert_eq!(self.question().await.id, question.id);
        assert_eq!(self.launches(), 1);
    }

    /// Wait for a scan that began after this call's first wake. One scan could already be
    /// in flight and report its completion without having seen that wake.
    async fn scan_after_wake(&self) {
        let mut scans = self.harness.state._automatic_updates.completed_scans();
        let expected = *scans.borrow_and_update() + 1;
        self.harness.manager.events().bump();
        wait_for_automatic_scan(&mut scans, expected).await;
        self.harness.manager.events().bump();
        wait_for_automatic_scan(&mut scans, expected + 1).await;
    }

    /// A successful fake installation must start reporting the new build on its own reconnect.
    fn update_build_on_restart(&self, host: HostId) {
        let fleet = Arc::clone(&self.harness.fleet);
        *self.backend.on_operation.lock().unwrap() = Some((
            "restart-supervisor",
            Box::new(move || fleet.edit(host, |script| script.build = "2.0.0".into())),
        ));
    }
}

/// Opening the SSH question must release the fleet scan. Answering it wakes the real listener without manual replay.
#[farhelm_testtrace::test]
async fn waiting_for_setup_sign_in_does_not_stall_other_hosts_and_ready_runs_update() {
    let fixture = Fixture::new(false, true).await;
    let batch = fixture.batch_host.unwrap();
    fixture.update_build_on_restart(batch);
    fixture.enabled(true).await;
    let question = fixture.question().await;
    assert!(!question.startup);
    assert_eq!(
        wait_finished(&fixture.service, batch).await.status,
        RunStatus::Completed
    );
    assert_eq!(
        fixture.service.view(fixture.host).await.unwrap().run_id,
        None
    );
    assert!(
        fixture
            .questions
            .list()
            .iter()
            .any(|entry| entry.id == question.id)
    );

    fixture.update_build_on_restart(fixture.host);
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    assert_eq!(
        wait_finished(&fixture.service, fixture.host).await.status,
        RunStatus::Completed
    );
    assert_eq!(
        fixture.launches(),
        1,
        "resumed batch planning shares the authenticated master"
    );
}

/// A full automatic budget must leave room for four interactive checks, and vice versa. In each direction the
/// fifth waits until a probe in its own class finishes, even if that probe fails. Dropping the remaining callers
/// must leave their places taken as long as the helm still owns their probes.
#[farhelm_testtrace::test]
async fn planning_limits_queue_only_the_fifth_check_of_the_same_kind() {
    for automatic in [false, true] {
        let harness = harness().await;
        let root = tempfile::tempdir().unwrap();
        let backend = FakeBackend::failing_probe(root.path().into(), "first probe failed");
        let service = service(&harness, backend.clone(), root.path());
        let (slots, other) = if automatic {
            (&service.automatic_plan_slots, &service.plan_slots)
        } else {
            (&service.plan_slots, &service.automatic_plan_slots)
        };
        let _full = other.try_acquire_many(4).unwrap();
        assert_eq!(other.available_permits(), 0);
        assert_eq!(slots.available_permits(), 4);
        let mut callers = Vec::new();
        for index in 0..4 {
            let destination = format!("probe-{index}.example");
            let host = harness
                .store
                .add_ssh_host(&destination, None, None)
                .await
                .unwrap();
            backend.block_probe.store(true, Ordering::SeqCst);
            let planner = service.clone();
            callers.push(tokio::spawn(async move {
                if automatic {
                    planner
                        .plan_update_for_budget_test(host, true)
                        .await
                        .map(drop)
                } else {
                    match index {
                        0 | 3 => planner.plan_update(host).await.map(drop),
                        1 => planner.probe(known_ssh_probe(&destination)).await.map(drop),
                        _ => planner.plan_uninstall(host).await.map(drop),
                    }
                }
            }));
            // Arm the one-shot gate again only once this request has taken it. That also fixes the order of
            // the waiters on release, so the planted failure goes to the first Update in either case.
            if tokio::time::timeout(Duration::from_secs(5), backend.entered.notified())
                .await
                .is_err()
            {
                panic!(
                    "probe {index}, automatic={automatic} did not start, free slots {} and {}, caller finished {}",
                    slots.available_permits(),
                    other.available_permits(),
                    callers[index].is_finished(),
                );
            }
            assert_eq!(slots.available_permits(), 3 - index);
        }

        // Poll at the first acquire. A pending join handle would tell us only that the spawned task hasn't
        // returned yet. Tokio hands the permit directly to the queued waiter before the test polls it again.
        let next = harness
            .store
            .add_ssh_host("next.example", None, None)
            .await
            .unwrap();
        // A cooperative yield before the acquire would look pending too. Disable that yield for one poll.
        let fifth = service.plan_update_owned_for_budget_test(next, automatic);
        tokio::pin!(fifth);
        assert!(futures_util::poll!(tokio::task::unconstrained(&mut fifth)).is_pending());
        backend.release.notify_one();
        let error = tokio::time::timeout(Duration::from_secs(5), callers.remove(0))
            .await
            .expect("the released Update should report the probe failure")
            .unwrap()
            .unwrap_err();
        assert!(error.is::<BackendFailure>(), "{error:#}");
        assert_eq!(slots.available_permits(), 0, "the fifth Update was queued");
        assert_eq!(backend.probes.load(Ordering::SeqCst), 4);
        tokio::time::timeout(Duration::from_secs(5), fifth)
            .await
            .expect("the fifth Update should need no slot from the other budget")
            .unwrap();
        assert_eq!(backend.probes.load(Ordering::SeqCst), 5);
        assert_eq!(slots.available_permits(), 1);

        // Wait for the caller tasks to be gone before counting. An abort request by itself could leave
        // a caller holding a place long enough to make a broken ownership handoff look right.
        for caller in callers {
            caller.abort();
            assert!(caller.await.unwrap_err().is_cancelled());
        }
        assert_eq!(
            slots.available_permits(),
            1,
            "three probes still need cleanup"
        );
        backend.release.notify_waiters();
        let _all = tokio::time::timeout(Duration::from_secs(5), slots.acquire_many(4))
            .await
            .expect("each detached probe must return its permit on exit")
            .unwrap();
    }
}

/// While interactive planning is full, a scan and a successful Setup answer must still plan in parallel.
/// Waiting on the held scan could let the authenticated master lapse before an update used it.
#[farhelm_testtrace::test]
async fn ready_setup_sign_in_resumes_while_another_hosts_probe_is_held() {
    let fixture = Fixture::new(false, true).await;
    let _interactive = fixture.service.plan_slots.try_acquire_many(4).unwrap();
    let batch = fixture.batch_host.unwrap();
    let gate = Arc::new(TestBoundaryGate {
        reached: tokio::sync::Notify::new(),
        release: tokio::sync::Notify::new(),
    });
    *fixture.service.automatic_admission_gate.lock().unwrap() = Some((Arc::clone(&gate), None));
    fixture.backend.block_probe.store(true, Ordering::Relaxed);
    fixture.update_build_on_restart(fixture.host);
    fixture.enabled(true).await;
    let question = fixture.question().await;
    tokio::time::timeout(Duration::from_secs(5), fixture.backend.entered.notified())
        .await
        .expect("the other host has reached its held batch probe");
    assert_eq!(
        fixture.service.automatic_plan_slots.available_permits(),
        3,
        "only the held batch probe should take a place while SSH waits for an answer"
    );
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    tokio::time::timeout(Duration::from_secs(5), gate.reached.notified())
        .await
        .expect("the signed-in host finishes batch planning without releasing the other probe");
    assert_eq!(fixture.service.view(batch).await.unwrap().run_id, None);
    gate.release.notify_one();
    assert_eq!(
        wait_finished(&fixture.service, fixture.host).await.status,
        RunStatus::Completed
    );
    fixture.update_build_on_restart(batch);
    fixture.backend.release.notify_one();
    assert_eq!(
        wait_finished(&fixture.service, batch).await.status,
        RunStatus::Completed
    );
    assert_eq!(fixture.launches(), 1);
}

/// An update whose SSH sign-in the user answers while another host's automatic update holds the automatic slot starts
/// at once, beside that update, and takes none of the shared interactive run slots (R-R4XDT's exception, R-WWEPC,
/// R-5PK8W).
///
/// Why it matters: automatic updates otherwise run one host at a time, and an answered sign-in stays usable for only
/// about a minute. Waiting for a slow host's update to finish would let it lapse and ask the user the same question
/// again, so the plan's 2026-12-13 decision, made on the maintainer's behalf, starts it right away, on condition that
/// setups, manual Updates, uninstalls and new environment launches are no more delayed for it. The test holds every
/// shared slot itself, so an answered update that queued for one, or for the automatic slot, never finishes.
#[farhelm_testtrace::test]
async fn an_answered_sign_in_updates_beside_a_running_automatic_update_without_a_shared_slot() {
    sign_in_beside_running_update(true).await;
}

/// A successful SSH check can finish without askpass. Its connection expires just as fast, so it must get
/// the same chance to run alongside a slow update as one where the user answered a question.
#[farhelm_testtrace::test]
async fn an_unprompted_sign_in_updates_beside_a_running_automatic_update() {
    sign_in_beside_running_update(false).await;
}

/// Gate either kind of SSH success until the scan has admitted the second host and all interactive slots
/// are taken. That makes a mistaken wait for either kind of run slot observable.
async fn sign_in_beside_running_update(prompt: bool) {
    let fixture = Fixture::new(false, true).await;
    let batch = fixture.batch_host.unwrap();
    // File locking on our Unix targets uses flock, just as the stand-in does. The child can start on either
    // side of the release and still has to wait until the other update holds the automatic run slot.
    let unprompted = (!prompt).then(|| {
        let gate = std::fs::File::create(fixture.root.path().join("unprompted")).unwrap();
        gate.try_lock().unwrap();
        gate
    });
    // The scan starts the signed-out host's check first (hosts go in id order), then admits the other host, whose
    // update is the first run to reach its first action and parks there holding the automatic slot.
    fixture.backend.block_first.store(true, Ordering::SeqCst);
    fixture.enabled(true).await;
    let question = if prompt {
        Some(fixture.question().await)
    } else {
        None
    };
    tokio::time::timeout(Duration::from_secs(5), fixture.backend.entered.notified())
        .await
        .expect("premise: the other host's automatic update reached its first action");
    assert_eq!(
        fixture.service.view(batch).await.unwrap().status,
        RunStatus::Running,
        "premise: the other host's automatic update is running"
    );
    assert_eq!(
        fixture.service.automatic_run_slots.available_permits(),
        0,
        "premise: the stuck update holds the automatic slot"
    );
    let shared = Arc::clone(&fixture.service.run_slots)
        .try_acquire_many_owned(u32::try_from(MAX_CONCURRENT_RUNS).unwrap())
        .expect("premise: no run holds a shared interactive slot");

    fixture.update_build_on_restart(fixture.host);
    if let Some(question) = question {
        fixture
            .reply(
                &question,
                serde_json::json!({"action":"send","answer":"fixture-code"}),
            )
            .await;
        assert_eq!(
            fixture.completion(&question.attempt).await,
            SshSignInOutcome::Ready
        );
    } else {
        drop(unprompted);
    }
    // Declined, queued for a shared slot and queued for the automatic slot
    // all look like "never finished", so a timeout reports what separates
    // them: no run at all, or a run stuck before its first operation.
    let Some(finished) = try_wait_finished(&fixture.service, fixture.host).await else {
        panic!(
            "the answered host's update did not finish beside the stuck one; answered host {:?}, \
             other host still {:?}, automatic slots free {}",
            fixture.service.view(fixture.host).await,
            fixture.service.view(batch).await.map(|view| view.status),
            fixture.service.automatic_run_slots.available_permits(),
        );
    };
    assert_eq!(
        finished.status,
        RunStatus::Completed,
        "the answered host's update ran beside the stuck one: {:?}",
        finished.message
    );
    assert_eq!(
        fixture.service.view(batch).await.unwrap().status,
        RunStatus::Running,
        "the answered update did not wait for the first one to finish"
    );
    assert_eq!(
        fixture.launches(),
        1,
        "the update used the answered sign-in rather than asking again"
    );

    drop(shared);
    fixture.update_build_on_restart(batch);
    fixture.backend.release.notify_one();
    assert_eq!(
        wait_finished(&fixture.service, batch).await.status,
        RunStatus::Completed
    );
}

/// An update whose SSH sign-in the user answers while the automatic slot is free takes that slot, the way the scan's
/// own updates do (R-5PK8W).
///
/// Why it matters: running beside the slot's holder is only the exception for a slot that is already taken. An
/// answered update that ran without the slot even when it was free would leave the scan free to start another host's
/// update alongside it, so automatic updates would overlap outside the exception. Nothing else would notice: every
/// other answered-sign-in test asserts only that the update finishes.
#[farhelm_testtrace::test]
async fn an_answered_sign_in_takes_a_free_automatic_slot() {
    let fixture = Fixture::new(false, true).await;
    let batch = fixture.batch_host.unwrap();
    fixture.update_build_on_restart(batch);
    fixture.enabled(true).await;
    let question = fixture.question().await;
    assert_eq!(
        wait_finished(&fixture.service, batch).await.status,
        RunStatus::Completed
    );
    // The run's task gives the slot back just after publishing its end.
    tokio::time::timeout(Duration::from_secs(5), async {
        while fixture.service.automatic_run_slots.available_permits() == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("premise: the other host's ended update gave the automatic slot back");

    // Park the answered host's update at its first action, so the slot's
    // count is read while that update is still running.
    fixture.backend.block_first.store(true, Ordering::SeqCst);
    fixture.update_build_on_restart(fixture.host);
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    tokio::time::timeout(Duration::from_secs(5), fixture.backend.entered.notified())
        .await
        .expect("the answered host's update reached its first action");
    assert_eq!(
        fixture.service.view(fixture.host).await.unwrap().status,
        RunStatus::Running,
        "premise: the answered host's update is the run parked at its first action"
    );
    assert_eq!(
        fixture.service.automatic_run_slots.available_permits(),
        0,
        "the answered update holds the free automatic slot"
    );

    fixture.backend.release.notify_one();
    assert_eq!(
        wait_finished(&fixture.service, fixture.host).await.status,
        RunStatus::Completed
    );
    assert_eq!(fixture.launches(), 1);
}

/// A prepared update can outlive the host's eligibility while the connection token stays the same.
/// Admission must check the latest host state before it claims a run.
#[farhelm_testtrace::test]
async fn automatic_admission_declines_when_skew_gives_way_to_sign_in_needed() {
    let fixture = Fixture::new(true, false).await;
    let listener = &fixture.harness.state._automatic_updates;
    let mut scans = listener.completed_scans();
    listener.stop();
    wait_for_automatic_listener_end(&mut scans).await;
    fixture.enabled(true).await;

    let before = fixture.harness.manager.status(fixture.host).unwrap();
    assert!(
        matches!(
            before.state,
            HostState::VersionSkew {
                known_manager: Some(KnownManager::ThisFarhelm),
                identity_unexpected: false,
                ..
            }
        ),
        "premise: only the later change of state makes the host ineligible: {:?}",
        before.state
    );
    let plan = fixture.service.plan_update(fixture.host).await.unwrap();
    fixture.sessions.ready.store(false, Ordering::Relaxed);
    assert!(
        fixture
            .harness
            .manager
            .retry_now(fixture.host)
            .await
            .unwrap()
    );
    fixture
        .harness
        .await_state(fixture.host, |state| {
            matches!(state, HostState::SignInNeeded)
        })
        .await;
    assert_eq!(
        fixture
            .harness
            .manager
            .status(fixture.host)
            .unwrap()
            .incarnation,
        before.incarnation,
        "the earlier connection-token check alone would still allow this plan"
    );

    let accepted = fixture
        .service
        .start_automatic_update(
            fixture.host,
            before.entry_uuid,
            before.incarnation,
            ProvisionRequest {
                probe_id: plan.probe_id,
            },
            AutomaticAdmission::Scan,
        )
        .await
        .unwrap();
    assert!(accepted.is_none());
    assert!(
        fixture
            .service
            .view(fixture.host)
            .await
            .unwrap()
            .run_id
            .is_none()
    );
    assert!(fixture.backend.operations.lock().unwrap().is_empty());
}

/// An automatic refusal must not disturb the sessions connection. In particular
/// the continuation after SSH sign-in plans without another interactive check,
/// just like a manual caller that has already signed in.
#[farhelm_testtrace::test]
async fn automatic_planning_never_refreshes_on_refusal() {
    let events = crate::test_capture::current();
    let refused = || {
        crate::test_capture::matching(&events, "automatic remote-host update refused before start")
    };
    for ask in [false, true] {
        let fixture = Fixture::new(false, false).await;
        if !ask {
            std::fs::write(fixture.root.path().join("setup-master"), "").unwrap();
        }
        report_supervisor_owner(&fixture.backend, fixture.root.path(), None);
        let before = fixture.harness.manager.nudge_revision(fixture.host);
        let previous = refused().len();
        let mut scans = fixture.harness.state._automatic_updates.completed_scans();
        fixture.enabled(true).await;
        if ask {
            let question = fixture.question().await;
            fixture
                .reply(
                    &question,
                    serde_json::json!({"action":"send","answer":"fixture-code"}),
                )
                .await;
        }
        // The continuation can finish between scans. The logged refusal
        // identifies the scan that saw the result, even if wakes coalesce.
        tokio::time::timeout(Duration::from_secs(5), async {
            while refused().len() == previous {
                scans.changed().await.unwrap();
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "no refusal, ask={ask}, launches={}, probe unused={}",
                fixture.launches(),
                probe_unused(&fixture.backend)
            )
        });
        assert!(!probe_unused(&fixture.backend));
        assert_eq!(fixture.launches(), usize::from(ask));
        assert_eq!(fixture.harness.manager.nudge_revision(fixture.host), before);
    }
}

/// A network refusal before askpass can be diagnosed from the automatic
/// update log. Hiding later echoes must preserve this safe evidence.
#[farhelm_testtrace::test]
async fn automatic_setup_logs_escaped_stderr_before_any_question() {
    let events = crate::test_capture::current();
    let fixture = Fixture::new(true, false).await;
    std::fs::write(fixture.root.path().join("offline"), "").unwrap();
    let mut scans = fixture.harness.state._automatic_updates.completed_scans();
    fixture.enabled(true).await;
    // SSH may finish between scans. Wait for the scan that consumed
    // the failure, independently of how many wakes were coalesced.
    let warning = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            scans.changed().await.unwrap();
            if let Some(event) = crate::test_capture::matching(
                &events,
                "automatic remote-host update stopped at SSH sign-in",
            )
            .pop()
            {
                return event;
            }
        }
    })
    .await
    .expect("the listener must observe the setup refusal");
    assert_eq!(fixture.launches(), 1);
    let reason = warning.field("reason").unwrap();
    assert!(reason.contains("SSH could not connect or log in"));
    assert!(reason.contains("fixture-network"));
    assert!(!reason.contains('\x1b'));
}

/// With nobody waiting on a planning reply, Hosts needs the error in
/// its Update row. An earlier result may give way, but a result that
/// arrived while the question was open must survive even after it ended.
#[farhelm_testtrace::test]
async fn automatic_sign_in_failure_only_replaces_the_progress_it_started_with() {
    for newer in [false, true] {
        let fixture = Fixture::new(true, false).await;
        let retained = |id: &str| ProvisioningView {
            run_id: Some(id.to_owned()),
            operation: Some(ProvisioningOperation::Update),
            message: None,
            ..ProvisioningView::idle(fixture.host)
        };
        fixture
            .service
            .insert_run_for_test(retained("earlier"))
            .await;
        fixture.enabled(true).await;
        let question = fixture.question().await;
        assert_eq!(
            fixture.service.view(fixture.host).await.unwrap(),
            retained("earlier")
        );
        if newer {
            fixture.service.insert_run_for_test(retained("later")).await;
        }
        fixture
            .reply(
                &question,
                serde_json::json!({"action":"send","answer":"refused-code"}),
            )
            .await;
        let SshSignInOutcome::Failed { reason } = fixture.completion(&question.attempt).await
        else {
            panic!("the fixture rejected the answer");
        };
        assert!(reason.contains("refused-code"));
        assert!(reason.contains("Exit status: 255"));
        let progress = fixture
            .service
            .runs()
            .await
            .runs
            .into_iter()
            .find(|view| view.host_id == fixture.host)
            .unwrap();
        if newer {
            assert_eq!(progress, retained("later"));
        } else {
            assert_eq!(progress.run_id.as_ref(), Some(&question.attempt));
            assert_eq!(progress.operation, Some(ProvisioningOperation::Update));
            assert_eq!(progress.status, RunStatus::Failed);
            assert_eq!(progress.message.as_ref(), Some(&reason));
            assert!(!format!("{progress:#?}").contains("refused-code"));
            assert!(progress.steps.is_empty());
        }
        assert!(
            !fixture
                .service
                .memory
                .lock()
                .await
                .busy
                .contains(&fixture.host)
        );
        assert!(fixture.backend.operations.lock().unwrap().is_empty());
    }
}

/// An automatic check and manual Update share one answer. Only the GUI
/// may see the peer's echo, even though the listener logs this failure.
#[farhelm_testtrace::test]
async fn failed_setup_echo_reaches_the_completion_but_never_the_update_log() {
    let events = crate::test_capture::current();
    let fixture = Fixture::new(true, false).await;
    fixture.enabled(true).await;
    let question = fixture.question().await;
    fixture.join_question("update", &question).await;
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"refused-code"}),
        )
        .await;
    let outcome = fixture.completion(&question.attempt).await;
    let SshSignInOutcome::Failed { reason } = &outcome else {
        panic!("the fixture refused the submitted code");
    };
    assert!(reason.contains("Exit status: 255"));
    assert!(reason.starts_with("SSH sign-in stopped before the host was connected ("));
    assert!(reason.ends_with("). Try again."));
    assert!(reason.contains("fixture-rejection"));
    assert!(reason.contains("refused-code"));
    assert!(reason.contains("[truncated]"));
    assert!(!reason.contains(&"x".repeat(129)));
    assert!(!reason.contains('\x1b'));
    assert!(!reason.contains(AUTH_DESTINATION));
    assert!(
        fixture
            .service
            .view(fixture.host)
            .await
            .unwrap()
            .run_id
            .is_none(),
        "a manual caller is already showing this attempt's completion"
    );
    for debug in [format!("{outcome:?}"), format!("{outcome:#?}")] {
        assert!(!debug.contains("refused-code"));
        assert!(!debug.contains("fixture-rejection"));
    }

    // The completion can arrive before the listener consumes its watch.
    fixture.scan_after_wake().await;
    let warnings = crate::test_capture::matching(
        &events,
        "automatic remote-host update stopped at SSH sign-in",
    );
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0]
            .field("reason")
            .unwrap()
            .contains("SSH sign-in stopped")
    );
    assert!(events.snapshot().unwrap().events().iter().all(|event| {
        event
            .fields
            .values()
            .chain(event.span_fields.values())
            .all(|value| !value.contains("refused-code") && !value.contains("fixture-rejection"))
    }));
}

/// Cancelling a shared question ends the manual Update quietly but still consumes the automatic
/// attempt. Otherwise a fleet wake could immediately ask the question the user just cancelled.
/// An explicit Sessions retry that reaches the old supervisor again gets a fresh attempt.
#[farhelm_testtrace::test]
async fn cancelling_an_automatic_setup_question_waits_for_a_new_incarnation() {
    let fixture = Fixture::new(true, false).await;
    let mut scans = fixture.harness.state._automatic_updates.completed_scans();
    fixture.enabled(true).await;
    let question = fixture.question().await;
    fixture.join_question("update", &question).await;
    let before = fixture
        .harness
        .manager
        .status(fixture.host)
        .unwrap()
        .incarnation;
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Cancelled { .. }
    ));
    // Following completion, a fleet change wake must still be unable to admit another attempt on this connection.
    let expected = *scans.borrow_and_update() + 1;
    fixture.harness.manager.events().bump();
    wait_for_automatic_scan(&mut scans, expected).await;
    assert_eq!(fixture.launches(), 1);
    assert_eq!(fixture.backend.probes.load(Ordering::Relaxed), 0);
    assert_eq!(
        fixture.service.view(fixture.host).await.unwrap().run_id,
        None
    );

    fixture.sessions.ready.store(false, Ordering::Relaxed);
    assert!(
        fixture
            .harness
            .manager
            .retry_now(fixture.host)
            .await
            .unwrap()
    );
    fixture
        .harness
        .await_state(fixture.host, |state| {
            matches!(state, HostState::SignInNeeded)
        })
        .await;
    fixture.sessions.ready.store(true, Ordering::Relaxed);
    assert!(
        fixture
            .harness
            .manager
            .retry_now(fixture.host)
            .await
            .unwrap()
    );
    let resumed = fixture.question().await;
    assert_ne!(resumed.attempt, question.attempt);
    assert!(
        fixture
            .harness
            .manager
            .status(fixture.host)
            .unwrap()
            .incarnation
            > before
    );
    assert_eq!(fixture.launches(), 2);
    fixture
        .reply(&resumed, serde_json::json!({"action":"cancel"}))
        .await;
    // No manual caller joined this time. The automatic failure goes in Update progress.
    let SshSignInOutcome::Failed { reason } = fixture.completion(&resumed.attempt).await else {
        panic!("cancellation must stop automatic setup");
    };
    assert!(reason.contains("SSH sign-in stopped"));
    assert!(reason.ends_with("). Try again."));
    assert!(reason.contains("cancelled"));
    let progress = fixture.service.view(fixture.host).await.unwrap();
    assert_eq!(progress.run_id, Some(resumed.attempt));
    assert_eq!(progress.status, RunStatus::Failed);
    assert_eq!(progress.message, Some(reason));
}

/// A reservation gives Update priority on success, but until it publishes a pending reply
/// there may be no manual waiter. Cancelling must leave the automatic failure visible.
#[farhelm_testtrace::test]
async fn preparing_update_alone_does_not_silence_automatic_cancellation() {
    let fixture = Fixture::new(false, false).await;
    fixture.enabled(true).await;
    let question = fixture.question().await;
    let prepared = fixture.prepare().await;
    assert_eq!(prepared.attempt.id, question.attempt);
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    let progress = fixture.service.view(fixture.host).await.unwrap();
    assert_eq!(progress.run_id, Some(question.attempt));
    assert_eq!(progress.status, RunStatus::Failed);
}

/// Uninstall can take ownership of an automatic security-key notice too. Cancelling it
/// must end planning without making the automatic side report a second outcome in Hosts.
#[farhelm_testtrace::test]
async fn cancelling_a_shared_uninstall_notice_leaves_no_failed_update() {
    let fixture = Fixture::new(false, false).await;
    std::fs::write(fixture.root.path().join("notice"), []).unwrap();
    fixture.enabled(true).await;
    let question = fixture.question().await;
    assert!(question.notice);
    fixture.join_question("uninstall", &question).await;
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Cancelled { .. }
    ));
    fixture.scan_after_wake().await;
    assert_eq!(
        fixture.service.view(fixture.host).await.unwrap().run_id,
        None
    );
    assert_eq!(fixture.launches(), 1);
}

/// Re-run is discovery on the stored route and has no Update priority reservation.
/// Its Cancel is quiet only if the setup master is gone when SSH stops.
#[farhelm_testtrace::test]
async fn cancelling_registered_setup_requires_an_absent_master() {
    for connected in [false, true] {
        let fixture = Fixture::new(false, false).await;
        let pending = fixture
            .service
            .probe(ProbeRequest {
                target: ProbeDestination::SshHost {
                    host: fixture.host,
                    destination: AUTH_DESTINATION.into(),
                },
                remote_farhelm: None,
                remote_state_dir: None,
                new_entry: None,
            })
            .await
            .unwrap_err()
            .downcast::<Pending>()
            .unwrap();
        let attempt = fixture.activate(pending).await.attempt;
        let question = fixture.question().await;
        assert_eq!(question.attempt, attempt);
        assert!(!question.notice);
        if connected {
            std::fs::write(fixture.root.path().join("setup-master"), []).unwrap();
        }
        fixture
            .reply(&question, serde_json::json!({"action":"cancel"}))
            .await;
        let outcome = fixture.completion(&attempt).await;
        if connected {
            assert!(matches!(outcome, SshSignInOutcome::Failed { .. }));
        } else {
            assert!(matches!(outcome, SshSignInOutcome::Cancelled { .. }));
        }
        assert_eq!(fixture.backend.probes.load(Ordering::Relaxed), 0);
    }
}

/// Expiry leaves no setup master either. Without a live Cancel the manual request still
/// needs a failure explaining why it stopped.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn an_expired_manual_update_question_reports_failure() {
    let fixture = Fixture::new(false, false).await;
    let attempt = fixture.activate(fixture.prepare().await).await.attempt;
    let question = fixture.question().await;
    assert_eq!(question.attempt, attempt);
    tokio::time::pause();
    // sleep-ok: cross the two-minute question deadline with the SSH helper still waiting.
    tokio::time::advance(Duration::from_secs(121)).await;
    tokio::time::resume();
    let SshSignInOutcome::Failed { reason } = fixture.completion(&attempt).await else {
        panic!("expiry must fail the pending Update");
    };
    assert!(reason.contains("expired"), "{reason}");
    assert!(fixture.questions.list().is_empty());
}

/// An answer can arrive after Update finds the live question and before its 202 reaches the client.
/// The planned handoff protects the replay and its confirmation. Once that run settles, automatic Update can try again.
#[farhelm_testtrace::test]
async fn manual_update_uses_a_shared_answer_before_automatic_update() {
    let fixture = Fixture::new(false, false).await;
    fixture.enabled(true).await;
    let question = fixture.question().await;
    let prepared = fixture.prepare().await;
    assert_eq!(prepared.attempt.id, question.attempt);
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    fixture.scan_after_wake().await;
    assert_eq!(fixture.backend.probes.load(Ordering::Relaxed), 0);
    assert_eq!(fixture.activate(prepared).await.attempt, question.attempt);

    let (status, body) = fixture.host_post("update", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let body: serde_json::Value = serde_json::from_str(&body).unwrap();
    let probe_id = body["probe_id"].as_str().expect("manual Update plan id");
    fixture.scan_after_wake().await;
    assert!(
        fixture
            .service
            .view(fixture.host)
            .await
            .unwrap()
            .run_id
            .is_none()
    );
    assert_eq!(fixture.backend.probes.load(Ordering::Relaxed), 1);

    fixture.backend.block_first.store(true, Ordering::Relaxed);
    *fixture.backend.fail.lock().unwrap() = Some("upload-farhelm".into());
    let (status, body) = fixture
        .host_post("update", Some(serde_json::json!({ "probe_id": probe_id })))
        .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    tokio::time::timeout(Duration::from_secs(5), fixture.backend.entered.notified())
        .await
        .expect("the manual run reached its first action");
    let manual = fixture.service.view(fixture.host).await.unwrap();
    assert_eq!(manual.status, RunStatus::Running);
    let before = fixture.backend.probes.load(Ordering::Relaxed);
    fixture.scan_after_wake().await;
    assert_eq!(fixture.backend.probes.load(Ordering::Relaxed), before);

    let gate = Arc::new(TestBoundaryGate {
        reached: tokio::sync::Notify::new(),
        release: tokio::sync::Notify::new(),
    });
    *fixture.service.automatic_admission_gate.lock().unwrap() = Some((Arc::clone(&gate), None));
    fixture.backend.release.notify_one();
    tokio::time::timeout(Duration::from_secs(5), gate.reached.notified())
        .await
        .expect("automatic admission is eligible again as soon as the manual run settles");
    assert_eq!(
        fixture.service.view(fixture.host).await.unwrap().status,
        RunStatus::Failed
    );
    assert_eq!(fixture.launches(), 1);
    gate.release.notify_one();
}

/// A confirmed Update signs in after its files have arrived, not before.
///
/// Why it matters: the signed-in connection closes after about a minute without use. Signing in before a download that
/// takes longer left the first step that needed the host with no connection, and the run failed after the user had
/// already answered. Specified: with planning's sign-in expired, a confirmed manual Update starts no SSH sign-in and
/// asks nothing while its download is open; the question appears once the files are there, and its answer carries the
/// run on to the upload.
#[farhelm_testtrace::test]
async fn a_confirmed_update_signs_in_after_its_download() {
    let fixture = Fixture::new(false, false).await;
    let answer = || serde_json::json!({"action":"send","answer":"fixture-code"});
    let pending = fixture.prepare().await;
    let attempt = fixture.activate(pending).await.attempt;
    let question = fixture.question().await;
    assert_eq!(question.attempt, attempt);
    fixture.reply(&question, answer()).await;
    assert_eq!(fixture.completion(&attempt).await, SshSignInOutcome::Ready);
    let planned = fixture.service.plan_update(fixture.host).await.unwrap();
    std::fs::remove_file(fixture.root.path().join("setup-master")).unwrap();
    assert_eq!(fixture.launches(), 1, "premise: only planning signed in");

    // Failing at the upload proves the run got past its sign-in and checks without scripting a whole installation.
    *fixture.backend.fail.lock().unwrap() = Some("upload-farhelm".into());
    fixture.payloads.hold();
    fixture
        .service
        .start_update(
            fixture.host,
            ProvisionRequest {
                probe_id: planned.probe_id,
            },
        )
        .await
        .unwrap();
    fixture.payloads.downloading(1).await;
    assert_eq!(fixture.launches(), 1);
    assert!(fixture.questions.list().is_empty());
    fixture.payloads.release();

    let question = fixture.question().await;
    assert_eq!(fixture.launches(), 2);
    fixture.reply(&question, answer()).await;
    let view = wait_finished(&fixture.service, fixture.host).await;
    assert_eq!(view.status, RunStatus::Failed);
    assert!(
        view.steps
            .iter()
            .find(|step| step.step == "upload-farhelm")
            .unwrap()
            .message
            .as_deref()
            .unwrap()
            .contains("planted failure in upload-farhelm")
    );
    assert_eq!(fixture.launches(), 2);
}

/// Once Update consumes its plan the same Cancel must fail the admitted run in Hosts.
/// Use the batch planning seam so the only question belongs to the run.
#[farhelm_testtrace::test]
async fn cancelling_sign_in_after_update_confirmation_fails_the_run() {
    let fixture = Fixture::new(false, false).await;
    let plan = fixture.service.plan_update(fixture.host).await.unwrap();
    let run = fixture
        .service
        .start_update(
            fixture.host,
            ProvisionRequest {
                probe_id: plan.probe_id,
            },
        )
        .await
        .unwrap();
    let question = fixture.question().await;
    let progress = fixture.service.view(fixture.host).await.unwrap();
    assert_eq!(progress.run_id.as_ref(), Some(&run.run_id));
    assert_eq!(progress.status, RunStatus::Running);
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    let result = wait_finished(&fixture.service, fixture.host).await;
    assert_eq!(result.run_id, Some(run.run_id));
    assert_eq!(result.status, RunStatus::Failed);
    assert!(result.message.unwrap().contains("cancelled"));
}

/// A shared answer can instead prepare an Uninstall confirmation. With no confirmation,
/// the handoff timer must wake the regular automatic scan even when nothing else changes.
#[farhelm_testtrace::test]
async fn a_shared_uninstall_answer_defers_automatic_update_until_expiry() {
    let fixture = Fixture::new(false, false).await;
    fixture
        .backend
        .repeat_probe
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .dial_farhelm = fixture.root.path().join("lib/farhelm");
    *fixture.backend.fail.lock().unwrap() = Some("create-directories".into());
    fixture.enabled(true).await;
    let question = fixture.question().await;
    fixture.join_question("uninstall", &question).await;
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    let (status, body) = fixture.host_post("uninstall", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    fixture.scan_after_wake().await;
    assert!(
        fixture
            .service
            .view(fixture.host)
            .await
            .unwrap()
            .run_id
            .is_none()
    );
    assert_eq!(fixture.launches(), 1);

    tokio::time::pause();
    // sleep-ok: cross the handoff deadline with no explicit confirmation or new fleet event.
    tokio::time::advance(Duration::from_secs(30)).await;
    tokio::time::resume();
    assert_eq!(
        wait_finished(&fixture.service, fixture.host).await.status,
        RunStatus::Failed
    );
    assert_eq!(fixture.launches(), 1);
}

/// When the Uninstall that got the shared answer is confirmed and fails, the automatic update stays away, also once the
/// 30 seconds an unconfirmed action gets are over.
///
/// Why it matters: the answered sign-in made the host reachable for the automatic update too, which then put back what
/// the failed Uninstall had removed.
#[farhelm_testtrace::test]
async fn a_failed_uninstall_after_a_shared_answer_keeps_automatic_updates_away() {
    let fixture = Fixture::new(false, false).await;
    fixture
        .backend
        .repeat_probe
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .dial_farhelm = fixture.root.path().join("lib/farhelm");
    *fixture.backend.fail.lock().unwrap() = Some("stop-supervisor".into());
    fixture.enabled(true).await;
    let question = fixture.question().await;
    fixture.join_question("uninstall", &question).await;
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    let (status, body) = fixture.host_post("uninstall", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let planned: serde_json::Value = serde_json::from_str(&body).unwrap();
    let (status, body) = fixture
        .host_post(
            "uninstall",
            Some(serde_json::json!({"probe_id": planned["probe_id"]})),
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let failed = wait_finished(&fixture.service, fixture.host).await;
    assert_eq!(failed.status, RunStatus::Failed, "{failed:?}");

    fixture.scan_after_wake().await;
    tokio::time::pause();
    // sleep-ok: cross the handoff deadline an unconfirmed Uninstall would have had.
    tokio::time::advance(Duration::from_secs(31)).await;
    tokio::time::resume();
    fixture.scan_after_wake().await;
    assert!(
        matches!(
            fixture.harness.manager.state(fixture.host),
            Some(HostState::Connected { build_version, .. }) if build_version == "1.0.0"
        ),
        "premise: the host is connected and still needs an update"
    );
    let shown = fixture.service.view(fixture.host).await.unwrap();
    assert_eq!(shown.run_id, failed.run_id, "{shown:?}");
}

/// The editor retires an automatic-only question and awaits its reader. A question already
/// shared with Update remains available to answer while the same edit waits its turn.
#[farhelm_testtrace::test]
async fn tailscale_route_edit_retires_automatic_only_checks_and_preserves_manual_questions() {
    for manual in [false, true] {
        let fixture = Fixture::new(false, false).await;
        fixture.enabled(true).await;
        let question = fixture.question().await;
        if manual {
            fixture.join_question("update", &question).await;
        }
        let routing = fixture.harness.manager.ssh_route_lock(fixture.host);
        assert!(
            Arc::clone(&routing).try_write_owned().is_err(),
            "the question holds the read guard"
        );

        // Only the new dial sees the updated build, keeping automatic updates enabled without
        // starting a real Tailscale lookup after the registry edit.
        fixture
            .harness
            .fleet
            .edit(fixture.host, |script| script.build = "2.0.0".into());
        let previous = fixture
            .harness
            .manager
            .status(fixture.host)
            .unwrap()
            .incarnation;
        let toggle = fixture.host_post("tailscale", Some(serde_json::json!({"tailscale":true})));
        tokio::pin!(toggle);
        if manual {
            tokio::select! {
                reply = &mut toggle => panic!("the route edit overtook its manual question: {reply:?}"),
                waited = tokio::time::timeout(Duration::from_secs(5), async {
                    while Arc::clone(&routing).try_read_owned().is_ok() {
                        tokio::task::yield_now().await;
                    }
                }) => { waited.expect("the route writer waits behind the manual question"); }
            }
            assert!(
                !stored_row(&fixture.harness.store, fixture.host)
                    .await
                    .tailscale
            );
            fixture
                .reply(
                    &question,
                    serde_json::json!({"action":"send","answer":"fixture-code"}),
                )
                .await;
            assert_eq!(
                fixture.completion(&question.attempt).await,
                SshSignInOutcome::Ready
            );
        }
        let (status, body) = tokio::time::timeout(Duration::from_secs(5), toggle)
            .await
            .expect("the route edit finishes within the reply bound after the reader retires");
        assert_eq!(status, StatusCode::OK, "{body}");
        if !manual {
            assert!(matches!(
                fixture.completion(&question.attempt).await,
                SshSignInOutcome::Failed { .. }
            ));
        }
        fixture
            .harness
            .await_refreshed_after(fixture.host, previous)
            .await;
        assert!(
            stored_row(&fixture.harness.store, fixture.host)
                .await
                .tailscale
        );
        assert_eq!(
            fixture
                .harness
                .store
                .preferences()
                .await
                .unwrap()
                .auto_update_remote_hosts,
            Some(true)
        );
        assert!(fixture.questions.list().is_empty());
        assert_eq!(fixture.launches(), 1);
    }
}

/// Turning off automatic updates cancels only checks without a manual owner. The manual 202 must name
/// the live question so the desktop can open it. The next opt-in can ask again on the same connection.
#[farhelm_testtrace::test]
async fn opt_out_cancels_only_automatic_checks_and_leaves_the_connection_eligible() {
    let fixture = Fixture::new(false, false).await;
    fixture.enabled(true).await;
    let initial = fixture.question().await;
    let incarnation = fixture
        .harness
        .manager
        .status(fixture.host)
        .unwrap()
        .incarnation;
    fixture.enabled(false).await;
    assert!(matches!(
        fixture.completion(&initial.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    assert!(fixture.questions.list().is_empty());

    fixture.enabled(true).await;
    let joined = fixture.question().await;
    assert_ne!(joined.attempt, initial.attempt);
    assert_eq!(
        fixture
            .harness
            .manager
            .status(fixture.host)
            .unwrap()
            .incarnation,
        incarnation
    );
    let (status, body) = send(
        &fixture.harness.router(),
        axum::http::Request::builder()
            .method("POST")
            .uri(format!("/api/hosts/{}/update", fixture.host))
            .header("host", "127.0.0.1:7433")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let pending: PendingSshSignIn = serde_json::from_str(&body).unwrap();
    assert_eq!(pending.attempt, joined.attempt);

    let mut scans = fixture.harness.state._automatic_updates.completed_scans();
    let expected = *scans.borrow_and_update() + 1;
    fixture.enabled(false).await;
    wait_for_automatic_scan(&mut scans, expected).await;
    fixture
        .reply(
            &joined,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&joined.attempt).await,
        SshSignInOutcome::Ready
    );
    assert_eq!(
        fixture.launches(),
        2,
        "the manual request reused the live check"
    );
    assert_eq!(
        fixture.service.view(fixture.host).await.unwrap().run_id,
        None
    );
}

/// Two callers can both see an absent setup master before either starts. The second caller receives the
/// first caller's id even when their prepared ids differed, and can keep the question alive on its own.
#[farhelm_testtrace::test]
async fn racing_preparations_return_the_single_winning_setup_attempt() {
    let fixture = Fixture::new(false, false).await;
    let automatic = fixture.prepare().await;
    let manual = fixture.prepare().await;
    assert_ne!(automatic.attempt.id, manual.attempt.id);
    let winning = automatic.attempt.id.clone();
    let owner = fixture.activate_automatic(automatic).await;
    assert_eq!(fixture.activate(manual).await.attempt, winning);
    drop(owner);
    let question = fixture.question().await;
    assert_eq!(question.attempt, winning);
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&winning).await,
        SshSignInOutcome::Cancelled { .. }
    ));
    assert_eq!(fixture.launches(), 1);
}

/// A durable opt-out cannot be lost to the fleet watch while the scan is busy preparing another host.
#[farhelm_testtrace::test]
async fn off_and_on_while_the_scan_is_held_releases_the_old_question() {
    let fixture = Fixture::new(false, true).await;
    fixture.update_build_on_restart(fixture.batch_host.unwrap());
    fixture.backend.block_probe.store(true, Ordering::Relaxed);
    fixture.enabled(true).await;
    let old = fixture.question().await;
    tokio::time::timeout(Duration::from_secs(5), fixture.backend.entered.notified())
        .await
        .expect("the scan is now waiting for the other host");

    fixture.enabled(false).await;
    fixture.enabled(true).await;
    assert!(matches!(
        fixture.completion(&old.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    assert!(fixture.questions.list().is_empty());
    fixture.backend.release.notify_one();
    let new = fixture.question().await;
    assert_ne!(new.attempt, old.attempt);
    fixture
        .reply(&new, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&new.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
}

/// A manual reply prepared against an open automatic prompt must remain useful even if the auto-only
/// prompt is released by opt-out before the HTTP reply is activated.
#[farhelm_testtrace::test]
async fn manual_reply_replaces_a_question_released_after_prepare() {
    let fixture = Fixture::new(false, false).await;
    fixture.enabled(true).await;
    let old = fixture.question().await;
    let manual = fixture.prepare().await;
    assert_eq!(manual.attempt.id, old.attempt);

    fixture.enabled(false).await;
    let new = fixture.activate(manual).await;
    assert_ne!(new.attempt, old.attempt);
    assert!(matches!(
        fixture.completion(&old.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    let question = fixture.question().await;
    assert_eq!(question.attempt, new.attempt);
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&new.attempt).await,
        SshSignInOutcome::Cancelled { .. }
    ));
}

/// The listener may see an opt-out before it observes a user's earlier cancellation. Once SSH reported
/// failure, toggling the preference must preserve that failure on the same connection.
#[farhelm_testtrace::test]
async fn opt_out_preserves_a_failure_that_settled_before_the_scan() {
    let fixture = Fixture::new(false, false).await;
    let listener = &fixture.harness.state._automatic_updates;
    let mut scans = listener.completed_scans();
    listener.stop();
    wait_for_automatic_listener_end(&mut scans).await;
    let mut attempts = HashMap::new();
    fixture.enabled(true).await;
    fixture
        .service
        .scan_automatic_updates(&mut attempts)
        .await
        .unwrap();
    let question = fixture.question().await;
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    fixture.enabled(false).await;
    fixture
        .service
        .scan_automatic_updates(&mut attempts)
        .await
        .unwrap();
    assert!(matches!(
        attempts.get(&fixture.host),
        Some(AttemptState::Attempted(_))
    ));
    fixture.enabled(true).await;
    fixture
        .service
        .scan_automatic_updates(&mut attempts)
        .await
        .unwrap();
    assert!(matches!(
        attempts.get(&fixture.host),
        Some(AttemptState::Attempted(_))
    ));
    assert_eq!(fixture.launches(), 1);
}

/// A manually owned check can be cancelled after the listener has observed opt-out.
/// Re-enabling on the same connection must still count this as a failed automatic attempt.
#[farhelm_testtrace::test]
async fn opt_out_keeps_observing_the_failure_of_a_manually_owned_check() {
    let fixture = Fixture::new(false, false).await;
    let listener = &fixture.harness.state._automatic_updates;
    let mut scans = listener.completed_scans();
    listener.stop();
    wait_for_automatic_listener_end(&mut scans).await;
    let mut attempts = HashMap::new();
    fixture.enabled(true).await;
    fixture
        .service
        .scan_automatic_updates(&mut attempts)
        .await
        .unwrap();
    let question = fixture.question().await;
    fixture.join_question("update", &question).await;
    let incarnation = fixture
        .harness
        .manager
        .status(fixture.host)
        .unwrap()
        .incarnation;

    fixture.enabled(false).await;
    fixture
        .service
        .scan_automatic_updates(&mut attempts)
        .await
        .unwrap();
    assert!(matches!(
        attempts.get(&fixture.host),
        Some(AttemptState::PendingSignIn { .. })
    ));
    fixture
        .reply(&question, serde_json::json!({"action":"cancel"}))
        .await;
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Cancelled { .. }
    ));

    fixture.enabled(true).await;
    fixture
        .service
        .scan_automatic_updates(&mut attempts)
        .await
        .unwrap();
    assert!(
        matches!(attempts.get(&fixture.host), Some(AttemptState::Attempted(seen)) if *seen == incarnation)
    );
    assert_eq!(
        fixture
            .harness
            .manager
            .status(fixture.host)
            .unwrap()
            .incarnation,
        incarnation
    );
    assert_eq!(fixture.launches(), 1);
    assert!(fixture.questions.list().is_empty());
}

/// When automatic planning finds a manual question but has not registered its listener yet,
/// an answer still belongs to the explicit action that was waiting for it.
#[farhelm_testtrace::test]
async fn automatic_planning_respects_a_manual_answer_that_arrives_before_activation() {
    let fixture = Fixture::new(false, false).await;
    let listener = &fixture.harness.state._automatic_updates;
    let mut scans = listener.completed_scans();
    listener.stop();
    wait_for_automatic_listener_end(&mut scans).await;
    fixture.enabled(true).await;
    let manual = fixture.activate(fixture.prepare().await).await;
    let question = fixture.question().await;
    assert_eq!(question.attempt, manual.attempt);

    let setup = fixture.service.setup_sign_in.as_ref().unwrap();
    let target = ProvisioningTarget::ssh(AUTH_DESTINATION);
    let row = stored_row(&fixture.harness.store, fixture.host).await;
    let automatic = setup
        .prepare(&target, Some(&row), SignInIntent::AutomaticUpdate)
        .await
        .unwrap_err()
        .downcast::<Pending>()
        .unwrap();
    assert_eq!(automatic.attempt.id, manual.attempt);
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&manual.attempt).await,
        SshSignInOutcome::Ready
    );

    let joined = fixture.activate_automatic(automatic).await;
    assert!(matches!(
        joined.outcome(),
        Some(SetupSettlement::ReadyForManualAction)
    ));
    assert!(
        fixture
            .service
            .memory
            .lock()
            .await
            .manual_ssh_handoff_active(fixture.host)
    );
    assert_eq!(fixture.launches(), 1);
}

/// If a planned automatic run loses its setup master before revalidation, the batch probe fails
/// as ordinary provisioning progress. That run must not open a second verification question.
#[farhelm_testtrace::test]
async fn an_automatic_run_with_an_expired_master_fails_without_asking_again() {
    let fixture = Fixture::new(false, false).await;
    let gate = Arc::new(TestBoundaryGate {
        reached: tokio::sync::Notify::new(),
        release: tokio::sync::Notify::new(),
    });
    *fixture.service.automatic_admission_gate.lock().unwrap() = Some((Arc::clone(&gate), None));
    fixture.enabled(true).await;
    let question = fixture.question().await;
    fixture
        .reply(
            &question,
            serde_json::json!({"action":"send","answer":"fixture-code"}),
        )
        .await;
    assert_eq!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Ready
    );
    tokio::time::timeout(Duration::from_secs(5), gate.reached.notified())
        .await
        .expect("premise: resumed planning finished with the master live");
    std::fs::remove_file(fixture.root.path().join("setup-master")).unwrap();
    *fixture.backend.probe.lock().unwrap() =
        Some(Err(BackendFailure::new("fixture setup master expired", "")));
    gate.release.notify_one();

    let result = wait_finished(&fixture.service, fixture.host).await;
    assert_eq!(result.status, RunStatus::Failed);
    assert!(
        result
            .message
            .unwrap()
            .contains("fixture setup master expired")
    );
    assert_eq!(fixture.launches(), 1);
    assert!(fixture.questions.list().is_empty());
}

/// Stopping the automatic listener must end its idle SSH child and withdraw the question, even with
/// no preference or host event left to run another scan.
#[farhelm_testtrace::test]
async fn stopping_the_listener_cancels_its_automatic_setup_question() {
    let fixture = Fixture::new(false, false).await;
    let listener = &fixture.harness.state._automatic_updates;
    let mut scans = listener.completed_scans();
    fixture.enabled(true).await;
    let question = fixture.question().await;
    listener.stop();
    wait_for_automatic_listener_end(&mut scans).await;
    assert!(matches!(
        fixture.completion(&question.attempt).await,
        SshSignInOutcome::Failed { .. }
    ));
    assert!(fixture.questions.list().is_empty());
    assert_eq!(fixture.launches(), 1);
}

/// A fresh setup sign-in can outlive the checked sessions connection.
/// Whether the plan relied on that connection or on a stopped service,
/// a collision during the wait must explain the failed run before removal.
#[farhelm_testtrace::test]
async fn duplicate_during_uninstall_sign_in_survives_the_recheck() {
    for offline in [false, true] {
        let fixture = Fixture::new(offline, false).await;
        let host = fixture.host;
        let manager = &fixture.harness.manager;
        if offline {
            fixture.sessions.ready.store(false, Ordering::Relaxed);
            assert!(manager.retry_now(host).await.unwrap());
            fixture
                .harness
                .await_state(host, |s| matches!(s, HostState::SignInNeeded))
                .await;
            *fixture.backend.repeat_probe.lock().unwrap() = None;
            *fixture.backend.present.lock().unwrap() = Some(Vec::new());
            *fixture.backend.unit_state.lock().unwrap() = "inactive".into();
        } else {
            fixture
                .backend
                .repeat_probe
                .lock()
                .unwrap()
                .as_mut()
                .unwrap()
                .dial_farhelm = fixture.root.path().join("lib/farhelm");
        }
        // Planning reuses an authenticated master. Only confirmation asks
        // for a code, giving the test a deterministic point to change state.
        let master = fixture.root.path().join("setup-master");
        std::fs::write(&master, "").unwrap();
        let plan = fixture.service.plan_uninstall(host).await.unwrap();
        std::fs::remove_file(master).unwrap();
        fixture
            .service
            .start_uninstall(
                host,
                ProvisionRequest {
                    probe_id: plan.probe_id,
                },
            )
            .await
            .unwrap();
        let question = fixture.question().await;
        assert!(
            manager
                .hold_connection(
                    host,
                    HostState::Duplicate {
                        twin: 42,
                        identity: "prod 1".into()
                    }
                )
                .await
        );
        fixture
            .reply(
                &question,
                serde_json::json!({"action":"send","answer":"fixture-code"}),
            )
            .await;
        let view = wait_finished(&fixture.service, host).await;
        assert_eq!(view.status, RunStatus::Failed);
        assert!(
            view.steps
                .iter()
                .all(|step| step.status == StepStatus::Pending)
        );
        let duplicate = view.duplicate_identity.unwrap();
        assert_eq!(duplicate.identity, "prod 1");
        assert_eq!(duplicate.holder_name, None);
        assert!(
            view.message
                .unwrap()
                .ends_with(crate::provisioning::uninstall_refusal::REMOVE_INSTEAD)
        );
    }
}

/// If a host enters another answering-but-unusable state while Uninstall waits
/// for SSH sign-in (changed identity, unverified identity, or version skew),
/// Uninstall must stop before removal and surface that state's specific
/// guidance instead of falling through to generic "isn't connected" advice.
#[farhelm_testtrace::test]
async fn unusable_host_during_uninstall_sign_in_keeps_specific_guidance() {
    let cases = [
        (
            "identity-mismatch",
            HostState::IdentityMismatch {
                recorded: "recorded-id".into(),
                reported: "reported-id".into(),
            },
            "choose adopt in the host's menu",
        ),
        (
            "identity-unverified",
            HostState::IdentityUnverified {
                recorded: "recorded-id".into(),
            },
            "doesn't say which Farhelm install it is",
        ),
        (
            "version-skew",
            HostState::VersionSkew {
                peer_protocol: 1,
                peer_build: "0.1.0".into(),
                our_protocol: 2,
                our_build: "0.9.0".into(),
                remediation: String::new(),
                known_manager: None,
                identity_unexpected: false,
            },
            "Update the host first",
        ),
    ];

    for (label, state, expected_phrase) in cases {
        for offline in [false, true] {
            let fixture = Fixture::new(offline, false).await;
            let host = fixture.host;
            let manager = &fixture.harness.manager;
            if offline {
                fixture.sessions.ready.store(false, Ordering::Relaxed);
                assert!(manager.retry_now(host).await.unwrap());
                fixture
                    .harness
                    .await_state(host, |s| matches!(s, HostState::SignInNeeded))
                    .await;
                *fixture.backend.repeat_probe.lock().unwrap() = None;
                *fixture.backend.present.lock().unwrap() = Some(Vec::new());
                *fixture.backend.unit_state.lock().unwrap() = "inactive".into();
            } else {
                fixture
                    .backend
                    .repeat_probe
                    .lock()
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .dial_farhelm = fixture.root.path().join("lib/farhelm");
            }
            let master = fixture.root.path().join("setup-master");
            std::fs::write(&master, "").unwrap();
            let plan = fixture.service.plan_uninstall(host).await.unwrap();
            std::fs::remove_file(master).unwrap();
            fixture
                .service
                .start_uninstall(
                    host,
                    ProvisionRequest {
                        probe_id: plan.probe_id,
                    },
                )
                .await
                .unwrap();
            let question = fixture.question().await;
            assert!(manager.hold_connection(host, state.clone()).await);
            fixture
                .reply(
                    &question,
                    serde_json::json!({"action":"send","answer":"fixture-code"}),
                )
                .await;
            let view = wait_finished(&fixture.service, host).await;
            assert_eq!(view.status, RunStatus::Failed, "{label} offline={offline}");
            assert!(
                view.steps
                    .iter()
                    .all(|step| step.status == StepStatus::Pending),
                "{label} offline={offline}"
            );
            assert!(
                view.duplicate_identity.is_none(),
                "{label} offline={offline}"
            );
            let message = view.message.unwrap();
            assert!(
                message.contains(expected_phrase),
                "{label} offline={offline}: {message}"
            );
            assert!(
                !message.contains("while it isn't connected"),
                "{label} offline={offline}: {message}"
            );
            assert!(
                message.ends_with(crate::provisioning::uninstall_refusal::REMOVE_INSTEAD),
                "{label} offline={offline}: {message}"
            );
        }
    }
}

/// Planning may need a sign-in. A confirmed cleanup that loses its
/// connection must keep the SSH error and the way out, without starting
/// any removal step or offering a new sign-in in place of the error.
#[farhelm_testtrace::test]
async fn disconnected_uninstall_retains_ssh_failure_and_remove_advice() {
    let fixture = Fixture::new(true, false).await;
    let host = fixture.host;
    fixture.sessions.ready.store(false, Ordering::Relaxed);
    assert!(fixture.harness.manager.retry_now(host).await.unwrap());
    fixture
        .harness
        .await_state(host, |state| matches!(state, HostState::SignInNeeded))
        .await;
    let pending = fixture.service.plan_uninstall(host).await.unwrap_err();
    assert!(pending.is::<Pending>(), "{pending}");
    drop(pending);

    // Only cleanup of a stopped service with its unit file already
    // removed can reach confirmation without a sessions connection.
    *fixture.backend.repeat_probe.lock().unwrap() = None;
    *fixture.backend.present.lock().unwrap() = Some(Vec::new());
    *fixture.backend.unit_state.lock().unwrap() = "inactive".into();
    let master = fixture.root.path().join("setup-master");
    std::fs::write(&master, "").unwrap();
    let plan = fixture.service.plan_uninstall(host).await.unwrap();
    std::fs::remove_file(master).unwrap();
    std::fs::write(fixture.root.path().join("offline"), "").unwrap();
    fixture
        .service
        .start_uninstall(
            host,
            ProvisionRequest {
                probe_id: plan.probe_id,
            },
        )
        .await
        .unwrap();
    let view = wait_finished(&fixture.service, host).await;
    assert_eq!(view.status, RunStatus::Failed);
    assert!(
        view.steps
            .iter()
            .all(|step| step.status == StepStatus::Pending)
    );
    let message = view.message.unwrap();
    assert!(message.contains("fixture-network"), "{message}");
    assert!(
        message.ends_with(crate::provisioning::uninstall_refusal::REMOVE_INSTEAD),
        "{message}"
    );
}
