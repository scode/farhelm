//! Extra refusals on the two forms of Replace that act on behalf of a
//! batch or another agent. Both still go through the supervisor's entry
//! point, including its locks and the second check just before the stop.

use super::super::relaunch::ReplaceFailure;
use super::super::replace::{Consent, ReplaceRequest, Source};
use super::direct_agents::{
    HeldStopped, codex_direct_launch, direct_row, published_runtime, waiting_starter,
    write_agent_launch_record, write_terminal_launch_record, write_waiting_launch_record,
};
use super::host_terminals::{end_child, wait_for};
use super::replace::{
    Surface::{self, Chat, Terminal},
    agent, create, end_agent, launch, listed, ready, reload, request, supervisor,
};
use super::replace_checks::refused;
use super::*;
use crate::direct_agent::runtime::tests::{agent_host_info, tagged_agent_host, until};
use crate::hosts::{HostName, HostProcess};
use crate::procs::ProcessIdentity;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// An agent's approval covers the real path. Use the same folder and
/// saved launch throughout so a stale approval can't explain a refusal.
async fn from_agent(sup: &Arc<Supervisor>, id: &str) -> ReplaceRequest {
    let mut req = request(sup, id, Terminal).await;
    req.source = Source::Agent;
    req.approved_cwd = Some(
        sup.state_dir
            .canonicalize()
            .unwrap()
            .to_str()
            .unwrap()
            .into(),
    );
    req
}

/// Only a single-session app request can name a conversation. Agent
/// requests must also have a folder to compare with the approval card.
/// Neither validation failure should reach the old agent.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_requires_the_agents_folder_and_refuses_a_named_bulk_or_agent_start() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let root = agent(&sup, &id).await;
    let mut req = from_agent(&sup, &id).await;
    refused(
        &sup,
        ReplaceRequest {
            approved_cwd: None,
            ..req.clone()
        },
        "needs the folder approved",
    )
    .await;
    req.named_start = Some(farhelm_proto::NamedConversationStart {
        conversation: "other".into(),
        argv: vec!["agent".into(), "other".into(), "{farhelm_args}".into()],
    });
    for source in [Source::Agent, Source::Bulk] {
        req.source = source;
        refused(&sup, req.clone(), "named conversation").await;
        assert_eq!(agent(&sup, &id).await, root);
    }
}

/// Model two outstanding relay requests (R-XMMNT). Hold both fences even
/// after one refusal, so each attempt must return without the other
/// giving up its fence. Once they're free the same request must work.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn crossing_agent_requests_refuse_while_both_commands_are_held() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let a = create(&sup, Terminal).await;
    let b = create(&sup, Chat).await;
    let first = agent(&sup, &a).await;
    let second = agent(&sup, &b).await;
    let replace_a = from_agent(&sup, &a).await;
    let replace_b = from_agent(&sup, &b).await;
    {
        let _asking_a = sup.agent_request_locks.claim(&a).await;
        let _asking_b = sup.agent_request_locks.claim(&b).await;
        let (left, right) = tokio::time::timeout(Duration::from_secs(30), async {
            tokio::join!(
                sup.replace_agent(replace_b),
                sup.replace_agent(replace_a.clone())
            )
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "crossed requests stalled with both fences held, agents {:?} and {:?}",
                first.recheck(),
                second.recheck()
            )
        });
        for result in [left, right] {
            let Err(ReplaceFailure::Refused(error)) = result else {
                panic!("expected an immediate conflict, got {result:?}");
            };
            let refusal = error.downcast_ref::<RequestError>().unwrap();
            assert_eq!(refusal.kind, ErrorKind::Conflict);
            assert!(refusal.message.contains("command in flight"), "{error:#}");
        }
    }
    assert_eq!(agent(&sup, &a).await, first);
    assert_eq!(agent(&sup, &b).await, second);
    assert_eq!(sup.replace_agent(replace_a).await.unwrap().id, a);
    assert_eq!(first.recheck().unwrap(), None);
    assert_eq!(agent(&sup, &b).await, second);
}

/// Leave a real host connected while the database still says Launching.
/// Fail just the first confirmation so the next Replace can succeed.
async fn unconfirmed(
    state: &StateDir,
    mut seams: SupervisorSeams,
    surface: Surface,
) -> (Arc<Supervisor>, Arc<SessionEntry>) {
    let armed = AtomicBool::new(true);
    seams.faults.host_restart_fault = Some(Arc::new(move |stage| {
        if stage == HostRestartStage::Confirmation && armed.swap(false, Ordering::SeqCst) {
            anyhow::bail!("injected confirmation failure");
        }
        Ok(())
    }));
    let sup = supervisor(state, seams).await;
    let id = create(&sup, Terminal).await;
    let failure = sup
        .replace_agent(request(&sup, &id, surface).await)
        .await
        .unwrap_err();
    assert!(
        matches!(failure, ReplaceFailure::RunningUnsaved(_)),
        "{failure:?}"
    );
    let entry = ready(&sup, &id, surface).await;
    assert_eq!(*entry.run.outcome.lock().unwrap(), LastOutcome::Launching);
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(row.outcome, LastOutcome::Launching);
    assert!(row.terminal_address.is_empty());
    (sup, entry)
}

/// The confirmation write can fail while the terminal still holds the
/// user's output. If the replacement never starts, undo must leave that
/// output readable even though the old agent itself has stopped.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn undo_keeps_the_terminal_of_an_unconfirmed_launch() {
    let state = StateDir::new();
    let mut seams = scopeless_seams();
    let (program, starts) = refusable_host_program(&state);
    seams.host_program = Some(program);
    let (sup, entry) = unconfirmed(&state, seams, Terminal).await;
    let id = &entry.info.id;
    let root = agent(&sup, id).await;
    let old = entry.terminal.as_ref().unwrap();
    old.send_input(b"scroll\r").await.unwrap();
    wait_for(old, "old scrollback", |host| {
        host.screen_tail(1024).contains("history-ready")
    })
    .await;

    starts.refuse();
    let failure = sup
        .replace_agent(request(&sup, id, Terminal).await)
        .await
        .unwrap_err();
    assert!(
        matches!(failure, ReplaceFailure::Restored(_)),
        "{failure:?}"
    );
    assert_eq!(root.recheck().unwrap(), None);
    let restored = sup.sessions.lock().await[id].clone();
    assert_eq!(restored.agent_instance, entry.agent_instance);
    let host = restored.terminal.as_ref().unwrap();
    assert_eq!(host.socket(), old.socket());
    assert!(host.socket().exists());
    wait_for(host, "the old agent's exit", |host| {
        matches!(host.liveness(), crate::hosts::Liveness::Exited { .. })
    })
    .await;
    assert!(host.screen_tail(1024).contains("history-ready"));

    // The failed confirmation left no address in the row. The next
    // supervisor needs the old launch record to find the terminal.
    let sup = reload(&state, sup).await;
    let adopted = sup.sessions.lock().await[id].clone();
    let host = adopted.terminal.as_ref().unwrap();
    assert_eq!(host.socket(), old.socket());
    wait_for(
        host,
        "the restored terminal's output after reload",
        |host| host.screen_tail(1024).contains("history-ready"),
    )
    .await;
}

/// Losing the confirmation write leaves a live agent. Even permission
/// to stop a working agent doesn't let another agent settle this launch.
/// The user's request needs the separate answer even if the run
/// already looks idle. That refusal must tell the app to ask again.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn only_the_app_can_replace_an_unconfirmed_launch() {
    for surface in [Terminal, Chat] {
        let state = StateDir::new();
        let (sup, entry) = unconfirmed(&state, scopeless_seams(), surface).await;
        let id = entry.info.id.clone();
        let root = agent(&sup, &id).await;
        let req = from_agent(&sup, &id).await;
        refused(&sup, req, "never confirmed").await;
        assert_eq!(agent(&sup, &id).await, root);
        let mut app = request(&sup, &id, Terminal).await;
        app.allow_unknown = false;
        let err = sup.replace_agent(app).await.unwrap_err();
        assert!(
            matches!(&err, ReplaceFailure::Refused(reason) if reason.is::<super::super::replace::NeedsUnknownConsent>()),
            "{err:?}"
        );
        assert_eq!(agent(&sup, &id).await, root);
        let reply = sup
            .replace_agent(request(&sup, &id, Terminal).await)
            .await
            .unwrap();
        assert_eq!(reply.id, id);
        assert_eq!(root.recheck().unwrap(), None);
        assert_ne!(
            ready(&sup, &id, Terminal).await.agent_instance,
            entry.agent_instance
        );
    }
}

/// A runtime can reject the saved socket even for a confirmed launch.
/// Its tag rules out an agent's request over a different agent and
/// everyone's request over a tab. Give the child both agent markers
/// so checking the tag only at shutdown would already have killed it.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_checks_the_tag_the_chat_runtime_already_refused_before_sweeping() {
    use crate::direct_agent::runtime::Stopped;
    use crate::hosts::{self, HostRole, HostTag};

    for (role, stopped, reason) in [
        (
            HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
            Stopped::OtherAgent { generation: 1 },
            "Another agent",
        ),
        (
            HostRole::Tab {
                tab_id: "t1".into(),
                scoped: false,
                number: None,
            },
            Stopped::Tab,
            "terminal tab",
        ),
    ] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let tag = HostTag {
            session_id: id.clone(),
            created_ns: 1,
            role,
        };
        let socket = hosts::spawn::spawn_agent_host_tagged_with(
            &hosts::test_program::unit_test_host_program(),
            state.path(),
            hosts::AgentChildSpec {
                argv: vec!["/bin/sleep".into(), "600".into()],
                cwd: state.path().into(),
                env: [
                    crate::launch::SESSION_ID_ENV_VAR,
                    crate::launch::AGENT_ID_ENV_VAR,
                ]
                .map(|key| (key.into(), id.as_str().into()))
                .into(),
                journal_cap: hosts::DEFAULT_AGENT_JOURNAL_CAP,
                initial_checkpoint: None,
            },
            tag.encode().unwrap(),
        )
        .await
        .unwrap()
        .socket;
        let info = agent_host_info(&socket).await;
        assert!(info.child_exit.is_none());
        let child = HostProcess::current(info.child_pid).unwrap();
        let record = write_agent_launch_record(&state, &id, 1, &socket);
        let mut row = direct_row(&id, 1);
        row.cwd = state.path().to_str().unwrap().into();
        row.terminal_address = socket.file_name().unwrap().to_str().unwrap().into();
        row.outcome = LastOutcome::Running;
        row.agent_instance = Some("current".into());
        row.launch_scoped = false;
        super::host_terminals::store_row(&state, row).await;
        let sup = supervisor(&state, scopeless_seams()).await;
        let runtime = published_runtime(&sup, &id).await;
        until(&runtime, "the wrong tag at the confirmed address", |s| {
            s.stopped_for_good() == Some(stopped)
        })
        .await;
        let req = if stopped == Stopped::Tab {
            request(&sup, &id, Terminal).await
        } else {
            from_agent(&sup, &id).await
        };
        assert_eq!(child.is_running(), Ok(true));
        assert!(record.exists());
        refused(&sup, req, reason).await;
        assert_eq!(child.is_running(), Ok(true));
        assert!(record.exists());
    }
}

/// A record found after startup can contradict a confirmed launch.
/// A silent host of the other kind can't belong to that agent, and a
/// later host of the same kind can't prove that it does. Leave both
/// the unresponsive host and the original agent for the app to resolve.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn agent_replace_refuses_a_silent_competing_launch() {
    use super::host_terminals::{AgentTerminal, ended_starter};

    for (old, other) in super::replace::PAIRS {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, old).await;
        let root = agent(&sup, &id).await;
        let req = from_agent(&sup, &id).await;
        let generation = req.expected_generation + i64::from(old == other);
        let (record, host) = match other {
            Chat => {
                let socket = tagged_agent_host(state.path(), &id, generation).await;
                let info = agent_host_info(&socket).await;
                assert!(info.child_exit.is_none());
                (
                    write_agent_launch_record(&state, &id, generation, &socket),
                    HostProcess::current(info.host_pid).unwrap(),
                )
            }
            Terminal => {
                let peer =
                    AgentTerminal::for_session(&state, &id, generation, "other", false).await;
                (
                    write_terminal_launch_record(
                        &state,
                        &id,
                        generation,
                        &peer.socket,
                        ended_starter(),
                    ),
                    peer.host,
                )
            }
        };
        let _frozen = HeldStopped::stop(host.pid).await;
        assert!(record.exists());
        assert_eq!(agent(&sup, &id).await, root);
        refused(&sup, req, "another agent may have used it").await;
        assert_eq!(host.is_running(), Ok(true));
        assert_eq!(agent(&sup, &id).await, root);
        assert!(record.exists());
    }
}

/// A starter can still launch an agent even with nothing at its socket.
/// Refuse before fencing it, for either record format. The identical
/// starter recorded for a tab must survive a successful replacement.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn agent_replace_checks_only_agent_starters() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let id = create(&sup, Terminal).await;
    let root = agent(&sup, &id).await;
    let req = from_agent(&sup, &id).await;
    let (starter, _child, _ends) = waiting_starter();
    let generation = req.expected_generation + 1;
    let socket = HostName::random()
        .unwrap()
        .socket_in(&crate::hosts::hosts_dir(state.path()));
    for surface in [Terminal, Chat] {
        let path = match surface {
            Terminal => write_terminal_launch_record(&state, &id, generation, &socket, starter),
            Chat => write_waiting_launch_record(&state, &id, generation, starter),
        };
        let record = std::fs::read(&path).unwrap();
        assert_eq!(starter.is_running(), Ok(true));
        refused(&sup, req.clone(), "startup process").await;
        assert_eq!(agent(&sup, &id).await, root);
        assert_eq!(starter.is_running(), Ok(true));
        assert_eq!(std::fs::read(&path).unwrap(), record);
        std::fs::remove_file(path).unwrap();
    }

    let path = crate::launch::tab_host_record_path(state.path(), &id, "t1");
    let record = super::super::host_launch::LaunchHostRecord {
        socket: HostName::random().unwrap(),
        starter,
    }
    .encode();
    std::fs::write(&path, &record).unwrap();
    assert_eq!(starter.is_running(), Ok(true));
    assert_eq!(sup.replace_agent(req).await.unwrap().id, id);
    assert_eq!(root.recheck().unwrap(), None);
    assert_eq!(starter.is_running(), Ok(true));
    assert_eq!(std::fs::read_to_string(path).unwrap(), record);
}

/// Leave capture entirely to the supervisor. The usual replacement
/// fixture seeds a conversation, which would always block a batch.
pub(super) async fn before_capture(
    sup: &Arc<Supervisor>,
    surface: Surface,
) -> (String, ReplaceRequest) {
    let id = sup
        .create_session(
            CreateInputs {
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                extra_instructions: None,
                named_start: None,
                cwd: sup.state_dir.to_str().unwrap(),
                github_checkout: None,
                launch: launch(surface),
                title: None,
                cols: 80,
                rows: 24,
            },
            None,
        )
        .await
        .unwrap()
        .id;
    ready(sup, &id, surface).await;
    assert!(
        sup.store
            .session(&id)
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .is_none()
    );
    let mut req = request(sup, &id, Terminal).await;
    req.source = Source::Bulk;
    (id, req)
}

/// An unsaved conversation, an uncheckable one and a saved Codex thread
/// each need individual attention. A batch can't authorize ignoring a
/// report or opening a thread without asking about its goal.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn bulk_refuses_an_unsaved_or_unverifiable_conversation() {
    let state = StateDir::new();
    let sup = supervisor(&state, scopeless_seams()).await;
    let (id, req) = before_capture(&sup, Chat).await;
    let root = agent(&sup, &id).await;
    let entry = sup.sessions.lock().await[&id].clone();
    let direct = entry.direct.as_ref().unwrap();
    let conversation = direct.reading().conversation.unwrap();
    // As after an attempt the runtime won't repeat. Without this,
    // admission itself could save the conversation and offer Resume.
    assert!(direct.first_commit_attempt(&conversation));
    refused(&sup, req, "hasn't saved").await;
    assert_eq!(agent(&sup, &id).await, root);

    // No runtime survived. A durable Codex capture still requires a
    // goal inspection, and a chat last known running can't be verified.
    for goal in [false, true] {
        let mut row = direct_row(&uuid::Uuid::new_v4().to_string(), 1);
        row.cwd = state.path().to_str().unwrap().into();
        row.outcome = LastOutcome::Running;
        row.launch_scoped = false;
        if goal {
            row.launch = codex_direct_launch(None);
            row.captured_conversation = Some("root".into());
        }
        sup.store.insert_session(row.clone(), None).await.unwrap();
        sup.publish_retained_stored_session(&row, false, None).await;
        let mut req = request(&sup, &row.id, Terminal).await;
        req.source = Source::Bulk;
        refused(
            &sup,
            req,
            if goal {
                "check its goal"
            } else {
                "couldn't verify"
            },
        )
        .await;
    }
}

/// The lifecycle lock doesn't prevent a hook from reporting a first
/// conversation. Deliver it inside the wait for an unfinished launch.
/// The second check must commit it and leave the original host in place.
/// Without a report the same ended session is eligible, even when the
/// supervisor can't tell whether it found all the tabs.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn bulk_rechecks_the_first_conversation_during_settlement() {
    for late in [false, true] {
        let state = StateDir::new();
        let (starter, child, _ends) = waiting_starter();
        let pending: Arc<OnceLock<(String, crate::hook_report::HookReport)>> = Arc::default();
        let mut seams = scopeless_seams();
        seams.faults.launch_starter_waiting = Some(Arc::new({
            let pending = pending.clone();
            let dir = state.path().to_owned();
            move || {
                let (id, report) = pending.get().unwrap();
                if late {
                    crate::hook_report::write_report(&dir, id, report).unwrap();
                }
                end_child(&child);
            }
        }));
        let sup = supervisor(&state, seams).await;
        let (id, mut req) = before_capture(&sup, Terminal).await;
        let root = agent(&sup, &id).await;
        refused(&sup, req.clone(), "can't confirm this session has ended").await;
        assert_eq!(agent(&sup, &id).await, root);
        // The hook snapshots the ancestry while the agent still runs,
        // but its file can become visible after that process exited.
        let report = recorded_report(
            farhelm_proto::ReportVendor::Goose,
            TEST_CONVERSATION.into(),
            "startup",
            Some(ProcessIdentity::read(root.pid).unwrap()),
        );
        assert!(pending.set((id.clone(), report)).is_ok());
        let tab = sup.open_tab(&id).await.unwrap();
        let shell = sup.tab_host_for_test(&id, &tab.id).await.unwrap();
        wait_for(&shell, "tab started", |h| {
            h.screen_tail(1024).contains("tab-")
        })
        .await;
        let shell_root = shell.live_root().unwrap().unwrap();
        end_agent(&sup, &id, root).await;
        assert_eq!(listed(&sup, &id).await.bulk_replace_refusal(None), None);
        req.consent = Consent::Ended;
        let entry = sup.sessions.lock().await[&id].clone();
        let old = entry.terminal.as_ref().unwrap().socket().to_owned();
        assert!(old.exists());
        if !late {
            // The tab check hid a known exit from the list. Replace
            // has no reason to wait for the next tab recovery pass.
            entry.session.unread_tabs.store(true, Ordering::Release);
            assert_eq!(listed(&sup, &id).await.status, SessionStatus::Unknown);
        } else {
            // A report directory that can't be listed isn't an empty
            // inbox. The session is eligible again once it's readable.
            let reports = crate::hook_report::session_dir(state.path(), &id).unwrap();
            std::fs::create_dir_all(reports.parent().unwrap()).unwrap();
            std::fs::write(&reports, "not a directory").unwrap();
            assert!(reports.is_file());
            refused(&sup, req.clone(), "couldn't check whether").await;
            std::fs::remove_file(reports).unwrap();
        }
        write_waiting_launch_record(&state, &id, req.expected_generation + 1, starter);
        assert_eq!(starter.is_running(), Ok(true));
        if late {
            refused(&sup, req.clone(), "can now resume").await;
            assert_eq!(listed(&sup, &id).await.restart_offer, RestartOffer::Resume);
            assert_eq!(
                sup.store
                    .session(&id)
                    .await
                    .unwrap()
                    .unwrap()
                    .captured_conversation
                    .as_deref(),
                Some(TEST_CONVERSATION)
            );
            // A request made after capture must refuse at admission too.
            refused(&sup, req, "can now resume").await;
            assert!(old.exists());
        } else {
            assert_eq!(sup.replace_agent(req).await.unwrap().id, id);
            ready(&sup, &id, Terminal).await;
            assert!(!old.exists());
        }
        assert_eq!(starter.is_running(), Ok(false));
        assert_eq!(shell_root.recheck().unwrap(), Some(shell_root));
        assert_eq!(listed(&sup, &id).await.tabs, [tab]);
    }
}
