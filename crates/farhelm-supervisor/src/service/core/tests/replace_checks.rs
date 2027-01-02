//! What the supervisor must still know about the old agent when it
//! stops it. A refusal before the stop should leave the same process
//! running, even if a new launch with those settings would look identical.

use super::super::{
    relaunch::ReplaceFailure,
    replace::{Consent, ReplaceRequest},
};
use super::direct_agents::{
    RestartPrograms, codex_direct_launch, direct_row, executable, holding_agent,
    incompatible_agent, live_failed_run, stored_direct_session_shaped, until_failed_run_shown,
    waiting_starter, write_terminal_launch_record, write_waiting_launch_record,
};
use super::host_terminals::{AgentTerminal, end_child, ended_starter, host_row, store_row};
use super::replace::{
    Surface,
    Surface::{Chat, Terminal},
    agent, assert_resumes, create, launch, ready, reload, request, supervisor,
};
use super::*;
use crate::direct_agent::runtime::tests::{SH_AGENT, launch as checkpoint};
use farhelm_proto::{FailedRun, NamedConversationStart, ResumeGoal};
use std::sync::atomic::Ordering;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(30);

/// Check the result the next caller will have to handle and the actual
/// row. A failed start with a successful undo would also keep the settings.
pub(super) async fn refused(sup: &Arc<Supervisor>, req: ReplaceRequest, reason: &str) {
    let id = req.session_id.clone();
    let generation = sup.sessions.lock().await[&id].generation;
    let result = sup.replace_agent(req).await;
    let Err(ReplaceFailure::Refused(error)) = result else {
        panic!("expected refusal for {reason}, got {result:?}");
    };
    assert!(format!("{error:#}").contains(reason), "{reason}: {error:#}");
    assert_eq!(
        sup.store.session(&id).await.unwrap().unwrap().generation,
        generation
    );
}

/// A launch number can be reused after restoring a backup. The agent ID
/// alone also survives a Restart with different settings. Vary each fact
/// separately, then check the Create rules on otherwise current requests.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_checks_settings_and_identity_before_stopping() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let root = agent(&sup, &id).await;
    let req = request(&sup, &id, Chat).await;
    let launch_bytes = farhelm_proto::CreateFields {
        cwd: "",
        launch: req.launch.as_ref().unwrap(),
        named_start: None,
        prompt: None,
        checkout_bytes: 0,
        title: None,
    }
    .bytes();
    // Just the folder pushes the request past the cap.
    let title = "a".repeat(farhelm_proto::CREATE_FIELD_CAP - launch_bytes);
    for (bad, reason) in [
        (
            ReplaceRequest {
                expected_generation: req.expected_generation + 1,
                ..req.clone()
            },
            "launch changed",
        ),
        (
            ReplaceRequest {
                expected_agent_instance: Some("another".into()),
                ..req.clone()
            },
            "launch changed",
        ),
        (
            ReplaceRequest {
                expected_launch: launch(Chat),
                ..req.clone()
            },
            "launch changed",
        ),
        (
            ReplaceRequest {
                title: Some("two\nlines".into()),
                ..req.clone()
            },
            "control characters",
        ),
        (
            ReplaceRequest {
                title: Some(title),
                ..req.clone()
            },
            "byte limit",
        ),
        (
            ReplaceRequest {
                synthetic_prompt: true,
                ..req.clone()
            },
            "Agent attribution",
        ),
    ] {
        refused(&sup, bad, reason).await;
        assert_eq!(root.recheck().unwrap(), Some(root), "{reason}");
    }
    // Teardown may have failed after an environment sealed. Its remaining
    // session doesn't authorize another launch.
    sup.sealed.store(true, Ordering::SeqCst);
    refused(&sup, req, SEALED_REFUSAL).await;
    assert_eq!(root.recheck().unwrap(), Some(root));
}

/// An undone Restart can leave the same settings, agent and conversation
/// behind. Its number must still invalidate an earlier Replace.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_refuses_an_old_request_after_restart_undo() {
    let state = StateDir::new();
    let (program, starts) = refusable_host_program(&state);
    let sup = supervisor(
        &state,
        SupervisorSeams {
            host_program: Some(program),
            ..scopeless_seams()
        },
    )
    .await;
    let id = create(&sup, Terminal).await;
    let before = request(&sup, &id, Chat).await;
    starts.refuse();
    sup.restart_session(&id, true, None, None)
        .await
        .unwrap_err();
    let after = request(&sup, &id, Chat).await;
    assert!(after.expected_generation > before.expected_generation);
    assert_eq!(
        before.expected_agent_instance,
        after.expected_agent_instance
    );
    assert_eq!(before.expected_launch, after.expected_launch);
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), Some("old-terminal"));
    assert!(!row.terminal_address.is_empty());
    refused(&sup, before, "launch changed").await;
}

/// A terminal the supervisor adopts can predate today's launch checks.
/// A retired container forbids even an edited launch. Old Grok and a
/// session with no launch settings forbid reuse of their saved command.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_refuses_retired_settings() {
    let mut retired = named_test_launch();
    let SessionLaunch::Agent { selection, .. } = &mut retired else {
        unreachable!()
    };
    selection.container = Some(farhelm_proto::ContainerConfig {
        engine: farhelm_proto::ContainerEngine::Podman,
        image: "localhost/agent:latest".into(),
        api_proxy_port: 42000,
        github_token_file: None,
    });
    let grok = declared_command("grok {farhelm_args}", LaunchHarness::Grok, None);
    for (settings, next, reason) in [
        (
            Some(retired),
            Some(launch(Chat)),
            crate::container::RETIRED_MESSAGE.to_string(),
        ),
        (
            Some(grok),
            None,
            LaunchHarness::Grok.require_offered().unwrap_err(),
        ),
        (None, None, "Replace with".to_string()),
    ] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let old = AgentTerminal::for_session(&state, &id, 0, "old", false).await;
        let mut row = host_row(&id, &old.socket);
        row.agent_instance = Some("old".into());
        if let Some(settings) = settings {
            row.launch = settings;
        }
        store_row(&state, row).await;
        let sup = supervisor(&state, scopeless_seams()).await;
        old.assert_running(true);
        let mut req = request(&sup, &id, Chat).await;
        req.launch = next;
        refused(&sup, req, &reason).await;
        old.assert_running(true);
    }
}

/// Even a Ready marker can't authorize a different directory at the same
/// path. Keep the original directory alive to rule out inode reuse.
/// The test shim skips checkout setup, so no clone runs.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_checks_the_checkout_before_stopping() {
    use crate::launch::{PreparationState, preparation_state_path, write_preparation_state};
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let root = state.path().join("checkouts");
    std::fs::create_dir(&root).unwrap();
    let origin = sup
        .create_session(
            CreateInputs {
                extra_instructions: None,
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                named_start: None,
                cwd: "",
                github_checkout: Some(checkout_fixture(&root)),
                launch: launch(Terminal),
                title: None,
                cols: 80,
                rows: 24,
            },
            None,
        )
        .await
        .unwrap();
    ready(&sup, &origin.id, Terminal).await;
    let child = agent(&sup, &origin.id).await;
    let plan = sup
        .store
        .origin_working_copy(&origin.id)
        .await
        .unwrap()
        .unwrap();
    let marker = preparation_state_path(state.path(), &plan.id);
    let req = request(&sup, &origin.id, Chat).await;
    write_preparation_state(
        &marker,
        &plan.id,
        &PreparationState::CloneStarted,
        &crate::files::RealFs,
    )
    .unwrap();
    refused(&sup, req.clone(), "not ready").await;
    write_preparation_state(
        &marker,
        &plan.id,
        &PreparationState::Ready,
        &crate::files::RealFs,
    )
    .unwrap();
    std::fs::rename(&origin.cwd, root.join("moved")).unwrap();
    refused(&sup, req.clone(), "no longer exists").await;
    std::fs::create_dir(&origin.cwd).unwrap();
    refused(&sup, req, "identity no longer matches").await;
    assert_eq!(child.recheck().unwrap(), Some(child));
}

/// A pre-upgrade row can list a symlink without knowing its target. The
/// approved path still binds, and after a successful Replace the chat
/// must retain that identity on both sides of a supervisor restart.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_pins_the_approved_folder() {
    use std::os::unix::fs::symlink;
    for recorded in [false, true] {
        let state = StateDir::new();
        let approved = state.path().canonicalize().unwrap().join("approved");
        std::fs::create_dir(&approved).unwrap();
        let alias = state.path().join("link");
        symlink(&approved, &alias).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        let old = AgentTerminal::for_session(&state, &id, 0, "old", false).await;
        let mut row = host_row(&id, &old.socket);
        row.agent_instance = Some("old".into());
        row.cwd = alias.to_str().unwrap().into();
        let real = approved.to_str().unwrap().to_owned();
        row.canonical_cwd = recorded.then(|| real.clone());
        store_row(&state, row).await;
        let sup = supervisor(&state, scopeless_seams()).await;
        let mut req = request(&sup, &id, Chat).await;
        req.approved_cwd = Some(real.clone());
        std::fs::remove_file(&alias).unwrap();
        symlink(state.path(), &alias).unwrap();
        assert_ne!(alias.canonicalize().unwrap(), approved);
        refused(&sup, req.clone(), alias.to_str().unwrap()).await;
        old.assert_running(true);
        std::fs::remove_file(&alias).unwrap();
        symlink(&approved, &alias).unwrap();
        let reply = sup.replace_agent(req).await.unwrap();
        assert_eq!(reply.cwd, alias.to_str().unwrap());
        let entry = ready(&sup, &id, Chat).await;
        assert_eq!(entry.canonical_cwd.as_deref(), Some(real.as_str()));
        sup.commit_direct_conversation(&entry).await;
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(row.canonical_cwd.as_deref(), Some(real.as_str()));
        let conversation = row.captured_conversation.unwrap();
        assert_resumes(&sup, &id, Chat, &conversation).await;
        let sup = reload(&state, sup).await;
        ready(&sup, &id, Chat).await;
        assert_resumes(&sup, &id, Chat, &conversation).await;
    }
}

/// An old session's alias can now point into another session's checkout.
/// A pending archive must refuse the stop. The launch joins the checkout,
/// and until any undo finishes, another Delete mustn't count that
/// provisional membership. Only a kept launch protects the directory
/// when the original owner is deleted.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_joins_the_checkout_behind_an_old_alias() {
    use super::replace_failures::Fault;
    use std::os::unix::fs::symlink;
    use std::sync::OnceLock;

    let state = StateDir::new();
    let alias = state.path().join("alias");
    let id = uuid::Uuid::new_v4().to_string();
    let old = AgentTerminal::for_session(&state, &id, 0, "old", false).await;
    let mut row = host_row(&id, &old.socket);
    row.agent_instance = Some("old".into());
    row.cwd = alias.to_str().unwrap().into();
    row.canonical_cwd = None;
    store_row(&state, row).await;

    // Observe admission at the last point before undo. A second
    // connection sees only the committed claim.
    let mut seams = Fault::Restored.seams(&state);
    let refuse = seams.faults.host_restart_fault.take().unwrap();
    let admission = Arc::new(OnceLock::<Arc<tokio::sync::Mutex<()>>>::new());
    let check = admission.clone();
    let db = state.path().join("supervisor.db");
    let path = db.clone();
    seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
        if stage == HostRestartStage::ReplacementUnwound {
            assert!(check.get().unwrap().try_lock().is_err());
            let count: i64 = rusqlite::Connection::open(&path)?.query_row(
                "SELECT COUNT(*) FROM working_copy_members",
                [],
                |r| r.get(0),
            )?;
            assert_eq!(count, 2);
        }
        refuse(stage)
    }));
    let sup = supervisor(&state, seams).await;
    admission.set(sup.working_copy_operations.clone()).unwrap();
    let root = state.path().join("checkouts");
    std::fs::create_dir(&root).unwrap();
    let origin = fresh_create(&sup, &checkout_fixture(&root), None)
        .await
        .unwrap();
    let owner = ready(&sup, &origin.id, Terminal).await;
    let subdir = Path::new(&origin.cwd).join("subdir");
    std::fs::create_dir(&subdir).unwrap();
    symlink(&subdir, &alias).unwrap();
    assert_eq!(alias.canonicalize().unwrap(), subdir);
    assert!(
        sup.store
            .member_working_copies_all(&id)
            .await
            .unwrap()
            .is_empty()
    );
    let req = request(&sup, &id, Chat).await;
    let conn = rusqlite::Connection::open(&db).unwrap();
    assert_eq!(conn.execute(
        "UPDATE working_copies SET allocation_state = 'archive_pending', archive_destination = ?1 WHERE allocation_state = 'allocated'",
        [root.join(".farhelm-trash/pending").to_str().unwrap()],
    ).unwrap(), 1);
    refused(&sup, req.clone(), "unresolved checkout archive").await;
    old.assert_running(true);
    assert_eq!(conn.execute(
        "UPDATE working_copies SET allocation_state = 'allocated', archive_destination = NULL WHERE allocation_state = 'archive_pending'",
        [],
    ).unwrap(), 1);
    drop(conn);
    Fault::Restored.fail(&sup, req).await;
    assert!(
        sup.store
            .member_working_copies_all(&id)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        sup.store
            .session(&id)
            .await
            .unwrap()
            .unwrap()
            .canonical_cwd
            .is_none()
    );

    sup.replace_agent(request(&sup, &id, Chat).await)
        .await
        .unwrap();
    ready(&sup, &id, Chat).await;
    let members = sup.store.member_working_copies_all(&id).await.unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(
        sup.store
            .working_copy_member_count(&members[0].id)
            .await
            .unwrap(),
        2
    );
    assert!(
        sup.teardown_session(&owner, &origin.id, test_admission(&sup).await)
            .await
            .is_ok()
    );
    assert!(sup.store.session(&origin.id).await.unwrap().is_none());
    assert_eq!(
        sup.store
            .working_copy_member_count(&members[0].id)
            .await
            .unwrap(),
        1
    );
    assert!(subdir.is_dir());
}

/// The first consent check sees an idle agent. While a starter keeps
/// settlement busy the user sends a prompt, or a new terminal sample
/// reports work. Neither agent may be stopped on that stale reading.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_rechecks_work_during_settlement() {
    use crate::agent_kind::screen_reader::ScreenState;
    use farhelm_proto::direct_agent::DirectAgentInput;
    for surface in [Terminal, Chat] {
        let state = StateDir::new();
        let (starter, child, _ends) = waiting_starter();
        let slot: Arc<std::sync::OnceLock<Arc<SessionEntry>>> = Arc::default();
        let faults = FaultHooks {
            launch_starter_waiting: Some(Arc::new({
                let slot = slot.clone();
                move || {
                    end_child(&child);
                    let entry = slot.get().unwrap();
                    if let Some(runtime) = &entry.direct {
                        runtime
                            .input(DirectAgentInput::SendPrompt {
                                intent: Default::default(),
                                steer_turn: None,
                                synthetic: false,
                                text: "hold".into(),
                                attachments: Vec::new(),
                                recordings: Vec::new(),
                                prompt_id: "prompt-1".into(),
                            })
                            .unwrap();
                    } else {
                        entry.run.activity.lock().unwrap().reading.state = ScreenState::Working;
                    }
                }
            })),
            ..Default::default()
        };
        let (sup, id) = match surface {
            Terminal => {
                let sup = supervisor(
                    &state,
                    SupervisorSeams {
                        faults,
                        ..scopeless_seams()
                    },
                )
                .await;
                let id = create(&sup, Terminal).await;
                let entry = sup.sessions.lock().await[&id].clone();
                {
                    let mut activity = entry.run.activity.lock().unwrap();
                    activity.reading.state = ScreenState::Idle;
                    activity.startup_provisional = false;
                }
                (sup, id)
            }
            Chat => {
                let stored = stored_direct_session_shaped(
                    &state,
                    &holding_agent(),
                    checkpoint(None),
                    Some("s1"),
                    faults,
                    false,
                    None,
                    || {},
                )
                .await;
                ready(&stored.sup, &stored.id, Chat).await;
                (stored.sup, stored.id)
            }
        };
        let entry = sup.sessions.lock().await[&id].clone();
        let root = agent(&sup, &id).await;
        assert_eq!(
            crate::service::status::live_status(&entry),
            SessionStatus::Idle
        );
        write_waiting_launch_record(&state, &id, entry.generation + 1, starter);
        assert!(slot.set(entry.clone()).is_ok());
        let mut req = request(&sup, &id, Terminal).await;
        req.consent = Consent::Ended;
        refused(&sup, req.clone(), "still running").await;
        assert_eq!(
            crate::service::status::live_status(&entry),
            SessionStatus::Idle
        );
        req.consent = Consent::Idle;
        refused(&sup, req, "working").await;
        assert_eq!(
            crate::service::status::live_status(&entry),
            SessionStatus::Running
        );
        assert_eq!(agent(&sup, &id).await, root);
    }
}

/// A verified leftover is part of cleanup. Require neither answer
/// for it, even when the listed run has exited and the other hasn't.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_ends_verified_leftovers_without_consent() {
    use super::direct_agents::write_agent_launch_record;
    use crate::direct_agent::runtime::tests::{agent_host_info, tagged_agent_host};

    for surface in [Terminal, Chat] {
        let state = StateDir::new();
        let (sup, id, child) = match surface {
            Terminal => {
                let id = uuid::Uuid::new_v4().to_string();
                let old = AgentTerminal::for_session(&state, &id, 0, "same", true).await;
                let mut row = host_row(&id, &old.socket);
                row.agent_instance = Some("same".into());
                row.launch_scoped = false;
                row.outcome = LastOutcome::Exited {
                    exit_code: Some(0),
                    annotation: None,
                };
                store_row(&state, row).await;
                let sup = supervisor(&state, scopeless_seams()).await;
                let later = AgentTerminal::for_session(&state, &id, 1, "same", false).await;
                write_terminal_launch_record(&state, &id, 1, &later.socket, ended_starter());
                (sup, id, later.child.unwrap())
            }
            Chat => {
                let stored = stored_direct_session_shaped(
                    &state,
                    "exit 0",
                    checkpoint(None),
                    None,
                    FaultHooks::default(),
                    false,
                    Some(RestartPrograms::running(&state, SH_AGENT)),
                    || {},
                )
                .await;
                let runtime = stored.sup.sessions.lock().await[&stored.id]
                    .direct
                    .clone()
                    .unwrap();
                until_failed_run_shown(&stored, &runtime).await;
                let later = tagged_agent_host(state.path(), &stored.id, 0).await;
                write_agent_launch_record(&state, &stored.id, 0, &later);
                let info = agent_host_info(&later).await;
                let child = crate::hosts::HostProcess::current(info.child_pid).unwrap();
                (
                    stored.sup,
                    stored.id,
                    crate::hosts::ProcessRoot {
                        pid: child.pid,
                        start: child.start,
                    },
                )
            }
        };
        let entry = sup.sessions.lock().await[&id].clone();
        assert!(crate::service::status::entry_info(&entry).agent_known_ended());
        assert_eq!(child.recheck().unwrap(), Some(child));
        let mut req = request(&sup, &id, surface).await;
        req.consent = Consent::Ended;
        req.allow_unknown = false;
        sup.replace_agent(req).await.unwrap();
        assert_eq!(child.recheck().unwrap(), None);
        ready(&sup, &id, surface).await;
    }
}

/// The same launch can display an error and still be running. All three
/// levels must match the run on the card, even if it has ended since.
/// Omitting the guard is different from naming an unidentified failure.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_checks_the_failed_run_at_every_consent_level() {
    for ended in [false, true] {
        let state = StateDir::new();
        let script = if ended {
            "exit 0".to_owned()
        } else {
            incompatible_agent()
        };
        let stored = stored_direct_session_shaped(
            &state,
            &script,
            checkpoint(None),
            None,
            FaultHooks::default(),
            false,
            Some(RestartPrograms::running(&state, SH_AGENT)),
            || {},
        )
        .await;
        let sup = &stored.sup;
        let id = &stored.id;
        let runtime = sup.sessions.lock().await[id].direct.clone().unwrap();
        let shown = if ended {
            until_failed_run_shown(&stored, &runtime)
                .await
                .failed_run()
                .unwrap()
        } else {
            live_failed_run(sup, id, &runtime).await
        };
        let FailedRun::Id(mut other) = shown else {
            panic!("expected an identified failed run")
        };
        other[0] ^= 1;
        let mut req = request(sup, id, Chat).await;
        for consent in [Consent::Ended, Consent::Idle, Consent::Always] {
            for wrong in [FailedRun::Unknown, FailedRun::Id(other)] {
                req.consent = consent;
                req.failed_run = Some(wrong);
                refused(sup, req.clone(), wrong.check(Some(shown)).unwrap_err()).await;
                assert_eq!(runtime.status().agent_running(), Some(!ended));
                assert!(!runtime.is_closed());
            }
        }
        req.failed_run = ended.then_some(shown);
        req.consent = if ended {
            Consent::Ended
        } else {
            Consent::Always
        };
        sup.replace_agent(req).await.unwrap();
        ready(sup, id, Chat).await;
    }
}

/// A terminal report already in flight can still commit after the final
/// drain. The notice must name that conversation, even though the new
/// generation immediately clears the capture.
#[farhelm_testtrace::test]
async fn replace_waits_for_a_late_report_before_naming_the_old_conversation() {
    replace_with_late_report(false).await;
}

/// The same report turns an eligible marked row into a resumable
/// session after the stop. Replace must leave that launch intact and
/// tell the caller it can now use Restart.
#[farhelm_testtrace::test]
async fn bulk_replace_spares_a_late_conversation() {
    replace_with_late_report(true).await;
}

/// Force the report between the final refresh and the claim that
/// opens the next launch. If Replace wins that claim, it can legitimately
/// fence the report out.
async fn replace_with_late_report(bulk: bool) {
    let state = StateDir::new();
    let mut seams = scopeless_seams();
    let target = Arc::new(std::sync::OnceLock::<(Arc<KeyedLocks>, String)>::new());
    let (send, mut stopped) = tokio::sync::mpsc::unbounded_channel();
    seams.faults.restart_stopped = Some(Arc::new({
        let target = target.clone();
        move || {
            let (locks, id) = target.get().unwrap();
            let guard = locks.try_claim(id).unwrap();
            send.send((guard, locks.claims_for_test(id))).unwrap();
        }
    }));
    let sup = supervisor(&state, seams).await;
    let (id, req) = if bulk {
        let (id, mut req) = super::replace_sources::before_capture(&sup, Terminal).await;
        super::replace::end_agent(&sup, &id, agent(&sup, &id).await).await;
        assert_eq!(
            super::replace::listed(&sup, &id)
                .await
                .bulk_replace_refusal(None),
            None
        );
        req.consent = Consent::Ended;
        req.allow_unknown = false;
        (id, req)
    } else {
        let id = create(&sup, Terminal).await;
        let req = request(&sup, &id, Terminal).await;
        (id, req)
    };
    let locks = &sup.capture_locks;
    assert!(target.set((locks.clone(), id.clone())).is_ok());
    let generation = req.expected_generation;
    let replace = tokio::spawn({
        let sup = sup.clone();
        async move { sup.replace_agent(req).await }
    });

    // On this single-thread runtime the refresh has to yield before
    // we can observe it waiting. Queue the report immediately behind it
    // on the FIFO mutex, before letting the refresh proceed.
    let (gate, baseline) = timeout(WAIT, stopped.recv()).await.unwrap().unwrap();
    timeout(WAIT, locks.claims_reached_for_test(&id, baseline + 1))
        .await
        .expect("final refresh never reached the capture lock");
    let mut late = reported(
        farhelm_proto::ReportVendor::Goose,
        "late-terminal".into(),
        "startup",
    );
    late.launch_generation = Some(generation);
    let report = sup.report_conversation(&id, late);
    tokio::pin!(report);
    tokio::select! {
        result = &mut report => panic!("report finished before the refresh: {result:?}"),
        queued = timeout(WAIT, locks.claims_reached_for_test(&id, baseline + 2)) => {
            queued.expect("report never reached the capture lock");
        }
    }
    drop(gate);
    // Leave the report queued until Replace is waiting behind it.
    // Admission must update both the row that prevents a fresh start
    // and the live entry that supplies the reply's Restart offer.
    timeout(WAIT, locks.claims_reached_for_test(&id, baseline + 3))
        .await
        .expect("Replace didn't wait for the report after the refresh");
    assert_eq!(
        timeout(WAIT, report)
            .await
            .expect("refresh didn't release the capture lock")
            .unwrap(),
        crate::hook_report::ReportAdmission::Committed { generation }
    );
    let result = timeout(WAIT, replace).await.unwrap().unwrap();
    if bulk {
        let outcome = result.unwrap_err().into_outcome();
        assert!(
            matches!(
                outcome,
                farhelm_proto::ReplaceOutcome::Stopped {
                    restart_offered: true,
                    deleted: false,
                    ..
                }
            ),
            "{outcome:?}"
        );
        let saved = sup.session_snapshot(&id).await.unwrap().unwrap();
        assert_eq!(saved.generation, generation);
        assert_eq!(
            saved.captured_conversation.as_deref(),
            Some("late-terminal")
        );
        assert!(saved.restart_offer.can_restart());
    } else {
        assert_eq!(
            result.unwrap().notifications[0]
                .dropped_conversation_id
                .as_deref(),
            Some("late-terminal")
        );
    }
    assert!(!locks.claimed_for_test(&id));
}

/// Cancellation after the old program exits must lose only the answer.
/// Hold the stop boundary while the caller goes away, then wait on the
/// agent-request lock for completion. A second admission would consume
/// two slots. Holding the folder lock here would stall unrelated creates.
#[farhelm_testtrace::test(flavor = "multi_thread", worker_threads = 2)]
async fn replace_finishes_without_its_caller() {
    let state = StateDir::new();
    let stopped = Arc::new(tokio::sync::Notify::new());
    let (release, wait) = std::sync::mpsc::channel();
    let mut seams = scopeless_seams();
    seams.faults.restart_stopped = Some(Arc::new({
        let stopped = stopped.clone();
        let wait = std::sync::Mutex::new(wait);
        move || {
            stopped.notify_one();
            tokio::task::block_in_place(|| wait.lock().unwrap().recv_timeout(WAIT).unwrap());
        }
    }));
    let sup = supervisor(&state, seams).await;
    let id = create(&sup, Terminal).await;
    let root = agent(&sup, &id).await;
    let req = request(&sup, &id, Chat).await;
    let slots = sup.admission.available_permits();
    let held = sup.agent_request_locks.claim(&id).await;
    let claims = sup.agent_request_locks.claims_for_test(&id);
    let caller = tokio::spawn({
        let sup = sup.clone();
        async move { sup.replace_agent(req).await }
    });
    timeout(
        WAIT,
        sup.agent_request_locks
            .claims_reached_for_test(&id, claims + 1),
    )
    .await
    .expect("Replace never reached the request lock");
    assert_eq!(sup.admission.available_permits(), slots);
    assert!(!sup.lifecycle_locks.claimed_for_test(&id));
    drop(held);
    timeout(WAIT, stopped.notified()).await.unwrap_or_else(|_| {
        panic!(
            "didn't reach stop, caller finished {}, old agent {:?}",
            caller.is_finished(),
            root.recheck()
        )
    });
    assert_eq!(root.recheck().unwrap(), None);
    caller.abort();
    assert!(caller.await.unwrap_err().is_cancelled());
    assert!(sup.agent_request_locks.claimed_for_test(&id));
    assert!(sup.lifecycle_locks.claimed_for_test(&id));
    assert_eq!(sup.admission.available_permits(), slots - 1);
    assert!(sup.working_copy_operations.try_lock().is_ok());
    release.send(()).unwrap();
    let _done = timeout(WAIT, sup.agent_request_locks.claim(&id))
        .await
        .expect("Replace didn't finish");
    assert_eq!(sup.admission.available_permits(), slots);
    assert!(!sup.lifecycle_locks.claimed_for_test(&id));
    let entry = ready(&sup, &id, Chat).await;
    assert!(entry.agent_instance.is_some());
    assert_eq!(entry.info.launch, launch(Chat));
}

/// Stand in for the private Codex metadata probe. Keep the thread
/// fixed while changing just its objective. The shell runs in the
/// verified folder, so it sees the file the stop callback writes there.
const GOAL_PROBE: &str = r#"
    # The shared launch shell also starts the old terminal. Let it run
    # the normal fixture command. Only the probe speaks JSON over pipes.
    if [ -t 0 ]; then exec /bin/sh "$@"; fi
    printf '\000'
    read -r init || exit 1
    echo '{"id":1,"result":{"codexHome":"/home"}}'
    read -r initialized && read -r gateway || exit 1
    echo '{"id":2,"result":{"providerId":"openai","required":false,"status":null,"error":null}}'
    read -r request || exit 1
    cat thread-reply
    read -r goal || exit 1
    objective=original
    if test -f changed; then objective=edited; fi
    printf '{"id":4,"result":{"goal":{"threadId":"root","status":"active","objective":"%s","tokenBudget":null,"tokensUsed":1,"timeUsedSeconds":1,"createdAt":1,"updatedAt":1}}}\n' "$objective"
"#;

/// Start with a live agent so the test can check its identity after
/// a refusal. Recovery tests supply a stored row instead.
async fn inspected_replacement(
    state: &StateDir,
    surface: Surface,
    faults: FaultHooks,
) -> (Arc<Supervisor>, crate::store::StoredSession, ReplaceRequest) {
    let sup = goal_supervisor(state, faults).await;
    let id = create(&sup, surface).await;
    let (owner, req) = inspected_replacement_for(&sup, &id).await;
    (sup, owner, req)
}

/// The replacement's probe reads the target thread in the session's
/// folder. Use the state directory so a test can edit the goal there.
pub(super) async fn goal_supervisor(state: &StateDir, faults: FaultHooks) -> Arc<Supervisor> {
    let cwd = state.path().canonicalize().unwrap();
    let thread = serde_json::json!({"id":3,"result":{"thread":{
        "id":"root", "cwd":cwd, "ephemeral":false, "source":"appServer",
        "turns":[], "parentThreadId":null, "modelProvider":"openai"
    }}});
    std::fs::write(cwd.join("thread-reply"), format!("{thread}\n")).unwrap();
    let seams = SupervisorSeams {
        faults,
        launch_shell: Some(
            executable(state, "goal-probe", GOAL_PROBE)
                .to_str()
                .unwrap()
                .into(),
        ),
        ..scopeless_seams()
    };
    supervisor(state, seams).await
}

/// Get consent through the named Create inspection, the way the app
/// must even for a session's own thread. An answer assembled by hand
/// would miss a disagreement between inspection and Replace.
pub(super) async fn inspected_replacement_for(
    sup: &Arc<Supervisor>,
    id: &str,
) -> (crate::store::StoredSession, ReplaceRequest) {
    let cwd = sup.state_dir.canonicalize().unwrap();
    let mut owner = direct_row(&uuid::Uuid::new_v4().to_string(), 1);
    owner.cwd = cwd.to_str().unwrap().into();
    owner.canonical_cwd = Some(owner.cwd.clone());
    owner.launch = codex_direct_launch(None);
    owner.captured_conversation = Some("root".into());
    owner.outcome = LastOutcome::Interrupted;
    // direct_row defaults to a scoped launch. This supervisor has no
    // scope manager to confirm such a launch stopped.
    owner.launch_scoped = false;
    sup.store.insert_session(owner.clone(), None).await.unwrap();
    sup.publish_retained_stored_session(&owner, false, None)
        .await;
    let mut req = request(sup, id, Chat).await;
    req.launch = Some(owner.launch.clone());
    req.named_start = Some(NamedConversationStart {
        conversation: "root".into(),
        argv: owner.launch.start_argv().unwrap(),
    });
    let answer = sup
        .inspect_resume_goal(
            None,
            Some(owner.cwd.clone()),
            req.named_start.clone(),
            req.launch.clone(),
            false,
        )
        .await
        .unwrap();
    assert!(matches!(answer.goal, ResumeGoal::Active(_)));
    assert!(answer.expected_launch.is_none());
    req.goal_consent = Some(answer);
    (owner, req)
}

/// Change the goal only once Replace has accepted its initial value.
/// Keep the guard until the test ends in case Replace never reaches
/// the starter named by the test's launch record.
pub(super) fn edit_goal_during_settlement(
    state: &StateDir,
) -> (
    crate::hosts::HostProcess,
    FaultHooks,
    super::host_terminals::EndsChildOnDrop,
) {
    let (starter, child, guard) = waiting_starter();
    let changed = state.path().join("changed");
    let faults = FaultHooks {
        launch_starter_waiting: Some(Arc::new(move || {
            std::fs::write(&changed, "").unwrap();
            end_child(&child);
        })),
        ..Default::default()
    };
    (starter, faults, guard)
}

/// An edit visible after waiting for a starter must spare the old
/// agent. Its chat viewer must still be able to send input on the
/// same attachment, even though the user authorized an unconditional stop.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_rechecks_the_inspected_goal_after_settlement() {
    use super::direct_agents::{assert_still_attached, attached_viewer};
    for surface in [Chat, Terminal] {
        let state = StateDir::new();
        let (starter, faults, _ends) = edit_goal_during_settlement(&state);
        let (sup, _, req) = inspected_replacement(&state, surface, faults).await;
        let id = req.session_id.clone();
        let root = agent(&sup, &id).await;
        let viewer = match surface {
            Chat => Some(attached_viewer(&sup, &id).await),
            Terminal => None,
        };
        write_waiting_launch_record(&state, &id, req.expected_generation + 1, starter);
        assert!(!state.path().join("changed").exists());
        refused(&sup, req, "goal changed").await;
        assert!(state.path().join("changed").exists());
        assert_eq!(agent(&sup, &id).await, root);
        assert!(!sup.resume_locks.claimed_for_test("root"));
        if let Some(mut viewer) = viewer {
            assert_still_attached(&mut viewer, "no longer waiting").await;
        }
    }
}

/// Another owner or missing consent blocks the stop. An objective
/// edited during the stop can still block the new start, including
/// when replacing the very session that captured the thread.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_rechecks_the_inspected_goal_after_stopping() {
    let state = StateDir::new();
    let cwd = state.path();
    let changed = cwd.join("changed");
    let faults = FaultHooks {
        restart_stopped: Some(Arc::new(move || std::fs::write(&changed, "").unwrap())),
        ..Default::default()
    };
    let (sup, owner, req) = inspected_replacement(&state, Terminal, faults).await;
    let id = req.session_id.clone();
    let child = agent(&sup, &id).await;
    refused(
        &sup,
        ReplaceRequest {
            goal_consent: None,
            ..req.clone()
        },
        "goal",
    )
    .await;
    // A still-starting session needn't have reached publication yet.
    // Its durable claim alone is enough to exclude another session.
    let mut competitor = owner.clone();
    competitor.id = uuid::Uuid::new_v4().to_string();
    competitor.outcome = LastOutcome::Launching;
    sup.store
        .insert_session(competitor.clone(), None)
        .await
        .unwrap();
    refused(&sup, req.clone(), "Another session").await;
    sup.store
        .delete_session(&competitor.id, None)
        .await
        .unwrap();
    assert_eq!(child.recheck().unwrap(), Some(child));
    assert!(!cwd.join("changed").exists());

    for target in [&id, &owner.id] {
        if target == &owner.id {
            std::fs::remove_file(cwd.join("changed")).unwrap();
        }
        let current = request(&sup, target, Chat).await;
        let generation = current.expected_generation;
        let result = sup
            .replace_agent(ReplaceRequest {
                named_start: req.named_start.clone(),
                goal_consent: req.goal_consent.clone(),
                launch: req.launch.clone(),
                ..current
            })
            .await;
        let Err(ReplaceFailure::Stopped(error)) = result else {
            panic!("expected a changed goal after the stop, got {result:?}");
        };
        let why = format!("{error:#}");
        assert!(
            why.contains("stopped") && why.contains("goal changed"),
            "{why}"
        );
        assert!(cwd.join("changed").exists());
        assert_eq!(child.recheck().unwrap(), None);
        assert_eq!(
            sup.store.session(target).await.unwrap().unwrap().generation,
            generation
        );
        assert!(!sup.resume_locks.claimed_for_test("root"));
    }
}
