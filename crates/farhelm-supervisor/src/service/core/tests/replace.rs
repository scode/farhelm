//! Real terminal and chat hosts on either side of an in-place Replace.
//! The shim stands in for the agent. The supervisor still prepares the
//! launch, drives the host and decides which process trees to stop.

use super::super::relaunch::ReplaceFailure;
use super::super::replace::{Consent, ReplaceRequest, Source};
use super::direct_agents::{direct_row, executable, select_pro, with_models};
use super::host_terminals::wait_for;
use super::*;
use crate::direct_agent::runtime::Link;
use crate::direct_agent::runtime::tests::{SH_AGENT, said, transcript_of, until};
use crate::hosts::Liveness;
use crate::hosts::terminal::ProcessRoot;
use crate::service::listing::list_all;
use farhelm_terminal_emulator::alacritty_terminal::grid::Dimensions as _;
use tokio::sync::Notify;

/// The two host protocols. Use the same pair of stand-ins for every
/// transition so only the direction and the fault under test vary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Surface {
    Terminal,
    Chat,
}

use Surface::{Chat, Terminal};

pub(super) const PAIRS: [(Surface, Surface); 4] = [
    (Terminal, Terminal),
    (Terminal, Chat),
    (Chat, Terminal),
    (Chat, Chat),
];

/// Both stand-ins can resume. The terminal leaves the selected ID in
/// the launch spec so the test can inspect the actual resume command.
pub(super) fn launch(surface: Surface) -> SessionLaunch {
    match surface {
        Terminal => declared_command(
            "agent {farhelm_args}",
            LaunchHarness::Goose,
            Some("agent {conversation} {farhelm_args}"),
        ),
        Chat => direct_row("unused", 0).launch,
    }
}

/// A new chat takes the shim's pid as its conversation ID. Loading one
/// keeps the requested ID. Otherwise a Restart that started fresh would
/// look just like a resume. A tab and a terminal each serve one stable
/// process that reports its pid and waits for input.
pub(super) async fn supervisor(state: &StateDir, seams: SupervisorSeams) -> Arc<Supervisor> {
    let agent = with_models(SH_AGENT).replace("session=s1", "session=$$");
    let shim = state.path().join("replacement-agent");
    if !shim.try_exists().unwrap() {
        executable(
            state,
            "replacement-agent",
            &format!(
                r#"
if [ "$2" = tab-shell ]; then
    echo tab-$$
    while read -r word; do echo "tab-$$-$word"; done
    exit
fi
if [ -t 0 ]; then
    # An exit with an unconsumed spec means the login shell failed.
    # Keep what reached this shim for the resume assertion.
    mv "$3" "$3.consumed" || exit 1
    echo terminal-$$
    while read -r word; do
        echo "old-history-$$"
        i=0
        while [ "$i" -lt 32 ]; do echo line; i=$((i+1)); done
        echo history-ready terminal-$$
    done
    exit
fi
{agent}
"#
            ),
        );
    }
    let sup = Supervisor::new_with_seams(state.path(), shim, SupervisorTimeouts::default(), seams)
        .await
        .unwrap();
    assert!(sup.owns_state_dir());
    sup
}

/// Wait for the program, including the chat protocol handshake. Host
/// startup alone can succeed before the agent has read anything.
pub(super) async fn ready(sup: &Supervisor, id: &str, surface: Surface) -> Arc<SessionEntry> {
    let entry = sup.sessions.lock().await[id].clone();
    match surface {
        Terminal => {
            assert!(entry.direct.is_none());
            let host = entry.terminal.as_ref().unwrap();
            wait_for(host, "terminal shim", |host| {
                host.screen_tail(1024).contains("terminal-")
            })
            .await;
        }
        Chat => {
            assert!(entry.terminal.is_none());
            let runtime = entry.direct.as_ref().unwrap();
            until(runtime, "idle chat", |s| {
                s.link == Link::Connected && s.session_status() == SessionStatus::Idle
            })
            .await;
            // Chat runs the stand-in at the agent-stdio step, before
            // the login shell would pass the spec path to the real
            // shim. Consume it here so a subsequent exit cannot look
            // like a shell failure. Adoption can revisit the same run.
            let files = LaunchArtifacts::for_launch(&sup.state_dir, id, entry.generation);
            if let Err(error) = std::fs::remove_file(files.spec()) {
                assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
            }
        }
    }
    entry
}

/// Use the runtime's pinned identity. Closing the socket alone does
/// not establish that the agent stopped.
pub(super) async fn agent(sup: &Supervisor, id: &str) -> ProcessRoot {
    let entry = sup.sessions.lock().await[id].clone();
    let root = match &entry.direct {
        Some(runtime) => runtime.pinned_child_root().unwrap().unwrap(),
        None => entry
            .terminal
            .as_ref()
            .unwrap()
            .live_root()
            .unwrap()
            .unwrap(),
    };
    assert_eq!(root.recheck().unwrap(), Some(root));
    root
}

/// Count the rows the program actually scrolled off the screen.
/// The host's scrollback_lines setting is the configured allowance.
async fn history_rows(host: &crate::hosts::HostTerminal) -> usize {
    host.read(|emulator| emulator.term().grid().history_size())
        .await
        .unwrap()
}

/// Use the same Create path for a clean comparison row and the agent
/// whose history the test will populate.
async fn start(sup: &Supervisor, surface: Surface, title: &str, prompt: Option<String>) -> String {
    sup.create_session(
        CreateInputs {
            setup_persistent_hooks: false,
            synthetic_prompt: false,
            prompt,
            extra_instructions: None,
            named_start: None,
            cwd: sup.state_dir.to_str().unwrap(),
            github_checkout: None,
            launch: launch(surface),
            title: Some(title.into()),
            cols: 91,
            rows: 21,
        },
        None,
    )
    .await
    .unwrap()
    .id
}

/// Start a resumable agent with something in its history. Without a
/// ticker the fixture must explicitly commit the ACP conversation.
pub(super) async fn create(sup: &Arc<Supervisor>, surface: Surface) -> String {
    let prompt = (surface == Chat).then(|| "old-message".into());
    let id = start(sup, surface, "old title", prompt).await;
    let entry = ready(sup, &id, surface).await;
    let root = agent(sup, &id).await;
    match surface {
        Terminal => {
            let host = entry.terminal.as_ref().unwrap();
            host.send_input(b"scroll\r").await.unwrap();
            wait_for(host, "old scrollback", |host| {
                host.screen_tail(1024).contains("history-ready")
            })
            .await;
            assert!(history_rows(host).await > 0);
            sup.record_conversation_for_test(&id, "old-terminal").await;
        }
        Chat => {
            let runtime = entry.direct.as_ref().unwrap();
            assert_eq!(runtime.reading().conversation, Some(root.pid.to_string()));
            assert!(said(&transcript_of(&runtime.attach().unwrap().0)).contains("echo"));
            sup.commit_direct_conversation(&entry).await;
        }
    }
    assert!(
        sup.store
            .session(&id)
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .is_some()
    );
    id
}

/// An app request approved against the currently published agent.
/// Tests can hold this across another operation to exercise stale consent.
pub(super) async fn request(sup: &Arc<Supervisor>, id: &str, next: Surface) -> ReplaceRequest {
    let entry = sup.sessions.lock().await[id].clone();
    ReplaceRequest {
        session_id: id.into(),
        expected_generation: entry.generation,
        expected_agent_instance: entry.agent_instance.clone(),
        expected_launch: entry.info.launch.clone(),
        launch: Some(launch(next)),
        named_start: None,
        goal_consent: None,
        prompt: None,
        synthetic_prompt: false,
        title: Some("new title".into()),
        extra_instructions: None,
        setup_persistent_hooks: false,
        consent: Consent::Always,
        allow_unknown: true,
        failed_run: None,
        approved_cwd: None,
        source: Source::App,
    }
}

/// A terminal missed during startup can later claim the same launch
/// as the one the supervisor holds. Even unconditional consent must
/// leave both running. The one record cannot account for both hosts.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_refuses_a_second_terminal_at_the_held_launch() {
    use super::direct_agents::write_terminal_launch_record;
    use super::host_terminals::{AgentTerminal, ended_starter, host_row, store_row};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let first = AgentTerminal::for_session(&state, &id, 0, "same", false).await;
    let mut row = host_row(&id, &first.socket);
    row.agent_instance = Some("same".into());
    store_row(&state, row).await;
    let sup = supervisor(&state, scopeless_seams()).await;
    // Give both terminals the same agent ID. Checking for a different
    // agent at the current generation cannot catch this conflict.
    let second = AgentTerminal::for_session(&state, &id, 0, "same", false).await;
    assert_ne!(first.socket, second.socket);
    let record = write_terminal_launch_record(&state, &id, 0, &second.socket, ended_starter());
    let req = request(&sup, &id, Terminal).await;
    assert_eq!(req.expected_generation, 0);
    assert_eq!(agent(&sup, &id).await, first.child.unwrap());
    second.assert_running(true);
    super::replace_checks::refused(&sup, req, "two terminals for the same launch").await;
    first.assert_running(true);
    second.assert_running(true);
    assert!(record.exists());
}

/// The session must remain visible exactly once, including while
/// Replace has the terminal's entry off the map.
pub(super) async fn listed(sup: &Supervisor, id: &str) -> SessionInfo {
    let mut rows = list_all(sup).await.unwrap().sessions;
    assert_eq!(rows.len(), 1);
    let row = rows.pop().unwrap();
    assert_eq!(row.id, id);
    row
}

/// Freeze publication after the claim. SQLite already has the notice,
/// and a listing at that point must still show the original history.
#[derive(Default)]
struct Window {
    reached: Notify,
    release: Notify,
}

impl Window {
    fn install(seams: &mut SupervisorSeams) -> Arc<Self> {
        let window = Arc::new(Self::default());
        let held = window.clone();
        seams.faults.restart_window_gate = Some(Arc::new(move || {
            let held = held.clone();
            Box::pin(async move {
                held.reached.notify_one();
                held.release.notified().await;
            })
        }));
        window
    }

    /// Prove the old program is gone *before* a new host can start.
    /// Both List and a retry of Create must still describe the old
    /// launch, including the notices that undo would put back.
    /// A second warning on a failed attempt makes undo restore two
    /// evictions. Removing the conversation notice alone would lose both.
    async fn replace(
        &self,
        sup: &Arc<Supervisor>,
        old: &StoredSession,
        root: ProcessRoot,
        next: Surface,
        failing: bool,
    ) -> Result<SessionInfo, ReplaceFailure> {
        let id = &old.id;
        let before = listed(sup, id).await;
        let mut request = request(sup, id, next).await;
        if root.recheck().unwrap().is_none() {
            request.consent = Consent::Ended;
        }
        let replace = sup.replace_agent(request);
        tokio::pin!(replace);
        tokio::time::timeout(Duration::from_secs(30), async {
            tokio::select! {
                ()=self.reached.notified()=>{}
                done=&mut replace=>panic!("Replace ended before the claim: {done:?}"),
            }
            assert_eq!(root.recheck().unwrap(), None);
            let row = sup.store.session(id).await.unwrap().unwrap();
            assert_eq!(row.generation, old.generation + 1);
            assert_eq!(row.captured_conversation, None);
            assert!(row.agent_instance.is_some());
            assert_ne!(row.agent_instance, old.agent_instance);
            assert_eq!(row.outcome, LastOutcome::Launching);
            assert_eq!(sup.saved_direct_config_for_test(id), None);
            let notices = sup.store.session_notifications(id).await.unwrap();
            assert_eq!(
                notices[0].dropped_conversation_id,
                old.captured_conversation
            );
            if failing {
                assert!(
                    sup.store
                        .record_session_notification(
                            id,
                            row.generation,
                            "hook_not_added",
                            "new warning",
                            100,
                            false
                        )
                        .await
                        .unwrap()
                );
                let now = sup.store.session_notifications(id).await.unwrap();
                assert_eq!(now[0].text, "new warning");
                assert_eq!(now[1], notices[0]);
            }
            sup.reload_notification_cell(id).await;
            let during = listed(sup, id).await;
            assert_eq!(during.notifications, before.notifications);
            assert_eq!(during.title, before.title);
            assert_eq!(during.tabs, before.tabs);
            // Retry the original Create while the row and notification
            // already name the provisional launch. Waiting for the
            // lifecycle lock would deadlock against this gate.
            let replay = sup
                .replay_created_session(&Reservation {
                    intent_key: "already-created".into(),
                    fingerprint: String::new(),
                    session_id: id.clone(),
                    dedup_scope: crate::store::DedupScope::SessionLifetime,
                    outcome: ReservationOutcome::Created,
                })
                .await
                .unwrap();
            assert_eq!(replay.agent_instance, old.agent_instance);
            assert_eq!(replay.launch_order, during.launch_order);
            assert_eq!(replay.launch, during.launch);
            assert_eq!(replay.title, during.title);
            assert_eq!(replay.notifications, during.notifications);
            assert_eq!(replay.tabs, during.tabs);
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "Replace window timed out for {id}, old agent {:?}",
                root.recheck()
            )
        });
        self.release.notify_one();
        replace.await
    }
}

/// Check the identity of a running tab and make that same shell answer
/// fresh input. Reading its screen alone can succeed with an exited shell.
async fn check_tab(sup: &Supervisor, id: &str, tab: &TabInfo, root: ProcessRoot, word: &str) {
    let shell = sup.tab_host_for_test(id, &tab.id).await.unwrap();
    assert_eq!(shell.live_root().unwrap(), Some(root));
    shell
        .send_input(format!("{word}\r").as_bytes())
        .await
        .unwrap();
    let response = format!("tab-{}-{word}", root.pid);
    wait_for(&shell, "the original shell to answer", |h| {
        h.screen_tail(1024).contains(&response)
    })
    .await;
    assert_eq!(
        listed(sup, id).await.tabs.as_slice(),
        std::slice::from_ref(tab)
    );
}

/// Simulate an agent that has ended on its own. Stop would also remove
/// the session's tabs and obscure which processes Replace left alone.
pub(super) async fn end_agent(sup: &Supervisor, id: &str, root: ProcessRoot) {
    let entry = sup.sessions.lock().await[id].clone();
    assert_eq!(root.recheck().unwrap(), Some(root));
    // SAFETY: the pid is the child this fixture just verified.
    assert_eq!(
        unsafe { libc::kill(root.pid.try_into().unwrap(), libc::SIGTERM) },
        0
    );
    wait_for_exit(&entry).await;
    sup.reconcile_for_test().await;
    let outcome = sup.store.session(id).await.unwrap().unwrap().outcome;
    assert!(matches!(outcome, LastOutcome::Exited { .. }), "{outcome:?}");
}

/// An undo can reopen a chat before it has replayed the old exit.
async fn wait_for_exit(entry: &SessionEntry) {
    if let Some(runtime) = &entry.direct {
        until(runtime, "the previous agent's exit", |s| {
            s.link == Link::Connected && s.core.as_ref().is_some_and(|c| c.exit.is_some())
        })
        .await;
    } else {
        wait_for(
            entry.terminal.as_ref().unwrap(),
            "the terminal program's exit",
            |h| matches!(h.liveness(), Liveness::Exited { .. }),
        )
        .await;
    }
}

/// A second supervisor must find this same program without help from
/// the first one's map. Don't rewrite the shim while it is still in use.
pub(super) async fn reload(state: &StateDir, sup: Arc<Supervisor>) -> Arc<Supervisor> {
    sup.stop_in_order_for_test().await;
    drop(sup);
    supervisor(state, scopeless_seams()).await
}

/// Disconnect after the generation claim and let the real connection
/// reap its reply waiter. Only then release the launch. If the waiter
/// owned the mutation, the old agent would be gone and the row left
/// launching with no host.
#[farhelm_testtrace::test]
async fn replacement_finishes_after_the_connection_has_closed() {
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use farhelm_proto::{ReplaceAgentRequest, ReplaceConsent, ReplaceOutcome, ReplaceSource};

    let state = StateDir::new();
    let mut seams = scopeless_seams();
    let window = Window::install(&mut seams);
    let sup = supervisor(&state, seams).await;
    let id = create(&sup, Terminal).await;
    let old = agent(&sup, &id).await;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    let request = |req_id, expected_generation| ControlMsg::ReplaceAgent {
        req_id,
        request: Box::new(ReplaceAgentRequest {
            session_id: id.clone(),
            expected_generation,
            expected_agent_instance: row.agent_instance.clone(),
            expected_launch: row.launch.clone(),
            launch: Some(launch(Terminal)),
            named_start: None,
            goal_consent: None,
            prompt: None,
            synthetic_prompt: false,
            title: Some("new title".into()),
            extra_instructions: None,
            setup_persistent_hooks: false,
            consent: ReplaceConsent::Always,
            allow_unknown: true,
            failed_run: None,
            approved_cwd: None,
            source: ReplaceSource::App,
        }),
    };
    let (client, server) = tokio::io::duplex(1 << 20);
    let mut connection = Box::pin(crate::service::connection::handle_connection(
        sup.clone(),
        server,
    ));
    let (read, write) = tokio::io::split(client);
    let mut reader = FrameReader::new(read);
    let mut writer = FrameWriter::new(write);
    let submit = async {
        handshake(&mut reader, &mut writer, "helm").await.unwrap();
        // The stale request must give a correlated reply without
        // touching the process. The next one can use the same reader.
        writer
            .write_control(&request(1, row.generation + 1))
            .await
            .unwrap();
        let reply = loop {
            let frame = reader.read_frame().await.unwrap().unwrap();
            let reply = parse_control(&frame).unwrap();
            if !matches!(reply, ControlMsg::SessionsChanged) {
                break reply;
            }
        };
        assert!(
            matches!(
                reply,
                ControlMsg::AgentReplaced {
                    req_id: 1,
                    outcome: ReplaceOutcome::Refused {
                        needs_unknown_consent: false,
                        ..
                    },
                }
            ),
            "{reply:?}"
        );
        assert_eq!(old.recheck(), Ok(Some(old)));
        writer
            .write_control(&request(2, row.generation))
            .await
            .unwrap();
        window.reached.notified().await;
    };
    tokio::select! {
        result = &mut connection => panic!("connection closed before claim: {result:?}"),
        result = tokio::time::timeout(Duration::from_secs(30), submit) => {
            result.unwrap_or_else(|_| panic!("claim timed out, old agent {:?}", old.recheck()));
        }
    }
    assert_eq!(old.recheck(), Ok(None));
    assert!(sup.lifecycle_locks.claimed_for_test(&id));
    drop((reader, writer));
    // No host work is needed until release. Let Tokio advance through
    // the shutdown grace while the connection drains its tasks.
    tokio::time::pause();
    let closed = tokio::time::timeout(Duration::from_secs(60), connection).await;
    tokio::time::resume();
    closed
        .expect("connection still draining at the launch gate")
        .unwrap();
    assert!(sup.lifecycle_locks.claimed_for_test(&id));
    window.release.notify_one();
    let settled = tokio::time::timeout(Duration::from_secs(30), sup.lifecycle_locks.claim(&id))
        .await
        .unwrap_or_else(|_| panic!("launch didn't settle, old agent {:?}", old.recheck()));
    drop(settled);
    fresh(&sup, &id, Terminal).await;
    let current = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(current.generation, row.generation + 1);
    assert_ne!(current.agent_instance, row.agent_instance);
    assert_eq!(current.title, "new title");
    assert_eq!(current.outcome, LastOutcome::Running);
}

/// No previous terminal output or chat turns should be visible, even
/// if both agents use exactly the same launch settings.
pub(super) async fn fresh(sup: &Supervisor, id: &str, next: Surface) -> ProcessRoot {
    let entry = ready(sup, id, next).await;
    let root = agent(sup, id).await;
    assert!(!listed(sup, id).await.restart_settling);
    assert_eq!(sup.saved_direct_config_for_test(id), None);
    match next {
        Terminal => {
            let host = entry.terminal.as_ref().unwrap();
            assert!(
                host.screen_tail(1024)
                    .contains(&format!("terminal-{}", root.pid))
            );
            assert_eq!(history_rows(host).await, 0);
            assert_eq!(
                listed(sup, id).await.restart_offer,
                RestartOffer::NotCaptured
            );
        }
        Chat => {
            let runtime = entry.direct.as_ref().unwrap();
            assert_eq!(runtime.reading().conversation, Some(root.pid.to_string()));
            let (snapshot, _, _, prompts) = runtime.attach().unwrap();
            assert!(said(&transcript_of(&snapshot)).is_empty());
            for message in prompts {
                let farhelm_proto::direct_agent::DirectAgentOutput::Prompts {
                    record,
                    undelivered,
                    ..
                } = message
                else {
                    panic!("expected prompt history")
                };
                assert!(record.is_empty() && undelivered.is_empty());
            }
        }
    }
    root
}

/// The store's ordinary projection omits the credential and some of the
/// launch's authorization. Read the table itself, including future columns.
fn columns(
    sup: &Supervisor,
    id: &str,
) -> std::collections::HashMap<String, rusqlite::types::Value> {
    rusqlite::Connection::open(sup.state_dir.join("supervisor.db"))
        .unwrap()
        .query_row("SELECT * FROM sessions WHERE id = ?1", [id], |row| {
            row.as_ref()
                .column_names()
                .into_iter()
                .map(|name| Ok((name.to_owned(), row.get(name)?)))
                .collect()
        })
        .unwrap()
}

/// The store test compares claims. Compare the two fully started agents
/// too, since Create and Replace prepare and confirm their own launches.
/// No ticker has committed the new chat's conversation in either case.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replacement_matches_create_in_every_session_column() {
    use rusqlite::types::Value;
    for (old, next) in PAIRS {
        let state = StateDir::new();
        let sup = supervisor(&state, scopeless_seams()).await;
        let id = create(&sup, old).await;
        let before = columns(&sup, &id);
        sup.replace_agent(request(&sup, &id, next).await)
            .await
            .unwrap();
        let entry = ready(&sup, &id, next).await;
        let replaced = columns(&sup, &id);
        let other = start(&sup, next, "new title", None).await;
        let fresh = ready(&sup, &other, next).await;
        let created = columns(&sup, &other);
        assert_eq!(
            created["terminal_address"],
            Value::Text(fresh.recorded_address().unwrap())
        );
        assert_eq!(created["agent_instance"], Value::Null);
        assert_eq!(before["generation"], Value::Integer(0));
        for (name, value) in &replaced {
            let expected = match name.as_str() {
                "id"
                | "created_at"
                | "creation_seq"
                | "session_token"
                | "fresh_checkout_id"
                | "cwd"
                | "canonical_cwd"
                | "last_activity_at"
                | "last_work_started_at" => &before[name],
                "generation" => &Value::Integer(1),
                "agent_instance" => &Value::Text(entry.agent_instance.clone().unwrap()),
                "terminal_address" => &Value::Text(entry.recorded_address().unwrap()),
                _ => &created[name],
            };
            // A failure on session_token must keep the credential out of the log.
            assert!(value == expected, "{old:?} to {next:?}: sessions.{name}");
        }
    }
}

/// Stand in for the terminal shim's profile and the record naming it.
/// A missing record alone wouldn't prove the supervisor unlinked the file.
pub(super) fn leave_profile(state: &StateDir, artifacts: &LaunchArtifacts) -> PathBuf {
    let profile = state.path().join("farhelm-old.config.toml");
    std::fs::write(&profile, b"").unwrap();
    std::fs::write(artifacts.profile_record(), profile.to_str().unwrap()).unwrap();
    assert!(profile.is_file() && artifacts.profile_record().is_file());
    profile
}

/// Both a live agent and an exited one leave a host behind. It and the
/// old agent's files must go, even when the new agent uses the other
/// host protocol. The tab, credential, files and session identity stay
/// through the change and the next supervisor's adoption. The reply
/// and both supervisors' listings must identify the new agent.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replace_keeps_the_session_and_its_running_tab() {
    for (old, next) in PAIRS {
        for ended in [false, true] {
            let state = StateDir::new();
            let mut seams = scopeless_seams();
            let window = Window::install(&mut seams);
            let sup = supervisor(&state, seams).await;
            let id = create(&sup, old).await;
            let root = agent(&sup, &id).await;
            let before = sup.store.session(&id).await.unwrap().unwrap();
            let token = sup.store.session_token(&id).await.unwrap().unwrap();
            let entry = sup.sessions.lock().await[&id].clone();
            assert_eq!(entry.info.agent_instance, None);
            let old_socket = if let Some(runtime) = &entry.direct {
                select_pro(runtime).await;
                runtime.socket().to_path_buf()
            } else {
                entry.terminal.as_ref().unwrap().socket().to_path_buf()
            };
            let tab = sup.open_tab(&id).await.unwrap();
            let shell = sup.tab_host_for_test(&id, &tab.id).await.unwrap();
            wait_for(&shell, "tab started", |h| {
                h.screen_tail(1024).contains("tab-")
            })
            .await;
            let tab_root = shell.live_root().unwrap().unwrap();
            check_tab(&sup, &id, &tab, tab_root, "before").await;
            if ended {
                end_agent(&sup, &id, root).await;
            } else {
                assert_eq!(root.recheck().unwrap(), Some(root));
            }

            let artifacts = LaunchArtifacts::for_launch(state.path(), &id, before.generation);
            let record = crate::launch::host_record_path(artifacts.host(), sup.boot_tag());
            assert!(record.is_file() && old_socket.exists());
            let profile = leave_profile(&state, &artifacts);
            let attachments = state.path().join("attachments").join(&id);
            std::fs::create_dir_all(&attachments).unwrap();
            let file = attachments.join("draft");
            std::fs::write(&file, b"kept").unwrap();

            let reply = window
                .replace(&sup, &before, root, next, false)
                .await
                .unwrap();
            assert_eq!(reply.id, id);
            assert_eq!(reply.launch, launch(next));
            assert_eq!(reply.title, "new title");
            assert_eq!(reply.tabs.as_slice(), std::slice::from_ref(&tab));
            assert!(!reply.terminal_missing);
            for gone in [
                record.as_path(),
                old_socket.as_path(),
                profile.as_path(),
                artifacts.profile_record(),
            ] {
                assert!(!gone.try_exists().unwrap(), "left {}", gone.display());
            }
            let new_root = fresh(&sup, &id, next).await;
            let new = sup.store.session(&id).await.unwrap().unwrap();
            assert!(new.agent_instance.is_some());
            assert_eq!(reply.agent_instance, new.agent_instance);
            assert_eq!(new.generation, before.generation + 1);
            let current = sup.sessions.lock().await[&id].clone();
            assert_eq!(current.agent_instance, new.agent_instance);
            if let (Some(old), Some(new)) = (&entry.terminal, &current.terminal) {
                assert_eq!(old.size(), new.size());
            }
            check_tab(&sup, &id, &tab, tab_root, "after").await;
            let shown = listed(&sup, &id).await;
            assert_eq!(shown.agent_instance, new.agent_instance);
            assert_eq!(
                shown.notifications[0].dropped_conversation_id,
                before.captured_conversation
            );
            assert_eq!(shown.cwd, before.cwd);
            assert_eq!(shown.title, reply.title);
            assert_eq!(shown.launch, reply.launch);

            let sup = reload(&state, sup).await;
            assert_eq!(fresh(&sup, &id, next).await, new_root);
            let adopted = sup.sessions.lock().await[&id].clone();
            assert_eq!(adopted.agent_instance, new.agent_instance);
            assert_eq!(adopted.info.agent_instance, new.agent_instance);
            assert_eq!(listed(&sup, &id).await.notifications, shown.notifications);
            assert!(sup.store.session_token(&id).await.unwrap().as_ref() == Some(&token));
            assert_eq!(std::fs::read(file).unwrap(), b"kept");
            check_tab(&sup, &id, &tab, tab_root, "reloaded").await;
        }
    }
}

/// A successful Restart must use the selected ID. Check what the
/// terminal's shim was asked to execute, or what the ACP agent confirmed
/// over its protocol. Keeping the ID in SQLite would prove neither.
pub(super) async fn assert_resumes(
    sup: &Arc<Supervisor>,
    id: &str,
    surface: Surface,
    conversation: &str,
) {
    let previous = sup.sessions.lock().await[id].clone();
    assert_eq!(listed(sup, id).await.restart_offer, RestartOffer::Resume);
    sup.restart_session(id, true, None, None).await.unwrap();
    let entry = ready(sup, id, surface).await;
    assert_eq!(entry.agent_instance, previous.agent_instance);
    assert!(entry.generation > previous.generation);
    match surface {
        Chat => assert_eq!(
            entry
                .direct
                .as_ref()
                .unwrap()
                .reading()
                .conversation
                .as_deref(),
            Some(conversation)
        ),
        Terminal => {
            let spec = LaunchArtifacts::for_launch(&sup.state_dir, id, entry.generation);
            let consumed = spec.spec().with_added_extension("consumed");
            let prepared: LaunchSpec =
                serde_json::from_slice(&std::fs::read(consumed).unwrap()).unwrap();
            assert!(prepared.argv.iter().any(|part| part.contains(conversation)));
        }
    }
}

/// The first replacement has an ID of its own. Reusing its settings
/// must still create a different agent. Only Restart should keep the ID
/// and resume its conversation, including after a third, failed Replace.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn replacing_twice_then_restarting_resumes_only_the_last_agent() {
    for (old, next) in PAIRS {
        let state = StateDir::new();
        let (program, starts) = refusable_host_program(&state);
        let mut seams = scopeless_seams();
        seams.host_program = Some(program);
        let sup = supervisor(&state, seams).await;
        let id = create(&sup, old).await;
        sup.replace_agent(request(&sup, &id, next).await)
            .await
            .unwrap();
        fresh(&sup, &id, next).await;
        let first = sup.sessions.lock().await[&id].clone();
        assert!(first.agent_instance.is_some());
        if next == Terminal {
            sup.record_conversation_for_test(&id, "middle-terminal")
                .await;
        } else {
            sup.commit_direct_conversation(&first).await;
        }
        let middle = sup
            .store
            .session(&id)
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .unwrap();
        let mut same = request(&sup, &id, next).await;
        same.launch = None;
        same.title = None;
        sup.replace_agent(same).await.unwrap();
        fresh(&sup, &id, next).await;
        let last = sup.sessions.lock().await[&id].clone();
        assert!(last.agent_instance.is_some());
        assert_ne!(last.agent_instance, first.agent_instance);
        assert_eq!(last.info.title, first.info.title);
        assert_eq!(last.info.launch, first.info.launch);
        if next == Terminal {
            sup.record_conversation_for_test(&id, "last-terminal").await;
        } else {
            sup.commit_direct_conversation(&last).await;
        }
        let conversation = sup
            .store
            .session(&id)
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .unwrap();
        assert_ne!(middle, conversation);
        if old == next {
            assert_resumes(&sup, &id, next, &conversation).await;
            continue;
        }
        // Unlike the original agent, this one has a nonempty ID. An undo
        // that merely clears it would lose Restart's link to this host.
        starts.refuse();
        let err = sup
            .replace_agent(request(&sup, &id, old).await)
            .await
            .unwrap_err();
        assert!(matches!(err, ReplaceFailure::Restored(_)), "{err:?}");
        std::fs::remove_file(&starts.flag).unwrap();
        let restored = sup.sessions.lock().await[&id].clone();
        assert_eq!(restored.agent_instance, last.agent_instance);
        assert_eq!(
            sup.store
                .session(&id)
                .await
                .unwrap()
                .unwrap()
                .agent_instance,
            last.agent_instance
        );
        wait_for_exit(&restored).await;
        assert_resumes(&sup, &id, next, &conversation).await;
    }
}

/// The reopened host still has the original launch number. Force both
/// ticker writes past their caches so a runtime bound to that number
/// would leave the row empty. No ticker runs in this fixture.
async fn check_chat_writes(sup: &Supervisor, entry: &Arc<SessionEntry>, before: &StoredSession) {
    let runtime = entry.direct.as_ref().unwrap();
    let id = &before.id;
    let choice = sup.saved_direct_config_for_test(id).unwrap();
    assert_eq!(runtime.settled_config_overrides().as_ref(), Some(&choice));
    rusqlite::Connection::open(sup.state_dir.join("supervisor.db"))
        .unwrap()
        .execute(
            "UPDATE sessions SET direct_config_overrides=NULL WHERE id=?1",
            [id],
        )
        .unwrap();
    *runtime.committed_config_overrides() = None;
    sup.commit_direct_config_overrides(entry, None)
        .await
        .unwrap();
    assert_eq!(sup.saved_direct_config_for_test(id), Some(choice));

    runtime
        .capture()
        .unwrap()
        .withdraw(|| runtime.is_closed())
        .await
        .unwrap();
    assert_eq!(
        sup.store
            .session(id)
            .await
            .unwrap()
            .unwrap()
            .captured_conversation,
        None
    );
    sup.commit_direct_conversation(entry).await;
    assert_eq!(
        sup.store
            .session(id)
            .await
            .unwrap()
            .unwrap()
            .captured_conversation,
        before.captured_conversation
    );
}

/// The old host has stopped its program. Its history must still be
/// readable and the row must explain who stopped it. Restart must be
/// able to resume it even after the supervisor restarts.
/// A late report or failure from the rejected launch
/// must never overwrite the restored session. A leftover profile still
/// belongs to the session and the next Restart must retire it.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn undo_restores_a_restartable_agent_past_the_failed_launch() {
    for (old, next) in PAIRS {
        for reboot in [false, true] {
            let state = StateDir::new();
            let mut seams = scopeless_seams();
            let (program, starts) = refusable_host_program(&state);
            seams.host_program = Some(program);
            let window = Window::install(&mut seams);
            let sup = supervisor(&state, seams).await;
            let id = create(&sup, old).await;
            let root = agent(&sup, &id).await;
            let before = sup.store.session(&id).await.unwrap().unwrap();
            let original = sup.sessions.lock().await[&id].clone();
            let choice = if let Some(runtime) = &original.direct {
                select_pro(runtime).await;
                Some(runtime.settled_config_overrides().unwrap())
            } else {
                None
            };
            for i in 0..10 {
                assert!(
                    sup.store
                        .record_session_notification(
                            &id,
                            before.generation,
                            &format!("fixture-{i}"),
                            &format!("warning {i}"),
                            i,
                            false
                        )
                        .await
                        .unwrap()
                );
            }
            assert!(sup.reload_notification_cell(&id).await);
            let history = listed(&sup, &id).await.notifications;
            assert_eq!(history.len(), 10);
            starts.refuse();
            let err = window
                .replace(&sup, &before, root, next, true)
                .await
                .unwrap_err();
            let outcome = err.into_outcome();
            assert!(
                matches!(
                    outcome,
                    farhelm_proto::ReplaceOutcome::Restored {
                        restart_offered: true,
                        ..
                    }
                ),
                "{outcome:?}"
            );
            assert_eq!(listed(&sup, &id).await.notifications, history);
            assert_eq!(sup.store.session_notifications(&id).await.unwrap(), history);

            let failed = before.generation + 1;
            assert!(
                !sup.store
                    .record_reported_conversation(&id, failed, "late")
                    .await
                    .unwrap()
            );
            let files = LaunchArtifacts::for_launch(state.path(), &id, failed);
            std::fs::write(files.status(), "injected launch failure").unwrap();
            // Model an unlink failure during unwind. The host record is
            // gone and undo restores a NULL agent ID, so the profile
            // record alone tells Restart there is cleanup left to do.
            let profile = (old == Chat && next == Terminal).then(|| leave_profile(&state, &files));
            let sup = if reboot {
                reload(&state, sup).await
            } else {
                std::fs::remove_file(&starts.flag).unwrap();
                // Restart uses the same gate. Let it proceed immediately.
                window.release.notify_one();
                sup
            };
            let entry = sup.sessions.lock().await[&id].clone();
            wait_for_exit(&entry).await;
            sup.reconcile_for_test().await;
            let row = sup.store.session(&id).await.unwrap().unwrap();
            assert_eq!(row.generation, failed + 1);
            assert_eq!(entry.generation, row.generation);
            assert_eq!(row.agent_instance, before.agent_instance);
            assert_eq!(entry.agent_instance, before.agent_instance);
            assert_eq!(row.title, before.title);
            assert_eq!(row.launch, before.launch);
            assert_eq!(row.terminal_address, before.terminal_address);
            assert_eq!(row.captured_conversation, before.captured_conversation);
            assert_eq!(sup.saved_direct_config_for_test(&id), choice);
            assert!(
                matches!(row.outcome, LastOutcome::Exited { .. }),
                "{:?}",
                row.outcome
            );
            let shown = listed(&sup, &id).await;
            assert_eq!(
                shown.annotation.as_deref(),
                Some(farhelm_proto::STOP_ANNOTATION)
            );
            assert_eq!(shown.title, before.title);
            assert_eq!(shown.launch, before.launch);
            assert_eq!(shown.notifications, history);
            match old {
                Terminal => {
                    let host = entry.terminal.as_ref().unwrap();
                    assert!(host.screen_tail(1024).contains("history-ready"));
                    assert!(history_rows(host).await > 0);
                }
                Chat => {
                    let runtime = entry.direct.as_ref().unwrap();
                    assert!(said(&transcript_of(&runtime.attach().unwrap().0)).contains("echo"));
                    check_chat_writes(&sup, &entry, &before).await;
                }
            }
            if let Some(path) = &profile {
                assert!(row.agent_instance.is_none());
                let host = crate::launch::host_record_path(files.host(), sup.boot_tag());
                assert!(!host.try_exists().unwrap());
                assert!(path.is_file() && files.profile_record().is_file());
            }
            assert_resumes(
                &sup,
                &id,
                old,
                before.captured_conversation.as_deref().unwrap(),
            )
            .await;
            if let Some(path) = profile {
                assert!(!path.try_exists().unwrap());
                assert!(!files.profile_record().try_exists().unwrap());
            }
        }
    }
}
