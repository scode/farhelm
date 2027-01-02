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
//! a pending permission request, a form) is the host's, not the viewer's or the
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
//!   conversation on the running agent (`/clear`), the supervisor's prompt
//!   queue (across viewers and a supervisor restart, taking a prompt back,
//!   and `/clear` refused over it), permission
//!   requests across a viewer and a supervisor going away, the agent's forms
//!   (each answer, a stopped turn, and the same two departures), the launch
//!   chain's
//!   isolation of the protocol (under bash, zsh where it is installed, and
//!   the launch scope wrapper where a user manager runs),
//!   output lost while no supervisor reads, Restart (a viewer attached
//!   before a load replay included), Stop and Delete, the startup reclaim of
//!   orphaned agent hosts, and shell tabs beside a direct agent.

use crate::direct_viewer::{DirectViewer, flatten};
use crate::harness::*;
use farhelm_helm::CreateExtras;
use farhelm_proto::direct_agent::{
    DirectAgentInput, DirectAgentOutput, DirectAgentSnapshot, IfWaiting, NoticeKind,
    PermissionOutcome, PromptEntry, PromptRecording, PromptState, QuestionAction, QuestionAnswer,
    QuestionFieldKind, QuestionOutcome, QuestionRequest, QuestionValue, QueuedPrompt, StopReason,
    StopTarget, ToolKind, ToolOutcome, Undelivered,
};
use farhelm_proto::{
    AgentKind, FailedRun, LaunchHarness, LaunchPermission, LaunchSelection, RestartOffer,
    SessionLaunch,
};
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
pub(crate) struct FakeAcp {
    work: farhelm_teststate::TestDir,
    log: PathBuf,
    marker: String,
}

impl FakeAcp {
    pub(crate) fn new() -> FakeAcp {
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
    pub(crate) fn agent_argv(&self, extra: &[&str]) -> Vec<String> {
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

    /// An Antigravity (Farhelm) agent launch, Guarded, running `start` where
    /// the helm would run `agy acp`: the shape the helm's compiler gives a
    /// direct agent (no `{farhelm_args}`, no resume command).
    pub(crate) fn launch_of(start: Vec<String>) -> SessionLaunch {
        SessionLaunch::Agent {
            custom_reporting: None,
            selection: LaunchSelection {
                custom_agent: None,
                harness: LaunchHarness::AntigravityAcp,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Guarded),
                guarded_reviewer: None,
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

    /// Every prompt the agent has received, in the order it read them: the
    /// prompt's text (its text blocks joined by newlines, as the fake agent
    /// reads them) and the names of the files linked with it. The order is
    /// the order the supervisor wrote them, since the fake agent logs each
    /// message as it reads it.
    fn prompts(&self) -> Vec<(String, Vec<String>)> {
        self.received()
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|message| message["method"] == "session/prompt")
            .map(|message| {
                let blocks = message["params"]["prompt"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                let text = blocks
                    .iter()
                    .filter_map(|block| block["text"].as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                let links = blocks
                    .iter()
                    .filter(|block| block["type"] == "resource_link")
                    .filter_map(|block| block["name"].as_str().map(str::to_string))
                    .collect();
                (text, links)
            })
            .collect()
    }

    /// The `sessionId` of each message calling `method` the agent has
    /// received, in order. This distinguishes a prompt to the original
    /// conversation from one to a conversation opened during a clear.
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
pub(crate) async fn create(
    h: &Harness,
    fake: &FakeAcp,
    launch: SessionLaunch,
    prompt: &str,
) -> SessionInfo {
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
pub(crate) async fn wait_for_status(h: &Harness, id: &str, status: SessionStatus) -> SessionInfo {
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
pub(crate) fn agent_sockets(state: &Path) -> Vec<PathBuf> {
    match std::fs::read_dir(state.join("agents")) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).collect(),
        Err(_) => Vec::new(),
    }
}

// ---- The viewer ------------------------------------------------------------------

// Keep the fixture's assertions and short waits here. Live checks use the
// fallible methods directly so they can classify an agent's refusal.
impl DirectViewer {
    async fn connect(sup: &Arc<Supervisor>) -> Self {
        Self::try_connect(sup, Duration::from_secs(WAIT_SECS))
            .await
            .expect("connect viewer")
    }

    /// A refusal here fails the test even if the next attempt would succeed.
    async fn attach(&mut self, session: &str, channel: u32) {
        self.try_attach(session, channel, Duration::from_secs(WAIT_SECS), false)
            .await
            .expect("attach viewer");
    }

    /// Allow the runtime to finish adopting its host after Create or Restart.
    async fn attach_once_served(&mut self, session: &str, channel: u32) {
        self.try_attach_once_served(session, channel, Duration::from_secs(WAIT_SECS))
            .await
            .expect("attach viewer after adoption");
    }

    async fn input(&mut self, channel: u32, input: &DirectAgentInput) {
        self.try_input(channel, input, Duration::from_secs(WAIT_SECS))
            .await
            .expect("send viewer input");
    }

    /// Include the fake agent's events in a failure to expose unexpected ordering.
    async fn until(&mut self, what: &str, done: impl Fn(&DirectViewer) -> bool) {
        if let Err(error) = self
            .try_until(what, Duration::from_secs(WAIT_SECS), done)
            .await
        {
            panic!("{error}, received {:?}", self.received);
        }
    }

    /// Every attach starts with the snapshot, even when the transcript is empty.
    fn snapshot_at_attach(&self, channel: u32) -> &DirectAgentSnapshot {
        match self.on(channel).first() {
            Some(DirectAgentOutput::Snapshot(snapshot)) => snapshot,
            other => panic!("an attach starts with a snapshot, not {other:?}"),
        }
    }

    /// The small records and lists here fit in one message. It must follow the
    /// snapshot before ReplayComplete, even if there are no live events.
    fn record_at_attach(&self, channel: u32) -> (String, u64, Vec<PromptEntry>, Vec<Undelivered>) {
        let replay = &self.on(channel)[..self.replayed[&channel]];
        match replay {
            [
                DirectAgentOutput::Snapshot(_),
                DirectAgentOutput::Prompts {
                    ledger,
                    accepted,
                    record,
                    undelivered,
                    last: true,
                },
            ] => (
                ledger.clone(),
                *accepted,
                record.clone(),
                undelivered.clone(),
            ),
            other => panic!("expected a snapshot and a complete prompt record, got {other:?}"),
        }
    }

    /// The pending permission requests in `channel`'s catch-up snapshot.
    fn pending_at_attach(
        &self,
        channel: u32,
    ) -> Vec<farhelm_proto::direct_agent::PermissionRequest> {
        self.snapshot_at_attach(channel).pending_permissions.clone()
    }

    /// The forms waiting in `channel`'s catch-up snapshot.
    fn forms_at_attach(&self, channel: u32) -> Vec<QuestionRequest> {
        self.snapshot_at_attach(channel).pending_questions.clone()
    }

    /// The prompts the supervisor held as of `channel`'s catch-up snapshot.
    fn queue_at_attach(&self, channel: u32) -> Vec<QueuedPrompt> {
        self.snapshot_at_attach(channel).queued_prompts.clone()
    }

    /// The run `channel`'s catch-up snapshot names.
    fn run_at_attach(&self, channel: u32) -> FailedRun {
        self.snapshot_at_attach(channel).run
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
            DirectAgentOutput::AssistantTextDelta { text, .. } => out.push_str(text),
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

/// Spec (R-GB343, R-D4659, R-N0Z5E): a create of an Antigravity (Farhelm)
/// launch starts the agent in an agent host and opens its protocol session
/// (`initialize`, `session/new`, Guarded selects Auto via configuration).
/// The initial prompt is the first turn. A viewer catches up and then
/// streams a scripted turn's thought, edit tool call, plan and text live; a
/// prompt from another agent (`PromptSession`, `PromptDelivery::Direct`) is
/// a turn the viewer sees as the user's; and the listing reads Idle between
/// turns with nothing missing.
///
/// Why: this is the path every direct agent session takes, and the one place
/// the create, the launch chain, the runtime and the stream are exercised
/// together over the real wire. The second prompt starts after replay, so
/// the supervisor must acknowledge the saved prompt by ID on the live
/// stream and date its reply and both ends of the scripted edit.
#[farhelm_testtrace::test]
async fn a_direct_agent_starts_streams_and_takes_prompts_from_viewers_and_agents() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), "text first-answer").await;
    let row = wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert!(!row.terminal_missing, "{row:?}");
    assert_eq!(fake.calls("initialize"), 1, "{}", fake.received());
    assert_eq!(fake.calls("session/new"), 1, "{}", fake.received());
    assert_eq!(config_values_sent(&fake, "mode"), ["auto"]);
    assert_eq!(fake.calls("session/set_mode"), 0, "{}", fake.received());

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
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "think pondering\nedit src/lib.rs\nplan read;write\ntext second-answer"
                    .to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
        )
        .await;
    viewer
        .until("the scripted turn's end", |viewer| {
            viewer.turns_finished(2) >= 1
        })
        .await;
    let live = &viewer.on(2)[viewer.replayed[&2]..];
    // The write-ahead checkpoint already holds this prompt by the time
    // the fake agent can answer it. The launch accounts for the first one.
    assert!(
        live.iter().any(|event| matches!(
            event,
            DirectAgentOutput::PromptsSaved { prompt_ids, accepted: 2 }
                if prompt_ids.as_slice() == ["prompt-1"]
        )),
        "{live:?}"
    );
    assert!(
        live.iter().any(|event| matches!(
            event,
            DirectAgentOutput::ToolCallStarted {
                kind: ToolKind::Edit,
                started_at_ms: Some(_),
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
    assert!(
        live.iter().any(|event| matches!(
            event,
            DirectAgentOutput::ToolCallFinished {
                finished_at_ms: Some(_),
                ..
            }
        )),
        "{live:?}"
    );
    assert!(
        live.iter().any(|event| matches!(
            event,
            DirectAgentOutput::AssistantTextDelta {
                observed_at_ms: Some(_),
                ..
            }
        )),
        "{live:?}"
    );

    h.client
        .prompt_session(
            &session.id,
            "text from-another-agent",
            session.agent_instance.clone(),
        )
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
/// `initialize` and the initial prompt not sent again. Guarded is applied
/// again and the picked model is already set in the first snapshot.
/// The viewer attached before is ended, and a viewer attaching afterwards
/// sees the next conversation number and none of the old transcript.
/// The session lists Idle. The next prompt goes to the new conversation,
/// and a Restart resumes it.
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
    assert_eq!(config_values_sent(&fake, "mode"), ["auto"]);

    viewer.input(2, &DirectAgentInput::NewConversation).await;
    viewer
        .until("the viewer to be told to attach again", |viewer| {
            viewer.detached.contains_key(&2)
        })
        .await;
    let mut fresh = DirectViewer::connect(&h.sup).await;
    fresh.attach(&session.id, 3).await;
    assert_eq!(viewer.snapshot_at_attach(2).conversation, 0);
    assert_eq!(fresh.run_at_attach(3), viewer.run_at_attach(2));
    assert_eq!(fresh.snapshot_at_attach(3).conversation, 1);
    // The fake opens on flash. Setup must be done by the first snapshot,
    // so waiting for a later model update would hide an early switch.
    assert_eq!(model_shown(&fresh.on(3)[0]), Some("pro"));
    assert!(fresh.snapshot_at_attach(3).pending.is_none());
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(fake.calls("initialize"), 1, "{}", fake.received());
    assert_eq!(fake.calls("session/new"), 2, "{}", fake.received());
    assert_eq!(fake.calls("session/prompt"), 1, "{}", fake.received());
    assert_eq!(config_values_sent(&fake, "mode"), ["auto", "auto"]);
    assert_eq!(fake.calls("session/set_mode"), 0, "{}", fake.received());
    assert_eq!(processes_naming(&fake.marker), agents, "the same agent");
    let text = fresh.text(3);
    assert!(!text.contains("first-answer"), "{text}");

    fresh.input(3, &prompt_input("text after-clear", &[])).await;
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

/// A Guarded clear that cannot establish an asking mode leaves the
/// viewer attached to the old conversation. A second clear can still
/// switch on the same agent (R-BWGME, R-3CZP5).
///
/// The viewer could keep showing the old settings even if prompts went
/// elsewhere. Check both the IDs on the wire and the settings the fake
/// reads in the conversation that actually got each prompt.
#[farhelm_testtrace::test]
async fn a_refused_guarded_clear_keeps_the_old_conversation_and_allows_a_retry() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let launch = fake.launch(&["--refuse-first-clear-mode"]);
    let session = create(&h, &fake, launch, "text first-answer").await;
    let mut viewer = pick_pro_high(&h, &session.id).await;
    assert_eq!(said(viewer.on(2)), "first-answer");
    assert_eq!(config_values_sent(&fake, "mode"), ["auto"]);

    viewer.input(2, &DirectAgentInput::NewConversation).await;
    viewer
        .until("the result of the first clear", |v| {
            v.detached.contains_key(&2)
                || warnings(v.on(2))
                    .iter()
                    .any(|text| text.starts_with("The conversation was not cleared:"))
                || clears_refused(v.on(2)).next().is_some()
        })
        .await;
    assert!(!viewer.detached.contains_key(&2), "{}", fake.received());
    assert_eq!(clears_refused(viewer.on(2)).next(), None);
    assert_eq!(config_values_sent(&fake, "mode"), ["auto", "auto"]);
    assert_eq!(
        fake.session_ids("session/set_config_option").last(),
        Some(&format!("{}-2", fake.marker)),
        "{}",
        fake.received()
    );
    assert_settings(&viewer, 2, "pro", Some("high"));
    viewer
        .input(2, &prompt_input("text old:\nsettings", &[]))
        .await;
    viewer
        .until("the old conversation's answer", |v| {
            v.turns_finished(2) == 1
        })
        .await;
    assert!(said(viewer.on(2)).ends_with("old:auto pro high"));
    assert_eq!(
        fake.session_ids("session/prompt"),
        [fake.marker.as_str(); 2]
    );

    viewer.input(2, &DirectAgentInput::NewConversation).await;
    viewer
        .until("the retry to replace the viewer", |v| {
            v.detached.contains_key(&2)
        })
        .await;
    let mut fresh = DirectViewer::connect(&h.sup).await;
    fresh.attach(&session.id, 3).await;
    assert_eq!(fresh.run_at_attach(3), viewer.run_at_attach(2));
    assert_eq!(fresh.snapshot_at_attach(3).conversation, 1);
    assert!(said(fresh.on(3)).is_empty());
    assert_settings(&fresh, 3, "pro", Some("high"));
    fresh.input(3, &prompt_input("settings", &[])).await;
    fresh
        .until("the new conversation's answer", |v| {
            v.turns_finished(3) == 1
        })
        .await;
    assert_eq!(said(fresh.on(3)), "auto pro high");
    assert_eq!(fake.calls("initialize"), 1);
    assert_eq!(fake.calls("session/new"), 3);
    assert_eq!(
        fake.session_ids("session/prompt"),
        [
            fake.marker.clone(),
            fake.marker.clone(),
            format!("{}-3", fake.marker)
        ]
    );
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
    // A clear that fails says so in a warning, and a refused one in the
    // notice of a refused input. Both keep the viewer attached; stop on that too, so the failure shows its reason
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
    fresh.input(6, &prompt_input("text after-clear", &[])).await;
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

// ---- Which settings survive a restart ----------------------------------------------

/// Pick a pair that the fake never opens on. Wait for each answer separately
/// so neither request can supersede the other. The returned viewer is still
/// attached for tests that immediately clear the conversation.
async fn pick_pro_high(h: &Harness, id: &str) -> DirectViewer {
    wait_for_status(h, id, SessionStatus::Idle).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(id, 2).await;
    assert_settings(&viewer, 2, "flash", Some("low"));
    for (option_id, value) in [("model", "pro"), ("thinking", "high")] {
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
    assert_settings(&viewer, 2, "pro", Some("high"));
    viewer
}

/// Read both options from the same metadata update. Looking back for
/// each value separately would miss a model that dropped the effort menu.
fn assert_settings(viewer: &DirectViewer, channel: u32, model: &str, effort: Option<&str>) {
    let event = viewer
        .on(channel)
        .iter()
        .rev()
        .find(|event| {
            matches!(
                event,
                DirectAgentOutput::Snapshot(_) | DirectAgentOutput::SessionMetaUpdated(_)
            )
        })
        .expect("the attached viewer has metadata");
    assert_eq!(model_shown(event), Some(model), "{event:?}");
    assert_eq!(option_shown(event, "thinking"), effort, "{event:?}");
}

/// Restart must reapply Guarded and use the accepted model and effort
/// even before a periodic commit. The harness has no ticker. The launch
/// still describes what was requested at
/// launch, and explicitly submitting that same launch clears both choices
/// for this and later runs (R-QHC43, R-X68AF, R-SEM24).
#[farhelm_testtrace::test]
async fn a_restart_keeps_the_viewers_model_and_effort() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let mut launch = fake.launch(&[]);
    let SessionLaunch::Agent { selection, .. } = &mut launch else {
        unreachable!("an agent launch");
    };
    selection.model = Some("flash".to_string());
    selection.effort = Some(farhelm_proto::launch::LaunchEffort::Low.into());
    let session = create(&h, &fake, launch.clone(), "text first-answer").await;
    pick_pro_high(&h, &session.id).await;
    assert_eq!(
        h.sup.saved_direct_config_for_test(&session.id),
        None,
        "no ticker has saved the switch yet"
    );

    let restarted = restart_and_attach(&h, &session).await;
    assert_settings(&restarted, 5, "pro", Some("high"));
    assert_eq!(fake.calls("session/resume"), 1, "{}", fake.received());
    assert_eq!(config_values_sent(&fake, "mode"), ["auto", "auto"]);
    assert_eq!(config_values_sent(&fake, "model"), ["pro", "pro"]);
    assert_eq!(config_values_sent(&fake, "thinking"), ["high", "high"]);
    let listed = wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(listed.launch, launch);

    h.client
        .restart_session_with(&session.id, true, Some(launch), None)
        .await
        .expect("Restart with");
    assert_eq!(h.sup.saved_direct_config_for_test(&session.id), None);
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    let mut reset = DirectViewer::connect(&h.sup).await;
    reset.attach(&session.id, 3).await;
    assert_settings(&reset, 3, "flash", Some("low"));
    let next = restart_and_attach(&h, &session).await;
    assert_settings(&next, 5, "flash", Some("low"));
}

/// A viewer learns the answer before the periodic commit. Wait for the
/// durable pair and a resumable conversation before simulating a reboot
/// or making an assertion about what the helm remembers.
async fn wait_for_saved_pair(h: &Harness, id: &str) {
    wait_for_listing_with(
        || async {
            let snapshot = snapshot_of(h, id).await;
            Ok((
                snapshot.restart_offer,
                h.sup.saved_direct_config_for_test(id),
            ))
        },
        WAIT_SECS,
        "the ticker to commit the conversation and both accepted settings",
        |(offer, pair)| {
            *offer == RestartOffer::Resume
                && pair.as_ref().is_some_and(|p| {
                    p.model.as_deref() == Some("pro") && p.effort.as_deref() == Some("high")
                })
        },
    )
    .await;
}

/// After a reboot there is no live driver or checkpoint to ask. The
/// supervisor can recover the pair only from the session row, and only
/// if the ticker committed it before the machine went away. The row has
/// the conversation ID but no transcript. Even though this peer offers
/// resume, Restart must load that ID to show the exchange again (R-TK73X).
#[farhelm_testtrace::test]
async fn restart_after_reboot_keeps_the_viewers_model_and_effort() {
    let seams = |boot: &'static str| SupervisorSeams {
        boot_id: Arc::new(move || Ok(Some(boot.to_string()))),
        ..scopeless_seams()
    };
    let h = harness_with_seams(SupervisorTimeouts::default(), seams("before")).await;
    let serving = crate::hook_identity::ServeTask::spawn(&h.sup, h.state.path()).await;
    let fake = FakeAcp::new();
    let history = fake.work.path().join("exchange.json");
    let launch = fake.launch(&["--replay-text", history.to_str().unwrap()]);
    let session = create(&h, &fake, launch, "text first-answer").await;
    let original = pick_pro_high(&h, &session.id).await;
    assert_eq!(said(original.on(2)), "first-answer");
    drop(original);
    wait_for_saved_pair(&h, &session.id).await;
    serving.stop().await;
    let h = h
        .restart_supervisor(|state| async move {
            end_all_terminals(&state).await;
            assert!(agent_sockets(&state).is_empty());
            new_supervisor(
                &state,
                farhelm_bin().into(),
                SupervisorTimeouts::default(),
                seams("after"),
            )
            .await
            .expect("post-reboot supervisor")
        })
        .await;
    // Boot classification precedes the asynchronous check of the old
    // socket. Wait because Restart refuses while that check is outstanding.
    // Once the host is gone, drop even its handle to exercise a row
    // with no runtime from which to recover the settings.
    wait_for_listing(
        &h.client,
        WAIT_SECS,
        "the previous agent host to be gone",
        |rows| {
            rows.iter().any(|row| {
                row.id == session.id
                    && row.terminal_missing
                    && row.status == SessionStatus::Interrupted
            })
        },
    )
    .await;
    h.sup
        .forget_agent_terminal_for_test(&session.id)
        .await
        .unwrap();
    let row = snapshot_of(&h, &session.id).await;
    assert_eq!(row.restart_offer, RestartOffer::Resume);
    let before = fake.received();
    let mut restarted = restart_and_attach(&h, &session).await;
    assert_settings(&restarted, 5, "pro", Some("high"));
    // The prompt itself contains the answer. Count each side in its
    // own events so the echoed prompt alone can't satisfy both checks.
    let replay = &restarted.snapshot_at_attach(5).transcript;
    let prompts: Vec<_> = replay
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::UserPrompt { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(prompts, ["text first-answer"]);
    assert_eq!(said(replay), "first-answer");

    restarted
        .input(5, &prompt_input("text next-answer", &[]))
        .await;
    restarted
        .until("the next turn in the loaded conversation", |viewer| {
            viewer.turns_finished(5) == 1
        })
        .await;
    assert_eq!(
        said(&restarted.on(5)[restarted.replayed[&5]..]),
        "next-answer"
    );

    // The answer puts all the setup and prompt calls in the agent's
    // log. Check the whole sequence so a second open or an automatic
    // resend can't pass on the strength of the recovered display.
    let received = fake.received();
    let calls: Vec<serde_json::Value> = received
        .strip_prefix(&before)
        .expect("the fake appends across processes")
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        calls
            .iter()
            .map(|call| (
                call["method"].as_str().unwrap(),
                call["params"]["configId"].as_str()
            ))
            .collect::<Vec<_>>(),
        [
            ("initialize", None),
            ("session/load", None),
            ("session/set_config_option", Some("mode")),
            ("session/set_config_option", Some("model")),
            ("session/set_config_option", Some("thinking")),
            ("session/prompt", None),
        ],
        "{received}"
    );
    for call in &calls[1..] {
        assert_eq!(call["params"]["sessionId"], fake.marker, "{call}");
    }
    assert_eq!(calls[2]["params"]["value"], "auto");
    assert_eq!(
        fake.prompts(),
        [
            ("text first-answer".to_string(), vec![]),
            ("text next-answer".to_string(), vec![])
        ]
    );
}

/// A missing effort option drops only the saved effort. Both ways of
/// reopening a conversation must warn once, even though Restart carries
/// the previous transcript. When effort returns, the old choice must not.
#[farhelm_testtrace::test]
async fn restart_and_clear_forget_an_unavailable_effort_after_warning_once() {
    let h = direct_harness().await;
    for clear in [false, true] {
        let fake = FakeAcp::new();
        let gate = fake.work.path().join("omit-effort");
        let launch = fake.launch(&["--omit-effort-while", gate.to_str().unwrap()]);
        let session = create(&h, &fake, launch, "text first-answer").await;
        let mut viewer = pick_pro_high(&h, &session.id).await;
        std::fs::write(&gate, "").unwrap();
        let mut fresh = if clear {
            viewer.input(2, &DirectAgentInput::NewConversation).await;
            viewer
                .until("the clear", |v| v.detached.contains_key(&2))
                .await;
            let mut fresh = DirectViewer::connect(&h.sup).await;
            fresh.attach(&session.id, 5).await;
            fresh
        } else {
            restart_and_attach(&h, &session).await
        };
        let count = |v: &DirectViewer| {
            warnings(v.on(5))
                .into_iter()
                .filter(|text| text.contains("does not offer effort high"))
                .count()
        };
        fresh
            .until("the unavailable effort warning", |v| count(v) > 0)
            .await;
        assert_settings(&fresh, 5, "pro", None);
        if clear {
            // Exercise the chosen model in the new conversation before
            // restarting it.
            fresh.input(5, &prompt_input("text after-clear", &[])).await;
            fresh
                .until("delivery after the clear", |v| v.turns_finished(5) == 1)
                .await;
        }
        let next = restart_and_attach(&h, &session).await;
        let saved = h.sup.saved_direct_config_for_test(&session.id).unwrap();
        assert_eq!(saved.model.as_deref(), Some("pro"));
        assert_eq!(saved.effort, None);
        assert_settings(&next, 5, "pro", None);
        assert_eq!(count(&next), 1, "{:?}", warnings(next.on(5)));
        std::fs::remove_file(&gate).unwrap();
        let restored = restart_and_attach(&h, &session).await;
        assert_settings(&restored, 5, "pro", Some("low"));
        assert_eq!(count(&restored), 1, "{:?}", warnings(restored.on(5)));
    }
}

/// An authenticated CLI Restart must refuse a working agent until the caller
/// consents, tell the caller which flag gives consent, then resume with
/// the same pair as the UI. The helm may learn about the work from the
/// listing or only at dispatch. Either refusal needs the same remedy.
/// New sessions, including those copied from a running session, use its
/// launch. Exercise the helm's history too, since that is where the
/// launcher gets the choices it offers again (R-QHC43, R-KJ5VF).
#[farhelm_testtrace::test]
async fn agent_restart_keeps_the_choices_but_new_sessions_use_the_launch() {
    use crate::agent_listing_real_stack::{
        agent_command_args, allow_agents_without_asking, await_local_host, bare_session_id,
        session_token,
    };
    use crate::hook_identity::ServeTask;
    use serde_json::json;

    let fake = FakeAcp::new();
    let h = direct_harness().await;
    let serving = ServeTask::spawn(&h.sup, h.state.path()).await;
    let helm = start_helm(h.state.path()).await;
    let client = helm.client();
    await_local_host(&client, &helm.base).await;
    allow_agents_without_asking(&client, &helm.base).await;

    // The wrapper ignores the appended agy and acp words. Each process
    // names its own conversation even though Clone copies the wrapper.
    std::fs::write(
        fake.work.path().join("agent.sh"),
        format!(
            "exec {} fake-acp --session-id \"$FARHELM_SESSION_ID\"\n",
            shell_words::quote(fixtures_bin())
        ),
    )
    .unwrap();
    let mut selection = fake.launch(&[]).agent_selection().unwrap().clone();
    selection.wrapper_prefix = Some(vec!["/bin/sh".into(), "./agent.sh".into()]);
    let sessions = format!("{}/api/sessions", helm.base);
    let body = json!({"cwd": fake.cwd(), "launch": selection});
    let (status, created) = post(&client, &sessions, body.clone()).await;
    assert!(status.is_success(), "{created}");
    let target: SessionInfo = serde_json::from_str(&created).unwrap();
    let id = bare_session_id(&target.id);
    let list = wait_for_listing_with(
        || async { Ok(serde_json::from_value(get_json(&client, &sessions).await)?) },
        WAIT_SECS,
        "the helm offers Restart",
        |list: &farhelm_proto::ui_channel::SessionList| {
            list.sessions.iter().any(|row| {
                row.info.id == target.id && row.info.restart_offer == RestartOffer::Resume
            })
        },
    )
    .await;
    let host = list
        .sessions
        .iter()
        .find(|row| row.info.id == target.id)
        .unwrap()
        .host;
    let history_url = format!("{}/api/launch-history?host={host}", helm.base);
    let history = get_json(&client, &history_url).await;
    assert_eq!(history["launches"][0]["selection"], json!(selection));
    let previous = pick_pro_high(&h, &id).await.run_at_attach(2);
    wait_for_saved_pair(&h, &id).await;
    assert_eq!(get_json(&client, &history_url).await, history);

    // A different session supplies the credential so the Restart cannot
    // tear down its own caller.
    let (status, created) = post(&client, &sessions, body.clone()).await;
    assert!(status.is_success(), "{created}");
    let controller: SessionInfo = serde_json::from_str(&created).unwrap();
    wait_for_status(&h, &bare_session_id(&controller.id), SessionStatus::Idle).await;
    let token = session_token(h.state.path(), &controller.id).await;
    let socket = h.state.path().join("supervisor.sock");
    let gate = fake.work.path().join("keep-working");
    h.client
        .prompt_session(&id, &format!("await {}", gate.display()), None)
        .await
        .unwrap();
    wait_for_status(&h, &id, SessionStatus::Running).await;
    let refused = crate::agent_listing_real_stack::spawn_agent_command_args(
        &["restart", "--session", &target.id],
        &controller.id,
        &token,
        &socket,
    )
    .await;
    let message = String::from_utf8_lossy(&refused.stderr);
    assert!(
        !refused.status.success()
            && message.contains(
                "the target session's agent is working; pass --stop-if-running to stop and restart it"
            ),
        "{message}"
    );
    wait_for_status(&h, &id, SessionStatus::Running).await;
    agent_command_args(
        &["restart", "--session", &target.id, "--stop-if-running"],
        &controller.id,
        &token,
        &socket,
    )
    .await;
    let row = wait_for_status(&h, &id, SessionStatus::Idle).await;
    assert_eq!(row.launch, target.launch);
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&id, 2).await;
    assert_ne!(viewer.run_at_attach(2), previous);
    assert_settings(&viewer, 2, "pro", Some("high"));

    let cloned = agent_command_args(
        &[
            "clone",
            "--source-session",
            &target.id,
            "--host",
            "this machine",
        ],
        &controller.id,
        &token,
        &socket,
    )
    .await;
    let clone_id = bare_session_id(cloned.trim());
    assert_ne!(clone_id, id);
    let clone = wait_for_status(&h, &clone_id, SessionStatus::Idle).await;
    assert_eq!(clone.launch, target.launch);
    // Check the clone's opening settings before switching them too, so
    // both forms of Replace have a source with an accepted override.
    pick_pro_high(&h, &clone_id).await;
    wait_for_saved_pair(&h, &clone_id).await;
    for (source, request) in [
        (target.id.as_str(), json!({})),
        (cloned.trim(), json!({"with": body})),
    ] {
        let (status, result) =
            post(&client, &format!("{sessions}/{source}/replace"), request).await;
        assert!(status.is_success(), "{result}");
        let replacement: SessionInfo = serde_json::from_str(&result).unwrap();
        assert_ne!(replacement.id, source);
        assert_eq!(replacement.launch, target.launch);
        let replacement_id = bare_session_id(&replacement.id);
        wait_for_status(&h, &replacement_id, SessionStatus::Idle).await;
        let mut fresh = DirectViewer::connect(&h.sup).await;
        fresh.attach(&replacement_id, 3).await;
        assert_settings(&fresh, 3, "flash", Some("low"));
    }
    helm.stop().await;
    serving.stop().await;
}

/// Spec (R-D4659, R-S4ME6):
/// Antigravity's session says it takes a prompt mid-turn; a viewer's prompt
/// during a turn that a running command holds open goes to the agent at
/// once: the open turn ends as superseded right before the prompt and its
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
    assert_eq!(
        meta.mid_turn_behavior,
        farhelm_proto::direct_agent::MidTurnBehavior::Split,
        "{meta:?}"
    );

    let before = viewer.on(2).len();
    viewer
        .input(2, &prompt_input("text after-the-switch", &[]))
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
                    stop_reason: StopReason::Superseded,
                    finished_at_ms: None,
                }
            ),
        "the open turn ends as superseded right before the prompt: {live:?}"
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
            &prompt_input(&format!("text third-held\nawait {}", gate.display()), &[]),
        )
        .await;
    viewer
        .until("the third turn's marker", |viewer| {
            said(&viewer.on(2)[before..]).contains("third-held")
        })
        .await;
    assert!(!gate.exists(), "the third turn is held open");
    h.client
        .prompt_session(
            &session.id,
            "text delivered-mid-turn",
            session.agent_instance.clone(),
        )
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
                stop_reason: StopReason::Superseded,
                finished_at_ms: None,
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
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: format!("run build-step\ntext second-held\nawait {}", gate.display()),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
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
                stop_reason: StopReason::Superseded,
                finished_at_ms: None,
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
    viewer
        .input(
            2,
            &DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: 2 },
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

// ---- The prompt queue ------------------------------------------------------------
//
// The supervisor holds a session's only prompt queue
// (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-ACCKR). The
// driver's and runtime's own tests cover its rules with scripted records;
// these check that it holds over the real wire, a real agent host's
// checkpoint and a real supervisor restart.

/// The supervisor's prompt queue as `events` last showed it: the newest
/// whole-queue update, or the snapshot's list when no update came after it
/// (each update replaces the whole list, R-ACCKR). `None` before the
/// attach's snapshot.
fn queue_shown(events: &[DirectAgentOutput]) -> Option<&[QueuedPrompt]> {
    events.iter().rev().find_map(|event| match event {
        DirectAgentOutput::QueueUpdated { prompts, .. } => Some(prompts.as_slice()),
        DirectAgentOutput::Snapshot(snapshot) => Some(snapshot.queued_prompts.as_slice()),
        _ => None,
    })
}

/// The texts of `prompts`, oldest first; none when nothing was shown.
fn queued_texts(prompts: Option<&[QueuedPrompt]>) -> Vec<&str> {
    prompts
        .unwrap_or_default()
        .iter()
        .map(|prompt| prompt.text.as_str())
        .collect()
}

/// Escape on a prompt shown waiting must leave its turn alone if the queue has moved on.
fn take_back(prompt: &QueuedPrompt) -> DirectAgentInput {
    DirectAgentInput::Stop {
        target: StopTarget::Queued {
            prompt_id: prompt.prompt_id.clone(),
        },
    }
}

/// The queue updates in `events`, each as its whole list and the id it
/// names as taken back.
fn queue_updates(events: &[DirectAgentOutput]) -> Vec<(&[QueuedPrompt], Option<&str>)> {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::QueueUpdated { prompts, retracted } => {
                Some((prompts.as_slice(), retracted.as_deref()))
            }
            _ => None,
        })
        .collect()
}

/// The text of every notice in `events` that warns the viewer, a snapshot's
/// transcript included: the warnings, and the refusals of its input other
/// than a prompt or an answer to a question, which have a kind of their own
/// (`crates/farhelm-supervisor/src/service/direct_stream.rs`). A refused
/// prompt is a `PromptRefused`, which this leaves out.
fn warnings(events: &[DirectAgentOutput]) -> Vec<&str> {
    let mut found = Vec::new();
    for event in events {
        match event {
            DirectAgentOutput::Snapshot(snapshot) => found.extend(warnings(&snapshot.transcript)),
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning | NoticeKind::InputRefused,
                text,
            } => found.push(text.as_str()),
            _ => {}
        }
    }
    found
}

/// A viewer's prompt of `text` with `attachments` (host paths, as the
/// desktop app sends them once uploaded). Use a distinct first line per
/// send in a session. The queue tests use it to predict the sender's ID,
/// so a repeated first line can turn a queue test into a duplicate-ID test (R-QEZRK).
fn prompt_input(text: &str, attachments: &[&Path]) -> DirectAgentInput {
    DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.to_string(),
        attachments: attachments
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect(),
        recordings: Vec::new(),
        // One line only: an ID with a line break in it is refused.
        prompt_id: format!("id of {}", text.lines().next().unwrap_or_default()),
    }
}

/// Create a direct agent session whose first turn asks permission `title`
/// and waits for the answer, and attach a viewer on `channel` once it lists
/// as Waiting.
///
/// While a question waits the supervisor gives the agent no prompt, though
/// Antigravity otherwise takes one mid-turn (R-S4ME6), so every prompt the
/// test sends waits in the supervisor's queue until the question is
/// answered. It is the one way to hold prompts on a ready agent for as long
/// as a test needs, a supervisor restart included: the question itself
/// survives one (`a_pending_permission_survives_a_supervisor_restart`).
async fn session_held_by_a_question(
    h: &Harness,
    fake: &FakeAcp,
    title: &str,
    channel: u32,
) -> (SessionInfo, DirectViewer) {
    let session = create(h, fake, fake.launch(&[]), &format!("ask {title}")).await;
    wait_for_status(h, &session.id, SessionStatus::Waiting).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, channel).await;
    let asked = viewer.pending_at_attach(channel);
    assert!(
        asked.len() == 1 && asked[0].title == title,
        "premise: the first turn waits on its question: {asked:?}"
    );
    (session, viewer)
}

/// Send each of `prompts` (its text and attached host paths) on `channel`
/// while the session holds them, and wait until the queue shows them all,
/// oldest first, behind whatever it held before. Returns the queue as then
/// shown.
async fn queue(
    viewer: &mut DirectViewer,
    channel: u32,
    prompts: &[(&str, &[&Path])],
) -> Vec<QueuedPrompt> {
    let mut expected: Vec<String> = queued_texts(queue_shown(viewer.on(channel)))
        .into_iter()
        .map(str::to_string)
        .collect();
    for (text, attachments) in prompts {
        expected.push(text.to_string());
        viewer
            .input(channel, &prompt_input(text, attachments))
            .await;
    }
    viewer
        .until("every prompt sent to show as queued", |viewer| {
            queued_texts(queue_shown(viewer.on(channel))) == expected
        })
        .await;
    queue_shown(viewer.on(channel))
        .expect("waited for above")
        .to_vec()
}

/// Send two inputs on `channel` that mark the point by which everything an
/// input sent before them has reached the viewer, and wait for both, in
/// what the viewer received from index `from` on. Returns those events.
///
/// The supervisor handles one attachment's inputs in the order they arrive,
/// and the events each one causes reach the viewer in that order (R-HCKBW),
/// so a model change to `model` sent last shows its update after any event
/// an earlier input caused, and its request reaches the agent after any
/// cancel an earlier input sent. Refusals do not keep that order against
/// other events, only among themselves (`crates/farhelm-supervisor/src/
/// service/direct_stream.rs`), so the model change is preceded by an answer
/// to a question that does not exist, whose refusal comes after any refusal
/// of an earlier input. Of the warnings returned, that refusal is the one
/// the barrier itself causes. `model` must differ from the model in effect,
/// or no update would show.
async fn behind_barriers(
    viewer: &mut DirectViewer,
    channel: u32,
    from: usize,
    model: &str,
) -> Vec<DirectAgentOutput> {
    viewer
        .input(
            channel,
            &DirectAgentInput::RespondPermission {
                request_id: "no-such-request".to_string(),
                option_id: "allow".to_string(),
            },
        )
        .await;
    viewer
        .input(
            channel,
            &DirectAgentInput::SetConfigOption {
                option_id: "model".to_string(),
                value: model.to_string(),
            },
        )
        .await;
    viewer
        .until(
            "the refusal and the model change sent as barriers",
            |viewer| {
                let live = &viewer.on(channel)[from..];
                live.iter().any(|event| model_shown(event) == Some(model))
                    && warnings(live)
                        .iter()
                        .any(|text| text.contains("no longer waiting"))
            },
        )
        .await;
    viewer.on(channel)[from..].to_vec()
}

/// Answer `request` on `channel` with its option labeled `label`.
async fn answer(
    viewer: &mut DirectViewer,
    channel: u32,
    request: &farhelm_proto::direct_agent::PermissionRequest,
    label: &str,
) {
    viewer
        .input(
            channel,
            &DirectAgentInput::RespondPermission {
                request_id: request.request_id.clone(),
                option_id: option_labeled(request, label),
            },
        )
        .await;
}

/// Spec (R-ATSYP, R-ACCKR, R-ZE9PQ): prompts the supervisor
/// queues outlive the viewer that sent them and the supervisor itself. A
/// viewer that attaches after the sender went away gets the same queue in
/// its snapshot. The prompt record also tells it which prompt the sender
/// took back. A supervisor restart restores both from the agent host's
/// checkpoint. The queue keeps the same texts,
/// attachments and prompt IDs (R-QEZRK) in the same order. Once the question
/// holding the queue is answered, the agent receives the prompts in the
/// order they were sent, the attached file with its prompt, and never the
/// prompt taken back before the restart. The recording description follows the attachment from the
/// queue to the transcript, even though the agent never returns it.
///
/// Why: the queue lives in the supervisor so that switching sessions,
/// closing or updating the desktop app, and losing the connection cannot
/// lose or reorder a prompt the user already sent. The helm relays the
/// stream without keeping any of it (R-4DZA6), so to the supervisor each
/// of those looks like this test's viewer going away and another attaching
/// later. A supervisor restart (an update, a crash) is the harder case:
/// only the host's checkpoint carries the queue across it. It keeps the
/// senders' IDs, which is how an app that reconnects finds its own prompt
/// again (R-A70GF).
///
/// Readiness: a prompt joining the queue reaches viewers without waiting
/// for a checkpoint, so the test takes the newest prompt back before the
/// restart. A retraction reaches viewers only once the host has accepted a
/// checkpoint holding it, and that checkpoint holds every earlier change
/// too (R-650Q4), so its update is the sign that the queue the restart
/// must restore is saved. The test relies on that order and does not check
/// it: a build that showed the retraction first would still ask for the
/// checkpoint at once, and it would almost always be accepted before the
/// restart. The runtime's tests check the order
/// (`a_retraction_reaches_viewers_once_a_checkpoint_holds_it`,
/// `an_attach_waits_for_a_retraction_to_be_saved`).
#[farhelm_testtrace::test]
async fn queued_prompts_outlive_their_viewer_and_a_supervisor_restart() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let notes = fake.work.path().join("notes.txt");
    std::fs::write(&notes, b"attached notes").expect("write the attached file");
    let (session, mut viewer) = session_held_by_a_question(&h, &fake, "hold-the-queue", 2).await;
    // Only the viewer can say which bytes came from dictation. The fake agent
    // sees an ordinary file reference and never needs to decode audio.
    let audio = fake.work.path().join("clip.wav");
    std::fs::write(&audio, b"fixture").expect("write the attached recording");
    let recordings = vec![PromptRecording {
        attachment: 0,
        duration_ms: 6_000,
        instruction: Some(0..4),
    }];
    viewer
        .input(
            2,
            &DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "text queued-one".into(),
                attachments: vec![audio.to_string_lossy().into_owned()],
                recordings: recordings.clone(),
                prompt_id: "id of text queued-one".to_string(),
            },
        )
        .await;
    viewer
        .until("the recording to join the queue", |viewer| {
            queued_texts(queue_shown(viewer.on(2))) == ["text queued-one"]
        })
        .await;
    let held = queue(
        &mut viewer,
        2,
        &[
            ("text queued-two", &[notes.as_path()]),
            ("text queued-three", &[]),
            ("text taken-back", &[]),
        ],
    )
    .await;
    assert_eq!(
        fake.prompts().len(),
        1,
        "premise: only the first turn's prompt reached the agent: {}",
        fake.received()
    );
    assert_eq!(held[0].recordings, recordings);
    assert_eq!(
        held.iter()
            .map(|prompt| prompt.prompt_id.as_str())
            .collect::<Vec<_>>(),
        [
            "id of text queued-one",
            "id of text queued-two",
            "id of text queued-three",
            "id of text taken-back",
        ],
        "the queue names each prompt by the ID it was sent with"
    );
    let newest = &held[3];
    viewer.input(2, &take_back(newest)).await;
    viewer
        .until("the retraction, shown once saved", |viewer| {
            queue_updates(viewer.on(2))
                .iter()
                .any(|(_, retracted)| *retracted == Some(newest.prompt_id.as_str()))
        })
        .await;
    let saved = queue_shown(viewer.on(2)).expect("shown").to_vec();
    assert_eq!(saved, held[..3], "the newest prompt alone was taken back");
    drop(viewer);

    let mut again = DirectViewer::connect(&h.sup).await;
    again.attach(&session.id, 3).await;
    assert_eq!(
        again.queue_at_attach(3),
        saved,
        "a viewer attaching after the sender left gets the same queue"
    );
    let (ledger, accepted, record, undelivered) = again.record_at_attach(3);
    assert!(undelivered.is_empty(), "a take-back is not a lost prompt");
    assert_eq!(accepted, 5, "the launch and four queued prompts");
    assert_eq!(record.len(), 5, "{record:?}");
    assert_eq!(record[0].state, PromptState::Sent);
    assert!(record.iter().all(|entry| entry.saved), "{record:?}");
    for (entry, prompt) in record[1..].iter().zip(&held) {
        assert_eq!(entry.prompt_id, prompt.prompt_id);
        let expected = if prompt.prompt_id == newest.prompt_id {
            PromptState::TakenBack
        } else {
            PromptState::Waiting
        };
        assert_eq!(entry.state, expected, "{entry:?}");
    }
    drop(again);

    let h = restart(h).await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    let mut restored = DirectViewer::connect(&h.sup).await;
    restored.attach(&session.id, 4).await;
    let after_restart = restored.queue_at_attach(4);
    assert_eq!(
        restored.record_at_attach(4),
        (ledger, accepted, record, undelivered),
        "a reconnect settles the same prompt IDs after a supervisor restart"
    );
    assert_eq!(
        after_restart, saved,
        "the restored queue keeps the same IDs, contents and order"
    );
    let asked = restored.pending_at_attach(4);
    assert_eq!(
        asked.len(),
        1,
        "premise: the question still holds the queue: {asked:?}"
    );

    answer(&mut restored, 4, &asked[0], "Allow").await;
    restored
        .until("the last queued prompt's answer", |viewer| {
            said(viewer.on(4)).contains("queued-three")
        })
        .await;
    assert_eq!(
        queued_texts(queue_shown(restored.on(4))),
        Vec::<&str>::new(),
        "every queued prompt left the queue"
    );
    let notes_name = "notes.txt".to_string();
    assert!(
        restored.on(4).iter().any(|event| matches!(event,
            DirectAgentOutput::UserPrompt { text, recordings: echoed, .. }
            if text == "text queued-one" && *echoed == recordings
        )),
        "the transcript keeps the recording after it leaves the queue"
    );
    assert_eq!(
        fake.prompts(),
        [
            ("ask hold-the-queue".to_string(), vec![]),
            ("text queued-one".to_string(), vec!["clip.wav".to_string()]),
            ("text queued-two".to_string(), vec![notes_name]),
            ("text queued-three".to_string(), vec![]),
        ],
        "the agent got the queue in order, and not the prompt taken back: {}",
        fake.received()
    );
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
}

/// Spec (R-HCKBW, R-ACCKR, R-ZE9PQ): a stop naming the newest
/// queued prompt takes it out of the queue: the viewer gets one queue
/// update naming it as taken back and listing the rest, with no warning,
/// and a viewer attaching afterwards gets the queue without it. A
/// stop aimed at a queued prompt that has meanwhile gone to the agent
/// does nothing: no queue update, no warning, no cancel sent to the agent,
/// and the turn that prompt started runs on to its own end, finished
/// rather than cancelled.
///
/// Why: Escape in an empty editor sends exactly this (R-ATSYP), and the
/// queue can move on between the frame the user saw and the moment the
/// supervisor reads the request. A press that raced the prompt it aimed at
/// must neither cancel the turn that prompt started, which would also stop
/// the commands the agent left running, nor tell the user that something
/// went wrong.
///
/// The order of input is the oracle for "nothing else happened": each
/// retraction is followed by the inputs of [`behind_barriers`], and only
/// once both have shown is what the retraction caused (or did not cause)
/// checked, so a warning, a second queue update or a cancel it caused
/// would already have been read.
#[farhelm_testtrace::test]
async fn a_retraction_takes_back_the_newest_prompt_and_a_stale_one_changes_nothing() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let gate = fake.work.path().join("dispatched-turn-gate");
    let (session, mut viewer) = session_held_by_a_question(&h, &fake, "hold-the-queue", 2).await;
    let first_text = format!("text first-queued\nawait {}", gate.display());
    let held = queue(
        &mut viewer,
        2,
        &[(&first_text, &[]), ("text second-queued", &[])],
    )
    .await;
    let (first, second) = (held[0].clone(), held[1].clone());

    let before = viewer.on(2).len();
    viewer.input(2, &take_back(&second)).await;
    viewer
        .until("the retraction", |viewer| {
            queue_updates(&viewer.on(2)[before..])
                .iter()
                .any(|(_, retracted)| *retracted == Some(second.prompt_id.as_str()))
        })
        .await;
    // The update can arrive before the rest of what the retraction caused:
    // a later event of the same step, or a refusal, which keeps no order
    // against events. The barriers make sure all of it has been read.
    let live = behind_barriers(&mut viewer, 2, before, "pro").await;
    assert_eq!(
        queue_updates(&live),
        [(
            std::slice::from_ref(&first),
            Some(second.prompt_id.as_str())
        )],
        "one update takes back the newest prompt and keeps the other: {live:?}"
    );
    let refused = warnings(&live);
    assert!(
        refused.len() == 1 && refused[0].contains("no longer waiting"),
        "the only warning is the barrier's own refusal: {refused:?}"
    );
    // A new attach takes the session over from the current one, so the
    // viewer that attaches afterwards carries the rest of the test.
    drop(viewer);
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 3).await;
    assert_eq!(
        viewer.queue_at_attach(3),
        std::slice::from_ref(&first),
        "the prompt taken back stays out of the queue"
    );

    // The answer lets the remaining prompt go to the agent, whose turn then
    // waits at the gate until the test opens it.
    let asked = viewer.pending_at_attach(3);
    assert_eq!(
        asked.len(),
        1,
        "premise: the question still waits: {asked:?}"
    );
    answer(&mut viewer, 3, &asked[0], "Allow").await;
    viewer
        .until("the dispatched prompt's turn", |viewer| {
            said(viewer.on(3)).contains("first-queued")
        })
        .await;
    let events = viewer.on(3);
    let echo = events
        .iter()
        .rposition(|event| {
            matches!(event, DirectAgentOutput::UserPrompt { text, .. } if *text == first_text)
        })
        .expect("the queued prompt went to the agent");
    let Some(DirectAgentOutput::TurnStarted { turn, .. }) = events.get(echo + 1) else {
        panic!("its turn starts right after it: {events:?}");
    };
    let turn = *turn;
    let ends_turn = |event: &DirectAgentOutput| matches!(event, DirectAgentOutput::TurnFinished { turn: ended, .. } if *ended == turn);
    assert!(
        !events[echo..].iter().any(ends_turn),
        "premise: the dispatched turn is held open at its gate: {events:?}"
    );
    assert_eq!(
        queued_texts(queue_shown(events)),
        Vec::<&str>::new(),
        "premise: nothing is queued any more"
    );

    let before = viewer.on(3).len();
    viewer.input(3, &take_back(&first)).await;
    // The first barrier switched the model to pro, so this one switches it
    // back, or no update would show.
    let live = behind_barriers(&mut viewer, 3, before, "flash").await;
    let refused = warnings(&live);
    assert!(
        refused.len() == 1 && refused[0].contains("no longer waiting"),
        "the only warning is the barrier's own refusal: {refused:?}"
    );
    assert!(
        queue_updates(&live).is_empty(),
        "the stale retraction changed no queue: {live:?}"
    );
    assert!(
        !live.iter().any(ends_turn),
        "the dispatched turn is still running: {live:?}"
    );
    assert_eq!(fake.calls("session/cancel"), 0, "{}", fake.received());

    std::fs::write(&gate, b"").expect("open the gate");
    viewer
        .until("the dispatched turn's end", |viewer| {
            viewer.on(3)[before..].iter().any(ends_turn)
        })
        .await;
    assert!(
        viewer.on(3)[before..].iter().any(|event| matches!(
            event,
            DirectAgentOutput::TurnFinished {
                turn: ended,
                stop_reason: StopReason::EndTurn,
                ..
            } if *ended == turn
        )),
        "the turn finished on its own, not cancelled: {:?}",
        &viewer.on(3)[before..]
    );
    assert_eq!(fake.calls("session/cancel"), 0, "{}", fake.received());
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
}

/// Spec (R-BWGME, R-QHC43, R-HCKBW): Farhelm's `/clear` (`NewConversation`)
/// on an agent whose turn waits on a question, with a prompt queued behind
/// it, does nothing. The viewer that sent it gets one `ClearRefused` that says
/// nothing was cleared, what is in the way and what to do. The queue is not touched, and once the question is answered the
/// agent gets the queued prompt, in the conversation it was written for.
///
/// Why: `/clear` used to discard the queue without asking and leave the
/// conversation open. A waiting message is often the only copy of its text.
#[farhelm_testtrace::test]
async fn a_busy_clear_is_refused_and_keeps_the_waiting_prompt() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let (session, mut viewer) = session_held_by_a_question(&h, &fake, "hold-the-queue", 2).await;
    let queued = queue(&mut viewer, 2, &[("text kept", &[])]).await;

    let before = viewer.on(2).len();
    viewer.input(2, &DirectAgentInput::NewConversation).await;
    viewer
        .until("the refusal", |viewer| {
            clears_refused(viewer.on(2)).next().is_some()
        })
        .await;
    assert_eq!(
        clears_refused(viewer.on(2)).collect::<Vec<_>>(),
        [
            "The conversation was not cleared: the agent is waiting for permission. Answer \
             the request or press Escape, then try again."
        ]
    );
    assert_eq!(
        queue_updates(&viewer.on(2)[before..]),
        [],
        "the queue is not touched"
    );
    assert_eq!(queue_shown(viewer.on(2)), Some(&queued[..]));

    let asked = viewer.pending_at_attach(2);
    answer(&mut viewer, 2, &asked[0], "Allow").await;
    viewer
        .until("the queued prompt's answer", |viewer| {
            said(viewer.on(2)).contains("kept")
        })
        .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(
        fake.prompts(),
        [
            ("ask hold-the-queue".to_string(), vec![]),
            ("text kept".to_string(), vec![])
        ],
        "{}",
        fake.received()
    );
    assert_eq!(fake.calls("session/new"), 1, "{}", fake.received());
}

/// Spec (R-ATSYP, R-QHC43, R-HCKBW): what two presses of Escape send, taking
/// the waiting prompt back and then stopping the turn, clears the way: the
/// `/clear` after them opens a new conversation, which detaches the viewer.
/// The agent never gets the prompt taken back.
///
/// Why: the user can press Escape before the queue update reaches the app.
/// One press still takes that prompt back, leaving the older turn for the next press.
#[farhelm_testtrace::test]
async fn taking_back_and_stopping_clears_the_way_for_a_clear() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let (session, mut viewer) = session_held_by_a_question(&h, &fake, "stop-me", 2).await;
    let prompt = prompt_input("text taken-back", &[]);
    let DirectAgentInput::SendPrompt { ref prompt_id, .. } = prompt else {
        unreachable!()
    };
    viewer.input(2, &prompt).await;
    viewer
        .input(
            2,
            &DirectAgentInput::Stop {
                target: StopTarget::Prompt {
                    prompt_id: prompt_id.clone(),
                    if_waiting: Some(IfWaiting::TakeBack),
                },
            },
        )
        .await;
    viewer
        .until("the saved take-back before the second press", |viewer| {
            queue_updates(viewer.on(2))
                .iter()
                .any(|(_, retracted)| *retracted == Some(prompt_id.as_str()))
        })
        .await;
    assert_eq!(fake.calls("session/cancel"), 0, "{}", fake.received());
    assert_eq!(queued_texts(queue_shown(viewer.on(2))), Vec::<&str>::new());
    viewer
        .input(
            2,
            &DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: 1 },
            },
        )
        .await;
    viewer
        .until("the stopped turn's end", |viewer| {
            viewer
                .on(2)
                .iter()
                .any(|event| matches!(event, DirectAgentOutput::TurnFinished { .. }))
        })
        .await;
    viewer.input(2, &DirectAgentInput::NewConversation).await;
    viewer
        .until("the viewer to be told to attach again", |viewer| {
            viewer.detached.contains_key(&2)
        })
        .await;
    assert_eq!(clears_refused(viewer.on(2)).next(), None);
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(fake.calls("session/new"), 2, "{}", fake.received());
    assert_eq!(
        fake.prompts(),
        [("ask stop-me".to_string(), vec![])],
        "{}",
        fake.received()
    );
}

/// What each refused `/clear` in `events` told the viewer.
fn clears_refused(events: &[DirectAgentOutput]) -> impl Iterator<Item = &str> {
    events.iter().filter_map(|event| match event {
        DirectAgentOutput::ClearRefused { text } => Some(text.as_str()),
        _ => None,
    })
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

// ---- Forms -----------------------------------------------------------------------

/// A directive that has the agent ask which drink to bring: a required
/// choice between two, and a free text field that may be left alone. The
/// agent's names (`drink`, `note`) and values (`c`, `t`) appear nowhere in
/// what a viewer is shown, so an answer that carries them went through the
/// supervisor's own mapping.
const DRINK_FORM: &str = concat!(
    r#"form {"message":"What should I bring?","requestedSchema":{"type":"object","#,
    r#""required":["drink"],"properties":{"#,
    r#""drink":{"type":"string","title":"Drink","oneOf":["#,
    r#"{"const":"c","title":"Coffee"},{"const":"t","title":"Tea"}]},"#,
    r#""note":{"type":"string","title":"Anything else?"}}}}"#,
);

/// The newest form `events` asked for (a snapshot's waiting ones included).
fn asked(events: &[DirectAgentOutput]) -> Option<&QuestionRequest> {
    events.iter().rev().find_map(|event| match event {
        DirectAgentOutput::Snapshot(snapshot) => snapshot.pending_questions.last(),
        DirectAgentOutput::QuestionRequested(request) => Some(request),
        _ => None,
    })
}

/// Where form `request_id` stood last in `events`, once it is settled.
fn settled<'a>(events: &'a [DirectAgentOutput], request_id: &str) -> Option<&'a QuestionOutcome> {
    events.iter().rev().find_map(|event| match event {
        DirectAgentOutput::QuestionResolved {
            request_id: named,
            outcome,
            ..
        } if named == request_id => Some(outcome),
        _ => None,
    })
}

/// A submission of [`DRINK_FORM`] that picks `drink` by its label and, with
/// a `note`, fills in the text too. The handles come from `form`, since the
/// supervisor names fields and options itself.
fn drink_answer(
    form: &QuestionRequest,
    submission_id: &str,
    drink: &str,
    note: Option<&str>,
) -> DirectAgentInput {
    let [choice, text] = form.fields.as_slice() else {
        panic!("the drink form has two fields: {form:?}");
    };
    let QuestionFieldKind::Choice { options, .. } = &choice.kind else {
        panic!("the drink is a choice: {form:?}");
    };
    let option = options
        .iter()
        .find(|option| option.label == drink)
        .unwrap_or_else(|| panic!("no {drink:?} in {options:?}"));
    let mut content = vec![QuestionAnswer {
        field: choice.id.clone(),
        value: QuestionValue::Choice {
            option: option.id.clone(),
        },
    }];
    content.extend(note.map(|note| QuestionAnswer {
        field: text.id.clone(),
        value: QuestionValue::Text {
            text: note.to_string(),
        },
    }));
    DirectAgentInput::RespondQuestion {
        request_id: form.request_id.clone(),
        submission_id: submission_id.to_string(),
        action: QuestionAction::Submit,
        content,
    }
}

/// `action` for form `request_id`, with no contents.
fn dismiss(request_id: &str, action: QuestionAction) -> DirectAgentInput {
    DirectAgentInput::RespondQuestion {
        request_id: request_id.to_string(),
        submission_id: "dismissal".to_string(),
        action,
        content: Vec::new(),
    }
}

/// Spec (R-FW5K0, R-2FVZK): an agent launched by this build is offered
/// forms. Each one it asks for reaches viewers in its own order and leaves
/// the session Waiting, and each of the user's three answers reaches the
/// agent, which goes on with the turn: a submission as the agent's own names
/// and values with a skipped field left out, a decline and a cancel as
/// themselves with no contents. The session is Idle after the turn.
///
/// Why: the unit tests hand the driver a form. Only here does an agent
/// decide to ask because of what the launch told it, and read the answer
/// off its own stdin.
#[farhelm_testtrace::test]
async fn an_agents_forms_take_an_answer_a_decline_and_a_cancel() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let script = format!("{DRINK_FORM}\n{DRINK_FORM}\n{DRINK_FORM}\n{DRINK_FORM}\ntext served");
    let session = create(&h, &fake, fake.launch(&[]), &script).await;
    let row = wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    assert!(!row.terminal_missing, "{row:?}");

    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let shown = viewer.forms_at_attach(2);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(shown[0].message, "What should I bring?");
    let titles: Vec<_> = shown[0].fields.iter().map(|f| f.title.as_str()).collect();
    assert_eq!(titles, ["Drink", "Anything else?"]);

    // The agent asks the same form each time, under a new request ID, and
    // says the last line of its script once the fourth is answered.
    type Answer = fn(&QuestionRequest) -> DirectAgentInput;
    type Settled = fn(&QuestionOutcome) -> bool;
    let steps: [(Answer, &str, Settled); 4] = [
        (
            |form| drink_answer(form, "a", "Tea", Some("oat milk")),
            r#"form accept {"drink":"t","note":"oat milk"}"#,
            |outcome| matches!(outcome, QuestionOutcome::Answered { .. }),
        ),
        (
            |form| drink_answer(form, "b", "Coffee", None),
            r#"form accept {"drink":"c"}"#,
            |outcome| matches!(outcome, QuestionOutcome::Answered { .. }),
        ),
        (
            |form| dismiss(&form.request_id, QuestionAction::Decline),
            "form decline",
            |outcome| *outcome == QuestionOutcome::Declined,
        ),
        (
            |form| dismiss(&form.request_id, QuestionAction::Cancel),
            "form cancel",
            |outcome| *outcome == QuestionOutcome::Cancelled,
        ),
    ];
    let mut form = Some(shown[0].clone());
    for (answer, said_back, expected) in steps {
        let current = form.take().expect("the agent asked again");
        let before = viewer.on(2).len();
        viewer.input(2, &answer(&current)).await;
        viewer
            .until(said_back, |viewer| {
                let live = &viewer.on(2)[before..];
                let heard = said(live);
                heard.contains(said_back) && (asked(live).is_some() || heard.contains("served"))
            })
            .await;
        let live = &viewer.on(2)[before..];
        let outcome = settled(live, &current.request_id).expect("the answered form is settled");
        assert!(expected(outcome), "{said_back}: {outcome:?}");
        form = asked(live).cloned();
        assert_ne!(
            form.as_ref().map(|next| &next.request_id),
            Some(&current.request_id)
        );
    }
    assert_eq!(form, None, "the agent asked four times");
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(fake.calls("session/cancel"), 0, "{}", fake.received());
}

/// Spec (R-FW5K0, R-HCKBW): stopping the turn takes its form back. Viewers
/// see it withdrawn, the turn ends as cancelled, the agent gets the cancel
/// and one answer to the form, `cancel`, and the session is Idle and takes
/// the next prompt.
///
/// Why: an agent whose form is never answered may wait for it forever, and
/// the next prompt would then go to one that is still blocked.
#[farhelm_testtrace::test]
async fn stopping_a_turn_withdraws_its_form() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), DRINK_FORM).await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let form = viewer.forms_at_attach(2).remove(0);

    viewer
        .input(
            2,
            &DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: 1 },
            },
        )
        .await;
    viewer
        .until("the stopped turn's end", |viewer| {
            viewer.on(2).iter().any(|event| {
                matches!(
                    event,
                    DirectAgentOutput::TurnFinished {
                        stop_reason: StopReason::Cancelled,
                        ..
                    }
                )
            })
        })
        .await;
    assert_eq!(
        settled(viewer.on(2), &form.request_id),
        Some(&QuestionOutcome::Withdrawn)
    );
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;

    // Asked of the agent after the stop, so by the time it answers it has
    // read everything the stop sent it.
    viewer.input(2, &prompt_input("text still-here", &[])).await;
    viewer
        .until("the next turn's answer", |viewer| {
            said(viewer.on(2)).contains("still-here")
        })
        .await;
    let answers: Vec<serde_json::Value> = fake
        .received()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| message["id"] == "form-1")
        .map(|message| message["result"].clone())
        .collect();
    assert_eq!(answers, [serde_json::json!({ "action": "cancel" })]);
    assert_eq!(fake.calls("session/cancel"), 1, "{}", fake.received());
}

/// Spec (R-FW5K0, R-HCKBW): a form is the session's, not a viewer's. One
/// that attaches after another went away, or that takes the session over
/// from one, is shown the same form. What the displaced viewer still sends
/// answers nothing. The first answer after that settles it, and a later one
/// is refused, naming the attempt, while the agent gets only the first.
///
/// Why: a laptop closing while the agent waits must not lose the question,
/// and two apps on one session must not leave the user guessing which of
/// several answers counted.
#[farhelm_testtrace::test]
async fn a_form_survives_a_viewer_disconnect_and_takes_one_answer() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let session = create(&h, &fake, fake.launch(&[]), DRINK_FORM).await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    let mut first = DirectViewer::connect(&h.sup).await;
    first.attach(&session.id, 2).await;
    let form = first.forms_at_attach(2);
    assert_eq!(form.len(), 1, "{form:?}");
    drop(first);

    let mut second = DirectViewer::connect(&h.sup).await;
    second.attach(&session.id, 3).await;
    assert_eq!(second.forms_at_attach(3), form);
    let mut third = DirectViewer::connect(&h.sup).await;
    third.attach(&session.id, 4).await;
    assert_eq!(third.forms_at_attach(4), form);

    let form = &form[0];
    second
        .until("the takeover to end the second viewer", |viewer| {
            viewer.detached.contains_key(&3)
        })
        .await;
    second
        .input(3, &drink_answer(form, "displaced", "Coffee", None))
        .await;
    third
        .input(4, &drink_answer(form, "first", "Tea", None))
        .await;
    third
        .until("the answer to settle the form", |viewer| {
            settled(viewer.on(4), &form.request_id).is_some()
        })
        .await;
    third
        .input(4, &drink_answer(form, "late", "Coffee", None))
        .await;
    third
        .until("the refusal of the late answer", |viewer| {
            viewer.on(4).iter().any(|event| {
                matches!(
                    event,
                    DirectAgentOutput::QuestionResponseRefused { request_id, submission_id, .. }
                        if *request_id == form.request_id && submission_id == "late"
                )
            })
        })
        .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    third
        .until("the agent's answer to the submission", |viewer| {
            said(viewer.on(4)).contains(r#"form accept {"drink":"t"}"#)
        })
        .await;
    assert_eq!(
        fake.received().matches(r#""action":"accept""#).count(),
        1,
        "{}",
        fake.received()
    );
}

/// Spec (R-FW5K0, R-RRTQ6, R-2FVZK): a form waiting when the supervisor
/// goes away still waits after the next one adopts the agent host. The
/// session lists as Waiting again, a viewer is shown the same form under the
/// same IDs (when it was asked can be lost, R-6A50T), and its answer reaches
/// the agent that asked, which was never started again. A form that agent asks for after the adoption is shown
/// too.
///
/// Why: an update of Farhelm restarts the supervisor under every running
/// agent. The agent was told once, by the old one, that it may ask, so the
/// new one has to keep both the waiting form and the promise.
#[farhelm_testtrace::test]
async fn a_form_survives_a_supervisor_restart() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let script = format!("{DRINK_FORM}\n{DRINK_FORM}");
    let session = create(&h, &fake, fake.launch(&[]), &script).await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    let agent = processes_naming(&fake.marker);
    assert_eq!(agent.len(), 1, "{agent:?}");
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let mut before = viewer.forms_at_attach(2);
    assert_eq!(before.len(), 1, "{before:?}");
    before[0].requested_at_ms = None;
    drop(viewer);

    let h = restart(h).await;
    wait_for_status(&h, &session.id, SessionStatus::Waiting).await;
    let mut viewer = DirectViewer::connect(&h.sup).await;
    viewer.attach(&session.id, 2).await;
    let mut after = viewer.forms_at_attach(2);
    after
        .iter_mut()
        .for_each(|form| form.requested_at_ms = None);
    assert_eq!(after, before);
    viewer
        .input(2, &drink_answer(&before[0], "a", "Tea", None))
        .await;
    viewer
        .until("the agent's next form", |viewer| {
            asked(viewer.on(2)).is_some_and(|form| form.request_id != before[0].request_id)
        })
        .await;
    assert!(said(viewer.on(2)).contains(r#"form accept {"drink":"t"}"#));
    let next = asked(viewer.on(2)).expect("waited for above").clone();
    viewer
        .input(2, &dismiss(&next.request_id, QuestionAction::Decline))
        .await;
    viewer
        .until("the agent's reaction to the decline", |viewer| {
            said(viewer.on(2)).contains("form decline")
        })
        .await;
    wait_for_status(&h, &session.id, SessionStatus::Idle).await;
    assert_eq!(processes_naming(&fake.marker), agent, "the same agent");
    assert_eq!(fake.calls("initialize"), 1, "{}", fake.received());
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
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "text through-the-wrapper".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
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
            session.agent_instance.clone(),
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

/// Restart session `session` and wait for its new run to list as Idle.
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

/// A fresh viewer after Restart can recover every prompt that was waiting
/// when the agent died (R-ACCKR, R-TK73X). A warning quotes only the start.
/// The host must keep the full text by ID even after the sender goes away,
/// without sending it to the replacement agent.
#[farhelm_testtrace::test]
async fn restart_after_a_killed_agent_keeps_waiting_prompts_for_a_new_viewer() {
    let h = direct_harness().await;
    let fake = FakeAcp::new();
    let (session, mut viewer) = session_held_by_a_question(&h, &fake, "hold-for-exit", 2).await;
    let run = viewer.run_at_attach(2);
    let (ledger, ..) = viewer.record_at_attach(2);
    let notes = fake.work.path().join("notes.txt");
    std::fs::write(&notes, b"attached notes").unwrap();
    let held = queue(
        &mut viewer,
        2,
        &[
            (
                "text waiting-one\ntext enough detail to run past the warning's excerpt\ntext final line",
                &[],
            ),
            ("text waiting-two\ntext second detail", &[notes.as_path()]),
        ],
    )
    .await;
    let before = fake.prompts();
    assert_eq!(
        before.len(),
        1,
        "only the launch prompt reached the agent: {before:?}"
    );

    // Leave the agent host and supervisor running to observe the exit.
    let agents = processes_naming(&fake.marker);
    assert_eq!(agents.len(), 1, "{agents:?}");
    let pid = i32::try_from(agents[0]).unwrap();
    assert!(pid > 0);
    // SAFETY: the unique session marker identifies the fake agent still
    // blocked on its permission request. Signal only that positive PID.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGKILL) }, 0);
    viewer
        .until("the killed agent's exit", |v| {
            v.on(2)
                .iter()
                .any(|event| matches!(event, DirectAgentOutput::Exited { .. }))
        })
        .await;
    drop(viewer);

    let mut fresh = restart_and_attach(&h, &session).await;
    assert_ne!(fresh.run_at_attach(5), run);
    assert!(fresh.queue_at_attach(5).is_empty());
    let (carried, accepted, record, undelivered) = fresh.record_at_attach(5);
    assert_eq!(carried, ledger);
    assert_eq!(accepted, 3, "the launch and both waiting prompts");
    // The launch prompt already went out. Only the two queued prompts
    // here are certain never to have reached the agent.
    let waiting: Vec<_> = undelivered.iter().filter(|p| !p.uncertain).collect();
    assert_eq!(waiting.len(), held.len(), "{undelivered:?}");
    let notices = warnings(fresh.on(5));
    for (entry, prompt) in waiting.iter().zip(&held) {
        assert_eq!(entry.prompt_id, prompt.prompt_id);
        assert_eq!(entry.text.as_deref(), Some(prompt.text.as_str()));
        assert_eq!(entry.attachments, prompt.attachments);
        assert!(
            record
                .iter()
                .any(|p| p.prompt_id == entry.prompt_id && p.state == PromptState::Undelivered),
            "{record:?}"
        );
        let start = prompt.text.lines().next().unwrap();
        assert_eq!(
            notices.iter().filter(|text| text.contains(start)).count(),
            1,
            "{notices:?}"
        );
    }

    // An empty queue could also mean the prompts already went out. Once
    // the agent answers a later prompt its log includes every earlier one.
    fresh
        .input(5, &prompt_input("text after-restart", &[]))
        .await;
    fresh
        .until("the replacement agent's answer", |v| {
            said(v.on(5)).contains("after-restart")
        })
        .await;
    let mut expected = before;
    expected.push(("text after-restart".into(), Vec::new()));
    assert_eq!(fake.prompts(), expected);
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
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "text after-restart".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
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
/// A message the app holds during `/clear` can go to a later conversation
/// only in the same run. A Restart can carry the old transcript and reuse
/// a conversation number, so the app needs the run ID to tell it apart
/// from a reconnect.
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
                && refused.contains(&format!(
                    "Restart with… to enter conversation ID {}",
                    fake.marker
                )),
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
/// ended-agent guard instead of the run's. A Delete that was shown no tab
/// refuses over one whose host went unreadable. A run guard sent before
/// the exit, covering that tab, still deletes the session and ends the
/// unreadable tab host.
///
/// Why: the listed run must stay matchable after the exit, or a request
/// already in flight would be refused for the exit alone, while new
/// requests from the ended row must be checked as an ended agent's.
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
    // A Delete that was shown no tab has nobody's consent to close this
    // one, so it refuses (R-9BG71, R-NNGTQ). The Delete drawn from the
    // listed row did cover the tab and would end it, so it isn't used here.
    h.client
        .delete_session_with(id, DeleteGuard::NothingAlive)
        .await
        .expect_err("a Delete that was shown no tab refuses the unreadable one");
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
        role: farhelm_supervisor::hosts::HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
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
        crate::host_relaunches::record_path(state, session_id, 0),
        format!("farhelm launch agent-host 1\nsocket {name}\nstarter {pid} 0\n"),
    )
    .expect("write the launch record");
}

/// A restored database can report a reboot even though both kinds of host
/// started on this boot. On upgrade, their untagged records are all that
/// keeps the startup reclaims from ending them (R-ZS4XF, R-CKFZJ).
#[farhelm_testtrace::test]
async fn an_upgrade_keeps_untagged_hosts_missing_from_a_restored_database() {
    use crate::host_relaunches::{back_up_database, record_path, restore_database};
    use crate::host_terminals::host_process;

    // An empty database suppresses both reclaims, so back up a real row.
    let h = crate::boot_id_durable_outcome::harness_believing_boot("earlier-boot").await;
    let (keeper, _old_work) = basic_session(&h).await;
    let backup = farhelm_teststate::tempdir().expect("backup");
    let backup_dir = backup.path();
    let h = h
        .restart_supervisor(|state| async move {
            back_up_database(&state, backup_dir);
            end_all_terminals(&state).await;
            new_supervisor(
                &state,
                farhelm_bin().into(),
                SupervisorTimeouts::default(),
                scopeless_seams(),
            )
            .await
            .expect("supervisor after reboot")
        })
        .await;

    let (terminal, _work) = basic_session(&h).await;
    let fake = FakeAcp::new();
    let direct = create(&h, &fake, fake.launch(&[]), "text keep-me").await;
    wait_for_status(&h, &direct.id, SessionStatus::Idle).await;
    let state = h.state.path();
    let terminal_socket = crate::host_restarts::agent_host(&h.sup, &terminal.id)
        .await
        .socket()
        .to_path_buf();
    let [agent_socket]: [PathBuf; 1] = agent_sockets(state).try_into().expect("one agent host");
    retire_supervisor(state, h.sup, h.client).await;

    // The record contents haven't changed. Give each its pre-upgrade name.
    let hosts =
        [(&terminal.id, terminal_socket), (&direct.id, agent_socket)].map(|(id, socket)| {
            let legacy = state.join("launch").join(format!("{id}.0.host"));
            std::fs::rename(record_path(state, id, 0), &legacy).expect("untag the launch record");
            let bytes = std::fs::read(&legacy).expect("saved launch record");
            let pid = host_process(&socket).expect("the host runs");
            (socket, pid, legacy, bytes)
        });
    restore_database(state, backup_dir);
    let db = state.join("supervisor.db");
    {
        let store = SessionStore::open(&db, false).await.unwrap();
        assert_eq!(
            store.boot_id().await.unwrap().as_deref(),
            Some("earlier-boot")
        );
        assert_eq!(
            store.known_session_ids().await.unwrap(),
            std::collections::HashSet::from([keeper.id])
        );
    }

    // Prove both reclaims ran by leaving a real orphan in each directory.
    let terminal_orphan = crate::host_reclaim::start_tagged_host(
        state,
        &uuid::Uuid::new_v4().to_string(),
        farhelm_supervisor::hosts::HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    )
    .await;
    let agent_orphan = start_tagged_agent_host(state, &uuid::Uuid::new_v4().to_string()).await;
    let orphans = [&terminal_orphan, &agent_orphan]
        .map(|socket| host_process(socket).expect("the orphan runs"));
    let sup = new_supervisor(
        state,
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .expect("upgraded supervisor");
    assert!(sup.owns_state_dir());
    let store = SessionStore::open(&db, false).await.unwrap();
    assert_eq!(
        store.boot_id().await.unwrap(),
        (SupervisorSeams::default().boot_id)().unwrap(),
        "startup recognized the apparent reboot"
    );
    drop(store);
    let serving = crate::hook_identity::ServeTask::spawn(&sup, state).await;
    for pid in orphans {
        wait_until_pid_gone(pid, WAIT_SECS).await;
    }
    for (socket, pid, legacy, bytes) in hosts {
        assert!(socket.exists(), "the original socket survives");
        assert_eq!(
            host_process(&socket),
            Some(pid),
            "the original host still runs"
        );
        assert_eq!(std::fs::read(legacy).expect("record survives"), bytes);
    }
    serving.stop().await;
    end_all_terminals(state).await;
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
