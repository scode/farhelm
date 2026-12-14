//! Directly integrated agents end to end: a real supervisor running the
//! deterministic fake ACP agent (`farhelm-fixtures fake-acp`) in a real
//! agent host, launched through the real `farhelm` launch shim, and viewed
//! over the supervisor's own protocol as the helm would.
//!
//! The unit tests beside the runtime drive its core with scripted records,
//! and the supervisor's own tests (`service::core::tests::direct_agents`)
//! drive a runtime over a POSIX-sh agent. This suite is the evidence the
//! two halves join up: a create starts the agent host and its protocol
//! survives the launch chain (hold, login shell, shim), the session's
//! lifecycle verbs (Stop, Restart, Delete, a supervisor restart) do what
//! they promise to a direct agent, and the agent's state (its transcript,
//! a pending permission request) is the host's, not the viewer's or the
//! supervisor's.
//!
//! Every test scripts the fake agent through the prompts it sends: each
//! prompt line is a directive (`fake_acp`'s module docs). The fake agent
//! logs every message it receives to a file the test reads, which is how a
//! test tells `session/resume` from `session/load`.
//!
//! ## Layout
//!
//! - The fixture: a launch of the fake agent, its log and a unique marker.
//! - [`DirectViewer`]: one helm-like connection attached to a direct agent's
//!   stream, filing every message by channel.
//! - The tests, grouped by what they cover: streaming and prompts, a fresh
//!   conversation on the running agent (`/clear`), permission
//!   requests across a viewer and a supervisor going away, the launch chain's
//!   isolation of the protocol (under bash, zsh where it is installed, and
//!   the launch scope wrapper where a user manager runs),
//!   output lost while no supervisor reads, Restart (a viewer attached
//!   before a load replay included), Stop and Delete, the startup reclaim of
//!   orphaned agent hosts, and shell tabs beside a direct agent.

use crate::harness::*;
use farhelm_helm::CreateExtras;
use farhelm_proto::direct_agent::{
    DirectAgentInput, DirectAgentOutput, NoticeKind, PermissionOutcome, StopReason, ToolKind,
    ToolOutcome,
};
use farhelm_proto::{
    AgentKind, DetachCode, FailedRun, LaunchHarness, LaunchPermission, LaunchSelection,
    RestartOffer, SessionLaunch, StreamKind,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// How long any single wait in this suite may take. Generous, because each
/// step crosses a forked agent host, a login shell and the launch shim on a
/// runner that may be loaded.
const WAIT_SECS: u64 = 60;

// ---- The fixture -----------------------------------------------------------------

/// One fake ACP agent's launch: its working directory, the file it logs
/// every received message to, and a marker unique to this test that names
/// the agent's protocol session (`--session-id`) and so appears on its
/// command line, where the process checks find it.
struct FakeAcp {
    work: farhelm_teststate::TestDir,
    log: PathBuf,
    marker: String,
}

impl FakeAcp {
    fn new() -> FakeAcp {
        let work = farhelm_teststate::tempdir().expect("agent working directory");
        let log = work.path().join("fake-acp.log");
        FakeAcp {
            work,
            log,
            marker: format!("fh-acp-{}", uuid::Uuid::new_v4()),
        }
    }

    fn cwd(&self) -> String {
        self.work.path().to_string_lossy().into_owned()
    }

    /// The fake agent's own command, with `extra` flags after the fixed ones.
    fn agent_argv(&self, extra: &[&str]) -> Vec<String> {
        let mut argv = vec![
            fixtures_bin().to_string(),
            "fake-acp".to_string(),
            "--log".to_string(),
            self.log.to_string_lossy().into_owned(),
            "--session-id".to_string(),
            self.marker.clone(),
        ];
        argv.extend(extra.iter().map(|flag| flag.to_string()));
        argv
    }

    /// An Antigravity (ACP) agent launch, Guarded, running `start` where
    /// the helm would run `agy acp`: the shape the helm's compiler gives a
    /// direct agent (no `{farhelm_args}`, no resume command).
    fn launch_of(start: Vec<String>) -> SessionLaunch {
        SessionLaunch::Agent {
            custom_reporting: None,
            selection: LaunchSelection {
                custom_agent: None,
                harness: LaunchHarness::AntigravityAcp,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Guarded),
                permission_flags: None,
                wrapper_prefix: None,
                workspace_trust: None,
                container: None,
            },
            start,
            resume: None,
        }
    }

    fn launch(&self, extra: &[&str]) -> SessionLaunch {
        FakeAcp::launch_of(self.agent_argv(extra))
    }

    /// Everything the agent has received so far, one JSON message per line.
    fn received(&self) -> String {
        std::fs::read_to_string(&self.log).unwrap_or_default()
    }

    /// How many messages calling `method` the agent has received.
    fn calls(&self, method: &str) -> usize {
        self.received()
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|message| message["method"] == method)
            .count()
    }

    /// The `sessionId` of each message calling `method` the agent has
    /// received, in order: the conversations it was asked to open.
    fn session_ids(&self, method: &str) -> Vec<String> {
        self.received()
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|message| message["method"] == method)
            .map(|message| {
                message["params"]["sessionId"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }
}

/// Create a direct agent session for `launch` in `fake`'s directory, with
/// `prompt` as its initial prompt.
async fn create(h: &Harness, fake: &FakeAcp, launch: SessionLaunch, prompt: &str) -> SessionInfo {
    let session = h
        .client
        .create_session_with_extras(
            &fake.cwd(),
            launch,
            None,
            100,
            30,
            CreateExtras {
                prompt: Some(prompt.to_string()),
                ..CreateExtras::default()
            },
        )
        .await
        .expect("create the direct agent session");
    assert_eq!(session.agent_kind, AgentKind::AntigravityAcp);
    session
}

/// Wait until session `id` lists with `status`, returning its row.
async fn wait_for_status(h: &Harness, id: &str, status: SessionStatus) -> SessionInfo {
    let what = format!("session {id} listing as {status:?}");
    let rows = wait_for_listing(&h.client, WAIT_SECS, &what, |rows| {
        rows.iter().any(|row| row.id == id && row.status == status)
    })
    .await;
    rows.into_iter()
        .find(|row| row.id == id)
        .expect("the settled row")
}

/// The harness this suite runs on: no launch scopes (the process checks
/// below are about the agent host's tree, and a restarted supervisor must
/// not wait on the user manager; `scopeless_seams` says why).
async fn direct_harness() -> Harness {
    harness_with_seams(SupervisorTimeouts::default(), scopeless_seams()).await
}

/// Restart `h`'s supervisor on its state directory with the same seams.
async fn restart(h: Harness) -> Harness {
    h.restart_supervisor(|state| async move {
        crate::harness::new_supervisor(
            &state,
            farhelm_bin().into(),
            SupervisorTimeouts::default(),
            scopeless_seams(),
        )
        .await
        .expect("the restarted supervisor")
    })
    .await
}

/// Every process whose command line has `marker` as one of its arguments.
fn processes_naming(marker: &str) -> Vec<u32> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir("/proc").expect("read /proc").flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(cmdline) = std::fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        if cmdline
            .split(|byte| *byte == 0)
            .any(|arg| arg == marker.as_bytes())
        {
            found.push(pid);
        }
    }
    found
}

/// The agent host sockets in `state`'s agent socket directory.
fn agent_sockets(state: &Path) -> Vec<PathBuf> {
    match std::fs::read_dir(state.join("agents")) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).collect(),
        Err(_) => Vec::new(),
    }
}

// ---- The viewer ------------------------------------------------------------------

/// A helm-like connection to a supervisor that attaches direct agent
/// streams and files every message it receives by channel.
struct DirectViewer {
    peer: RawPeer,
    received: HashMap<u32, Vec<DirectAgentOutput>>,
    /// How many messages each channel had received when its
    /// `ReplayComplete` arrived.
    replayed: HashMap<u32, usize>,
    detached: HashMap<u32, DetachCode>,
    replies: HashMap<u64, ControlMsg>,
}

impl DirectViewer {
    async fn connect(sup: &Arc<Supervisor>) -> DirectViewer {
        DirectViewer {
            peer: RawPeer::connect(sup).await,
            received: HashMap::new(),
            replayed: HashMap::new(),
            detached: HashMap::new(),
            replies: HashMap::new(),
        }
    }

    /// Attach `session`'s direct agent stream on `channel` and wait for its
    /// catch-up to complete. Fails the test unless the attach is accepted.
    async fn attach(&mut self, session: &str, channel: u32) {
        let reply = self.request_attach(session, channel).await;
        assert!(
            matches!(reply, ControlMsg::Attached { .. }),
            "the direct agent attach must be accepted: {reply:?}"
        );
        self.until("the attach's catch-up", |viewer| {
            viewer.replayed.contains_key(&channel)
        })
        .await;
    }

    /// Like [`Self::attach`], but for a runtime that may still be adopting
    /// its host after Create or Restart:
    /// an attach refused as unavailable is asked again until it is
    /// accepted, within [`WAIT_SECS`]. The runtime refuses an attach until
    /// it has restored its state, and nothing in either reply says
    /// it has.
    async fn attach_once_served(&mut self, session: &str, channel: u32) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(WAIT_SECS);
        loop {
            match self.request_attach(session, channel).await {
                ControlMsg::Attached { .. } => break,
                ControlMsg::Error {
                    kind: ErrorKind::Unavailable,
                    message,
                    ..
                } => assert!(
                    tokio::time::Instant::now() < deadline,
                    "the direct agent attach was still refused after {WAIT_SECS}s: {message}"
                ),
                other => panic!("the direct agent attach must be accepted: {other:?}"),
            }
            // sleep-ok: the runtime publishes no signal for having restored its state; ask again until it serves the attach.
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        self.until("the attach's catch-up", |viewer| {
            viewer.replayed.contains_key(&channel)
        })
        .await;
    }

    /// Send an attach of `session`'s direct agent stream on `channel` and
    /// return its reply.
    async fn request_attach(&mut self, session: &str, channel: u32) -> ControlMsg {
        let req_id = u64::from(channel) + 1000;
        self.peer
            .control(&ControlMsg::Attach {
                req_id,
                session_id: session.to_string(),
                channel,
                cols: 100,
                rows: 30,
                terminal: TerminalSelector::Agent,
                lease: format!("direct-viewer-{channel}"),
                if_unowned: false,
                stream: StreamKind::DirectAgent,
            })
            .await;
        self.until("the attach's reply", |viewer| {
            viewer.replies.contains_key(&req_id)
        })
        .await;
        self.replies.remove(&req_id).expect("the reply")
    }

    /// Send one input message on `channel`, encoded as the composer does.
    async fn input(&mut self, channel: u32, input: &DirectAgentInput) {
        let bytes = input.encode().expect("a valid input message");
        self.peer.data(channel, bytes).await;
    }

    async fn read_one(&mut self) {
        let frame = self
            .peer
            .reader
            .read_frame()
            .await
            .expect("read a frame")
            .expect("the connection stays open");
        match frame.kind {
            FrameKind::Data => {
                let message =
                    DirectAgentOutput::decode(&frame.body).expect("a valid direct-agent message");
                self.received
                    .entry(frame.channel)
                    .or_default()
                    .push(message);
            }
            FrameKind::Control => match parse_control(&frame).expect("a control frame") {
                ControlMsg::ReplayComplete { channel } => {
                    let count = self.received.get(&channel).map_or(0, Vec::len);
                    self.replayed.insert(channel, count);
                }
                ControlMsg::Detached { channel, code, .. } => {
                    self.detached.insert(channel, code);
                }
                other => {
                    if let Some(req_id) = other.reply_req_id() {
                        self.replies.insert(req_id, other);
                    }
                }
            },
        }
    }

    /// Read frames until `done` holds; fails after [`WAIT_SECS`].
    async fn until(&mut self, what: &str, done: impl Fn(&DirectViewer) -> bool) {
        let reached = tokio::time::timeout(Duration::from_secs(WAIT_SECS), async {
            while !done(self) {
                self.read_one().await;
            }
        })
        .await;
        assert!(
            reached.is_ok(),
            "{what} did not happen; received {:?}, detached {:?}",
            self.received,
            self.detached
        );
    }

    /// Everything `channel` received, oldest first.
    fn on(&self, channel: u32) -> &[DirectAgentOutput] {
        self.received.get(&channel).map_or(&[], Vec::as_slice)
    }

    /// The text a reader of `channel` would see: the attach's snapshot
    /// transcript and every live event after it, flattened.
    fn text(&self, channel: u32) -> String {
        flatten(self.on(channel))
    }

    /// The pending permission requests in `channel`'s catch-up snapshot.
    fn pending_at_attach(
        &self,
        channel: u32,
    ) -> Vec<farhelm_proto::direct_agent::PermissionRequest> {
        match self.on(channel).first() {
            Some(DirectAgentOutput::Snapshot(snapshot)) => snapshot.pending_permissions.clone(),
            other => panic!("an attach starts with a snapshot, not {other:?}"),
        }
    }

    /// The run `channel`'s catch-up snapshot names.
    fn run_at_attach(&self, channel: u32) -> FailedRun {
        match self.on(channel).first() {
            Some(DirectAgentOutput::Snapshot(snapshot)) => snapshot.run,
            other => panic!("an attach starts with a snapshot, not {other:?}"),
        }
    }

    /// How many `TurnFinished` events `channel` has received live.
    fn turns_finished(&self, channel: u32) -> usize {
        self.on(channel)
            .iter()
            .filter(|event| matches!(event, DirectAgentOutput::TurnFinished { .. }))
            .count()
    }
}

/// The ID a viewer answers `request` with to pick the option labeled
/// `label`. The supervisor names options itself (the agent's own IDs never
/// reach a viewer), so a test finds its choice by label as a viewer would.
fn option_labeled(request: &farhelm_proto::direct_agent::PermissionRequest, label: &str) -> String {
    request
        .options
        .iter()
        .find(|option| option.label == label)
        .unwrap_or_else(|| panic!("no option labeled {label:?}: {request:?}"))
        .id
        .clone()
}

/// `events` as one string a test can search: text and prompts as written,
/// other events as bracketed tags, a snapshot as its transcript.
fn flatten(events: &[DirectAgentOutput]) -> String {
    let mut out = String::new();
    for event in events {
        match event {
            DirectAgentOutput::Snapshot(snapshot) => {
                if snapshot.earlier_omitted {
                    out.push_str("[omitted]\n");
                }
                out.push_str(&flatten(&snapshot.transcript));
            }
            DirectAgentOutput::UserPrompt { text, .. } => {
                out.push_str(&format!("[user] {text}\n"));
            }
            DirectAgentOutput::AssistantTextDelta { text } => out.push_str(text),
            DirectAgentOutput::ThoughtDelta { text } => {
                out.push_str(&format!("[thought] {text}\n"))
            }
            DirectAgentOutput::Notice { kind, text } => {
                out.push_str(&format!("\n[notice {kind:?}] {text}\n"));
            }
            DirectAgentOutput::PermissionRequested(request) => {
                out.push_str(&format!("\n[ask] {}\n", request.title));
            }
            DirectAgentOutput::OutputGap { .. } => out.push_str("\n[gap]\n"),
            DirectAgentOutput::Exited { code, .. } => {
                out.push_str(&format!("\n[exited {code:?}]\n"));
            }
            DirectAgentOutput::TurnFinished { .. } => out.push_str("\n[turn finished]\n"),
            _ => {}
        }
    }
    out
}

/// Only what the agent said in `events` (its reply text, a snapshot's
/// included), concatenated. A test that checks the agent answered searches
/// this, not [`flatten`]: every prompt in these tests carries the words its
/// answer will contain, so the echo of the user's own prompt would satisfy
/// a search of the whole transcript even if the agent never answered.
fn said(events: &[DirectAgentOutput]) -> String {
    let mut out = String::new();
    for event in events {
        match event {
            DirectAgentOutput::Snapshot(snapshot) => out.push_str(&said(&snapshot.transcript)),
            DirectAgentOutput::AssistantTextDelta { text } => out.push_str(text),
            _ => {}
        }
    }
    out
}

/// The ID of the newest tool call in `events` (a snapshot's transcript
/// included) whose title is `title`.
fn tool_started(events: &[DirectAgentOutput], title: &str) -> Option<String> {
    events.iter().rev().find_map(|event| match event {
        DirectAgentOutput::Snapshot(snapshot) => tool_started(&snapshot.transcript, title),
        DirectAgentOutput::ToolCallStarted {
            id, title: named, ..
        } if named == title => Some(id.clone()),
        _ => None,
    })
}

// ---- Streaming and prompts -------------------------------------------------------

/// Spec (R-GB343, R-D4659, R-N0Z5E): a create of an Antigravity (ACP)
/// launch starts the agent in an agent host and opens its protocol session
/// (`initialize`, `session/new`, Guarded applied as a mode); the initial
/// prompt is the first turn; a viewer's attach catches up with it and then
/// streams a scripted turn's thought, edit tool call, plan and text live; a
/// prompt from another agent (`PromptSession`, `PromptDelivery::Direct`) is
/// a turn the viewer sees as the user's; and the listing reads Idle between
/// turns with nothing missing.
///
/// Why: this is the path every direct agent session takes, and the one place
/// the create, the launch chain, the runtime and the stream are exercised
/// together over the real wire.
#[farhelm_testtrace::test]
async fn a_direct_agent_starts_streams_and_takes_prompts_from_viewers_and_agents() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text first-answer").await;
    let row = wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert!(!row.terminal_missing, "{row:?}");
    assert_eq!(fake.calls("initialize"), 1, "{}", fake.received());
    assert_eq!(fake.calls("session/new"), 1, "{}", fake.received());
    assert!(fake.calls("session/set_mode") >= 1, "{}", fake.received());

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let caught_up = viewer.text(2);
    assert!(
        caught_up.contains("[user] text first-answer"),
        "{caught_up}"
    );
    assert!(said(viewer.on(2)).contains("first-answer"), "{caught_up}");

    viewer
        .input(
            2,
            &DirectAgentInput::SendPrompt {
                text: "think pondering\nedit src/lib.rs\nplan read;write\ntext second-answer"
                    .to_string(),
                attachments: Vec::new(),
            },
        )
        .await;
    viewer
        .until("the scripted turn's end", |viewer| {
            viewer.turns_finished(2) >= 1
        })
        .await;
    let live = &viewer.on(2)[viewer.replayed[&2]..];
    assert!(
        live.iter().any(|event| matches!(
            event,
            DirectAgentOutput::ToolCallStarted {
                kind: ToolKind::Edit,
                ..
            }
        )),
        "{live:?}"
    );
    assert!(
        live.iter()
            .any(|event| matches!(event, DirectAgentOutput::PlanUpdated { entries } if entries.len() == 2)),
        "{live:?}"
    );
    let text = flatten(live);
    assert!(text.contains("[thought] pondering"), "{text}");
    assert!(said(live).contains("second-answer"), "{text}");

    h.client
        .prompt_session(&session.id, "text from-another-agent")
        .await
        .expect("another agent's prompt is delivered");
    viewer
        .until("the delivered prompt's answer", |viewer| {
            viewer.turns_finished(2) >= 2
        })
        .await;
    let text = viewer.text(2);
    assert!(text.contains("[user] text from-another-agent"), "{text}");
    assert!(said(viewer.on(2)).contains("from-another-agent"), "{text}");
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
}

// ---- A fresh conversation (`/clear`) -----------------------------------------------

/// The value `event` shows as current for the configuration option `id`
/// (the fake agent's `model` or `thinking`): a snapshot's or a metadata
/// update's, if it has that option.
fn option_shown<'a>(event: &'a DirectAgentOutput, id: &str) -> Option<&'a str> {
    let meta = match event {
        DirectAgentOutput::Snapshot(snapshot) => &snapshot.meta,
        DirectAgentOutput::SessionMetaUpdated(meta) => meta,
        _ => return None,
    };
    meta.config_options
        .iter()
        .find(|option| option.id == id)
        .map(|option| option.current.as_str())
}

/// The model `event` shows as current (`option_shown` for `model`).
fn model_shown(event: &DirectAgentOutput) -> Option<&str> {
    option_shown(event, "model")
}

/// The `session/set_config_option` values the agent has received for
/// `config_id`, in order.
fn config_values_sent(fake: &FakeAcp, config_id: &str) -> Vec<String> {
    fake.received()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| {
            message["method"] == "session/set_config_option"
                && message["params"]["configId"] == config_id
        })
        .map(|message| {
            message["params"]["value"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        })
        .collect()
}

/// Spec (R-BWGME, R-05KGH, R-N0Z5E): a viewer's `NewConversation` on an
/// idle direct agent opens a fresh conversation on the running agent: one
/// more `session/new`, in the same agent process, with no second
/// `initialize` and the initial prompt not sent again; Guarded is applied
/// again and the model the user had picked is set on the new conversation;
/// the viewer attached before is ended, and a viewer attaching afterwards
/// sees none of the old conversation; the session lists Idle; the next
/// prompt goes to the new conversation, and it is the one the session
/// captured, so a Restart resumes it.
///
/// Why: this is `/clear` over the real wire: the viewer's input, the
/// runtime's reset of transcript and viewers, the driver's setup of the new
/// conversation, and the service's capture of its id all have to join up,
/// or a cleared session would show the old conversation, run without
/// Guarded, or come back as the old conversation after a Restart.
#[farhelm_testtrace::test]
async fn a_clear_opens_a_fresh_conversation_on_the_running_agent() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text first-answer").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    let agents = processes_naming(&fake.marker);
    assert_eq!(agents.len(), 1, "{agents:?}");

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    viewer
        .input(
            2,
            &DirectAgentInput::SetConfigOption {
                option_id: "model".to_string(),
                value: "pro".to_string(),
            },
        )
        .await;
    viewer
        .until("the model change", |viewer| {
            viewer
                .on(2)
                .iter()
                .any(|event| model_shown(event) == Some("pro"))
        })
        .await;
    let modes_before = fake.calls("session/set_mode");

    viewer.input(2, &DirectAgentInput::NewConversation).await;
    viewer
        .until("the viewer to be told to attach again", |viewer| {
            viewer.detached.contains_key(&2)
        })
        .await;
    let mut fresh = DirectViewer::connect(&h.sup).await;
    fresh.attach(&session.id, 3).await;
    // The new conversation starts on the agent's default model; the clear
    // sets the one picked before once the agent has named it.
    fresh
        .until("the picked model on the new conversation", |viewer| {
            viewer
                .on(3)
                .iter()
                .any(|event| model_shown(event) == Some("pro"))
        })
        .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(fake.calls("initialize"), 1, "{}", fake.received());
    assert_eq!(fake.calls("session/new"), 2, "{}", fake.received());
    assert_eq!(fake.calls("session/prompt"), 1, "{}", fake.received());
    assert!(
        fake.calls("session/set_mode") > modes_before,
        "Guarded again: {}",
        fake.received()
    );
    assert_eq!(processes_naming(&fake.marker), agents, "the same agent");
    let text = fresh.text(3);
    assert!(!text.contains("first-answer"), "{text}");

    fresh
        .input(
            3,
            &DirectAgentInput::SendPrompt {
                text: "text after-clear".to_string(),
                attachments: Vec::new(),
            },
        )
        .await;
    fresh
        .until("the new conversation's answer", |viewer| {
            said(viewer.on(3)).contains("after-clear")
        })
        .await;
    let cleared = format!("{}-2", fake.marker);
    assert_eq!(
        fake.session_ids("session/prompt").last(),
        Some(&cleared),
        "{}",
        fake.received()
    );

    let restarted = restart_and_attach(&h, &session).await;
    assert_eq!(
        fake.session_ids("session/resume"),
        [cleared],
        "{}",
        fake.received()
    );
    let text = restarted.text(5);
    assert!(!text.contains("first-answer"), "{text}");
}

/// The warnings among `events`, as their text: a snapshot's transcript
/// and live notices alike.
fn warnings(events: &[DirectAgentOutput]) -> Vec<String> {
    events
        .iter()
        .flat_map(|event| match event {
            DirectAgentOutput::Snapshot(snapshot) => warnings(&snapshot.transcript),
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text,
            } => vec![text.clone()],
            _ => Vec::new(),
        })
        .collect()
}

/// Spec (R-BWGME, R-QHC43): a viewer's `NewConversation` on the first run
/// after a Restart opens a fresh conversation, just as on the run that was
/// created: the viewer attached to the new run is told to attach again
/// with no warning, a viewer attaching afterwards sees none of the old
/// conversation, and the next prompt goes to a conversation other than the
/// one the Restart resumed.
///
/// Why: the test above covers `/clear` then Restart; this is the reverse
/// order, where the agent process continued a conversation it never opened
/// itself. The fake agent once answered that `/clear` with the resumed
/// conversation's own id, which the runtime rightly refuses as no clear at
/// all, so a clear after Restart was never shown to work end to end. This
/// test keeps the fixture honest for that order and covers the runtime's
/// clear on a resumed run.
#[farhelm_testtrace::test]
async fn a_clear_after_a_restart_opens_a_fresh_conversation() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text first-answer").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    let mut viewer = restart_and_attach(&h, &session).await;
    // Premise: the new run continued the launch's conversation and opened
    // none of its own, so the clear below is its process's first
    // `session/new`, the one that could collide with the resumed id.
    assert_eq!(
        fake.session_ids("session/resume"),
        std::slice::from_ref(&fake.marker),
        "premise: {}",
        fake.received()
    );
    assert_eq!(fake.calls("session/new"), 1, "premise: {}", fake.received());
    let warned_before = warnings(viewer.on(5)).len();

    viewer.input(5, &DirectAgentInput::NewConversation).await;
    // A clear that fails or is refused says so in a warning and keeps the
    // viewer attached; stop on that too, so the failure shows its reason
    // rather than a timeout.
    viewer
        .until("the clear to replace the viewer or warn", |viewer| {
            viewer.detached.contains_key(&5) || warnings(viewer.on(5)).len() > warned_before
        })
        .await;
    let warned = warnings(viewer.on(5)).split_off(warned_before);
    assert!(warned.is_empty(), "{warned:?}: {}", fake.received());
    assert!(viewer.detached.contains_key(&5), "{}", fake.received());
    assert_eq!(fake.calls("session/new"), 2, "{}", fake.received());

    let mut fresh = DirectViewer::connect(&h.sup).await;
    fresh.attach(&session.id, 6).await;
    let text = fresh.text(6);
    assert!(!text.contains("first-answer"), "{text}");
    fresh
        .input(
            6,
            &DirectAgentInput::SendPrompt {
                text: "text after-clear".to_string(),
                attachments: Vec::new(),
            },
        )
        .await;
    fresh
        .until("the new conversation's answer", |viewer| {
            said(viewer.on(6)).contains("after-clear")
        })
        .await;
    // The resumed conversation is the marker, so the clear's is the next
    // one the fake numbers.
    assert_eq!(
        fake.session_ids("session/prompt").last(),
        Some(&format!("{}-2", fake.marker)),
        "{}",
        fake.received()
    );
}

/// Spec (R-QHC43, R-X68AF, R-SEM24): a model and effort a viewer picks
/// (`/model`, `/effort`) last only for the agent's run: a Restart starts
/// the agent again with the model and effort the session was launched
/// with, applied to the resumed conversation, and the new run shows those
/// as current.
///
/// Why: the decision recorded in plan `acp-slash-commands` (2026-12-11)
/// is that a choice does not carry across Restart, so the session row and details
/// bar, which name the launch's settings, stay true after a Restart.
/// Carrying the choice instead is a separate decision; this test is the
/// fence that keeps it from happening by accident.
#[farhelm_testtrace::test]
async fn a_restart_starts_again_from_the_launchs_model_and_effort() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let mut launch = fake.launch(&[]);
    let SessionLaunch::Agent { selection, .. } = &mut launch else {
        unreachable!("an agent launch");
    };
    selection.model = Some("pro".to_string());
    selection.effort = Some(farhelm_proto::launch::LaunchEffortValue::Known(
        farhelm_proto::launch::LaunchEffort::High,
    ));
    let session = create(&h, &fake, launch, "text first-answer").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    // The fake agent opens on flash and low, so the launch's settings are
    // sent to it once each.
    assert_eq!(
        config_values_sent(&fake, "model"),
        ["pro"],
        "{}",
        fake.received()
    );
    assert_eq!(
        config_values_sent(&fake, "thinking"),
        ["high"],
        "{}",
        fake.received()
    );

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    for (option_id, value) in [("model", "flash"), ("thinking", "low")] {
        viewer
            .input(
                2,
                &DirectAgentInput::SetConfigOption {
                    option_id: option_id.to_string(),
                    value: value.to_string(),
                },
            )
            .await;
        viewer
            .until("the viewer's choice", |viewer| {
                viewer
                    .on(2)
                    .iter()
                    .any(|event| option_shown(event, option_id) == Some(value))
            })
            .await;
    }

    let mut restarted = restart_and_attach(&h, &session).await;
    restarted
        .until("the launch's model and effort on the new run", |viewer| {
            let shown = |id| {
                viewer
                    .on(5)
                    .iter()
                    .rev()
                    .find_map(|event| option_shown(event, id))
            };
            shown("model") == Some("pro") && shown("thinking") == Some("high")
        })
        .await;
    assert_eq!(fake.calls("session/resume"), 1, "{}", fake.received());
    assert_eq!(
        config_values_sent(&fake, "model"),
        ["pro", "flash", "pro"],
        "{}",
        fake.received()
    );
    assert_eq!(
        config_values_sent(&fake, "thinking"),
        ["high", "low", "high"],
        "{}",
        fake.received()
    );
}

/// Spec (R-D4659, R-S4ME6):
/// Antigravity's session says it takes a prompt mid-turn; a viewer's prompt
/// during a turn that a running command holds open goes to the agent at
/// once: the open turn ends as finished right before the prompt and its
/// new turn, the command is never reported cancelled and completes under
/// the new turn, and no cancel is sent. A prompt another agent delivers
/// during a turn goes at once the same way. Each open turn is held on an
/// `await` gate the test never opens, so no turn can end on its own.
///
/// Why: the driver's own tests play the agent's side by hand; this checks
/// the same promise over the real wire against an agent that behaves as
/// Antigravity does (the fake's `--prompt-mid-turn`), through the runtime,
/// the stream and the delivery path another agent uses.
#[farhelm_testtrace::test]
async fn a_prompt_during_a_turn_goes_at_once_and_the_turns_commands_carry_over() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    // Never created: every turn that awaits it stays open until a prompt
    // ends it.
    let gate = fake.work.path().join("never-opened");
    let session = create(
        &h,
        &fake,
        fake.launch(&["--prompt-mid-turn"]),
        &format!(
            "run serve-forever\ntext first-held\nawait {}",
            gate.display()
        ),
    )
    .await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    // Create can reply before the runtime serves viewers. The first
    // turn stays open at the gate even if we join it through replay.
    viewer.attach_once_served(&session.id, 2).await;
    viewer
        .until("the first turn's marker", |viewer| {
            said(viewer.on(2)).contains("first-held")
        })
        .await;
    assert!(!gate.exists(), "the first turn is held open");
    let command =
        tool_started(viewer.on(2), "serve-forever").expect("the first turn's command started");
    // The attach may come before the session opened, so the flag is read
    // from the newest meta the viewer has, whether its catch-up or live.
    let meta = viewer
        .on(2)
        .iter()
        .rev()
        .find_map(|event| match event {
            DirectAgentOutput::SessionMetaUpdated(meta) => Some(meta.clone()),
            DirectAgentOutput::Snapshot(snapshot) => Some(snapshot.meta.clone()),
            _ => None,
        })
        .expect("the attach's snapshot at least");
    assert!(meta.mid_turn_prompts, "{meta:?}");

    let before = viewer.on(2).len();
    viewer
        .input(
            2,
            &DirectAgentInput::SendPrompt {
                text: "text after-the-switch".to_string(),
                attachments: Vec::new(),
            },
        )
        .await;
    viewer
        .until("the second turn's end", |viewer| {
            viewer.on(2)[before..]
                .iter()
                .any(|event| matches!(event, DirectAgentOutput::TurnFinished { turn: 2, .. }))
        })
        .await;
    let live = &viewer.on(2)[before..];
    let prompt = live
        .iter()
        .position(|event| matches!(event, DirectAgentOutput::UserPrompt { .. }))
        .expect("the prompt went to the agent");
    assert!(
        prompt >= 1
            && matches!(
                live[prompt - 1],
                DirectAgentOutput::TurnFinished {
                    turn: 1,
                    stop_reason: StopReason::EndTurn,
                    ..
                }
            ),
        "the open turn ends as finished right before the prompt: {live:?}"
    );
    assert!(
        matches!(
            live.get(prompt + 1),
            Some(DirectAgentOutput::TurnStarted { turn: 2, .. })
        ),
        "{live:?}"
    );
    let finished: Vec<(usize, &str, ToolOutcome)> = live
        .iter()
        .enumerate()
        .filter_map(|(index, event)| match event {
            DirectAgentOutput::ToolCallFinished { id, outcome, .. } => {
                Some((index, id.as_str(), *outcome))
            }
            _ => None,
        })
        .collect();
    let second_end = live
        .iter()
        .position(|event| matches!(event, DirectAgentOutput::TurnFinished { turn: 2, .. }))
        .expect("waited for above");
    assert!(
        matches!(
            finished.as_slice(),
            [(index, id, ToolOutcome::Completed)]
                if *id == command && *index > prompt + 1 && *index < second_end
        ),
        "the first turn's command completes inside turn 2: {live:?}"
    );
    assert!(said(live).contains("after-the-switch"), "{live:?}");
    assert_eq!(fake.calls("session/cancel"), 0, "{}", fake.received());

    let before = viewer.on(2).len();
    viewer
        .input(
            2,
            &DirectAgentInput::SendPrompt {
                text: format!("text third-held\nawait {}", gate.display()),
                attachments: Vec::new(),
            },
        )
        .await;
    viewer
        .until("the third turn's marker", |viewer| {
            said(&viewer.on(2)[before..]).contains("third-held")
        })
        .await;
    assert!(!gate.exists(), "the third turn is held open");
    h.client
        .prompt_session(&session.id, "text delivered-mid-turn")
        .await
        .expect("another agent's prompt is delivered during the turn");
    viewer
        .until("the delivered prompt's turn's end", |viewer| {
            viewer.on(2)[before..]
                .iter()
                .any(|event| matches!(event, DirectAgentOutput::TurnFinished { turn: 4, .. }))
        })
        .await;
    let live = &viewer.on(2)[before..];
    assert!(
        live.iter().any(|event| matches!(
            event,
            DirectAgentOutput::TurnFinished {
                turn: 3,
                stop_reason: StopReason::EndTurn,
                ..
            }
        )),
        "{live:?}"
    );
    assert!(said(live).contains("delivered-mid-turn"), "{live:?}");
    assert_eq!(fake.calls("session/prompt"), 4, "{}", fake.received());
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
}

/// Spec (R-HCKBW, R-S4ME6, harness-antigravity R-7SXR6): cancelling a
/// turn that a mid-turn prompt started ends the commands it carried from
/// the turn it superseded as well as its own: one cancel reaches the agent,
/// the turn ends as cancelled, and each command is reported ended (failed,
/// as Antigravity was seen reporting a turn's own command a cancel stopped)
/// before the turn's end, never completed. The session then lists as Idle.
///
/// Why: the driver's own test of this feeds it the agent's side by hand,
/// and until the fake reported a cancelled turn's commands failed it
/// reported them completed, so no test over the real wire could see a
/// stopped background command shown as a success. This one runs the
/// runtime, the stream and the cancel path a viewer uses against an agent
/// that ends carried commands the way Antigravity is assumed to (only its
/// own-command case was probed).
#[farhelm_testtrace::test]
async fn cancelling_a_turn_ends_the_commands_a_mid_turn_prompt_carried() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    // Never created: each turn stays open on it until a prompt supersedes
    // it or a cancel ends it.
    let gate = fake.work.path().join("never-opened");
    let session = create(
        &h,
        &fake,
        fake.launch(&["--prompt-mid-turn"]),
        &format!(
            "run serve-forever\ntext first-held\nawait {}",
            gate.display()
        ),
    )
    .await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach_once_served(&session.id, 2).await;
    viewer
        .until("the first turn's marker", |viewer| {
            said(viewer.on(2)).contains("first-held")
        })
        .await;
    let carried =
        tool_started(viewer.on(2), "serve-forever").expect("the first turn's command started");

    let before = viewer.on(2).len();
    viewer
        .input(
            2,
            &DirectAgentInput::SendPrompt {
                text: format!("run build-step\ntext second-held\nawait {}", gate.display()),
                attachments: Vec::new(),
            },
        )
        .await;
    viewer
        .until("the second turn's marker", |viewer| {
            said(&viewer.on(2)[before..]).contains("second-held")
        })
        .await;
    // The premise the cancel acts on: the first turn was superseded rather
    // than cancelled, both commands are still running in the second turn,
    // and no cancel has reached the agent yet.
    assert!(!gate.exists(), "the second turn is held open");
    let own = tool_started(&viewer.on(2)[before..], "build-step")
        .expect("the second turn's command started");
    assert_ne!(own, carried);
    let live = &viewer.on(2)[before..];
    assert!(
        live.iter().any(|event| matches!(
            event,
            DirectAgentOutput::TurnFinished {
                turn: 1,
                stop_reason: StopReason::EndTurn,
                ..
            }
        )),
        "the first turn was superseded: {live:?}"
    );
    assert!(
        !viewer
            .on(2)
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::ToolCallFinished { .. })),
        "both commands still run: {:?}",
        viewer.on(2)
    );
    assert_eq!(fake.calls("session/cancel"), 0, "{}", fake.received());

    let before = viewer.on(2).len();
    viewer.input(2, &DirectAgentInput::CancelTurn).await;
    viewer
        .until("the second turn's end", |viewer| {
            viewer.on(2)[before..]
                .iter()
                .any(|event| matches!(event, DirectAgentOutput::TurnFinished { turn: 2, .. }))
        })
        .await;
    let live = &viewer.on(2)[before..];
    let end = live
        .iter()
        .position(|event| matches!(event, DirectAgentOutput::TurnFinished { turn: 2, .. }))
        .expect("waited for above");
    assert!(
        matches!(
            live[end],
            DirectAgentOutput::TurnFinished {
                stop_reason: StopReason::Cancelled,
                ..
            }
        ),
        "{live:?}"
    );
    let finished: Vec<(usize, &str, ToolOutcome)> = live
        .iter()
        .enumerate()
        .filter_map(|(index, event)| match event {
            DirectAgentOutput::ToolCallFinished { id, outcome, .. } => {
                Some((index, id.as_str(), *outcome))
            }
            _ => None,
        })
        .collect();
    for command in [&carried, &own] {
        assert!(
            matches!(
                finished
                    .iter()
                    .filter(|(_, id, _)| id == command)
                    .collect::<Vec<_>>()
                    .as_slice(),
                [(index, _, ToolOutcome::Failed)] if *index < end
            ),
            "{command} ends failed, once, before the cancelled turn's end: {live:?}"
        );
    }
    assert_eq!(fake.calls("session/cancel"), 1, "{}", fake.received());
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
}

// ---- Permission requests ---------------------------------------------------------

/// Spec (R-N0Z5E, plan PR 3 "Layer 2"): an agent's permission request is
/// the session's, not a viewer's: the session lists as Waiting while it is
/// unanswered, a viewer that attaches after another one went away is shown
/// the same request in its catch-up, and its answer reaches the agent,
/// which goes on (`chose allow`) and leaves the session Idle.
///
/// Why: a laptop closing mid-question must not lose the question or wedge
/// the agent behind it.
#[farhelm_testtrace::test]
async fn a_pending_permission_survives_a_viewer_disconnect() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "ask deploy-now").await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;

    let mut first = DirectViewer::connect(&h.sup).await;
    first.attach(&session.id, 2).await;
    let asked = first.pending_at_attach(2);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].title, "deploy-now");
    drop(first);

    let mut second = DirectViewer::connect(&h.sup).await;
    second.attach(&session.id, 3).await;
    let still = second.pending_at_attach(3);
    assert_eq!(still, asked, "the request outlives the viewer that saw it");
    let allow = option_labeled(&still[0], "Allow");
    second
        .input(
            3,
            &DirectAgentInput::RespondPermission {
                request_id: still[0].request_id.clone(),
                option_id: allow.clone(),
            },
        )
        .await;
    second
        .until("the agent's answer to the choice", |viewer| {
            viewer.text(3).contains("chose allow")
        })
        .await;
    assert!(
        second.on(3).iter().any(|event| matches!(
            event,
            DirectAgentOutput::PermissionResolved {
                outcome: PermissionOutcome::Selected { option_id },
                ..
            } if *option_id == allow
        )),
        "{:?}",
        second.on(3)
    );
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
}

/// Spec (R-RRTQ6, R-2FVZK): a permission request pending when the
/// supervisor goes away is still pending after the next supervisor adopts
/// the agent host: the session lists as Waiting again, a viewer's catch-up
/// shows the same request, and its answer reaches the agent the old
/// supervisor was talking to.
///
/// Why: the agent's question lives in the host (its checkpoint and the
/// output after it), so a supervisor restart (an update, a crash) must
/// neither drop it nor answer it.
#[farhelm_testtrace::test]
async fn a_pending_permission_survives_a_supervisor_restart() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "ask keep-me").await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    let agent = processes_naming(&fake.marker);
    assert_eq!(agent.len(), 1, "{agent:?}");

    let h = restart(h).await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let asked = viewer.pending_at_attach(2);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].title, "keep-me");
    viewer
        .input(
            2,
            &DirectAgentInput::RespondPermission {
                request_id: asked[0].request_id.clone(),
                option_id: option_labeled(&asked[0], "Reject"),
            },
        )
        .await;
    viewer
        .until("the agent's answer to the choice", |viewer| {
            viewer.text(2).contains("chose reject")
        })
        .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(
        processes_naming(&fake.marker),
        agent,
        "the same agent process answered, and no second one was started"
    );
    assert_eq!(
        fake.calls("initialize"),
        1,
        "the agent was never started again: {}",
        fake.received()
    );
}

// ---- The launch chain ------------------------------------------------------------

/// Spec (R-HRGEV, R-ZBF29): output a login shell's startup files print and
/// input they read never touch the agent's protocol: a profile that prints
/// a banner and reads stdin sees end of input, its lines are shown as
/// startup notices, and the agent (which itself prints non-protocol lines
/// first) still answers its initial prompt.
///
/// Why: the login shell runs between the agent host and the agent, and its
/// rc files are the user's. One banner line on the protocol stdout, or a
/// read that swallows the supervisor's first message, would break every
/// direct agent of a user with a chatty profile.
#[farhelm_testtrace::test]
async fn login_shell_noise_never_reaches_the_agent_protocol() {
    let bash = shell_on_path("bash").expect("Bash is on PATH");
    login_shell_keeps_the_protocol_apart(bash, ".bash_profile").await;
}

/// Spec (R-HRGEV): the protocol pre-step's descriptors survive an
/// interactive login zsh, as they survive bash: under `zsh -l -i` with a
/// noisy `.zprofile`, the agent still speaks its protocol and answers its
/// initial prompt, and the profile's lines are shown as startup notices.
/// Returns early with a `SKIPPED` line where zsh is not on `PATH`.
///
/// Why: zsh is macOS's default login shell. A shell that closed, or marked
/// close-on-exec, the descriptors the pre-step parks the protocol pipes on
/// would leave every direct agent of its users without a protocol; bash's
/// survival says nothing about zsh's.
#[farhelm_testtrace::test]
async fn the_protocol_survives_a_login_zsh() {
    let Some(zsh) = shell_on_path("zsh") else {
        eprintln!(
            "SKIPPED the_protocol_survives_a_login_zsh: no zsh on PATH, so the protocol \
             pre-step was not checked under zsh"
        );
        return;
    };
    login_shell_keeps_the_protocol_apart(zsh, ".zprofile").await;
}

/// Spec (R-HRGEV, R-SCDAF): with launch scopes on (the real user manager,
/// else `SKIPPED`), a direct agent's launch runs through the scope wrapper
/// (`farhelm internal launch-wrapped` and `systemd-run --user --scope`)
/// and its protocol still works: the agent process lands in its launch's
/// scope unit, answers its initial prompt, and takes a viewer's prompt as a
/// live turn. Delete ends it.
///
/// Why: every other test in this suite runs without scopes
/// ([`direct_harness`] says why), yet on Linux with a user manager this is
/// the chain every direct agent takes in production. The protocol pipes
/// are parked on descriptors 40 and 41 before the login shell and must
/// survive two more programs here, the wrapper and `systemd-run`, before
/// the shim takes them back; a wrapper that closed or redirected them would
/// leave the agent with no protocol, and nothing else would notice.
#[farhelm_testtrace::test]
async fn the_protocol_survives_the_launch_scope_wrapper() {
    let Some((h, _scopes)) =
        scope_gated_harness("the_protocol_survives_the_launch_scope_wrapper").await
    else {
        return;
    };
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text inside-the-scope").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    // Only `systemd-run --scope` puts a process in the launch's scope unit,
    // and only the scoped launch (`launch-wrapped`) runs it, so this is the
    // evidence the protocol below crossed the wrapper.
    let agent = processes_naming(&fake.marker);
    let [agent] = agent[..] else {
        panic!("exactly one fake agent runs for this test: {agent:?}");
    };
    let unit = farhelm_supervisor::scope::unit_name(&session.id, 0).expect("a scope unit name");
    let cgroup = std::fs::read_to_string(format!("/proc/{agent}/cgroup")).expect("read the cgroup");
    assert!(
        cgroup
            .lines()
            .any(|line| line.trim_end_matches('/').ends_with(&format!("/{unit}"))),
        "the agent runs in its launch scope {unit}: {cgroup}"
    );

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    assert!(
        said(viewer.on(2)).contains("inside-the-scope"),
        "{}",
        viewer.text(2)
    );
    viewer
        .input(
            2,
            &DirectAgentInput::SendPrompt {
                text: "text through-the-wrapper".to_string(),
                attachments: Vec::new(),
            },
        )
        .await;
    viewer
        .until("the viewer's turn's end", |viewer| {
            viewer.turns_finished(2) >= 1
        })
        .await;
    let live = &viewer.on(2)[viewer.replayed[&2]..];
    assert!(said(live).contains("through-the-wrapper"), "{live:?}");

    h.client
        .delete_session(&session.id)
        .await
        .expect("delete the scoped direct agent");
    wait_until_pid_gone(agent, WAIT_SECS).await;
}

/// The absolute path of `shell` as `PATH` finds it, or `None` when it is
/// not there.
fn shell_on_path(shell: &str) -> Option<String> {
    let found = std::process::Command::new("sh")
        .args(["-c", &format!("command -v {shell}")])
        .output()
        .expect("run sh to look for a shell");
    let path = String::from_utf8(found.stdout).ok()?.trim().to_string();
    (found.status.success() && path.starts_with('/')).then_some(path)
}

/// The body of the login-shell checks: a supervisor whose launches run
/// `shell` as the login shell (the `launch_shell` seam, so nothing in this
/// process's environment changes), with a home whose `profile` prints a
/// banner and tries to read stdin; a direct agent created there, itself
/// printing non-protocol lines first, must answer its initial prompt, and
/// the profile's lines must be startup notices that saw no input.
async fn login_shell_keeps_the_protocol_apart(shell: String, profile: &str) {
    let home = farhelm_teststate::tempdir().expect("login home");
    std::fs::write(
        home.path().join(profile),
        "echo profile-banner-line\nif read -r swallowed; then echo \"stdin-leaked:[$swallowed]\"; \
         else echo stdin-was-empty; fi\n",
    )
    .expect("write the noisy profile");
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_env: vec![
                (
                    "HOME".to_string(),
                    home.path().to_string_lossy().into_owned(),
                ),
                // zsh reads its startup files from `ZDOTDIR` when that is
                // set, ignoring `HOME`; the launch inherits this process's
                // environment, so an ambient `ZDOTDIR` would replace the
                // test's noisy `.zprofile` with the developer's own.
                (
                    "ZDOTDIR".to_string(),
                    home.path().to_string_lossy().into_owned(),
                ),
                ("SHELL".to_string(), shell.clone()),
            ],
            launch_shell: Some(shell),
            ..scopeless_seams()
        },
    )
    .await;
    let fake = FakeAcp::new();
    let session = create(
        &h,
        &fake,
        fake.launch(&["--noise", "3"]),
        "text past-the-noise",
    )
    .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let text = viewer.text(2);
    assert!(said(viewer.on(2)).contains("past-the-noise"), "{text}");
    assert!(
        text.contains(&format!(
            "[notice {:?}] profile-banner-line",
            NoticeKind::CheckoutPrep
        )),
        "{text}"
    );
    assert!(text.contains("stdin-was-empty"), "{text}");
    assert!(!text.contains("stdin-leaked"), "{text}");
}

// ---- Output lost while no supervisor reads ---------------------------------------

/// Spec (R-VVYHG, plan PR 3 "OutputGap"): output the agent host evicted
/// from its journal while no supervisor was reading is shown as an output
/// gap, and the session recovers past it: the turn that overflowed finishes,
/// its last text is shown, and the session lists as Idle.
///
/// Why: the journal is bounded on purpose (32 MiB), so a long absence of the
/// supervisor while the agent floods its output is an expected event, and
/// it must leave the session usable, not wedged at a lost position.
///
/// The agent waits for a gate file before it floods, and touches a done file
/// after, so the flood is written exactly while no supervisor exists. The
/// flood is output the runtime skips (not protocol messages), more than the
/// journal keeps: a flood of reply text would push the gap's marker out of
/// the far smaller transcript before any viewer could see it.
#[farhelm_testtrace::test]
async fn an_output_gap_while_no_supervisor_reads_is_recovered() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let gate = fake.work.path().join("flood-gate");
    let done = fake.work.path().join("flood-done");
    let session = create(&h, &fake, fake.launch(&[]), "text ready").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    h.client
        .prompt_session(
            &session.id,
            &format!(
                "await {}\nnoise 40000\ntouch {}\ntext after-the-flood",
                gate.display(),
                done.display()
            ),
        )
        .await
        .expect("the flooding prompt is delivered");
    wait_for_status(&h, &session.id, SessionStatus::Running).await;

    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    retire_supervisor(state.path(), sup, client).await;
    std::fs::write(&gate, b"").expect("open the gate");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(WAIT_SECS);
    while !done.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the agent never finished its flood"
        );
        // sleep-ok: the fake agent signals the end of its flood only by creating a file in another process.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("the next supervisor");
    let client = connect_client(&sup).await;
    let h = Harness {
        client,
        sup,
        state,
        _slot,
    };

    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let text = viewer.text(2);
    let gap = text
        .find("[gap]")
        .unwrap_or_else(|| panic!("the lost output is shown as a gap: {text}"));
    assert!(
        said(viewer.on(2)).contains("after-the-flood"),
        "the turn went on past it: {text}"
    );
    // The prompt, which names the same words, came before the gap; the
    // answer's are the last.
    assert!(
        text.rfind("after-the-flood")
            .is_some_and(|answer| answer > gap),
        "the answer follows the gap: {text}"
    );
}

// ---- Restart ---------------------------------------------------------------------

/// Restart session `session` and wait for its new run to answer a prompt.
/// Returns the viewer attached to the new run on channel 5.
async fn restart_and_attach(h: &Harness, session: &SessionInfo) -> DirectViewer {
    let restarted = h
        .client
        .restart_session(&session.id, true)
        .await
        .expect("restart the direct agent");
    assert_eq!(restarted.id, session.id);
    wait_for_status(h, &session.id, SessionStatus::Idle).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 5).await;
    viewer
}

/// Spec (R-TK73X, R-VYRDE, R-H4XZZ): Restart of a direct agent whose
/// protocol reported its conversation starts a fresh agent host that
/// resumes it with `session/resume` (the agent advertises it), keeps the
/// previous run's transcript above the restart separator, and takes
/// prompts; the previous agent process is gone and only the new host's
/// socket remains.
///
/// Why: Restart means "continue this conversation in a fresh process"; a
/// carried transcript is what the user was looking at, and two agents
/// resuming one conversation side by side is what R-6EZDQ forbids.
#[farhelm_testtrace::test]
async fn restart_resumes_with_session_resume_keeping_the_carried_transcript() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text before-restart").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    let first_agents = processes_naming(&fake.marker);
    assert_eq!(first_agents.len(), 1, "{first_agents:?}");

    let mut viewer = restart_and_attach(&h, &session).await;
    assert_eq!(fake.calls("session/resume"), 1, "{}", fake.received());
    assert_eq!(fake.calls("session/load"), 0, "{}", fake.received());
    let text = viewer.text(5);
    let carried = text.find("before-restart").expect("the carried transcript");
    let separator = text
        .find("Restarted")
        .unwrap_or_else(|| panic!("the restart separator: {text}"));
    assert!(carried < separator, "{text}");

    viewer
        .input(
            5,
            &DirectAgentInput::SendPrompt {
                text: "text after-restart".to_string(),
                attachments: Vec::new(),
            },
        )
        .await;
    viewer
        .until("the resumed run's answer", |viewer| {
            said(viewer.on(5)).contains("after-restart")
        })
        .await;
    let now = processes_naming(&fake.marker);
    assert_eq!(now.len(), 1, "{now:?}");
    assert_ne!(now, first_agents, "the agent runs in a new process");
    assert_eq!(agent_sockets(h.state.path()).len(), 1, "the old host ended");
}

/// Spec (R-6A50T, R-A70GF): every catch-up snapshot names the agent run it
/// shows. A second viewer's attach and an attach after a supervisor restart
/// name the same run as the first; after a Restart the snapshot names a
/// different one, though its transcript still carries the earlier run's.
///
/// Why: the desktop app binds each prompt it sent and has not yet seen
/// settled to the run it was typed for. The run in the snapshot is the
/// only thing that tells it an ordinary reconnect (settle the prompts
/// against the snapshot, offering an unsent one back to the user) from a
/// replacement (drop them with a warning, offer nothing to send into the
/// new run). The transcript cannot: a carried transcript, a load replay or
/// a trim can each hide the Restart separator. An identity that changed on
/// a supervisor restart would drop prompts for no reason, and one that
/// stayed the same across Restart would invite resending them into the new
/// run.
#[farhelm_testtrace::test]
async fn a_snapshot_names_its_run_through_reattaches_and_a_new_one_after_restart() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text first-run").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let first = viewer.run_at_attach(2);
    assert!(matches!(first, FailedRun::Id(_)), "{first:?}");
    let mut again = DirectViewer::connect(&h.sup).await;
    again.attach(&session.id, 3).await;
    assert_eq!(
        again.run_at_attach(3),
        first,
        "a reattach shows the same run"
    );
    drop((viewer, again));

    let h = restart(h).await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 4).await;
    assert_eq!(
        viewer.run_at_attach(4),
        first,
        "a supervisor restart keeps the run"
    );
    drop(viewer);

    let viewer = restart_and_attach(&h, &session).await;
    let replacement = viewer.run_at_attach(5);
    assert!(
        viewer.text(5).contains("first-run"),
        "premise: the replacement carries the first run's transcript: {}",
        viewer.text(5)
    );
    assert!(matches!(replacement, FailedRun::Id(_)), "{replacement:?}");
    assert_ne!(replacement, first, "a Restart's run is another run");
}

/// Spec (R-TK73X): when the agent does not advertise `session/resume`,
/// Restart reopens the conversation with `session/load`, and the
/// transcript is the agent's own replay (its earlier prompt and reply)
/// rather than the carried one plus the replay, so nothing shows twice.
///
/// Why: the two resume paths are the agent's choice, and a load that
/// replayed on top of the carried transcript would show the conversation
/// twice.
#[farhelm_testtrace::test]
async fn restart_falls_back_to_session_load_when_resume_is_not_advertised() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(
        &h,
        &fake,
        fake.launch(&["--no-resume"]),
        "text carried-away",
    )
    .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    let viewer = restart_and_attach(&h, &session).await;
    assert_eq!(fake.calls("session/load"), 1, "{}", fake.received());
    assert_eq!(fake.calls("session/resume"), 0, "{}", fake.received());
    let text = viewer.text(5);
    assert!(text.contains("earlier reply"), "the agent's replay: {text}");
    assert!(
        !text.contains("carried-away"),
        "the carried transcript gives way to the replay: {text}"
    );
}

/// Spec (R-ZE9PQ, R-05KGH): a viewer attached while a restarted agent is
/// still starting holds the carried transcript; when the agent's
/// `session/load` replay then replaces it, that viewer is ended (told to
/// attach again) rather than left showing the carried transcript with the
/// replay's events after it, and a viewer attaching afterwards sees the
/// agent's replay once and the carried transcript not at all.
///
/// Why: the replay replaces the transcript wholesale, which live events
/// alone cannot express to a viewer that already holds the old one; left
/// attached, it would show the conversation twice.
#[farhelm_testtrace::test]
async fn a_viewer_attached_before_a_load_replay_attaches_again() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let gate = fake.work.path().join("start-gate");
    let gate_flag = gate.to_string_lossy().into_owned();
    let session = create(
        &h,
        &fake,
        fake.launch(&["--no-resume", "--hold-start-while", &gate_flag]),
        "text carried-away",
    )
    .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    // The restarted agent waits before it answers `initialize`, so the
    // runtime has its carried transcript and has not asked for the load.
    std::fs::write(&gate, b"").expect("close the start gate");
    h.client
        .restart_session(&session.id, true)
        .await
        .expect("restart the direct agent");
    let mut early = DirectViewer::connect(&h.sup).await;
    early.attach_once_served(&session.id, 2).await;
    assert!(
        said(early.on(2)).contains("carried-away"),
        "premise: the early viewer holds the carried transcript: {}",
        early.text(2)
    );
    assert_eq!(
        fake.calls("session/load"),
        0,
        "premise: {}",
        fake.received()
    );

    std::fs::remove_file(&gate).expect("open the start gate");
    early
        .until("the early viewer to be told to attach again", |viewer| {
            viewer.detached.contains_key(&2)
        })
        .await;
    // The viewers are reset when the load is asked for, before the agent
    // replays anything, so the early viewer never received a replayed
    // event: a detach after duplicated replay output had reached it (or a
    // detach for some other reason, which shares its wording) would leave
    // the replay on its channel.
    assert!(
        !said(early.on(2)).contains("earlier reply"),
        "the early viewer was ended before the replay reached it: {}",
        early.text(2)
    );
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(fake.calls("session/load"), 1, "{}", fake.received());
    let mut late = DirectViewer::connect(&h.sup).await;
    late.attach(&session.id, 3).await;
    let text = late.text(3);
    assert_eq!(
        said(late.on(3)).matches("earlier reply").count(),
        1,
        "the replay, once: {text}"
    );
    assert!(!text.contains("carried-away"), "{text}");
}

/// Spec (R-RG0ME, R-TK73X, plan Must change item 7): Restart with that
/// names a conversation, for a direct agent, starts a fresh agent host that
/// opens the named conversation over the protocol (`session/resume` with
/// its ID, since the agent advertises it) rather than the one the session
/// captured, keeps the previous run's transcript above the restart
/// separator, and leaves the named conversation as the session's own: a
/// later plain Restart resumes it.
///
/// Why: a direct agent's launch has no resume command, so the conversation
/// the user picked can reach the agent only through its protocol; and a
/// named Restart that the next plain Restart forgot would silently put the
/// user back in the conversation they moved away from.
#[farhelm_testtrace::test]
async fn a_named_restart_with_resumes_the_named_conversation() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let launch = fake.launch(&[]);
    let session = create(&h, &fake, launch.clone(), "text before-named").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    let picked = format!("{}-picked", fake.marker);
    let named = farhelm_helm::compile_named_start(&launch, picked.clone())
        .expect("the helm composes a named start for a direct agent");

    let restarted = h
        .client
        .restart_session_named(&session.id, true, Some(launch.clone()), None, Some(named))
        .await
        .expect("a named Restart with of the direct agent");
    assert_eq!(restarted.id, session.id);
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(
        fake.session_ids("session/resume"),
        vec![picked.clone()],
        "{}",
        fake.received()
    );
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 5).await;
    let text = viewer.text(5);
    let carried = text.find("before-named").expect("the carried transcript");
    let separator = text
        .find("Restarted")
        .unwrap_or_else(|| panic!("the restart separator: {text}"));
    assert!(carried < separator, "{text}");
    drop(viewer);

    restart_and_attach(&h, &session).await;
    assert_eq!(
        fake.session_ids("session/resume"),
        vec![picked.clone(), picked],
        "a plain Restart resumes the named conversation: {}",
        fake.received()
    );
}

/// Spec (R-75ND8, R-3XDE5, R-A6JEC, R-816JY, R-0B625): a Restart with a
/// launch whose agent advertises neither `session/resume` nor
/// `session/load` never opens a new conversation in place of the one it
/// carries: the agent gets no second `session/new`, the session lists as
/// Error naming the conversation and saying Replace starts the session
/// over, the transcript shows the same error, and the carried transcript
/// is still shown. Restart is then withdrawn while that run lasts: the
/// listing no longer offers it, and a plain Restart, a Restart with the
/// same launch, and a named Restart with the same launch are each refused,
/// naming the conversation, with nothing more reaching the agent. The
/// session keeps its conversation: a named Restart with the original
/// launch, naming the ID the error gave, resumes it (`session/resume` with
/// the ID the create's `session/new` opened, still no second
/// `session/new`) and Restart is offered again; after a second failed
/// Restart with, an unnamed Restart with the original launch resumes the
/// kept capture the same way.
///
/// Why: the Restart's own error is only given when the supervisor's Restart
/// tells the run it is a Restart; a Restart that reached the agent as a named
/// start would fail with a start's error, which says nothing about Restart
/// keeping the session's conversation, and the driver's own tests cannot see
/// that plumbing. A Restart known to fail must not stay offered or run
/// (R-3XDE5), a named one included, since it runs as a Restart too. But one
/// mistaken Restart with must not cut the session off from its conversation
/// (R-2S4A6: Restart with may change the launch, and changing it back is how
/// the user recovers). The app's Restart with asks for the conversation while
/// the offer is not `resume` (R-0B625), so the named recovery is the one a user
/// can reach, and the error is where the user reads the ID; the unnamed one is
/// the helm API's.
///
/// This harness runs no activity ticker, so the capture is committed only
/// by the commit each Restart makes at decision time: the first Restart's
/// commit stores the create's conversation, which the later ones resume.
#[farhelm_testtrace::test]
async fn a_restart_whose_agent_cannot_continue_fails_and_withdraws_restart() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text before-restart").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(fake.calls("session/new"), 1, "premise: {}", fake.received());
    let cannot_continue = fake.launch(&["--no-resume", "--no-load"]);
    let named_failure = format!("Restart could not continue conversation {}", fake.marker);
    let list_offer = async || {
        let listing = h.client.list_sessions().await.expect("list the sessions");
        listing
            .sessions
            .iter()
            .find(|row| row.id == session.id)
            .expect("the session's row")
            .restart_offer
    };
    // Restart with the launch that cannot continue; the run fails, and the
    // listing says so naming the conversation.
    let fail_with_cannot_continue = async || {
        h.client
            .restart_session_named(&session.id, true, Some(cannot_continue.clone()), None, None)
            .await
            .expect("restart the direct agent with a launch that cannot continue");
        let what = format!("session {} to fail its Restart", session.id);
        let rows = wait_for_listing(&h.client, WAIT_SECS, &what, |rows| {
            rows.iter().any(|row| {
                row.id == session.id && matches!(&row.status, SessionStatus::Error { .. })
            })
        })
        .await;
        let failed = rows
            .into_iter()
            .find(|row| row.id == session.id)
            .expect("the failed row");
        let SessionStatus::Error { detail, .. } = &failed.status else {
            unreachable!("waited for Error");
        };
        assert!(
            detail.contains(&named_failure) && detail.contains("Replace starts the session over"),
            "the error names the conversation and the way out: {detail}"
        );
        assert_eq!(
            failed.restart_offer,
            RestartOffer::NotCaptured,
            "a Restart of this launch is not offered"
        );
    };

    fail_with_cannot_continue().await;
    assert_eq!(
        fake.calls("session/new"),
        1,
        "no new conversation: {}",
        fake.received()
    );
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 5).await;
    let text = viewer.text(5);
    assert!(
        text.contains("before-restart"),
        "the carried transcript: {text}"
    );
    assert!(
        text.contains(&named_failure),
        "the transcript's error names the conversation: {text}"
    );
    drop(viewer);

    let named_same = farhelm_helm::compile_named_start(&cannot_continue, fake.marker.clone())
        .expect("the helm composes a named start for a direct agent");
    let refusals = [
        h.client
            .restart_session(&session.id, true)
            .await
            .expect_err("Restart is withdrawn once the agent cannot continue"),
        h.client
            .restart_session_named(&session.id, true, Some(cannot_continue.clone()), None, None)
            .await
            .expect_err("a Restart with the same launch is refused like a plain Restart"),
        h.client
            .restart_session_named(
                &session.id,
                true,
                Some(cannot_continue.clone()),
                None,
                Some(named_same),
            )
            .await
            .expect_err("a named Restart with the same launch runs as a Restart, so is refused"),
    ];
    for refused in refusals {
        let refused = format!("{refused:#}");
        assert!(
            refused.contains("cannot be restarted with its current launch")
                && refused.contains(&format!("naming conversation {}", fake.marker)),
            "{refused}"
        );
    }
    assert_eq!(
        fake.calls("initialize"),
        2,
        "the refused Restarts started nothing: {}",
        fake.received()
    );
    assert_eq!(list_offer().await, RestartOffer::NotCaptured);

    // The way back a user has: Restart with a launch that can continue,
    // naming the conversation the error gave.
    let working = fake.launch(&[]);
    let named_back = farhelm_helm::compile_named_start(&working, fake.marker.clone())
        .expect("the helm composes a named start for a direct agent");
    h.client
        .restart_session_named(
            &session.id,
            true,
            Some(working.clone()),
            None,
            Some(named_back),
        )
        .await
        .expect("a named Restart with the launch whose agent can continue");
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(
        fake.session_ids("session/resume"),
        vec![fake.marker.clone()],
        "the named conversation is resumed: {}",
        fake.received()
    );
    assert_eq!(list_offer().await, RestartOffer::Resume);

    // The helm API's other way back: an unnamed Restart with resumes the
    // capture the session kept through a second failure.
    fail_with_cannot_continue().await;
    h.client
        .restart_session_named(&session.id, true, Some(working), None, None)
        .await
        .expect("Restart with the launch whose agent can continue");
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(
        fake.session_ids("session/resume"),
        vec![fake.marker.clone(), fake.marker.clone()],
        "the kept capture is resumed: {}",
        fake.received()
    );
    assert_eq!(
        fake.calls("session/new"),
        1,
        "still no new conversation: {}",
        fake.received()
    );
    assert_eq!(list_offer().await, RestartOffer::Resume);
}

/// Spec (R-K2W85, R-FKKYZ, R-A6JEC): a create that names a conversation
/// for a direct agent runs the launch's own start command and opens the
/// named conversation over the protocol (`session/resume` with its ID),
/// never a new one.
///
/// Why: the helm composes a direct agent's named start as its ordinary
/// start command, which has no Farhelm argument slot; a check that held it
/// to a terminal agent's start shape refused every such create.
#[farhelm_testtrace::test]
async fn a_named_create_resumes_the_named_conversation() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let launch = fake.launch(&[]);
    let picked = format!("{}-picked", fake.marker);
    let named = farhelm_helm::compile_named_start(&launch, picked.clone())
        .expect("the helm composes a named start for a direct agent");
    let session = h
        .client
        .create_session_with_extras(
            &fake.cwd(),
            launch,
            None,
            100,
            30,
            CreateExtras {
                named_start: Some(named),
                ..CreateExtras::default()
            },
        )
        .await
        .expect("a named create of the direct agent");
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(
        fake.session_ids("session/resume"),
        vec![picked],
        "{}",
        fake.received()
    );
    assert_eq!(fake.calls("session/new"), 0, "{}", fake.received());
}

// ---- Stop and Delete -------------------------------------------------------------

/// A failed protocol session can still have a live agent. Restart it
/// through a healthy launch and back into the same failure. Neither
/// agent may be stopped or deleted from the first Error, even when the
/// session, conversation and failure message all match again. A fresh
/// action can stop the failed agent. Once its exit is witnessed the row
/// keeps the run but lists the agent ended, so a fresh Delete takes the
/// ended-agent guard and, like any exited session's, refuses a tab whose
/// host went unreadable. A run guard sent before the exit, covering that
/// tab, still deletes the session and ends the unreadable tab host.
///
/// Why: the listed run must stay matchable after the exit, or a request
/// already in flight would be refused for the exit alone, while new
/// requests from the ended row must not keep the failed-run exemption.
#[farhelm_testtrace::test]
async fn a_failed_run_guard_spares_a_replacement_even_when_it_fails_the_same_way() {
    use farhelm_proto::{DeleteGuard, FailedRun};

    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text before-failure").await;
    let id = &session.id;
    wait_for_status(&h, id, SessionStatus::Idle).await;
    // The agent answers initialize, then stays alive with no way to
    // open the conversation the Restart carried over.
    let fail = async || {
        h.client
            .restart_session_named(
                id,
                true,
                Some(fake.launch(&["--no-resume", "--no-load"])),
                None,
                None,
            )
            .await
            .expect("start a run that cannot continue");
        let rows = wait_for_listing(
            &h.client,
            WAIT_SECS,
            "a failed Restart with its run known",
            |rows| {
                rows.iter().any(|row| {
                    &row.id == id && matches!(row.failed_run_guard(), Some(FailedRun::Id(_)))
                })
            },
        )
        .await;
        let row = rows.into_iter().find(|row| &row.id == id).unwrap();
        assert!(row.tabs.is_empty());
        row
    };
    let first = fail().await;
    let stale = first.failed_run_guard().unwrap();
    // Every guard reports Conflict. Check which one fired so an
    // unrelated refusal can't stand in for the guard under test.
    let refuse = async |run, reasons: [&str; 2]| {
        let before = processes_naming(&fake.marker);
        assert_eq!(before.len(), 1, "the replacement is running");
        let stop = h
            .client
            .stop_session_guarded(id, true, false, Some(run))
            .await
            .expect_err("refuse Stop");
        let delete = h
            .client
            .delete_session_with(
                id,
                DeleteGuard::FailedRun {
                    run,
                    refuse_if_tabs_open: true,
                },
            )
            .await
            .expect_err("refuse Delete");
        for (refusal, reason) in [stop, delete].into_iter().zip(reasons) {
            let error = refusal
                .downcast_ref::<SupervisorError>()
                .expect("a supervisor refusal");
            assert_eq!(error.kind(), ErrorKind::Conflict, "{error}");
            assert!(
                error.message().contains(reason),
                "expected {reason:?} in {error}"
            );
        }
        assert_eq!(
            processes_naming(&fake.marker),
            before,
            "the same process survived"
        );
    };
    h.client
        .restart_session_named(id, true, Some(fake.launch(&[])), None, None)
        .await
        .expect("restart with a launch that can resume");
    wait_for_status(&h, id, SessionStatus::Idle).await;
    refuse(stale, ["different agent run"; 2]).await;

    let current = fail().await;
    let (SessionStatus::Error { detail: old, .. }, SessionStatus::Error { detail: new, .. }) =
        (&first.status, &current.status)
    else {
        panic!("both Restarts failed");
    };
    assert_eq!(old, new);
    assert_ne!(first.failed_run_guard(), current.failed_run_guard());
    refuse(stale, ["different agent run"; 2]).await;
    refuse(FailedRun::Unknown, ["can't identify"; 2]).await;

    // A matching run does not waive the independent empty-tab check.
    let tab = h
        .client
        .open_tab(id)
        .await
        .expect("open a tab after the listing");
    let shell = crate::host_tabs::tab_host(&h.sup, id, &tab.id).await;
    assert!(shell.child_root().is_some(), "the tab shell runs");
    refuse(
        current.failed_run_guard().unwrap(),
        ["terminal tabs open", "1 terminal tab open"],
    )
    .await;
    assert!(shell.child_root().is_some(), "the tab shell survived");
    h.client
        .close_tab(id, &tab.id)
        .await
        .expect("close the tab");
    h.client
        .stop_session_guarded(id, true, false, current.failed_run_guard())
        .await
        .expect("the fresh action may stop this failed agent");
    assert!(processes_naming(&fake.marker).is_empty(), "the agent ended");
    // This time the user saw a tab. Once the exit is witnessed the row
    // keeps the same run but lists its agent ended, so a fresh Delete
    // from it is the ordinary ended-agent one (R-JGQCF).
    let tab = h.client.open_tab(id).await.expect("open a tab after Stop");
    let run = current.failed_run().expect("the failed run is identified");
    let rows = wait_for_listing(
        &h.client,
        WAIT_SECS,
        "the stopped failed run listed with its agent ended and the tab",
        |rows| {
            rows.iter().any(|row| {
                &row.id == id
                    && row.failed_run() == Some(run)
                    && row.agent_known_ended()
                    && row.tabs.iter().any(|listed| listed.id == tab.id)
            })
        },
    )
    .await;
    let shown = rows.into_iter().find(|row| &row.id == id).unwrap();
    assert_eq!(shown.failed_run_guard(), None);
    assert_eq!(DeleteGuard::for_session(&shown), DeleteGuard::AgentEnded);
    let shell = crate::host_tabs::tab_host(&h.sup, id, &tab.id).await;
    assert!(shell.child_root().is_some(), "the tab shell runs");
    crate::host_tabs::make_tab_unreadable(&shell).await;
    let pid = crate::host_terminals::host_process(shell.socket()).expect("the tab host still runs");
    // The ended-agent guard cannot tell whether the unreadable tab still
    // runs, so it refuses as it would for any exited session (R-JTD92).
    h.client
        .delete_session_with(id, DeleteGuard::for_session(&shown))
        .await
        .expect_err("a fresh ended-agent Delete refuses the unreadable tab");
    assert!(
        !process_is_gone(pid),
        "the refused Delete left the tab host"
    );
    // A run guard sent while the agent still showed alive, covering the
    // tab, arrives now. The matched run authorizes Delete even after the
    // tab's host stops answering its runtime (R-JTD92, R-JGQCF).
    h.client
        .delete_session_with(
            id,
            DeleteGuard::FailedRun {
                run,
                refuse_if_tabs_open: false,
            },
        )
        .await
        .expect("an in-flight guard for the same failed run still deletes after Stop");
    assert!(process_is_gone(pid), "Delete ended the unreadable tab host");
    assert!(h.client.list_sessions().await.unwrap().sessions.is_empty());
}

/// Spec (R-0HQSX, plan "final transcript viewable after exit/Stop"): Stop
/// ends the agent, the session lists as exited, and a viewer attaching
/// afterwards still sees the whole transcript, ending with the agent's
/// exit; the agent host stays until the session is deleted.
///
/// Why: a stopped session is still something the user reads, and with a
/// direct agent there is no terminal scrollback to fall back on.
#[farhelm_testtrace::test]
async fn stop_leaves_the_final_transcript_viewable() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text last-words").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    h.client
        .stop_session(&session.id)
        .await
        .expect("stop the direct agent");
    wait_for_listing(
        &h.client,
        WAIT_SECS,
        "the session listing as exited",
        |rows| {
            rows.iter().any(|row| {
                row.id == session.id && matches!(row.status, SessionStatus::Exited { .. })
            })
        },
    )
    .await;
    assert!(processes_naming(&fake.marker).is_empty(), "the agent ended");
    assert_eq!(agent_sockets(h.state.path()).len(), 1, "its host stays");

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let text = viewer.text(2);
    assert!(said(viewer.on(2)).contains("last-words"), "{text}");
    assert!(text.contains("[exited"), "{text}");
}

/// Spec (R-DCQ1C, R-6BWN3, R-6EZDQ): Delete of a running direct agent
/// ends its agent host and every process the agent started, including one
/// it put in the background, and removes the host's socket and launch
/// record.
///
/// Why: Delete is the user's "this is gone", and an agent's leftover
/// background job, or an agent host nobody will ever adopt, is a process
/// that outlives every way the user has to find it.
#[farhelm_testtrace::test]
async fn delete_ends_the_agent_host_and_reaps_every_descendant() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let descendant = format!("{}-descendant", fake.marker);
    // The agent's wrapper leaves a background job holding the marker, then
    // becomes the agent, as a wrapper prefix might.
    let mut start = vec![
        "/bin/sh".to_string(),
        "-c".to_string(),
        // `; :` keeps the inner shell from exec'ing `sleep` (as bash does
        // with a lone last command), so the job keeps the marker as its
        // `$0` whichever shell `/bin/sh` is.
        "/bin/sh -c 'sleep 3600; :' \"$0\" </dev/null >/dev/null 2>&1 & exec \"$@\"".to_string(),
        descendant.clone(),
    ];
    start.extend(fake.agent_argv(&[]));
    let session = create(&h, &fake, FakeAcp::launch_of(start), "text doomed").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(processes_naming(&fake.marker).len(), 1, "the agent runs");
    assert!(
        !processes_naming(&descendant).is_empty(),
        "the background job runs"
    );
    assert_eq!(agent_sockets(h.state.path()).len(), 1);

    h.client
        .delete_session(&session.id)
        .await
        .expect("delete the direct agent");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(WAIT_SECS);
    loop {
        let left: Vec<u32> = processes_naming(&fake.marker)
            .into_iter()
            .chain(processes_naming(&descendant))
            .filter(|pid| process_state(*pid).is_some_and(|state| state != 'Z'))
            .collect();
        if left.is_empty() {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "processes outlived the delete: {left:?}"
        );
        // sleep-ok: a killed process leaves /proc only once its parent reaps it, which this test cannot wait on.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        agent_sockets(h.state.path()).is_empty(),
        "the host's socket is gone"
    );
    let records: Vec<PathBuf> = std::fs::read_dir(h.state.path().join("launch"))
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    assert!(
        records
            .iter()
            .all(|path| !path.to_string_lossy().contains(&session.id)),
        "the launch record is gone: {records:?}"
    );
    let rows = h.client.list_sessions().await.expect("list").sessions;
    assert!(rows.iter().all(|row| row.id != session.id));
}

// ---- The startup reclaim ---------------------------------------------------------

/// Start an agent host in `state`'s agent socket directory tagged for
/// `session_id`'s first launch, running a shell that waits, and return its
/// socket: a host the test plants, as a leftover would be.
async fn start_tagged_agent_host(state: &Path, session_id: &str) -> PathBuf {
    let tag = farhelm_supervisor::hosts::HostTag {
        session_id: session_id.to_string(),
        created_ns: farhelm_supervisor::hosts::tag::creation_stamp(),
        role: farhelm_supervisor::hosts::HostRole::Agent { generation: 0 },
    };
    farhelm_supervisor::hosts::spawn_agent_host(
        Path::new(farhelm_bin()),
        state,
        farhelm_supervisor::hosts::AgentChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), "exec sleep 1000".into()],
            cwd: "/".into(),
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            journal_cap: farhelm_supervisor::hosts::DEFAULT_AGENT_JOURNAL_CAP,
            initial_checkpoint: None,
        },
        &tag,
    )
    .await
    .expect("the agent host starts")
    .socket
}

/// Write the launch record of `session_id`'s first launch naming the agent
/// host at `socket` and a first stage that has already ended, as a create
/// leaves one once its host started (`service::core::direct_agents`'s
/// record format).
fn write_agent_host_record(state: &Path, session_id: &str, socket: &Path) {
    let mut ended = std::process::Command::new("true")
        .spawn()
        .expect("start a process to end");
    let pid = ended.id();
    ended.wait().expect("reap it");
    let launch = state.join("launch");
    std::fs::create_dir_all(&launch).expect("the launch directory");
    let name = socket
        .file_name()
        .expect("a socket path")
        .to_string_lossy()
        .into_owned();
    std::fs::write(
        launch.join(format!("{session_id}.0.host")),
        format!("farhelm launch agent-host 1\nsocket {name}\nstarter {pid} 0\n"),
    )
    .expect("write the launch record");
}

/// Spec (R-45HRB, R-ZS4XF): at start, a serving supervisor ends an agent
/// host whose tag names a session nobody knows (no row, no reservation, no
/// launch record) and removes its socket; it leaves running an agent host
/// whose session only a launch record knows, and the agent host of a
/// session the database holds, which its own runtime adopted.
///
/// Why: the reclaim ends processes. An agent host nothing will ever adopt
/// is a process the user has no way to find, but one whose session a launch
/// record still names is what a database that went backwards leaves, and
/// ending it would destroy a running agent because of a database accident.
#[farhelm_testtrace::test]
async fn orphaned_agent_hosts_are_reclaimed_and_recorded_ones_left() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let kept = create(&h, &fake, fake.launch(&[]), "text keep-me").await;
    wait_for_status(&h, &kept.id, SessionStatus::Idle).await;
    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    retire_supervisor(state.path(), sup, client).await;

    let orphan = start_tagged_agent_host(state.path(), &uuid::Uuid::new_v4().to_string()).await;
    let recorded_session = uuid::Uuid::new_v4().to_string();
    let recorded = start_tagged_agent_host(state.path(), &recorded_session).await;
    write_agent_host_record(state.path(), &recorded_session, &recorded);
    let orphan_pid =
        crate::host_terminals::host_process(&orphan).expect("premise: the orphan host runs");
    let recorded_pid =
        crate::host_terminals::host_process(&recorded).expect("premise: the recorded host runs");

    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("the next supervisor");
    let serving = crate::hook_identity::ServeTask::spawn(&sup, state.path()).await;
    // The reclaim's shutdown returns at the host's `Goodbye`, and the host
    // hangs up its child and exits only after writing it, so the process
    // may still be on its way out.
    wait_until_pid_gone(orphan_pid, WAIT_SECS).await;
    assert!(!orphan.exists(), "its socket is gone");
    assert!(
        !process_is_gone(recorded_pid),
        "the host only a launch record knows still runs"
    );
    let client = connect_client(&sup).await;
    wait_for_status_with(&client, &kept.id, SessionStatus::Idle).await;
    assert_eq!(
        processes_naming(&fake.marker).len(),
        1,
        "the known session's agent still runs"
    );

    let (connection, _) = farhelm_supervisor::hosts::agent_client::AgentConnection::connect_with(
        &recorded,
        farhelm_supervisor::hosts::ClientDeadlines::default(),
    )
    .await
    .expect("the recorded host answers");
    connection.shutdown().await.expect("end the recorded host");
    client.delete_session(&kept.id).await.expect("delete");
    serving.stop().await;
    retire_supervisor(state.path(), sup, client).await;
}

/// [`wait_for_status`] over a bare client, for a test that rebuilt its
/// supervisor outside a [`Harness`].
async fn wait_for_status_with(client: &SupervisorClient, id: &str, status: SessionStatus) {
    let what = format!("session {id} listing as {status:?}");
    wait_for_listing(client, WAIT_SECS, &what, |rows| {
        rows.iter().any(|row| row.id == id && row.status == status)
    })
    .await;
}

// ---- Shell tabs ------------------------------------------------------------------

/// Spec (R-RS0C3, R-HHQBD, R-NMG3V): a direct agent session's shell tab is
/// an ordinary terminal in the session's directory, and Restart of the
/// agent leaves it running: the same attachment keeps working after the
/// agent's host was replaced. Restart's reply itself lists that tab, marks
/// the new agent host available, and reports a status of the new run, not
/// an ended one; the later listing lists the tab too.
///
/// Why: the plan keeps shell tabs exactly as they are beside the new
/// surface; a Restart that replaced or detached them would lose the
/// user's shell work for an agent operation. The reply matters on its own
/// because the helm records it over the session's row: a reply listing no
/// tabs (as one built from the session's creation-time metadata did) let a
/// Delete in the moments after the Restart skip the open-tab question, or
/// leave the running shell out of it, and end that shell unasked
/// (R-PAD9D).
#[farhelm_testtrace::test]
async fn a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text with-a-tab").await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    let tab = h
        .client
        .open_tab(&session.id)
        .await
        .expect("open a shell tab");
    let (channel, replay, mut stream) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Tab { id: tab.id.clone() },
            "tab-lease",
        )
        .await
        .expect("attach the tab");
    let mut seen = replay;
    h.client
        .send_keys(
            channel,
            b"echo tab-in-$(basename \"$PWD\")-$((6*7))\r".to_vec(),
        )
        .await;
    let basename = fake
        .work
        .path()
        .file_name()
        .expect("a named directory")
        .to_string_lossy()
        .into_owned();
    wait_for(&mut stream, &mut seen, &format!("tab-in-{basename}-42"), 20).await;
    // The premise the reply is checked against: the session lists this one
    // tab, open, before the Restart.
    let before = h
        .client
        .list_sessions()
        .await
        .expect("list")
        .sessions
        .into_iter()
        .find(|row| row.id == session.id)
        .expect("the session")
        .tabs;
    assert_eq!(
        before.iter().map(|tab| &tab.id).collect::<Vec<_>>(),
        [&tab.id],
        "premise: the shell tab is listed before the Restart"
    );

    // No viewer attaches to the restarted agent here: an attach under
    // another lease takes the whole session over, tab included, which is
    // the ordinary one-client rule and not what this test is about.
    let reply = h
        .client
        .restart_session(&session.id, true)
        .await
        .expect("restart the direct agent");
    assert_eq!(
        reply.tabs.iter().map(|tab| &tab.id).collect::<Vec<_>>(),
        [&tab.id],
        "Restart's reply lists the shell tab it left running: {reply:?}"
    );
    assert!(
        !reply.terminal_missing,
        "Restart's reply marks the new agent host available: {reply:?}"
    );
    // Which of these the new run is in when the reply is built depends on
    // how far its runtime got with the new host; none of them is an ended
    // run's.
    assert!(
        matches!(
            reply.status,
            SessionStatus::Unknown | SessionStatus::Running | SessionStatus::Idle
        ),
        "Restart's reply reports the new run's status: {reply:?}"
    );
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    h.client
        .send_keys(channel, b"echo still-here-$((6*8))\r".to_vec())
        .await;
    wait_for(&mut stream, &mut seen, "still-here-48", 20).await;
    let tabs = h
        .client
        .list_sessions()
        .await
        .expect("list")
        .sessions
        .into_iter()
        .find(|row| row.id == session.id)
        .expect("the session")
        .tabs;
    assert_eq!(tabs.len(), 1, "{tabs:?}");
    assert_eq!(tabs[0].id, tab.id);
}
