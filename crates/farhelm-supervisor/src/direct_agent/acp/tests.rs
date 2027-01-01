//! The ACP driver against scripted agent transcripts: each test plays the
//! agent's side line by line and checks what the driver sends and what it
//! shows. The driver does no I/O, so nothing here waits on anything.

use farhelm_proto::direct_agent::queued_prompt_bytes;
use farhelm_proto::direct_agent::{
    DirectAgentInput, DirectAgentOutput, NoticeKind, PermissionOutcome, PermissionRequest,
    StopReason, ToolBody, ToolLocation, ToolOutcome, diff_common_lines, layout_lines,
};
use serde_json::{Value, json};

use super::*;
use crate::direct_agent::antigravity::AntigravityAcp;
use crate::direct_agent::driver::{
    DirectAgentDriver, DriverPhase, Effects, OutboundKind, Rehydrate, SessionEnd,
};

mod questions;
mod stops;

static ADAPTER: AntigravityAcp = AntigravityAcp;

use crate::direct_agent::{TEST_RUN_TAG, take_back};

/// The stream ID the driver under test mints for its `number`th tool call
/// (counting from 0): what a viewer sees for that call.
fn call(number: u64) -> String {
    mint_call_id(TEST_RUN_TAG, number)
}

/// Antigravity's adapter, except that the agent takes a prompt only between
/// turns: the shape every ACP agent has unless its adapter says otherwise
/// (ACP v1 leaves a prompt during a turn undefined), and the shape the
/// queue's own tests need, since Antigravity's prompts never wait behind a
/// turn that takes them.
struct BetweenTurnsOnly;

static BETWEEN_TURNS: BetweenTurnsOnly = BetweenTurnsOnly;

impl AcpAdapter for BetweenTurnsOnly {
    fn display_name(&self) -> &'static str {
        ADAPTER.display_name()
    }

    fn client_name(&self) -> &'static str {
        ADAPTER.client_name()
    }

    fn session_meta(&self, plan: &LaunchPlan) -> Option<Value> {
        ADAPTER.session_meta(plan)
    }

    fn mode_config_option_id(&self) -> Option<&'static str> {
        ADAPTER.mode_config_option_id()
    }

    fn mode_label(&self, name: &str) -> String {
        ADAPTER.mode_label(name)
    }

    fn guarded_mode(&self, modes: &[ModeInfo]) -> Option<String> {
        ADAPTER.guarded_mode(modes)
    }

    fn is_guarded_mode(&self, mode_id: &str) -> bool {
        ADAPTER.is_guarded_mode(mode_id)
    }

    fn is_unrestricted_mode(&self, mode: &ModeInfo) -> bool {
        ADAPTER.is_unrestricted_mode(mode)
    }

    fn accepts_conversation(&self, id: &str) -> bool {
        ADAPTER.accepts_conversation(id)
    }

    fn takes_prompt_mid_turn(&self) -> bool {
        false
    }
}

/// Progress can exceed the entire event budget even when the result
/// fits on one line. Only text gets that space back. A diff beside it
/// still has to show exactly which bytes changed.
#[test]
fn progress_cannot_displace_the_result_or_rewrite_a_diff() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("run")).unwrap();
    let raw = "old\r\x1b[31mnew";
    let progress = format!("{}done", "10%\r".repeat(10000));
    agent.update(json!({"sessionUpdate":"tool_call","toolCallId":"t","title":"run","kind":"execute","status":"completed","content":[text_part(&progress),{"type":"diff","path":"/a","oldText":"old","newText":raw}]}));
    assert_eq!(
        latest_drawer(&agent),
        [
            ToolBody::Text {
                text: "done".into()
            },
            ToolBody::Diff {
                path: "/a".into(),
                old_text: Some("old".into()),
                new_text: raw.into(),
                truncated: false
            }
        ]
    );
}

/// Inspect the latest body replacement, regardless of the call's phase.
fn latest_drawer(agent: &Agent) -> &[ToolBody] {
    agent
        .events
        .iter()
        .rev()
        .find_map(|event| match event {
            DirectAgentOutput::ToolCallStarted { body, .. }
            | DirectAgentOutput::ToolCallUpdated {
                body: Some(body), ..
            }
            | DirectAgentOutput::ToolCallFinished {
                body: Some(body), ..
            } => Some(body.as_slice()),
            _ => None,
        })
        .expect("drawer")
}

/// A redraw cannot turn approval evidence into progress output. Even
/// identical bytes can need a fresh drawer when they come from a request.
#[test]
fn execute_drawers_keep_the_approval_raw() {
    let raw = "first\r\x1b[31mlast";
    let literal = [ToolBody::Text { text: raw.into() }];
    let clean = [ToolBody::Text {
        text: "last".into(),
    }];
    for repeats_content in [true, false] {
        let mut agent = Agent::new(plan());
        agent.open(json!({}), json!({}));
        agent.input(prompt("run")).unwrap();
        let mut call = json!({"sessionUpdate":"tool_call","toolCallId":"t","title":"run","kind":"execute","status":"in_progress","content":[text_part(raw)]});
        agent.update(call.clone());
        assert_eq!(latest_drawer(&agent), clean);
        call.as_object_mut().unwrap().remove("content");
        agent.update(call.clone());
        assert_eq!(latest_drawer(&agent), clean);
        let mut request = json!({"toolCallId":"t","title":"run"});
        if repeats_content {
            request["content"] = json!([text_part(raw)]);
        }
        agent.line(ask("ask", request));
        assert_eq!(agent.driver.view().pending_permissions[0].body, literal);
        if repeats_content {
            assert_eq!(latest_drawer(&agent), literal);
            agent.update(call);
            assert_eq!(latest_drawer(&agent), literal);
        }
    }
}

/// A terminal query passes through unchanged. A permission request
/// repeating it therefore has no new drawer content to publish.
#[test]
fn repeated_query_needs_no_drawer_update() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("run")).unwrap();
    let content = [text_part("\x1b[6n")];
    agent.update(json!({"sessionUpdate":"tool_call","toolCallId":"t","title":"run","kind":"execute","status":"in_progress","content":content}));
    let from = agent.events.len();
    agent.line(ask(
        "ask",
        json!({"toolCallId":"t","title":"run","content":content}),
    ));
    assert_eq!(agent.driver.view().pending_permissions.len(), 1);
    assert!(!agent.events[from..].iter().any(|event| matches!(
        event,
        DirectAgentOutput::ToolCallUpdated { body: Some(_), .. }
    )));
}

/// Adoption loses the live kind. Require fresh evidence of both execution
/// and status before interpreting a replacement as terminal output.
#[test]
fn execute_requires_kind_and_explicit_status() {
    let raw = "old\rnew";
    let literal = [ToolBody::Text { text: raw.into() }];
    let clean = [ToolBody::Text { text: "new".into() }];
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("run")).unwrap();
    agent.update(json!({"sessionUpdate":"tool_call","toolCallId":"t","title":"run","kind":"execute","status":"pending","content":[text_part(raw)]}));
    assert_eq!(latest_drawer(&agent), literal);
    let mut update =
        json!({"sessionUpdate":"tool_call_update","toolCallId":"t","content":[text_part(raw)]});
    agent.update(update.clone());
    assert_eq!(latest_drawer(&agent), literal);
    update["status"] = json!("in_progress");
    agent.update(update.clone());
    assert_eq!(latest_drawer(&agent), clean);
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).unwrap();
    agent.update(update.clone());
    assert_eq!(latest_drawer(&agent), literal);
    for kind in ["execute", "edit", "execute"] {
        update["kind"] = json!(kind);
        agent.update(update.clone());
        assert_eq!(
            latest_drawer(&agent),
            if kind == "execute" { &clean } else { &literal }
        );
    }
    update["status"] = json!("completed");
    agent.update(update);
    assert_eq!(latest_drawer(&agent), clean);
}

/// A launch plan with the given choices and nothing else.
pub(crate) fn plan() -> LaunchPlan {
    LaunchPlan {
        cwd: "/work".to_string(),
        conversation: None,
        model: None,
        effort: None,
        exact_config_overrides: false,
        guarded_reviewer: None,
        guarded: false,
        synthetic_prompt: false,
        initial_prompt: None,
        system_prompt_append: Some("read the farhelm instructions".to_string()),
        restart: false,
    }
}

/// The driver under test with the agent's side of the conversation.
struct Agent {
    driver: AcpDriver,
    plan: LaunchPlan,
    /// Every message the driver sent, decoded.
    sent: Vec<Value>,
    /// What each of `sent` was sent as.
    kinds: Vec<OutboundKind>,
    /// Why the driver gave up on the protocol, once it did
    /// (`Effects::protocol_broken`).
    broken: Option<String>,
    /// Every event the driver produced.
    events: Vec<DirectAgentOutput>,
    rehydrate: Vec<Rehydrate>,
    /// How many steps told the runtime to start a fresh transcript (a
    /// cleared conversation opened).
    fresh_transcripts: usize,
    /// How many steps reported a removal from the queue at the user's
    /// request (`Effects::queue_removed`).
    queue_removals: usize,
    now: u64,
}

impl Agent {
    fn new(plan: LaunchPlan) -> Self {
        Self::with_adapter(&ADAPTER, plan)
    }

    /// The driver under test with `adapter` in place of Antigravity's.
    fn with_adapter(adapter: &'static dyn AcpAdapter, plan: LaunchPlan) -> Self {
        Self::with_run_tag(adapter, plan, TEST_RUN_TAG)
    }

    /// The driver under test for a run tagged `run_tag` ([`AcpState::run_tag`]).
    fn with_run_tag(adapter: &'static dyn AcpAdapter, plan: LaunchPlan, run_tag: u64) -> Self {
        Agent {
            driver: AcpDriver::new(adapter, run_tag),
            plan,
            sent: Vec::new(),
            kinds: Vec::new(),
            broken: None,
            events: Vec::new(),
            rehydrate: Vec::new(),
            fresh_transcripts: 0,
            queue_removals: 0,
            now: 1_000,
        }
    }

    fn take(&mut self, out: Effects) {
        for message in out.outbound {
            assert_eq!(message.bytes.last(), Some(&b'\n'), "one line per message");
            assert!(
                !message.bytes[..message.bytes.len() - 1].contains(&b'\n'),
                "a message is one line"
            );
            self.sent
                .push(serde_json::from_slice(&message.bytes).expect("the driver sends JSON"));
            self.kinds.push(message.kind);
        }
        self.broken = self.broken.take().or(out.protocol_broken);
        // Model the runtime's warning for the prompts the driver
        // handed back. The runtime tests cover persistence and batching.
        for (prompt, why) in out.dropped_prompts {
            self.events.push(
                crate::direct_agent::prompts::Undelivered {
                    prompt_id: prompt.prompt_id,
                    synthetic: false,
                    text: Some(prompt.text),
                    attachments: prompt.attachments,
                    missing_files: 0,
                    uncertain: false,
                    after: crate::direct_agent::prompts::After::First,
                }
                .warning(Some(&why)),
            );
        }
        self.events.extend(out.events);
        self.rehydrate.extend(out.rehydrate);
        self.fresh_transcripts += usize::from(out.fresh_transcript);
        self.queue_removals += usize::from(out.queue_removed);
    }

    fn begin(&mut self) {
        let mut out = Effects::default();
        self.driver.begin(&self.plan, &mut out);
        self.take(out);
    }

    /// Simulate the runtime observing a live input or output. During a
    /// load the driver itself must discard this observation time.
    fn live_step(&self) -> Effects {
        Effects {
            event_time: Some(self.now),
            ..Effects::default()
        }
    }

    /// The agent writes one line.
    fn line(&mut self, line: Value) {
        self.line_at(line, 0);
    }

    /// Supply a host position only for tests that distinguish replies
    /// by their order in the journal.
    fn line_at(&mut self, line: Value, end_offset: u64) {
        self.now += 1;
        let mut out = self.live_step();
        let bytes = serde_json::to_vec(&line).expect("encodes");
        self.driver.on_line(
            &bytes,
            Some(&[]),
            &self.plan,
            self.now,
            &mut out,
            end_offset,
        );
        self.take(out);
    }

    fn raw(&mut self, bytes: &[u8]) {
        let mut out = self.live_step();
        self.driver
            .on_line(bytes, Some(&[]), &self.plan, self.now, &mut out, 0);
        self.take(out);
    }

    /// Stop the turn that is open now, which has to be.
    fn stop_turn(&mut self) -> Result<(), String> {
        let turn = self.driver.view().turn.expect("premise: a turn is open");
        self.input(stop(turn.turn))
    }

    fn input(&mut self, input: DirectAgentInput) -> Result<(), String> {
        self.now += 1;
        let mut out = self.live_step();
        let result = self.driver.on_input(input, &self.plan, self.now, &mut out);
        self.take(out);
        result
    }

    fn gap(&mut self) {
        let mut out = self.live_step();
        self.driver.on_gap(&[], &self.plan, self.now, &mut out);
        self.take(out);
    }

    /// The runtime drops a line of the agent's for its length; `head` is
    /// the start of it that the driver is given.
    fn dropped(&mut self, head: &[u8]) {
        let mut out = self.live_step();
        self.driver
            .on_dropped(head, &[], &self.plan, self.now, &mut out);
        self.take(out);
    }

    fn end(&mut self) {
        let mut out = self.live_step();
        self.driver
            .on_end(SessionEnd::AgentEnded, self.now, &mut out);
        self.take(out);
    }

    /// The last message sent, which must be a request for `method`;
    /// returns its id.
    fn expect_request(&mut self, method: &str) -> Value {
        let last = self.sent.last().cloned().expect("something was sent");
        assert_eq!(last["method"], method, "sent {last}");
        last["id"].clone()
    }

    /// Answer the last request with `result`.
    fn answer(&mut self, method: &str, result: Value) {
        let id = self.expect_request(method);
        self.line(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }

    fn fail(&mut self, method: &str, message: &str) {
        let id = self.expect_request(method);
        self.line(
            json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32000, "message": message } }),
        );
    }

    fn update(&mut self, update: Value) {
        self.line(json!({ "jsonrpc": "2.0", "method": "session/update",
                           "params": { "sessionId": "s1", "update": update } }));
    }

    /// Handshake and open a new session with the given result extras.
    fn open(&mut self, capabilities: Value, session: Value) {
        self.begin();
        self.answer(
            "initialize",
            json!({ "protocolVersion": 1, "agentCapabilities": capabilities }),
        );
        let mut session = session;
        if session.get("sessionId").is_none() {
            session["sessionId"] = json!("s1");
        }
        let method = self.sent.last().expect("opened")["method"]
            .as_str()
            .expect("method")
            .to_string();
        self.answer(&method, session);
    }

    fn notices(&self) -> Vec<(NoticeKind, String)> {
        self.events
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::Notice { kind, text } => Some((*kind, text.clone())),
                _ => None,
            })
            .collect()
    }

    fn methods(&self) -> Vec<String> {
        self.sent
            .iter()
            .map(|message| {
                message["method"]
                    .as_str()
                    .map_or_else(|| "<reply>".to_string(), str::to_string)
            })
            .collect()
    }
}

/// The stop of turn `turn`, open or not (R-HCKBW).
pub(crate) fn stop(turn: u64) -> DirectAgentInput {
    DirectAgentInput::Stop {
        target: StopTarget::Turn { turn },
    }
}

/// Include a synthetic unrestricted choice so tests can distinguish a
/// report of the opening mode from a switch into one that bypasses checks.
fn mode_option(current: &str) -> Value {
    json!({
        "id":"mode", "name":"Permission mode", "type":"select",
        "currentValue":current,
        "options":[
            {"value":"default","name":"Default"},
            {"value":"auto","name":"Auto"},
            {"value":"yolo","name":"Bypass permissions"},
            {"value":"plan","name":"Plan"},
            {"value":"accept-edits","name":"Accept edits"}
        ]
    })
}

/// The agent reports a whole menu at a time. Keep model and effort in
/// the reply when a mode change leaves those settings available.
fn with_mode(mut options: Value, mode: Value) -> Value {
    options.as_array_mut().unwrap().push(mode);
    options
}

/// A live report replaces the entire list, here just the permission mode.
fn mode_update(current: &str) -> Value {
    json!({"sessionUpdate":"config_option_update","configOptions":[mode_option(current)]})
}

/// Offer no way to switch out of the opening mode, even though the
/// model and effort menus would otherwise allow setup to continue.
fn unrestricted_only() -> Value {
    let mut mode = mode_option("yolo");
    mode["options"] = json!([{ "value": "yolo", "name": "Bypass permissions" }]);
    mode
}

/// Guarded, model and effort use the same RPC. Confirm the pending
/// request is Guarded's switch before returning the agent's full menu.
fn confirm_auto(agent: &mut Agent) {
    assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "mode");
    assert_eq!(agent.sent.last().unwrap()["params"]["value"], "auto");
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":with_mode(config(), mode_option("auto"))}),
    );
}

fn config() -> Value {
    json!([
        { "id": "model", "name": "Model", "category": "model", "currentValue": "flash",
          "options": [ { "value": "flash", "name": "Flash" }, { "value": "pro", "name": "Pro" } ] },
        { "id": "thinking", "name": "Thinking", "category": "thought_level", "currentValue": "low",
          "options": [ { "group": "levels", "options": [
              { "value": "low", "name": "Low" }, { "value": "high", "name": "High" } ] } ] },
    ])
}

/// Why: the agent host journals stdout and stderr together under one cap,
/// so a launch whose checkout preparation prints a lot can lose output
/// before the agent has said anything (`crates/agent-host/CONTRACT.md`,
/// R-02TNB, R-G7KCV). The driver used to treat that gap like one during
/// its handshake and fail the run before `initialize` was ever sent, for
/// good: a failed driver is never begun.
///
/// Specified: a gap before `begin` leaves the driver not started and
/// sends nothing; `begin` then sends `initialize` with the first request
/// id, and the handshake opens the session as usual. Only output lost
/// before `begin` is covered: a gap once the handshake is under way still
/// fails the start, since an answer may be among the lost bytes.
#[test]
fn a_gap_before_the_handshake_does_not_fail_the_start() {
    let mut agent = Agent::new(plan());
    agent.gap();
    assert_eq!(agent.driver.view().phase, DriverPhase::NotStarted);
    assert!(agent.sent.is_empty());

    agent.begin();
    let id = agent.expect_request("initialize");
    assert_eq!(id, json!(0), "initialize is the first request");
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    agent.answer("session/new", json!({ "sessionId": "s1" }));
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
}

/// Why: a Guarded launch must be in its asking mode before the agent sees
/// the first prompt, and the launch's model and effort apply before it
/// too; sending them together would let the initial prompt run in the
/// agent's default mode while the mode change is still in flight.
///
/// Specified: initialize (protocol 1, no file system or terminal
/// capability), session/new with the working directory, no MCP servers and
/// the instructions `_meta`, then configuration requests for mode, model and
/// effort, and the initial prompt, each sent only after the previous step
/// was answered; the initial prompt shows as the user's prompt and starts
/// turn 1.
#[test]
fn launch_settings_apply_one_at_a_time_before_the_initial_prompt() {
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        model: Some("pro".to_string()),
        effort: Some("High".to_string()),
        initial_prompt: Some("fix the build".to_string()),
        ..plan()
    });
    agent.begin();
    let init = agent.sent[0].clone();
    assert_eq!(init["params"]["protocolVersion"], 1);
    assert_eq!(
        init["params"]["clientCapabilities"],
        json!({ "fs": { "readTextFile": false, "writeTextFile": false }, "terminal": false,
                "elicitation": { "form": {} } }),
        "form mode and nothing else"
    );
    agent.answer(
        "initialize",
        json!({ "protocolVersion": 1, "agentCapabilities": { "loadSession": true } }),
    );
    let new = agent.sent.last().cloned().expect("session/new");
    assert_eq!(new["method"], "session/new");
    assert_eq!(new["params"]["cwd"], "/work");
    assert_eq!(new["params"]["mcpServers"], json!([]));
    assert_eq!(
        new["params"]["_meta"]["antigravity"]["systemPrompt"]["append"],
        "read the farhelm instructions"
    );
    agent.answer(
        "session/new",
        json!({ "sessionId": "s1", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    let mode = agent.sent.last().cloned().expect("mode change");
    assert_eq!(mode["method"], "session/set_config_option");
    assert_eq!(
        mode["params"],
        json!({ "sessionId": "s1", "configId": "mode", "value": "auto" })
    );
    assert_eq!(agent.sent.len(), 3, "nothing else before the mode is set");
    confirm_auto(&mut agent);
    let model = agent.sent.last().cloned().expect("model");
    assert_eq!(
        model["params"],
        json!({ "sessionId": "s1", "configId": "model", "value": "pro" })
    );
    agent.answer("session/set_config_option", json!({}));
    let effort = agent.sent.last().cloned().expect("effort");
    assert_eq!(
        effort["params"],
        json!({ "sessionId": "s1", "configId": "thinking", "value": "high" }),
        "a grouped choice matched by name"
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Starting);
    agent.answer("session/set_config_option", json!({}));
    let prompt = agent.sent.last().cloned().expect("prompt");
    assert_eq!(prompt["method"], "session/prompt");
    assert_eq!(
        prompt["params"]["prompt"],
        json!([{ "type": "text", "text": "fix the build" }])
    );
    let view = agent.driver.view();
    assert_eq!(view.phase, DriverPhase::Ready);
    assert_eq!(view.turn.map(|turn| turn.turn), Some(1));
    assert_eq!(view.meta.current_mode.as_deref(), Some("auto"));
    assert_eq!(view.conversation.as_deref(), Some("s1"));
    assert!(agent.events.contains(&DirectAgentOutput::UserPrompt {
        synthetic: false,
        text: "fix the build".to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: Some(agent.driver.initial_id.clone()),
    }));
}

/// Why: `FARHELM_AGENT_INSTRUCTIONS=off` must withhold the instructions
/// from a direct agent as it does from a terminal one (R-035YF).
///
/// Specified: a plan without appended text sends no `_meta`.
#[test]
fn no_instructions_means_no_meta() {
    let mut agent = Agent::new(LaunchPlan {
        system_prompt_append: None,
        ..plan()
    });
    agent.begin();
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    assert!(
        agent.sent.last().expect("new")["params"]
            .get("_meta")
            .is_none()
    );
}

/// A launch plan that continues conversation `c-42`: a named start, or with
/// `restart` a Restart.
fn continuing(restart: bool) -> LaunchPlan {
    LaunchPlan {
        conversation: Some("c-42".to_string()),
        restart,
        ..plan()
    }
}

/// The error notices the driver showed.
fn errors(agent: &Agent) -> Vec<String> {
    agent
        .notices()
        .into_iter()
        .filter(|(kind, _)| *kind == NoticeKind::Error)
        .map(|(_, text)| text)
        .collect()
}

/// Why: a named start (`--conversation <ID>` on create) asks for that
/// conversation (R-JE2Q9). The driver must use what the agent advertises
/// and prefer resume (which does not replay history the carried transcript
/// already shows). When the conversation cannot be continued, a fresh one
/// in its place would look like the named one had lost its history, so the
/// run fails the way a Restart's does (R-A6JEC).
///
/// Specified: resume when advertised; load when only load is, with the
/// carried transcript set aside during the replay and dropped after it; a
/// failed resume tries load when it is advertised. A failed load (which
/// restores the carried transcript), a failed resume with no load, and
/// neither advertised each send no `session/new` and fail the run, with one
/// error notice, the same text as the run's error, worded as a start's
/// (`Could not continue conversation c-42:`, never a Restart's) and saying
/// that Replace starts the session over; one with an initial prompt says it
/// was not sent.
#[test]
fn a_named_start_continues_by_resume_or_load_and_fails_when_it_cannot() {
    let named = continuing(false);

    let mut resume = Agent::new(named.clone());
    resume.begin();
    resume.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true, "sessionCapabilities": { "resume": {} } } }),
    );
    let sent = resume.sent.last().cloned().expect("resume");
    assert_eq!(sent["method"], "session/resume");
    assert_eq!(sent["params"]["sessionId"], "c-42");
    resume.answer("session/resume", json!({}));
    assert_eq!(resume.driver.view().conversation.as_deref(), Some("c-42"));

    let mut load = Agent::new(named.clone());
    load.begin();
    load.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    assert_eq!(load.expect_request("session/load"), json!(1));
    assert_eq!(load.rehydrate, vec![Rehydrate::Begin]);
    load.update(json!({ "sessionUpdate": "user_message_chunk",
                        "content": { "type": "text", "text": "earlier" } }));
    load.answer("session/load", json!({}));
    assert_eq!(load.rehydrate, vec![Rehydrate::Begin, Rehydrate::Done]);

    let mut resume_then_load = Agent::new(named.clone());
    resume_then_load.begin();
    resume_then_load.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true, "sessionCapabilities": { "resume": {} } } }),
    );
    resume_then_load.fail("session/resume", "gone");
    resume_then_load.expect_request("session/load");

    let mut failed = Agent::new(named.clone());
    failed.begin();
    failed.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    failed.fail("session/load", "no such conversation");
    assert_eq!(failed.rehydrate, vec![Rehydrate::Begin, Rehydrate::Failed]);
    assert_eq!(failed.methods(), vec!["initialize", "session/load"]);

    let mut resume_only = Agent::new(named.clone());
    resume_only.begin();
    resume_only.answer(
        "initialize",
        json!({ "agentCapabilities": { "sessionCapabilities": { "resume": {} } } }),
    );
    resume_only.fail("session/resume", "gone");
    assert_eq!(resume_only.methods(), vec!["initialize", "session/resume"]);

    let mut neither = Agent::new(LaunchPlan {
        initial_prompt: Some("fix the build".to_string()),
        ..named
    });
    neither.begin();
    neither.answer("initialize", json!({ "agentCapabilities": {} }));
    assert_eq!(neither.methods(), vec!["initialize"]);
    let DriverPhase::Failed(detail) = neither.driver.view().phase else {
        panic!("the run failed: {:?}", neither.driver.view().phase);
    };
    assert!(
        detail.contains("the initial prompt was not sent"),
        "{detail}"
    );
    // The other two named starts carry no initial prompt, so their errors
    // must not claim one was dropped.
    for promptless in [&failed, &resume_only] {
        let DriverPhase::Failed(detail) = promptless.driver.view().phase else {
            panic!("the run failed: {:?}", promptless.driver.view().phase);
        };
        assert!(!detail.contains("initial prompt"), "{detail}");
    }

    for unable in [&failed, &resume_only, &neither] {
        let DriverPhase::Failed(detail) = unable.driver.view().phase else {
            panic!("the run failed: {:?}", unable.driver.view().phase);
        };
        assert!(
            detail.starts_with("Could not continue conversation c-42:"),
            "{detail}"
        );
        assert!(
            detail.contains("Replace starts the session over"),
            "{detail}"
        );
        assert_eq!(errors(unable), vec![detail]);
        assert!(unable.driver.view().conversation.is_none());
    }
}

/// Why: a Restart always preserves the conversation (R-75ND8), and when
/// Farhelm knows it cannot resume, Restart never starts fresh (R-3XDE5,
/// R-NWSAY: the one fresh Restart is R-KFY26's, a Claude one). An agent
/// that advertises neither `session/resume` nor `session/load` cannot
/// continue the conversation a Restart carries, so the run must not open a
/// new one in its place.
///
/// Specified: a Restart whose agent's `initialize` advertises neither sends
/// nothing after `initialize` (no `session/new`); the run fails, with one
/// error notice that names the conversation, says the agent can neither
/// resume nor load one and that Replace starts the session over, and the
/// same text as the run's error; the run reports no conversation for
/// capture; a prompt sent afterwards is refused with nothing sent.
#[test]
fn a_restart_whose_agent_cannot_continue_opens_no_conversation_and_fails() {
    let mut agent = Agent::new(continuing(true));
    agent.begin();
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    assert_eq!(agent.methods(), vec!["initialize".to_string()]);
    let view = agent.driver.view();
    let DriverPhase::Failed(detail) = &view.phase else {
        panic!("the run failed: {:?}", view.phase);
    };
    assert_eq!(errors(&agent), vec![detail.clone()]);
    for part in [
        "c-42",
        "can neither resume nor load",
        "Replace starts the session over",
    ] {
        assert!(detail.contains(part), "{part}: {detail}");
    }
    assert!(view.conversation.is_none());
    assert!(
        agent
            .input(DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "hello".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            })
            .is_err()
    );
    assert_eq!(agent.sent.len(), 1, "nothing reaches the agent");
}

/// Why: as above (R-75ND8, R-3XDE5), for an agent that advertises a way to
/// continue but fails at it: a new conversation would silently replace the
/// one a Restart carries. Like R-816JY's read failure, a failed continuation
/// may be passing, so the Restart is not withdrawn: the session's capture
/// is left alone for another try.
///
/// Specified: a Restart whose resume and then load both fail, and one whose
/// resume fails with no load advertised, never sends `session/new`; each
/// run fails with an error notice naming the conversation, why it could not
/// be continued and that Replace starts the session over; a failed load
/// puts the carried transcript back (`Rehydrate::Failed`) before that
/// error; a resume failure followed by a load is only a warning, and the
/// load failure's error keeps the resume's reason too, so the user sees why
/// each way failed; neither run says it continues no conversation.
#[test]
fn a_restart_whose_resume_and_load_fail_opens_no_conversation_and_fails() {
    let mut both = Agent::new(continuing(true));
    both.begin();
    both.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true, "sessionCapabilities": { "resume": {} } } }),
    );
    both.fail("session/resume", "expired");
    assert!(
        errors(&both).is_empty(),
        "a resume that load follows is only a warning"
    );
    both.fail("session/load", "no such conversation");
    assert_eq!(
        both.methods(),
        vec!["initialize", "session/resume", "session/load"]
    );
    assert_eq!(both.rehydrate, vec![Rehydrate::Begin, Rehydrate::Failed]);
    let detail = match both.driver.view().phase {
        DriverPhase::Failed(detail) => detail,
        other => panic!("the run failed: {other:?}"),
    };
    for part in [
        "c-42",
        "could not resume it (expired)",
        "nor load it: no such conversation",
        "Replace starts the session over",
    ] {
        assert!(detail.contains(part), "{part}: {detail}");
    }
    assert_eq!(errors(&both), vec![detail]);
    assert!(
        !both.driver.view().continues_no_conversation,
        "a failed call keeps the capture for another try"
    );

    let mut resume_only = Agent::new(continuing(true));
    resume_only.begin();
    resume_only.answer(
        "initialize",
        json!({ "agentCapabilities": { "sessionCapabilities": { "resume": {} } } }),
    );
    resume_only.fail("session/resume", "expired");
    assert_eq!(resume_only.methods(), vec!["initialize", "session/resume"]);
    let errors = errors(&resume_only);
    assert_eq!(errors.len(), 1, "{errors:?}");
    for part in [
        "c-42",
        "could not resume it",
        "expired",
        "Replace starts the session over",
    ] {
        assert!(errors[0].contains(part), "{part}: {}", errors[0]);
    }
}

/// Simulate the supervisor taking over the same host. A request already
/// in the journal must keep its ID and wait for its reply, even if the
/// new supervisor tries to start the driver.
fn adopt_opening(agent: &mut Agent) {
    let sent = agent.sent.len();
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("adopt opening");
    agent.begin();
    assert_eq!(agent.sent.len(), sent, "no request sent twice");
}

/// Both ways of opening c-42 are available. Round-trip the decision before
/// the handshake, while a successor still has no capabilities to go by.
fn restart_with_both(plan: LaunchPlan, has_conversation: bool, interrupted: Option<&str>) -> Agent {
    let mut agent = Agent::new(plan);
    agent
        .driver
        .prepare_restart(has_conversation, interrupted.map(str::to_owned));
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("adopt before begin");
    agent.begin();
    agent.answer(
        "initialize",
        json!({"agentCapabilities":{"loadSession":true,"sessionCapabilities":{"resume":{}}}}),
    );
    agent
}

/// A successful load can be empty. Only the runtime has the transcript to
/// decide that. Hand the decision to it once, even after adoption, and
/// never follow a successful reply with a resume. A warm Restart still
/// resumes and can load if that fails.
#[test]
fn a_cold_restart_requests_history_only_when_available() {
    let mut cold = restart_with_both(continuing(true), false, None);
    assert_eq!(cold.methods(), ["initialize", "session/load"]);
    assert_eq!(
        cold.sent[1]["params"],
        json!({"sessionId":"c-42","cwd":"/work","mcpServers":[],
               "_meta":{"antigravity":{"systemPrompt":{"append":"read the farhelm instructions"}}}})
    );
    adopt_opening(&mut cold);
    cold.answer("session/load", json!({}));
    assert_eq!(cold.methods(), ["initialize", "session/load"]);
    assert_eq!(
        cold.rehydrate,
        [Rehydrate::Begin, Rehydrate::History("Antigravity")]
    );
    assert_eq!(cold.driver.view().phase, DriverPhase::Ready);
    assert_eq!(cold.driver.view().conversation.as_deref(), Some("c-42"));
    assert_eq!(cold.driver.interrupted_load(), None);

    let mut warm = restart_with_both(continuing(true), true, None);
    warm.fail("session/resume", "expired");
    warm.answer("session/load", json!({}));
    assert_eq!(
        warm.methods(),
        ["initialize", "session/resume", "session/load"]
    );
    assert_eq!(warm.rehydrate, [Rehydrate::Begin, Rehydrate::Done]);

    let mut resume_only = Agent::new(continuing(true));
    resume_only.driver.prepare_restart(false, None);
    resume_only.open(
        json!({"sessionCapabilities":{"resume":{}}}),
        json!({"sessionId":"c-42"}),
    );
    assert_eq!(resume_only.methods(), ["initialize", "session/resume"]);
    assert_eq!(resume_only.driver.view().phase, DriverPhase::Ready);
    assert!(warnings(&resume_only).is_empty());

    let mut load_only = Agent::new(continuing(true));
    load_only.driver.prepare_restart(false, None);
    load_only.begin();
    load_only.answer(
        "initialize",
        json!({"agentCapabilities":{"loadSession":true}}),
    );
    load_only.fail("session/load", "no history");
    assert_eq!(load_only.methods(), ["initialize", "session/load"]);
    assert!(matches!(
        load_only.driver.view().phase,
        DriverPhase::Failed(_)
    ));
    assert_eq!(load_only.driver.interrupted_load(), None);
}

/// A historical model menu must neither satisfy a saved choice nor cause
/// a switch. Even a supervisor adopting an older writer's mid-load menu
/// needs fresh choices from the opening reply.
#[test]
fn replayed_settings_are_not_an_opening_menu() {
    for current in ["flash", "pro"] {
        let mut agent = restart_with_both(
            LaunchPlan {
                model: Some("pro".into()),
                ..continuing(true)
            },
            false,
            None,
        );
        let options = config_at(current, "high");
        agent.line(update_in(
            "c-42",
            json!({
                "sessionUpdate":"config_option_update","configOptions":options
            }),
        ));
        assert!(agent.driver.view().meta.config_options.is_empty());
        agent.driver.state.meta.config_options = config_options(options.as_array().unwrap(), None);
        assert!(!agent.driver.state.meta.config_options.is_empty());
        adopt_opening(&mut agent);
        assert!(agent.driver.view().meta.config_options.is_empty());
        agent.answer("session/load", json!({}));
        assert_eq!(agent.methods(), ["initialize", "session/load"]);
        assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
        assert!(agent.driver.view().meta.config_options.is_empty());
        assert!(!warnings(&agent).is_empty());
    }
}

/// A refused resume's menu belongs to the failed opening. The fallback
/// must discard it even when no supervisor restart intervenes.
#[test]
fn a_refused_resumes_menu_cannot_supply_the_loads_model() {
    for adopt in [false, true] {
        let mut agent = restart_with_both(
            LaunchPlan {
                model: Some("pro".into()),
                ..continuing(true)
            },
            false,
            Some("c-42"),
        );
        agent.line(update_in(
            "c-42",
            json!({
                "sessionUpdate":"config_option_update","configOptions":config()
            }),
        ));
        assert!(!agent.driver.view().meta.config_options.is_empty());
        agent.fail("session/resume", "try load");
        assert!(agent.driver.view().meta.config_options.is_empty());
        if adopt {
            adopt_opening(&mut agent);
        }
        agent.answer("session/load", json!({}));
        assert_eq!(
            agent.methods(),
            ["initialize", "session/resume", "session/load"]
        );
        assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
        assert!(agent.driver.view().meta.config_options.is_empty());
        assert!(warnings(&agent).iter().any(|text| text.contains("pro")));
    }
}

/// A fallback must identify the requested conversation. Reject a bad
/// answer once and explain both failures even after adoption.
#[test]
fn rejected_load_and_unusable_resume_report_both_failures() {
    for id in [json!("other"), json!(42), json!(""), json!("bad\n")] {
        let mut agent = restart_with_both(continuing(true), false, None);
        agent.fail("session/load", "load refused");
        adopt_opening(&mut agent);
        agent.answer("session/resume", json!({"sessionId":id}));
        assert_eq!(
            agent.methods(),
            ["initialize", "session/load", "session/resume"]
        );
        let DriverPhase::Failed(detail) = agent.driver.view().phase else {
            panic!("accepted {id}");
        };
        assert!(
            detail.contains("load refused") && detail.contains("c-42"),
            "{detail}"
        );
        assert!(
            detail.contains(if id == "other" { "other" } else { "ID" }),
            "{detail}"
        );
        assert_eq!(errors(&agent), [detail]);
        assert!(agent.driver.view().conversation.is_none());
    }
}

/// A second Restart can carry output from an unanswered resume. The ID
/// still warrants a warning on resume, but a successful fallback replay
/// now replaces conversation content and gets no cold-start notice.
#[test]
fn interrupted_retry_with_content_keeps_only_the_resume_warning() {
    let mut retry = restart_with_both(continuing(true), true, Some("c-42"));
    retry.answer("session/resume", json!({}));
    assert!(
        warnings(&retry)
            .iter()
            .any(|text| text.contains("interrupted"))
    );
    let mut fallback = restart_with_both(continuing(true), true, Some("c-42"));
    fallback.fail("session/resume", "try load");
    fallback.answer("session/load", json!({}));
    assert_eq!(fallback.rehydrate, [Rehydrate::Begin, Rehydrate::Done]);
    assert_eq!(fallback.driver.interrupted_load(), None);
}

/// A permission in partial replay must never become live, even if the
/// agent reuses its tool ID on the next turn. Abandon the replay before
/// resuming the same ID. Keep the queued prompt behind Guarded and warn
/// once about missing history before its echo.
#[test]
fn rejected_cold_load_resumes_once_and_warns_only_at_readiness() {
    let mut agent = restart_with_both(
        LaunchPlan {
            guarded: true,
            ..continuing(true)
        },
        false,
        None,
    );
    let load = agent.expect_request("session/load");
    agent.input(prompt("continue")).expect("queued");
    agent.line(update_in("c-42", mode_update("yolo")));
    agent.line(update_in(
        "c-42",
        json!({
            "sessionUpdate": "tool_call", "toolCallId": "t", "title": "Old action",
            "kind": "edit", "status": "in_progress", "locations": [{"path": "/work/old"}]
        }),
    ));
    assert_eq!(tool_events(&agent.events), [("start", call(0))]);
    let mut request = ask("old", json!({"toolCallId":"t","title":"Edit"}));
    request["params"]["sessionId"] = json!("c-42");
    agent.line(request.clone());
    assert!(answered_cancelled(&agent, "old"));
    assert!(agent.driver.view().pending_permissions.is_empty());
    adopt_opening(&mut agent);
    agent.line(json!({"jsonrpc":"2.0","id":load,"error":{"code":-32000,"message":"cannot load"}}));
    assert_eq!(agent.rehydrate, [Rehydrate::Begin, Rehydrate::Failed]);
    assert_eq!(
        agent.methods(),
        ["initialize", "session/load", "<reply>", "session/resume"]
    );
    assert_eq!(agent.sent[3]["params"], agent.sent[1]["params"]);
    assert_eq!(agent.driver.interrupted_load(), None);
    adopt_opening(&mut agent);
    agent.answer(
        "session/resume",
        json!({"configOptions":[mode_option("default")]}),
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Starting);
    assert_eq!(agent.driver.queued_prompts(), listed(&["continue"]));
    assert!(prompts_sent(&agent).is_empty());
    assert!(!agent.driver.view().yolo_latched);
    let missing = |event: &DirectAgentOutput| {
        matches!(
            event,
            DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
                if text.contains("earlier messages")
        )
    };
    assert!(!agent.events.iter().any(missing));
    adopt_opening(&mut agent);
    confirm_auto(&mut agent);
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    assert_eq!(prompts_sent(&agent), ["continue"]);
    assert_eq!(agent.sent.last().unwrap()["params"]["sessionId"], "c-42");
    let echo = agent
        .events
        .iter()
        .position(|event| {
            matches!(event, DirectAgentOutput::UserPrompt { text, .. } if text == "continue")
        })
        .expect("echo");
    assert!(agent.events[..echo].iter().any(missing));
    request["id"] = json!("new");
    agent.line(request);
    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].tool_call, Some(call(1)));
    assert!(pending[0].locations.is_empty());
    assert_eq!(
        agent.events.iter().filter(|event| missing(event)).count(),
        1
    );
}

/// A broken ID in a successful load reply must not redirect the session.
/// Name the requested conversation so the user knows which Restart failed.
#[test]
fn a_cold_load_with_an_unusable_id_names_the_requested_conversation() {
    for id in [
        String::new(),
        "bad\nname".into(),
        "x".repeat(MAX_SENT_CONVERSATION_ID + 1),
    ] {
        let mut agent = restart_with_both(continuing(true), false, None);
        agent.answer("session/load", json!({"sessionId": id}));
        let DriverPhase::Failed(detail) = agent.driver.view().phase else {
            panic!("an unusable ID cannot open a conversation");
        };
        assert!(detail.contains("c-42"), "{detail}");
        assert!(agent.driver.view().conversation.is_none());
        assert_eq!(agent.methods(), ["initialize", "session/load"]);
    }
}

/// A failed fallback ends the attempt. Preserve the bounded first error
/// across adoption, give the user one explanation and let a later Restart
/// try loading again.
#[test]
fn rejected_cold_load_and_resume_report_both_errors() {
    let mut agent = restart_with_both(continuing(true), false, None);
    agent.fail(
        "session/load",
        &format!("load refused {}", "x".repeat(5000)),
    );
    assert_eq!(
        agent.methods(),
        ["initialize", "session/load", "session/resume"]
    );
    let mut saved = agent.driver.save();
    let reason = saved["requests"][0]["call"]["after_load"]
        .as_str()
        .expect("load reason");
    assert!(reason.starts_with("load refused"));
    assert!(reason.len() <= MAX_KEPT_LABEL);
    // Restoring a longer reason must apply the same bound, while
    // preserving enough of it for the combined error below.
    saved["requests"][0]["call"]["after_load"] =
        json!(format!("load refused {}", "x".repeat(5000)));
    let restored = AcpDriver::restore(&ADAPTER, saved).expect("restore long reason");
    assert!(
        restored.save()["requests"][0]["call"]["after_load"]
            .as_str()
            .unwrap()
            .len()
            <= MAX_KEPT_LABEL
    );
    adopt_opening(&mut agent);
    agent.fail("session/resume", "resume refused");
    assert_eq!(
        agent.methods(),
        ["initialize", "session/load", "session/resume"]
    );
    assert!(warnings(&agent).is_empty());
    let DriverPhase::Failed(detail) = agent.driver.view().phase else {
        panic!("both attempts failed");
    };
    for part in ["c-42", "load refused", "resume refused"] {
        assert!(detail.contains(part), "{detail}");
    }
    assert_eq!(errors(&agent), [detail]);
    assert!(agent.driver.view().conversation.is_none());
    assert_eq!(agent.driver.interrupted_load(), None);
    let mut retry = restart_with_both(continuing(true), false, agent.driver.interrupted_load());
    retry.answer("session/load", json!({}));
    assert_eq!(retry.driver.view().phase, DriverPhase::Ready);
    assert!(warnings(&retry).is_empty());
}

/// An agent that hangs or exits loading a particular ID shouldn't keep
/// the user out of that chat. Try resume next time, keep the usual load
/// fallback, and forget the interruption when the agent is ready. An
/// unusable reply doesn't authorize opening anything else in this run.
#[test]
fn interrupted_cold_load_prefers_resume_once_for_the_same_id() {
    for interruption in ["hung", "exit", "gap", "wrong", "malformed"] {
        let mut agent = restart_with_both(continuing(true), false, None);
        agent.expect_request("session/load");
        match interruption {
            "hung" => (),
            "exit" => agent.end(),
            "gap" => agent.gap(),
            "wrong" => agent.answer("session/load", json!({"sessionId":"other"})),
            "malformed" => agent.answer("session/load", json!({"sessionId":42})),
            _ => unreachable!(),
        }
        if interruption != "hung" {
            assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
            assert_eq!(agent.rehydrate, [Rehydrate::Begin, Rehydrate::Failed]);
        }
        assert_eq!(agent.methods(), ["initialize", "session/load"]);
        assert_eq!(agent.driver.view().conversation, None);
        assert_eq!(
            agent.driver.interrupted_load(),
            Some("c-42"),
            "{interruption}"
        );
    }

    let mut retry = restart_with_both(continuing(true), false, Some("c-42"));
    assert_eq!(retry.methods(), ["initialize", "session/resume"]);
    assert_eq!(retry.sent[1]["params"]["sessionId"], "c-42");
    assert!(warnings(&retry).is_empty());
    adopt_opening(&mut retry);
    assert_eq!(retry.driver.interrupted_load(), Some("c-42"));
    retry.answer("session/resume", json!({}));
    assert_eq!(retry.driver.view().phase, DriverPhase::Ready);
    let notices = warnings(&retry);
    assert!(
        matches!(notices.as_slice(), [text] if text.contains("interrupted")
        && text.contains("earlier messages")),
        "{notices:?}"
    );
    assert_eq!(retry.driver.interrupted_load(), None);
    let again = restart_with_both(continuing(true), false, retry.driver.interrupted_load());
    assert_eq!(again.methods(), ["initialize", "session/load"]);

    let mut fallback = restart_with_both(continuing(true), false, Some("c-42"));
    fallback.fail("session/resume", "try load");
    fallback.answer("session/load", json!({}));
    assert_eq!(
        fallback.methods(),
        ["initialize", "session/resume", "session/load"]
    );
    assert_eq!(fallback.driver.view().phase, DriverPhase::Ready);
    assert_eq!(fallback.driver.interrupted_load(), None);
    assert!(
        !warnings(&fallback)
            .iter()
            .any(|text| text.contains("interrupted"))
    );
}

/// Why: an agent asked to continue one conversation may answer that it opened
/// another. Farhelm went on in that one: the user's prompts went to a
/// conversation without the context they expected, and it replaced the
/// recorded one, so no later Restart could return (R-A6JEC, R-3VMY2,
/// R-H4XZZ). The protocol defines no such answer, and no agent is known to
/// give one.
///
/// Specified: a Restart and a named start, each by `session/resume` (with a
/// load also advertised) and by `session/load`, fail when the answer names
/// another usable conversation. The error is the run's own and its one error
/// notice, names both conversations, says that Farhelm sent the other one
/// nothing and how to start over, and only a named start's says that the
/// initial prompt was not sent. Nothing goes out after the opening, no load
/// follows the resume, no conversation is reported for capture, Restart
/// isn't withdrawn, and a load gives the carried transcript back.
#[test]
fn an_answer_opening_another_conversation_fails_the_start() {
    let both = json!({ "loadSession": true, "sessionCapabilities": { "resume": {} } });
    for restart in [true, false] {
        for (capabilities, opening, rehydrate) in [
            (both.clone(), "session/resume", vec![]),
            (
                json!({ "loadSession": true }),
                "session/load",
                vec![Rehydrate::Begin, Rehydrate::Failed],
            ),
        ] {
            let case = format!("restart {restart}, {opening}");
            let mut agent = Agent::new(LaunchPlan {
                model: Some("pro".to_string()),
                initial_prompt: (!restart).then(|| "go".to_string()),
                ..continuing(restart)
            });
            agent.begin();
            agent.answer("initialize", json!({ "agentCapabilities": capabilities }));
            agent.answer(
                opening,
                json!({ "sessionId": "c-43", "configOptions": config() }),
            );
            let view = agent.driver.view();
            let DriverPhase::Failed(detail) = &view.phase else {
                panic!("{case}: {:?}", view.phase);
            };
            assert_eq!(errors(&agent), vec![detail.clone()], "{case}");
            let expected = if restart {
                "Restart could not continue conversation c-42: the agent opened conversation c-43 \
                 instead, and Farhelm didn't send anything to it. Restart never switches to \
                 another conversation, so the session did not start. Replace starts the session \
                 over."
            } else {
                "Could not continue conversation c-42: the agent opened conversation c-43 instead, \
                 and Farhelm didn't send anything to it. Farhelm never switches to a different \
                 conversation when you ask for a specific one, so the session did not start and \
                 the initial prompt was not sent. Replace starts the session over."
            };
            assert_eq!(detail, expected, "{case}");
            assert_eq!(agent.methods(), ["initialize", opening], "{case}");
            assert!(view.conversation.is_none(), "{case}: nothing to capture");
            assert!(!view.continues_no_conversation, "{case}: Restart stays");
            assert_eq!(agent.rehydrate, rehydrate, "{case}");
        }
    }
}

/// An unreadable ID used to count as an omitted one, letting the launch
/// send settings and prompts without knowing which conversation got them.
/// Fail every opening before sending anything else, even a fallback load,
/// and tell the runtime to put back the transcript it set aside for a load.
#[test]
fn an_unreadable_conversation_id_fails_the_start() {
    for (opening, capabilities, launch) in [
        ("session/new", json!({ "loadSession": true }), plan()),
        (
            "session/resume",
            json!({ "loadSession": true, "sessionCapabilities": { "resume": {} } }),
            continuing(false),
        ),
        (
            "session/load",
            json!({ "loadSession": true }),
            continuing(false),
        ),
    ] {
        for id in [json!(42), json!(false), json!([]), json!({})] {
            let case = format!("{opening}, {id}");
            let mut agent = Agent::new(LaunchPlan {
                model: Some("pro".to_string()),
                initial_prompt: Some("go".to_string()),
                ..launch.clone()
            });
            agent.begin();
            agent.answer("initialize", json!({ "agentCapabilities": capabilities }));
            agent.answer(
                opening,
                json!({ "sessionId": id, "configOptions": config() }),
            );
            let view = agent.driver.view();
            let DriverPhase::Failed(detail) = &view.phase else {
                panic!("{case}: {:?}", view.phase);
            };
            assert!(
                detail.contains("unreadable conversation ID"),
                "{case}: {detail}"
            );
            if let Some(asked) = &launch.conversation {
                assert!(detail.contains(asked), "{case}: {detail}");
            }
            assert!(detail.contains("No prompt was sent"), "{case}: {detail}");
            assert!(
                detail.contains("the session did not start"),
                "{case}: {detail}"
            );
            assert_eq!(errors(&agent), std::slice::from_ref(detail), "{case}");
            assert!(view.conversation.is_none(), "{case}");
            assert!(!view.continues_no_conversation, "{case}: Restart stays");
            assert_eq!(agent.methods(), ["initialize", opening], "{case}");
            if opening == "session/load" {
                assert_eq!(
                    agent.rehydrate,
                    [Rehydrate::Begin, Rehydrate::Failed],
                    "{case}"
                );
            }
        }
    }
}

/// Why: `session/resume` and `session/load` answers were read whole or not
/// at all, so one unreadable field hid the conversation named beside it. An
/// agent that had opened another conversation, or named an unusable one, was
/// then taken to have opened the one asked for (R-A6JEC).
///
/// Specified: beside a `configOptions` that is no list, a resume and a load
/// answer naming an empty ID, one with a control character, one past the
/// bound or another conversation each fail the start and report nothing for
/// capture; one naming the conversation asked for opens it, and so does an
/// answer with an omitted or null ID.
#[test]
fn an_unreadable_field_hides_no_conversation_a_resume_or_load_names() {
    let long = "c".repeat(MAX_SENT_CONVERSATION_ID + 1);
    for (capabilities, opening) in [
        (
            json!({ "sessionCapabilities": { "resume": {} } }),
            "session/resume",
        ),
        (json!({ "loadSession": true }), "session/load"),
    ] {
        let opened = |answer: Value| {
            let mut agent = Agent::new(continuing(true));
            agent.begin();
            agent.answer("initialize", json!({ "agentCapabilities": capabilities }));
            agent.answer(opening, answer);
            agent.driver.view()
        };
        for (id, why) in [
            ("", "empty conversation ID"),
            ("c\u{1}", "holds control characters"),
            (long.as_str(), "longer than"),
            ("c-43", "the agent opened conversation c-43 instead"),
        ] {
            let view = opened(json!({ "sessionId": id, "configOptions": "no list" }));
            let DriverPhase::Failed(detail) = &view.phase else {
                panic!("{opening}, {why}: {:?}", view.phase);
            };
            assert!(detail.contains(why), "{opening}: {detail}");
            assert!(view.conversation.is_none(), "{opening}, {why}");
        }
        for answer in [
            json!({ "sessionId": "c-42", "configOptions": "no list" }),
            json!({ "sessionId": "c-42" }),
            json!({ "sessionId": null }),
            json!({}),
        ] {
            let view = opened(answer.clone());
            assert_eq!(view.phase, DriverPhase::Ready, "{opening}: {answer}");
            assert_eq!(
                view.conversation.as_deref(),
                Some("c-42"),
                "{opening}: {answer}"
            );
        }
    }
}

/// Why: an agent offered version 1 may answer with another version it speaks
/// instead. Farhelm drove it as version 1 all the same, leaving the user with
/// whatever failed later instead of the reason (R-A6JEC, R-EF0DR).
///
/// Specified: an answer with version 2, or with the text `"1"`, fails the
/// start even beside a field that cannot be read. The error, the run's one
/// error notice, names both versions and the conversation asked for, says
/// that no prompt was sent and what to do; nothing is opened, and Restart
/// isn't withdrawn. Version 1, no version and `null` open the session.
#[test]
fn an_agent_speaking_another_protocol_version_fails_the_start() {
    for (version, named) in [(json!(2), "2"), (json!("1"), "\"1\"")] {
        let mut agent = Agent::new(LaunchPlan {
            initial_prompt: Some("go".to_string()),
            ..continuing(true)
        });
        agent.begin();
        agent.answer(
            "initialize",
            json!({ "protocolVersion": version, "agentCapabilities": "unreadable" }),
        );
        let view = agent.driver.view();
        let DriverPhase::Failed(detail) = &view.phase else {
            panic!("{version}: {:?}", view.phase);
        };
        assert_eq!(errors(&agent), vec![detail.clone()], "{version}");
        for words in [
            &format!("protocol version {named}, but Farhelm only supports version 1. "),
            "Conversation c-42 was not opened and no prompt was sent. ",
            "Update Farhelm or use a compatible version of the agent.",
        ] {
            assert!(detail.contains(words), "{words}: {detail}");
        }
        assert_eq!(agent.methods(), ["initialize"], "{version}");
        assert!(!view.continues_no_conversation, "{version}: Restart stays");
    }
    for answer in [
        json!({ "protocolVersion": 1 }),
        json!({}),
        json!({ "protocolVersion": null }),
    ] {
        let mut agent = Agent::new(plan());
        agent.begin();
        agent.answer("initialize", answer.clone());
        assert_eq!(
            agent.methods(),
            ["initialize", "session/new"],
            "{answer} opens a session"
        );
    }
}

/// Why: a failed run stays failed (R-N0Z5E). A run fails while it starts,
/// with its startup requests still out; an agent that answers one late
/// (after the output gap that failed the run, say) must not carry on where
/// the failure stopped: open the session, configure it and send the
/// initial prompt into a run every viewer was told had failed, or fail it a
/// second time.
///
/// Specified: a run with an initial prompt that fails on an output gap
/// while its `session/new` is out stays failed with the same detail when
/// that `session/new` is answered late, whether with a session or an
/// error; nothing more reaches the agent, and the only error notice is the
/// one the failure showed.
#[test]
fn a_failed_run_ignores_a_late_answer_to_its_startup_requests() {
    for late in [
        json!({ "result": { "sessionId": "s1", "configOptions": [mode_option("default")] } }),
        json!({ "error": { "code": -32000, "message": "too late" } }),
    ] {
        let mut agent = Agent::new(LaunchPlan {
            initial_prompt: Some("go".to_string()),
            ..plan()
        });
        agent.begin();
        agent.answer("initialize", json!({ "agentCapabilities": {} }));
        let id = agent.expect_request("session/new");
        agent.gap();
        let DriverPhase::Failed(detail) = agent.driver.view().phase else {
            panic!("the gap fails the opening: {:?}", agent.driver.view().phase);
        };
        let mut answer = late.clone();
        answer["jsonrpc"] = json!("2.0");
        answer["id"] = id;
        agent.line(answer);
        assert_eq!(
            agent.driver.view().phase,
            DriverPhase::Failed(detail.clone()),
            "{late}"
        );
        assert_eq!(agent.methods(), vec!["initialize", "session/new"], "{late}");
        assert_eq!(errors(&agent), vec![detail], "{late}");
        assert!(agent.driver.view().turn.is_none(), "{late}");
    }
}

/// Why: a failed run's detail is its error in every session listing, and
/// one listing carries every session on the host in a single bounded frame
/// (R-17MFR, R-069ZK). An agent that refused to start with a multi-megabyte
/// message used to store it whole, and a listing over the frame limit is
/// refused outright, so one session broke the list for the whole host. A
/// checkpoint an earlier build wrote can hold such a detail too.
///
/// Specified: an `initialize` or `session/new` refusal of any size leaves a
/// run error (and its one error notice) of at most a label's bytes beyond
/// the driver's own wording, cut with the marker that says so; a restored
/// failed run whose stored detail is over [`MAX_FAILURE_DETAIL`] restores
/// (it is not refused) with the detail clamped to that bound, and one
/// within it comes back unchanged.
#[test]
fn an_oversized_refusal_or_restored_failure_is_clamped() {
    let huge = "x".repeat(4 << 20);
    for (refuses, prefix) in [
        ("initialize", "the agent refused to start its protocol: "),
        ("session/new", "the agent could not open a session: "),
    ] {
        let mut agent = Agent::new(plan());
        agent.begin();
        if refuses == "session/new" {
            agent.answer("initialize", json!({ "agentCapabilities": {} }));
        }
        agent.fail(refuses, &huge);
        let DriverPhase::Failed(detail) = agent.driver.view().phase else {
            panic!("{refuses}: the refusal fails the run");
        };
        assert!(detail.starts_with(prefix), "{refuses}: {detail:.80}");
        assert!(
            detail.len() <= prefix.len() + clamp_label(&huge).len(),
            "{refuses}: {} bytes",
            detail.len()
        );
        assert!(detail.ends_with("bytes cut]"), "{refuses}: {detail:.80}");
        assert_eq!(errors(&agent), vec![detail], "{refuses}");
    }

    let mut failed = Agent::new(plan());
    failed.begin();
    failed.fail("initialize", "no");
    let saved = failed.driver.save();
    assert_eq!(saved["phase"]["t"], "failed", "the fixture is a failed run");

    let mut oversized = saved.clone();
    oversized["phase"]["detail"] = json!(huge);
    let restored = AcpDriver::restore(&ADAPTER, oversized).expect("an oversized detail restores");
    let DriverPhase::Failed(detail) = restored.view().phase else {
        panic!("the restored run is still failed");
    };
    assert!(detail.len() <= MAX_FAILURE_DETAIL, "{} bytes", detail.len());
    assert!(detail.starts_with("xxx") && detail.ends_with("bytes cut]"));

    let within = "y".repeat(MAX_FAILURE_DETAIL);
    let mut exact = saved;
    exact["phase"]["detail"] = json!(within);
    let restored = AcpDriver::restore(&ADAPTER, exact).expect("restores");
    assert_eq!(restored.view().phase, DriverPhase::Failed(within));
}

/// Why: a Restart's carried transcript is the conversation's only history
/// on screen while `session/load` replays it over the top (R-A6JEC). A
/// replay that never finishes (the agent's output gaps and fails the run,
/// or the agent dies on a damaged conversation) must give that history
/// back, or the failed Restart shows an empty session.
///
/// Specified: a Restart whose `session/load` is still out when its output
/// gaps, or when the agent ends, ends the replay with `Rehydrate::Failed`
/// after its `Rehydrate::Begin`, once, an agent that ends after the gap
/// failed the run included; a Restart cut short during `session/resume`,
/// which sets nothing aside, asks for nothing.
#[test]
fn a_load_cut_short_gives_the_carried_transcript_back() {
    let loading = || {
        let mut agent = Agent::new(continuing(true));
        agent.begin();
        agent.answer(
            "initialize",
            json!({ "agentCapabilities": { "loadSession": true } }),
        );
        agent.expect_request("session/load");
        assert_eq!(agent.rehydrate, vec![Rehydrate::Begin]);
        agent
    };

    let mut gapped = loading();
    gapped.gap();
    assert!(matches!(gapped.driver.view().phase, DriverPhase::Failed(_)));
    assert_eq!(gapped.rehydrate, vec![Rehydrate::Begin, Rehydrate::Failed]);
    gapped.end();
    assert_eq!(
        gapped.rehydrate,
        vec![Rehydrate::Begin, Rehydrate::Failed],
        "given back once"
    );

    let mut ended = loading();
    ended.end();
    assert_eq!(ended.rehydrate, vec![Rehydrate::Begin, Rehydrate::Failed]);

    let mut resuming = Agent::new(continuing(true));
    resuming.begin();
    resuming.answer(
        "initialize",
        json!({ "agentCapabilities": { "sessionCapabilities": { "resume": {} } } }),
    );
    resuming.expect_request("session/resume");
    resuming.gap();
    resuming.end();
    assert!(resuming.rehydrate.is_empty(), "{:?}", resuming.rehydrate);
}

/// Why: a pending `session/load` is saved in every checkpoint while it
/// replays, and format 1 first wrote it as a bare tag; the resume reason
/// it now carries was added to that frozen format, so a checkpoint written
/// before must still restore, and one written now without a resume before
/// the load must encode as before (`CONTRACT.md`, R-AE47K).
///
/// Specified: a load that follows no resume saves its pending request as
/// `{"t":"load_session"}`; one that follows a failed resume saves the
/// reason; a driver restored from a saved bare tag fails that load with
/// the load's reason alone, and one restored with the reason names both.
#[test]
fn a_pending_load_saves_the_resume_reason_only_when_there_is_one() {
    let mut plain = Agent::new(continuing(true));
    plain.begin();
    plain.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    let saved = plain.driver.save();
    assert_eq!(
        saved["requests"],
        json!([{ "id": 1, "call": { "t": "load_session" } }])
    );

    let mut after = Agent::new(continuing(true));
    after.begin();
    after.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true, "sessionCapabilities": { "resume": {} } } }),
    );
    after.fail("session/resume", "expired");
    let with_reason = after.driver.save();
    assert_eq!(
        with_reason["requests"],
        json!([{ "id": 2, "call": { "t": "load_session", "after_resume": "expired" } }])
    );

    for (saved, id, reason) in [
        (saved, 1, "the agent could not load it: broken"),
        (
            with_reason,
            2,
            "the agent could not resume it (expired), nor load it: broken",
        ),
    ] {
        let mut restored = Agent::new(continuing(true));
        restored.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
        restored.line(json!({ "jsonrpc": "2.0", "id": id,
                              "error": { "code": -32000, "message": "broken" } }));
        let DriverPhase::Failed(detail) = restored.driver.view().phase else {
            panic!("the load failed the Restart");
        };
        assert!(detail.contains(reason), "{reason}: {detail}");
    }
}

/// Why: R-3XDE5 offers Restart only for a conversation Farhelm can resume,
/// and R-816JY withdraws a Restart once it is known to fail rather than
/// leaving it offered. An agent that advertises neither `session/resume`
/// nor `session/load` makes that known for the run, unlike a failed call;
/// the driver says so, and the service stops offering the session's
/// Restart on it while keeping its capture. The flag is in the checkpoint,
/// so its encoding is pinned: a renamed field would make a checkpoint an
/// older build wrote read as "not known", and offer that Restart again.
///
/// Specified: `continues_no_conversation` is false before `initialize` is
/// answered and when it is refused; true once an `initialize` advertising
/// neither is answered, a Restart and a first launch alike; false when
/// either is advertised, a resume and a load that then fail included; it
/// is saved as `"continues_none": true` and survives a checkpoint.
#[test]
fn an_agent_that_advertises_neither_way_continues_no_conversation() {
    let mut fresh = Agent::new(continuing(true));
    assert!(!fresh.driver.view().continues_no_conversation);
    fresh.begin();
    assert!(!fresh.driver.view().continues_no_conversation);
    fresh.fail("initialize", "no");
    assert!(!fresh.driver.view().continues_no_conversation);

    for plan in [continuing(true), plan()] {
        let mut neither = Agent::new(plan);
        neither.begin();
        neither.answer("initialize", json!({ "agentCapabilities": {} }));
        assert!(neither.driver.view().continues_no_conversation);
        assert_eq!(neither.driver.save()["continues_none"], json!(true));
        let restored = AcpDriver::restore(&ADAPTER, neither.driver.save()).expect("restores");
        assert!(restored.view().continues_no_conversation);
    }

    let mut failing = Agent::new(continuing(true));
    failing.begin();
    failing.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true, "sessionCapabilities": { "resume": {} } } }),
    );
    failing.fail("session/resume", "expired");
    failing.fail("session/load", "gone");
    assert!(matches!(
        failing.driver.view().phase,
        DriverPhase::Failed(_)
    ));
    assert!(!failing.driver.view().continues_no_conversation);
}

/// Why: Restart is offered only when Farhelm has captured the conversation
/// and can resume it (R-3XDE5). An agent whose `initialize` advertises
/// neither `session/resume` nor `session/load` can continue no
/// conversation, so the conversation it opens must not be captured: a
/// capture would offer a Restart that is known to fail. Withholding the
/// report is what keeps that Restart unoffered for the conversation the
/// run opens, since the session captures exactly what the runtime reports
/// (R-K32D7); an earlier run's capture stays, and the session stops
/// offering Restart for it separately
/// ([`an_agent_that_advertises_neither_way_continues_no_conversation`]).
///
/// Specified: after `session/new` answered with a session id, the view
/// reports that conversation when the agent advertised load, or resume, and
/// none when it advertised neither.
#[test]
fn an_agent_that_cannot_continue_a_conversation_reports_none_for_capture() {
    for (capabilities, reported) in [
        (json!({ "loadSession": true }), true),
        (json!({ "sessionCapabilities": { "resume": {} } }), true),
        (json!({}), false),
        (
            json!({ "loadSession": false, "sessionCapabilities": { "resume": null } }),
            false,
        ),
    ] {
        let mut agent = Agent::new(plan());
        agent.open(capabilities.clone(), json!({}));
        assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
        assert_eq!(
            agent.driver.view().conversation.as_deref(),
            reported.then_some("s1"),
            "{capabilities}"
        );
    }
}

/// Why: the transcript a viewer sees is the driver's mapping of ACP's
/// updates; a wrong mapping shows the wrong thing, and an update the driver
/// does not know must be visible (dimly) rather than silently dropped or
/// fatal.
///
/// Specified: message and thought chunks become deltas; a tool call with a
/// diff and its completion become started and finished events; a plan
/// replaces the plan; commands and mode updates update the session meta;
/// unknown updates share one info notice, without protocol names.
/// Usage replaces metadata, session info adds nothing, and neither
/// takes a slot in the bounded record of unhandled kinds.
#[test]
fn updates_map_onto_the_stream_and_unknown_ones_show_once() {
    let mut agent = Agent::new(plan());
    agent.open(
        json!({}),
        json!({ "configOptions": [mode_option("default")] }),
    );
    agent.events.clear();
    agent.line_at(
        update_in(
            "s1",
            json!({ "sessionUpdate": "agent_message_chunk",
                          "content": { "type": "text", "text": "Hello" } }),
        ),
        100,
    );
    let reply_at = agent.now;
    agent.line_at(
        update_in(
            "s1",
            json!({ "sessionUpdate": "agent_thought_chunk",
                          "content": { "type": "text", "text": "hmm" } }),
        ),
        200,
    );
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit a.rs",
                          "kind": "edit", "status": "pending",
                          "locations": [ { "path": "/work/a.rs", "line": 3 } ],
                          "content": [ { "type": "diff", "path": "/work/a.rs",
                                         "oldText": "a", "newText": "b" } ] }),
    );
    let started = agent.now;
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                          "status": "completed" }),
    );
    let finished = agent.now;
    agent.update(json!({ "sessionUpdate": "plan", "entries": [
        { "content": "read", "status": "completed", "priority": "high" },
        { "content": "write", "status": "in_progress", "priority": "high" } ] }));
    agent.update(json!({ "sessionUpdate": "available_commands_update",
                          "availableCommands": [ { "name": "review", "description": "Review" } ] }));
    agent.update(json!({ "sessionUpdate": "brand_new_thing", "x": 1 }));
    agent.update(json!({ "sessionUpdate": "brand_new_thing", "x": 2 }));
    let before_routine_updates = agent.events.len();
    agent.update(json!({ "sessionUpdate": "usage_update", "used": 1200, "size": 200000 }));
    agent.update(json!({
        "sessionUpdate": "session_info_update",
        "title": "Edit a.rs",
        "updatedAt": "2026-12-21T12:00:00Z"
    }));
    let meta = agent.driver.view().meta;
    assert_eq!(meta.context, ContextUsage::new(1200, 200000));
    assert_eq!(
        &agent.events[before_routine_updates..],
        &[DirectAgentOutput::SessionMetaUpdated(meta)]
    );

    assert_eq!(
        agent.events[0],
        DirectAgentOutput::AssistantTextDelta {
            item_id: format!(
                "i{TEST_RUN_TAG:016x}-{}",
                2 * crate::direct_agent::transcript::TRANSCRIPT_EVENTS + 100
            ),
            revision: 1,
            replace: false,
            observed_at_ms: Some(reply_at),
            text: "Hello".to_string()
        }
    );
    assert_eq!(
        agent.events[1],
        DirectAgentOutput::ThoughtDelta {
            item_id: format!(
                "i{TEST_RUN_TAG:016x}-{}",
                2 * crate::direct_agent::transcript::TRANSCRIPT_EVENTS + 200
            ),
            revision: 1,
            replace: false,
            text: "hmm".to_string()
        }
    );
    match &agent.events[2] {
        DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            id,
            kind,
            title,
            locations,
            body,
            started_at_ms,
        } => {
            assert_eq!(*id, call(0), "the run's first call");
            assert_eq!(*started_at_ms, Some(started));
            assert_eq!(*kind, farhelm_proto::direct_agent::ToolKind::Edit);
            assert_eq!(title, "Edit a.rs");
            assert_eq!(locations[0].line, Some(3));
            assert_eq!(
                body[0],
                ToolBody::Diff {
                    truncated: false,
                    path: "/work/a.rs".to_string(),
                    old_text: Some("a".to_string()),
                    new_text: "b".to_string(),
                }
            );
        }
        other => panic!("expected a tool call, got {other:?}"),
    }
    assert_eq!(
        agent.events[3],
        DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: Some(finished),
            id: call(0),
            outcome: ToolOutcome::Completed,
            body: None,
        }
    );
    assert!(
        matches!(&agent.events[4], DirectAgentOutput::PlanUpdated { entries } if entries.len() == 2)
    );
    assert_eq!(agent.driver.view().meta.commands[0].name, "review");
    let unhandled: Vec<_> = agent
        .notices()
        .into_iter()
        .filter(|(_, text)| text == UNKNOWN_UPDATE)
        .collect();
    assert_eq!(unhandled.len(), 1, "shown once");
    assert_eq!(unhandled[0].0, NoticeKind::Info);
    // Routine updates must leave the bounded diagnostic slots for
    // genuinely unknown kinds.
    assert_eq!(
        agent.driver.state.unhandled,
        vec!["brand_new_thing".to_string()],
        "only the unknown kind is remembered, once"
    );
}

const UNKNOWN_UPDATE: &str = "The agent sent an update that this version of Farhelm doesn't show.";

/// A second image is a second gap in the reply. Mark each omission
/// where it occurs, including thought blocks, without spending any
/// of the record for unknown updates.
#[test]
fn each_non_text_reply_or_thought_leaves_a_notice_in_place() {
    let mut agent = idle(plan());
    for (role, content, description) in [
        ("agent_message_chunk", "image", "an image"),
        ("agent_message_chunk", "image", "an image"),
        ("agent_thought_chunk", "audio", "audio"),
        ("agent_message_chunk", "resource", "a resource"),
        ("agent_thought_chunk", "resource_link", "a resource"),
        ("agent_message_chunk", "other", "content"),
    ] {
        let from = agent.events.len();
        agent.update(json!({"sessionUpdate":role, "content":{"type":content}}));
        assert_eq!(
            events_since(&agent, from),
            [DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: format!("The agent sent {description} that Farhelm can't show."),
            }]
        );
    }
    assert!(agent.driver.state.unhandled.is_empty());
}

/// A replay can mix text and attachments. Never invent a prompt for
/// an attachment, and don't repeat the notice when the agent sends it
/// again after the conversation opens.
#[test]
fn non_text_user_chunks_share_one_notice_across_load_and_live_updates() {
    let mut agent = Agent::new(continuing(false));
    agent.begin();
    agent.answer(
        "initialize",
        json!({"agentCapabilities":{"loadSession":true}}),
    );
    agent.expect_request("session/load");
    let chunk = update_in(
        "c-42",
        json!({"sessionUpdate":"user_message_chunk","content":{"type":"image"}}),
    );
    let from = agent.events.len();
    agent.line(chunk.clone());
    assert_eq!(
        events_since(&agent, from),
        [DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: "Part of an earlier message can't be shown here.".to_string(),
        }]
    );
    agent.answer("session/load", json!({}));
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    let from = agent.events.len();
    agent.line(chunk);
    assert!(events_since(&agent, from).is_empty());
}

/// Restoring a checkpoint that remembers old content omissions must
/// leave the compatibility notice available. Subsequent kinds still
/// need distinct diagnostics even though the user sees one notice.
#[farhelm_testtrace::test]
fn legacy_content_keys_leave_one_notice_for_unknown_updates() {
    let mut agent = idle(plan());
    let mut saved = agent.driver.save();
    saved["unhandled"] = json!(["agent_message_chunk content", "agent_thought_chunk content"]);
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("legacy content keys");
    assert_eq!(agent.driver.state.unhandled.len(), 2);
    let capture = farhelm_testtrace::current_capture().unwrap();
    let before = capture.snapshot().unwrap().events().len();
    let from = agent.events.len();
    agent.update(json!({"sessionUpdate":"brand_new_thing"}));
    assert_eq!(
        events_since(&agent, from),
        [DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: UNKNOWN_UPDATE.to_string(),
        }]
    );
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("after first notice");
    let from = agent.events.len();
    agent.update(json!({"sessionUpdate":"brand_new_thing"}));
    agent.update(json!({"sessionUpdate":"other-2"}));
    agent.line(json!({"jsonrpc":"2.0", "method":"session/foo","params":{"text":"private"}}));
    assert!(events_since(&agent, from).is_empty());
    let logs = capture.snapshot().unwrap();
    let events = &logs.events()[before..];
    assert_eq!(events.len(), 3);
    for (event, kind) in events
        .iter()
        .zip(["brand_new_thing", "other-2", "session/foo"])
    {
        assert_eq!(event.fields.len(), 2);
        assert_eq!(event.fields["kind"], kind);
        assert_eq!(event.fields["message"], "Unhandled ACP update");
    }
}

/// Unknown updates can fill an older checkpoint before the first loss of
/// tool state. Both missing explanations must still appear exactly once.
#[test]
fn a_full_diagnostic_list_leaves_room_for_distinct_notices() {
    let mut agent = idle(plan());
    for i in 0..MAX_UNHANDLED_KINDS {
        agent.update(json!({"sessionUpdate":format!("unknown_{i}")}));
    }
    let before = agent.notices().len();
    for _ in 0..2 {
        agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("full checkpoint");
        agent.update(json!({"sessionUpdate":"user_message_chunk","content":{"type":"image"}}));
        agent.update(json!({"sessionUpdate":"tool_call"}));
        agent.update(json!({"sessionUpdate":"tool_call_update"}));
        agent.update(json!({"sessionUpdate":"unknown_0"}));
        assert_eq!(agent.driver.state.unhandled.len(), MAX_UNHANDLED_KINDS);
    }
    let notes = agent.notices();
    assert_eq!(notes.len(), before + 2);
    assert!(notes[before].1.contains("earlier message"));
    assert!(notes[before + 1].1.contains("tool activity"));
}

/// Bad choices prevent a prompt from opening. The warning can still
/// identify the action from its running call when the request omits it.
#[test]
fn an_early_refusal_names_the_running_action() {
    let mut agent = idle(plan());
    agent.update(json!({"sessionUpdate":"tool_call","toolCallId":"t","title":"Edit README","status":"in_progress"}));
    let mut request = ask("bad", json!({"toolCallId":"t"}));
    request["params"]["options"] = json!([]);
    agent.line(request);
    assert!(answered_cancelled(&agent, "bad"));
    assert!(
        warnings(&agent)
            .last()
            .unwrap()
            .contains("for \"Edit README\"")
    );
}

/// A wire update can spell an old checkpoint key. It gets the ordinary
/// compatibility notice and cannot suppress either dedicated explanation.
#[test]
fn unknown_update_names_cannot_spend_private_notices() {
    let mut agent = idle(plan());
    let before = agent.notices().len();
    for name in [
        "agent_message_chunk content",
        "tool_call without a readable ID",
        "user_message_chunk content",
    ] {
        agent.update(json!({"sessionUpdate":name}));
    }
    let notes = agent.notices();
    assert_eq!(
        &notes[before..],
        &[(NoticeKind::Info, UNKNOWN_UPDATE.to_string())]
    );
    agent.update(json!({"sessionUpdate":"tool_call"}));
    agent.update(json!({"sessionUpdate":"user_message_chunk","content":{"type":"image"}}));
    let notes = agent.notices();
    assert!(notes[before + 1].1.contains("tool activity"));
    assert!(notes[before + 2].1.contains("earlier message"));
}

/// The protocol permits arbitrary strings here. Keep the known local
/// diagnostics distinct without copying free text into the log.
#[test]
fn unhandled_log_labels_only_admit_short_identifiers() {
    for (kind, label) in [
        ("tool_call without a readable ID", "tool_call_without_id"),
        (
            "tool_call_update without a readable ID",
            "tool_call_update_without_id",
        ),
        ("user_message_chunk content", "user_message_chunk_content"),
        ("notification session/foo", "session/foo"),
        ("notification ", "unknown"),
        ("notification user_message_chunk content", "unknown"),
        ("private words", "unknown"),
        ("/tmp/path", "unknown"),
        ("音", "unknown"),
        ("x\ny", "unknown"),
        (&"x".repeat(65), "unknown"),
    ] {
        assert_eq!(unhandled_log_label(kind), label, "{kind:?}");
    }
}

/// A window is a snapshot, so either count can decrease. A partial or
/// unrelated sample must never supply half of the next reading.
#[test]
fn context_replaces_the_pair_only_for_valid_changes_in_this_conversation() {
    let mut agent = idle(plan());
    let sent = agent.sent.len();
    for (used, size) in [(u64::MAX, u64::MAX), (24, 100), (24, 200), (0, 200)] {
        agent.events.clear();
        let sample = json!({"sessionUpdate":"usage_update","used":used,"size":size});
        agent.update(sample.clone());
        agent.update(sample);
        let meta = agent.driver.view().meta;
        assert_eq!(meta.context, ContextUsage::new(used, size));
        assert_eq!(agent.events, [DirectAgentOutput::SessionMetaUpdated(meta)]);
    }
    agent.events.clear();
    let view = agent.driver.view();
    for bad in [json!(-1), json!(0.5), json!("5"), json!(true), Value::Null] {
        agent.update(json!({"sessionUpdate":"usage_update","used":bad,"size":10}));
        agent.update(json!({"sessionUpdate":"usage_update","used":0,"size":bad}));
    }
    for mut update in [
        json!({"used":1}),
        json!({"size":10}),
        json!({"used":0,"size":0}),
        json!({"used":11,"size":10}),
        json!({"_meta":{"used":1,"size":10}}),
    ] {
        update["sessionUpdate"] = json!("usage_update");
        agent.update(update);
    }
    let sample = json!({"sessionUpdate":"usage_update","used":1,"size":10});
    for id in [json!("s2"), json!("s1 "), json!(1), Value::Null] {
        agent.line(json!({"jsonrpc":"2.0","method":"session/update",
            "params":{"sessionId":id,"update":sample}}));
    }
    agent.line(json!({"jsonrpc":"2.0","method":"session/update","params":{"update":sample}}));
    assert_eq!(agent.driver.view(), view);
    assert_eq!(agent.sent.len(), sent);
    assert!(agent.events.is_empty());
}

/// Restart replays history under the very same conversation ID. Only
/// the ready agent can tell us how much of it is in the window now.
#[test]
fn context_waits_for_live_usage_after_load_and_configuration() {
    let mut agent = Agent::new(LaunchPlan {
        model: Some("pro".into()),
        ..continuing(true)
    });
    agent.begin();
    agent.answer(
        "initialize",
        json!({"agentCapabilities":{"loadSession":true}}),
    );
    agent.expect_request("session/load");
    let report = update_in(
        "c-42",
        json!({"sessionUpdate":"usage_update","used":1,"size":10}),
    );
    agent.line(report.clone());
    agent.answer("session/load", json!({"configOptions":config()}));
    agent.expect_request("session/set_config_option");
    agent.line(report.clone());
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    assert!(agent.driver.view().meta.context.is_none());
    assert!(!agent.events.iter().any(|event|
        matches!(event, DirectAgentOutput::SessionMetaUpdated(meta) if meta.context.is_some())));
    agent.line(report);
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(1, 10));
}

/// The model the agent reports determines the reading's lifetime.
/// Changing effort or a label keeps it, as does refusing a switch.
/// Both a full report and a bare success can confirm a new model.
#[test]
fn context_follows_the_active_model_across_updates_and_replies() {
    let mut agent = idle(plan());
    let sample = json!({"sessionUpdate":"usage_update","used":1,"size":10});
    agent.update(sample.clone());
    let mut options = config_at("flash", "high");
    options[0]["name"] = json!("Renamed");
    agent.update(json!({"sessionUpdate":"config_option_update","configOptions":options}));
    switch(&mut agent, "model", "pro");
    agent.fail("session/set_config_option", "unavailable");
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(1, 10));
    switch(&mut agent, "model", "pro");
    agent.answer("session/set_config_option", json!({}));
    assert!(agent.driver.view().meta.context.is_none());
    agent.update(sample.clone());
    switch(&mut agent, "thinking", "low");
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":config_at("pro","low")}),
    );
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(1, 10));
    agent.update(json!({"sessionUpdate":"config_option_update","configOptions":config()}));
    assert!(agent.driver.view().meta.context.is_none());
    agent.update(sample.clone());
    switch(&mut agent, "model", "pro");
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":config_at("pro","low")}),
    );
    assert!(
        matches!(agent.events.last(), Some(DirectAgentOutput::SessionMetaUpdated(meta)) if meta.context.is_none())
    );

    // A switch can still take effect after the agent withdrew its
    // menu. A reading taken in between belongs to the earlier model.
    switch(&mut agent, "model", "flash");
    agent.update(json!({"sessionUpdate":"config_option_update","configOptions":[]}));
    agent.update(sample);
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(1, 10));
    agent.answer("session/set_config_option", json!({}));
    assert!(agent.driver.view().meta.context.is_none());
}

/// Losing output can hide a switch even while idle. Otherwise the last
/// window survives turns and failed clears until the new conversation opens.
#[test]
fn context_survives_turns_and_failed_clears_but_not_a_gap_or_switch() {
    let mut agent = idle(plan());
    let sample = json!({"sessionUpdate":"usage_update","used":1,"size":10});
    agent.update(sample.clone());
    agent.input(prompt("work")).unwrap();
    assert!(agent.input(DirectAgentInput::NewConversation).is_err());
    agent.answer("session/prompt", json!({"stopReason":"end_turn"}));
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.fail("session/new", "busy");
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(1, 10));
    agent.events.clear();
    agent.gap();
    assert!(agent.driver.view().meta.context.is_none());
    assert!(
        agent
            .events
            .contains(&DirectAgentOutput::SessionMetaUpdated(
                agent.driver.view().meta
            ))
    );
    agent.update(sample.clone());
    agent.input(DirectAgentInput::NewConversation).unwrap();
    assert_eq!(agent.driver.view().meta.context, ContextUsage::new(1, 10));
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":config()}),
    );
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    agent.update(sample);
    assert!(agent.driver.view().meta.context.is_none());
}

/// Optional display data in a checkpoint cannot cost the resumed
/// conversation its settings or change how prompts are delivered.
#[test]
fn invalid_saved_context_leaves_the_rest_of_metadata_alone() {
    let agent = idle(plan());
    let mut saved = agent.driver.save();
    for pair in [json!({"size":10}), json!({"used":11,"size":10})] {
        saved["meta"]["context"] = pair;
        let restored = AcpDriver::restore(&ADAPTER, saved.clone()).unwrap();
        assert_eq!(restored.view().meta, agent.driver.view().meta);
    }
}

/// The common metadata reader knows about other agents' commands and
/// estimates. Neither can be enabled by restoring a forged ACP view.
#[test]
fn saved_metadata_cannot_enable_compaction_on_acp() {
    let agent = idle(plan());
    let mut saved = agent.driver.save();
    saved["meta"]["compact_supported"] = json!(true);
    saved["meta"]["compact"] = json!({"request_id":"manual", "status":"running"});
    saved["meta"]["context"] = json!(farhelm_proto::direct_agent::ContextUsage::largest());
    let restored = AcpDriver::restore(&ADAPTER, saved).unwrap();
    assert_eq!(restored.view().meta, agent.driver.view().meta);
}

/// Why: a viewer takes a `UserPrompt` as the relay of a prompt it sent and
/// waits for that prompt's turn to start (R-6A50T), so one that no prompt
/// caused would hold its prompt queue and Escape on a turn that never
/// comes. The agent's echo of the user's words is history only while a
/// `session/load` replays the conversation; anywhere else it is agent
/// output the driver does not handle (R-GB1W8).
///
/// Specified: a `user_message_chunk` while a `session/load` is out becomes
/// a `UserPrompt` with its text; after the load finished, one becomes no
/// `UserPrompt` but a single compatibility notice,
/// shown once however many arrive; a chunk in a session opened fresh is
/// handled the same way.
#[test]
fn a_user_message_chunk_is_a_prompt_only_while_a_load_replays() {
    let user_chunk = |text: &str| {
        json!({ "sessionUpdate": "user_message_chunk",
                "content": { "type": "text", "text": text } })
    };
    let prompts = |agent: &Agent| -> Vec<String> {
        agent
            .events
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::UserPrompt { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    let unhandled = |agent: &Agent| -> Vec<(NoticeKind, String)> {
        agent
            .notices()
            .into_iter()
            .filter(|(_, text)| text == UNKNOWN_UPDATE)
            .collect()
    };

    let mut load = Agent::new(continuing(false));
    load.begin();
    load.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    load.expect_request("session/load");
    load.line(update_in("c-42", user_chunk("earlier")));
    assert_eq!(prompts(&load), ["earlier"], "a replayed prompt is history");
    load.answer("session/load", json!({}));
    assert_eq!(load.rehydrate, vec![Rehydrate::Begin, Rehydrate::Done]);
    assert_eq!(load.driver.view().phase, DriverPhase::Ready, "the premise");
    load.line(update_in("c-42", user_chunk("echo")));
    load.line(update_in("c-42", user_chunk("echo again")));
    assert_eq!(prompts(&load), ["earlier"], "no prompt after the load");
    assert_eq!(
        unhandled(&load),
        [(NoticeKind::Info, UNKNOWN_UPDATE.to_string())]
    );

    let mut fresh = Agent::new(plan());
    fresh.open(json!({}), json!({}));
    assert_eq!(fresh.driver.view().phase, DriverPhase::Ready, "the premise");
    fresh.update(user_chunk("echo"));
    assert!(prompts(&fresh).is_empty(), "{:?}", fresh.events);
    assert_eq!(
        unhandled(&fresh),
        [(NoticeKind::Info, UNKNOWN_UPDATE.to_string())]
    );
}

/// Why: a permission request is the agent waiting on the user; the answer
/// must reach the exact request (by the agent's own JSON-RPC id) with the
/// exact option the viewer showed, and nothing else may answer it.
///
/// Specified: a request becomes a pending permission with option ids
/// minted from the options' positions; answering sends the agent's
/// `optionId` under the request's id and resolves it; an unknown request
/// or option is refused with nothing sent; the session reads waiting while
/// a request is pending.
#[test]
fn permission_answers_reach_the_request_with_the_option_shown() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go".to_string(),
            attachments: vec!["/tmp/up/a b.png".to_string()],
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    let prompt = agent.sent.last().cloned().expect("prompt");
    assert_eq!(prompt["params"]["prompt"][1]["type"], "resource_link");
    assert_eq!(
        prompt["params"]["prompt"][1]["uri"],
        "file:///tmp/up/a%20b.png"
    );
    agent.line(
        json!({ "jsonrpc": "2.0", "id": "agent-7", "method": "session/request_permission",
        "params": { "sessionId": "s1",
            "toolCall": { "toolCallId": "t9", "title": "Run cargo test" },
            "options": [
                { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                { "optionId": "always", "name": "Always", "kind": "allow_always" },
                { "optionId": "deny", "name": "Deny", "kind": "reject_once" } ] } }),
    );
    let view = agent.driver.view();
    assert_eq!(view.pending_permissions.len(), 1);
    let request = &view.pending_permissions[0];
    assert_eq!(request.title, "Run cargo test");
    assert_eq!(
        request
            .options
            .iter()
            .map(|o| o.id.as_str())
            .collect::<Vec<_>>(),
        ["o0", "o1", "o2"]
    );
    let before = agent.sent.len();
    assert!(
        agent
            .input(DirectAgentInput::RespondPermission {
                request_id: "nope".to_string(),
                option_id: "o0".to_string(),
            })
            .is_err()
    );
    assert!(
        agent
            .input(DirectAgentInput::RespondPermission {
                request_id: request.request_id.clone(),
                option_id: "o9".to_string(),
            })
            .is_err()
    );
    assert_eq!(agent.sent.len(), before, "a refusal sends nothing");
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: "o1".to_string(),
        })
        .expect("answer");
    assert_eq!(
        agent.sent.last().expect("answer"),
        &json!({ "jsonrpc": "2.0", "id": "agent-7",
                 "result": { "outcome": { "outcome": "selected", "optionId": "always" } } })
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        agent
            .events
            .contains(&DirectAgentOutput::PermissionResolved {
                resolved_at_ms: Some(agent.now),
                request_id: request.request_id.clone(),
                outcome: PermissionOutcome::Selected {
                    option_id: "o1".to_string()
                },
            })
    );
}

/// Why: ACP requires a client that cancels a turn to answer the agent's
/// pending permission requests as cancelled; a turn whose output was lost
/// may never be answered, and must still be cancellable.
///
/// Specified: a stop of the turn sends session/cancel and answers every pending
/// request cancelled; the turn ends when the agent answers the prompt with
/// `cancelled`. After a gap, pending requests are answered cancelled and
/// resolved, and a cancel then ends the turn at once. Neither the turn
/// nor an outstanding tool gets a finish time that could hide a lost end.
#[test]
fn cancelling_answers_pending_requests_and_a_gap_makes_the_turn_cancellable_locally() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    let prompt_id = agent.expect_request("session/prompt");
    agent.line(
        json!({ "jsonrpc": "2.0", "id": 99, "method": "session/request_permission",
        "params": { "toolCall": { "toolCallId": "t1" },
                    "options": [ { "optionId": "a", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    agent.stop_turn().expect("cancel");
    let tail: Vec<_> = agent.sent[agent.sent.len() - 2..].to_vec();
    assert_eq!(tail[0]["method"], "session/cancel");
    assert_eq!(
        tail[1],
        json!({ "jsonrpc": "2.0", "id": 99, "result": { "outcome": { "outcome": "cancelled" } } })
    );
    assert!(
        agent.driver.view().turn.is_some(),
        "the agent ends the turn"
    );
    agent.line(
        json!({ "jsonrpc": "2.0", "id": prompt_id, "result": { "stopReason": "cancelled" } }),
    );
    assert!(agent.driver.view().turn.is_none());
    assert!(agent.events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::TurnFinished {
            stop_reason: StopReason::Cancelled,
            ..
        }
    )));

    // A gap mid-turn.
    agent
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "again".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    agent.update(json!({"sessionUpdate":"tool_call","toolCallId":"lost","status":"in_progress"}));
    agent.line(
        json!({ "jsonrpc": "2.0", "id": 100, "method": "session/request_permission",
        "params": { "options": [ { "optionId": "a", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    agent.gap();
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert_eq!(
        agent.sent.last().expect("answer"),
        &json!({ "jsonrpc": "2.0", "id": 100, "result": { "outcome": { "outcome": "cancelled" } } })
    );
    agent.stop_turn().expect("cancel");
    assert!(
        agent.driver.view().turn.is_none(),
        "an uncertain turn ends here"
    );
    assert!(agent.events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::ToolCallFinished {
            outcome: ToolOutcome::Cancelled,
            finished_at_ms: None,
            ..
        }
    )));
    assert!(agent.events.contains(&DirectAgentOutput::TurnFinished {
        turn: 2,
        stop_reason: StopReason::Cancelled,
        finished_at_ms: None
    }));
}

/// Why: R-X3YRS/R-P951M: a session that switched to a mode running without
/// asking must say so for the rest of the run, whoever switched it.
///
/// Specified: an agent-reported switch to a bypass mode latches; a later
/// switch back does not unlatch; a user's switch latches once the agent
/// accepts it.
#[test]
fn switching_to_an_unrestricted_mode_latches_yolo() {
    let mut agent = Agent::new(plan());
    agent.open(
        json!({}),
        json!({ "configOptions": [mode_option("default")] }),
    );
    assert!(!agent.driver.view().yolo_latched);
    agent.update(mode_update("yolo"));
    assert!(agent.driver.view().yolo_latched);
    agent.update(mode_update("default"));
    assert!(agent.driver.view().yolo_latched, "latched for the run");

    let mut user = Agent::new(plan());
    user.open(
        json!({}),
        json!({ "configOptions": [mode_option("default")] }),
    );
    user.input(DirectAgentInput::SetMode {
        mode_id: "yolo".to_string(),
    })
    .expect("set mode");
    assert!(
        !user.driver.view().yolo_latched,
        "not before the agent accepts"
    );
    user.answer("session/set_config_option", json!({}));
    assert!(user.driver.view().yolo_latched);
    assert!(
        user.input(DirectAgentInput::SetMode {
            mode_id: "nope".to_string()
        })
        .is_err()
    );
}

/// The agent's side of a permission request, for `agent.line`.
fn permission_request(id: u64) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "session/request_permission",
            "params": { "sessionId": "s1", "toolCall": { "toolCallId": "t1", "title": "Run it" },
                        "options": [ { "optionId": "yes", "name": "Yes", "kind": "allow_once" } ] } })
}

/// Why: R-QJB3P: a Guarded launch promises that the agent's approvals pass
/// a check. An agent that offers no asking mode, or refuses the switch to
/// one, would otherwise run the launch's initial prompt, or any prompt
/// after it, unguarded while the session reads as Guarded; and R-JE2Q9 /
/// R-Y27QW make the initial prompt the session's first turn, so no product
/// rule allows a run that withholds it and goes on. The run must end as a
/// failed start instead, with nothing the user sends reaching the agent.
///
/// Specified: when the agent offers no `auto` or `default` mode, or refuses
/// `session/set_config_option`, and its current mode is not one of those, the run
/// fails (also for a Restart of a Guarded session): one error notice, the
/// run's error, names the mode the agent runs in and says that a YOLO
/// launch runs it in that mode; nothing after the failed step is sent (no
/// model or effort setting, no `session/prompt`), no prompt shows and no
/// turn starts; YOLO is not latched; afterwards a prompt, a mode change, a
/// setting change and a permission answer are refused with nothing sent, a
/// cancel sends nothing, a prompt queued while starting is dropped with a
/// warning, and a permission request the agent makes before or after the
/// failure is answered cancelled and is never pending. When its current
/// mode already asks before acting, a refused switch fails nothing and the
/// prompt is sent.
#[test]
fn a_guarded_launch_that_cannot_be_guarded_fails_before_its_first_turn() {
    let guarded = LaunchPlan {
        guarded: true,
        model: Some("pro".to_string()),
        initial_prompt: Some("fix the build".to_string()),
        ..plan()
    };
    let failed_before_its_first_turn = |agent: &Agent, mode: &str| {
        let view = agent.driver.view();
        let DriverPhase::Failed(detail) = &view.phase else {
            panic!("the run failed: {:?}", view.phase);
        };
        assert_eq!(errors(agent), vec![detail.clone()]);
        assert!(detail.contains(mode), "{detail}");
        assert!(
            detail.contains("a YOLO launch runs it in that mode"),
            "{detail}"
        );
        assert!(!view.yolo_latched, "no latch: the agent never works");
        assert!(view.turn.is_none(), "no turn was started");
        assert!(prompts_sent(agent).is_empty());
        assert!(
            agent
                .sent
                .iter()
                .filter(|m| m["method"] == "session/set_config_option")
                .all(|m| m["params"]["configId"] == "mode")
        );
        assert!(!agent.events.iter().any(|event| matches!(
            event,
            DirectAgentOutput::UserPrompt { .. } | DirectAgentOutput::TurnStarted { .. }
        )));
    };

    let mut no_mode = Agent::new(guarded.clone());
    no_mode.open(
        json!({}),
        json!({ "configOptions": with_mode(config(), unrestricted_only()) }),
    );
    assert_eq!(no_mode.methods(), vec!["initialize", "session/new"]);
    failed_before_its_first_turn(&no_mode, "mode yolo");
    // Nothing the user sends afterwards reaches the agent.
    let sent = no_mode.sent.len();
    for input in [
        DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go ahead".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
        DirectAgentInput::SetMode {
            mode_id: "yolo".to_string(),
        },
        DirectAgentInput::SetConfigOption {
            option_id: "model".to_string(),
            value: "pro".to_string(),
        },
        DirectAgentInput::RespondPermission {
            request_id: "p0".to_string(),
            option_id: "o0".to_string(),
        },
    ] {
        assert!(no_mode.input(input.clone()).is_err(), "{input:?}");
    }
    no_mode.input(stop(1)).expect("nothing to cancel");
    assert_eq!(no_mode.sent.len(), sent, "nothing reached the agent");
    // The agent asking anyway is told no at once.
    no_mode.line(permission_request(70));
    assert_eq!(
        no_mode.sent.last().expect("answer"),
        &json!({ "jsonrpc": "2.0", "id": 70, "result": { "outcome": { "outcome": "cancelled" } } })
    );
    assert!(no_mode.driver.view().pending_permissions.is_empty());

    let mut silent = Agent::new(guarded.clone());
    silent.open(json!({}), json!({}));
    failed_before_its_first_turn(&silent, "a mode Farhelm could not identify");

    // The switch refused, with a prompt queued and a permission request
    // held while the launch was still starting.
    let mut refused = Agent::new(guarded.clone());
    refused.begin();
    refused.answer("initialize", json!({ "agentCapabilities": {} }));
    refused.answer(
        "session/new",
        json!({"sessionId":"s1","configOptions":with_mode(config(), mode_option("yolo"))}),
    );
    let set_mode = refused.expect_request("session/set_config_option");
    refused
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "and then this".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("queued while starting");
    refused.line(permission_request(71));
    assert_eq!(refused.driver.view().pending_permissions.len(), 1);
    refused.line(json!({ "jsonrpc": "2.0", "id": set_mode,
                         "error": { "code": -32000, "message": "not now" } }));
    failed_before_its_first_turn(&refused, "mode yolo");
    assert!(errors(&refused)[0].contains("refused to switch"));
    assert_eq!(
        refused.sent.last().expect("answer"),
        &json!({ "jsonrpc": "2.0", "id": 71, "result": { "outcome": { "outcome": "cancelled" } } })
    );
    assert!(refused.driver.view().pending_permissions.is_empty());
    assert!(refused.driver.queued_prompts().is_empty());
    assert!(
        refused
            .notices()
            .iter()
            .any(|(kind, text)| *kind == NoticeKind::Warning
                && text.contains("queued prompt was not delivered")
                && text.ends_with("the agent's session failed to start."))
    );

    // A Restart of a Guarded session is held to the same.
    let mut restart = Agent::new(LaunchPlan {
        conversation: Some("c-42".to_string()),
        restart: true,
        initial_prompt: None,
        ..guarded.clone()
    });
    restart.begin();
    restart.answer(
        "initialize",
        json!({ "agentCapabilities": { "sessionCapabilities": { "resume": {} } } }),
    );
    restart.answer(
        "session/resume",
        json!({ "configOptions": [unrestricted_only()] }),
    );
    failed_before_its_first_turn(&restart, "mode yolo");

    let mut already = Agent::new(guarded);
    already.begin();
    already.answer("initialize", json!({ "agentCapabilities": {} }));
    already.answer(
        "session/new",
        json!({"sessionId":"s1","configOptions":[mode_option("default")]}),
    );

    already.fail("session/set_config_option", "not now");
    assert!(errors(&already).is_empty(), "its mode already asks first");
    assert!(!already.driver.view().yolo_latched);
    already.expect_request("session/prompt");
}

/// A provider may send both generations of updates. A stale legacy
/// notification must neither override the live choice nor add a notice.
#[test]
fn deprecated_mode_reports_are_silent() {
    let mut agent = idle(plan());
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("default")
    );
    agent.events.clear();
    agent.update(json!({"sessionUpdate":"current_mode_update","currentModeId":"yolo"}));
    assert!(agent.events.is_empty());
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("default")
    );
    assert!(!agent.driver.view().yolo_latched);
}

/// Both input forms name the same switch. A bare success or an absent
/// current value must not hide a possible unrestricted switch, even
/// when only the original menu's label identifies it as unrestricted
/// and the reply no longer offers the choice.
#[test]
fn both_mode_inputs_latch_on_unrestricted_switches() {
    let mut mode = mode_option("default");
    mode["options"][2]["value"] = json!("unattended");
    mode["category"] = json!("model");
    let mut unstated = mode.clone();
    unstated.as_object_mut().unwrap().remove("currentValue");
    for by_config in [false, true] {
        for outcome in [
            "reported",
            "bare",
            "unstated",
            "withdrawn",
            "gap",
            "refused",
        ] {
            let mut agent = idle_in(plan(), mode.clone());
            if by_config {
                switch(&mut agent, "mode", "unattended");
            } else {
                agent
                    .input(DirectAgentInput::SetMode {
                        mode_id: "unattended".into(),
                    })
                    .unwrap();
            }
            agent.expect_request("session/set_config_option");
            assert_eq!(
                agent.sent.last().unwrap()["params"],
                json!({"sessionId":"s1","configId":"mode","value":"unattended"})
            );
            assert!(!agent.driver.view().yolo_latched);
            agent.events.clear();
            match outcome {
                "reported" => {
                    let mut reported = mode.clone();
                    reported["currentValue"] = json!("unattended");
                    agent.answer(
                        "session/set_config_option",
                        json!({"configOptions":[reported]}),
                    );
                }
                "bare" => agent.answer("session/set_config_option", json!({})),
                "unstated" | "withdrawn" => {
                    let mut reply = unstated.clone();
                    if outcome == "withdrawn" {
                        reply["options"] = json!([{ "value": "default", "name": "Default" }]);
                    }
                    agent.answer(
                        "session/set_config_option",
                        json!({ "configOptions": [reply] }),
                    );
                    assert!(
                        warnings(&agent)
                            .iter()
                            .any(|warning| warning.contains(
                                "The agent accepted the request for mode Bypass permissions but didn't confirm which mode is active."
                            ))
                    );
                }
                "gap" => agent.gap(),
                "refused" => agent.fail("session/set_config_option", "no"),
                _ => unreachable!(),
            }
            let view = agent.driver.view();
            if outcome == "withdrawn" {
                assert_eq!(view.meta.modes.len(), 1);
                assert_eq!(view.meta.modes[0].id, "default");
            }
            assert_eq!(
                view.yolo_latched,
                outcome != "refused",
                "{outcome}, config {by_config}"
            );
            assert_eq!(
                view.meta.current_mode.as_deref(),
                Some(if outcome == "refused" {
                    "default"
                } else {
                    "unattended"
                })
            );
            assert_eq!(agent.driver.settled_config_overrides(), None);
        }
    }
}

/// Lose the choice's original label after dispatch, before any reply.
/// The refresh or a subsequent adoption must not count as a switch or
/// restore a withdrawn choice to the menu.
fn pending_after_refresh(name: &str, by_config: bool, adopt: bool) -> Agent {
    let mut mode = mode_option("default");
    mode["options"][2] = json!({ "value": "unattended", "name": name });
    let mut agent = idle_in(plan(), mode);
    if by_config {
        switch(&mut agent, "mode", "unattended");
    } else {
        agent
            .input(DirectAgentInput::SetMode {
                mode_id: "unattended".into(),
            })
            .unwrap();
    }
    agent.expect_request("session/set_config_option");
    assert_eq!(agent.sent.last().unwrap()["params"]["value"], "unattended");
    assert!(!agent.driver.view().yolo_latched);
    agent.update(json!({
        "sessionUpdate": "config_option_update",
        "configOptions": [{ "id": "mode", "currentValue": "default",
            "options": [{ "value": "default", "name": "Default" }] }]
    }));
    if adopt {
        agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).unwrap();
        agent.driver.after_supervisor_restart();
    }
    let before = agent.driver.view();
    assert_eq!(before.meta.current_mode.as_deref(), Some("default"));
    assert_eq!(before.meta.modes.len(), 1);
    assert_eq!(before.meta.modes[0].id, "default");
    assert!(!before.yolo_latched);
    agent
}

/// A menu refresh can withdraw a choice before the switch settles.
/// Only the original label identifies this choice as unrestricted.
/// Even after adoption, a gap or an inconclusive success counts the
/// switch as made. A refusal, a different reported current value or
/// removal of the mode option in the reply rules out that inference.
#[test]
fn a_pending_bypass_switch_survives_a_menu_refresh() {
    let remaining = json!([{ "value": "default", "name": "Default" }]);
    for by_config in [false, true] {
        for adopt in [false, true] {
            for outcome in ["bare", "unstated", "gap", "refused", "removed", "different"] {
                let mut agent = pending_after_refresh("Bypass permissions", by_config, adopt);
                match outcome {
                    "bare" => agent.answer("session/set_config_option", json!({})),
                    "unstated" => agent.answer(
                        "session/set_config_option",
                        json!({ "configOptions": [{ "id": "mode", "options": remaining }] }),
                    ),
                    "gap" => agent.gap(),
                    "refused" => agent.fail("session/set_config_option", "no"),
                    "removed" => {
                        agent.answer("session/set_config_option", json!({ "configOptions": [] }))
                    }
                    "different" => agent.answer(
                        "session/set_config_option",
                        json!({ "configOptions": [mode_option("plan")] }),
                    ),
                    _ => unreachable!(),
                }
                let view = agent.driver.view();
                let expected = match outcome {
                    "refused" => Some("default"),
                    "removed" => None,
                    "different" => Some("plan"),
                    _ => Some("unattended"),
                };
                let what = format!("{outcome}, adopted {adopt}, config {by_config}");
                assert_eq!(view.meta.current_mode.as_deref(), expected, "{what}");
                assert_eq!(view.yolo_latched, expected == Some("unattended"), "{what}");
                assert!(
                    view.meta.modes.iter().all(|mode| mode.id != "unattended"),
                    "{what}"
                );
                assert_eq!(agent.driver.settled_config_overrides(), None);
            }
        }
    }
}

/// Withdrawal itself provides no evidence of bypass. Repeat the same
/// choice ID and menu change with a neutral label so that treating
/// every missing choice as unrestricted would fail this test.
#[test]
fn losing_an_ordinary_mode_does_not_latch_on_adoption_or_settlement() {
    for gap in [false, true] {
        let mut agent = pending_after_refresh("Ordinary", true, true);
        if gap {
            agent.gap();
        } else {
            agent.answer("session/set_config_option", json!({}));
        }
        let view = agent.driver.view();
        assert_eq!(view.meta.current_mode.as_deref(), Some("default"));
        assert!(!view.yolo_latched);
    }
}

/// Why: a bare success does not prove an asking mode, and a delayed answer
/// for a superseded request must not invent an unrestricted switch. The
/// mode shown then stays the old one, so without a warning the user cannot
/// tell whether the switch worked (R-A6JEC).
///
/// Specified: of two switches answered without settings, the superseded one
/// (to `yolo`) changes and says nothing, and the last one (to `auto`) keeps
/// the mode shown and warns that the agent didn't confirm the mode. So do a
/// switch back to the very mode shown, which the agent may have left, and
/// one to `yolo`, which alone is taken as made.
#[test]
fn bare_user_mode_replies_do_not_guess_other_switches() {
    let mut agent = idle(plan());
    let first = switch(&mut agent, "mode", "yolo");
    let last = switch(&mut agent, "mode", "auto");
    let answer = |agent: &mut Agent, id: Value| {
        let from = agent.events.len();
        agent.line(json!({"jsonrpc":"2.0","id":id,"result":{}}));
        let view = agent.driver.view();
        let warned: Vec<_> = events_since(agent, from)
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::Notice { kind, text } => Some((*kind, text.clone())),
                _ => None,
            })
            .collect();
        (view.meta.current_mode, view.yolo_latched, warned)
    };
    let warning = |mode: &str| {
        vec![(
            NoticeKind::Warning,
            format!(
                "The agent accepted the request for mode {mode} but didn't confirm which mode is \
                 active."
            ),
        )]
    };
    let shown = Some("default".to_string());
    assert_eq!(answer(&mut agent, first), (shown.clone(), false, vec![]));
    assert_eq!(
        answer(&mut agent, last),
        (shown.clone(), false, warning("Auto"))
    );
    let id = switch(&mut agent, "mode", "default");
    assert_eq!(answer(&mut agent, id), (shown, false, warning("Default")));
    let id = switch(&mut agent, "mode", "yolo");
    assert_eq!(
        answer(&mut agent, id),
        (
            Some("yolo".to_string()),
            true,
            warning("Bypass permissions")
        )
    );
}

/// Guarded's preference for auto is independent of the user's saved
/// model. A refusal or an explicit report of default must leave the
/// saved pair alone, including the absent effort. Check the fallback
/// flag while the model is pending, before finishing setup consumes it.
#[test]
fn guarded_mode_changes_leave_saved_choices_alone() {
    for refused in [false, true] {
        let mut agent = Agent::new(LaunchPlan {
            guarded: true,
            exact_config_overrides: true,
            model: Some("pro".into()),
            ..continuing(true)
        });
        let mut mode = mode_option("default");
        mode["category"] = json!("model");
        let options = with_mode(config(), mode);
        agent.open(
            json!({"sessionCapabilities":{"resume":{}}}),
            json!({"sessionId":"c-42","configOptions":options}),
        );
        assert_eq!(agent.methods()[1], "session/resume");
        for session in ["c-42", "s2"] {
            if session == "s2" {
                // The first setup left Default in effect. Clearing tries
                // Auto again, so the viewer must see that change first.
                let offer = agent.driver.permission_offer(&agent.plan).unwrap();
                assert_eq!(offer.restore_on_clear.unwrap().id, "auto");
                assert!(agent.input(DirectAgentInput::NewConversation).is_err());
                live_change(
                    &mut agent,
                    farhelm_proto::direct_agent::permissions::PermissionTarget::RestoreOnClear,
                )
                .unwrap();
                agent.answer(
                    "session/new",
                    json!({"sessionId":session,"configOptions":options}),
                );
            }
            assert_eq!(agent.driver.saved_pair(), pair(Some("pro"), None));
            assert_eq!(
                agent.sent.last().unwrap()["params"],
                json!({"sessionId":session,"configId":"mode","value":"auto"})
            );
            if refused {
                agent.fail("session/set_config_option", "no");
            } else {
                agent.answer(
                    "session/set_config_option",
                    json!({"configOptions":options}),
                );
            }
            assert!(!agent.driver.state.config_fallback);
            assert_eq!(
                agent.sent.last().unwrap()["params"],
                json!({"sessionId":session,"configId":"model","value":"pro"})
            );
            agent.answer("session/set_config_option", json!({}));
            if session == "s2" {
                // A clear carries the effort the old conversation ran at,
                // sent since the model's answer says nothing of it. Carrying
                // it is no choice of the user's, so none is saved.
                assert_eq!(
                    agent.sent.last().unwrap()["params"],
                    json!({"sessionId":session,"configId":"thinking","value":"low"})
                );
                agent.answer("session/set_config_option", json!({}));
            }
            assert_eq!(agent.driver.state.phase, Phase::Ready);
            assert_eq!(
                agent.driver.settled_config_overrides(),
                pair(Some("pro"), None)
            );
        }
    }
}

/// The menu cap applies independently to modes and ordinary settings.
/// A grouped mode option past the cap still governs launch and clear,
/// even when the agent gives it the effort category and repeats choices.
#[test]
fn guarded_reads_the_mode_beyond_the_config_menu_bound() {
    let mut options: Vec<_> = (0..=MAX_KEPT_LIST)
        .map(|i| json!({"id":format!("other-{i}"),"currentValue":"x","options":[{"value":"x"}]}))
        .collect();
    let label = "z".repeat(16_384);
    let mut choices = vec![
        json!({"value":"bad\nmode"}),
        json!({"value":"auto","name":"Auto","description":label}),
        json!({"value":"auto","name":"Duplicate"}),
        json!({"value":"plan","name":label}),
    ];
    choices.extend((0..MAX_KEPT_LIST).map(|i| json!({"value":format!("mode-{i}")})));
    options.push(
        json!({"id":"mode","type":"select","category":"thought_level","currentValue":"plan",
        "options":[{"group":"permissions","name":"Permissions","options":choices}]}),
    );
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent.begin();
    agent.answer("initialize", json!({}));
    for session in ["s1", "s2"] {
        if session == "s2" {
            agent.input(DirectAgentInput::NewConversation).unwrap();
        }
        agent.answer(
            "session/new",
            json!({"sessionId":session,"configOptions":options}),
        );
        let meta = agent.driver.view().meta;
        assert_eq!(meta.config_options.len(), MAX_KEPT_LIST);
        assert_eq!(meta.current_mode.as_deref(), Some("plan"));
        assert_eq!(meta.modes.len(), MAX_KEPT_LIST);
        assert_eq!(meta.modes[0].id, "auto");
        assert_eq!(meta.modes[0].name, "Auto");
        assert_eq!(meta.modes[0].description, Some(clamp_label(&label)));
        assert_eq!(meta.modes[1].id, "plan");
        assert_eq!(meta.modes[1].name, clamp_label(&label));
        assert_eq!(agent.sent.last().unwrap()["params"]["sessionId"], session);
        assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "mode");
        assert_eq!(agent.sent.last().unwrap()["params"]["value"], "auto");
        agent.answer(
            "session/set_config_option",
            json!({"configOptions":[mode_option("auto")]}),
        );
        assert_eq!(agent.driver.state.phase, Phase::Ready);
        assert_eq!(
            agent.driver.view().meta.current_mode.as_deref(),
            Some("auto")
        );
    }
}

/// Even a plausible legacy report cannot stand in for the mode option.
/// Nor can a category, an unlisted current ID or a case variant prove
/// that an asking mode is available.
#[test]
fn guarded_requires_a_listed_asking_mode_on_open() {
    let legacy = json!({"currentModeId":"auto","availableModes":[{"id":"auto","name":"Auto"}]});
    for options in [
        Value::Null,
        json!([{"id":"other","category":"mode","currentValue":"auto","options":[{"value":"auto"}]}]),
        json!([{"id":"mode","currentValue":"auto","options":[{"value":"plan"}]}]),
        json!([{"id":"mode","currentValue":"Auto","options":[{"value":"Auto"}]}]),
        json!([{"id":"mode","currentValue":"Default","options":[{"value":"Default"}]}]),
        json!([{"id":"mode","currentValue":"auto","options":[
            {"value":"auto","name":"Auto"},{"value":"auto","name":"Bypass checks"}]}]),
    ] {
        let mut agent = Agent::new(LaunchPlan {
            guarded: true,
            initial_prompt: Some("first".into()),
            ..plan()
        });
        agent.open(json!({}), json!({"configOptions":options,"modes":legacy}));
        assert!(
            matches!(agent.driver.view().phase, DriverPhase::Failed(_)),
            "{options}"
        );
        assert_eq!(agent.methods(), ["initialize", "session/new"]);
    }
}

/// The first choice happens to be an asking mode. Using it as the
/// current value would let a refused switch start an unguarded run.
fn invalid_current_modes() -> Vec<Value> {
    let mut missing = mode_option("default");
    missing.as_object_mut().unwrap().remove("currentValue");
    let mut cases = vec![missing];
    for value in [
        Value::Null,
        json!(false),
        json!(""),
        json!("bad\nmode"),
        json!("x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1)),
    ] {
        let mut option = mode_option("default");
        option["currentValue"] = value;
        cases.push(option);
    }
    cases
}

/// A refused switch may leave an already guarded conversation usable.
/// No such exception applies to an unknown opening mode.
#[test]
fn an_invalid_opening_mode_cannot_excuse_a_refused_switch() {
    for mode in invalid_current_modes() {
        let mut agent = Agent::new(LaunchPlan {
            guarded: true,
            ..plan()
        });
        agent.open(json!({}), json!({"configOptions":[mode]}));
        assert!(agent.driver.view().meta.current_mode.is_none(), "{mode}");
        assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "mode");
        agent.fail("session/set_config_option", "no");
        assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
    }
}

/// A switch error leaves the opening report in force. Unlike default,
/// the documented plan mode is insufficient to release a guarded prompt.
#[test]
fn refusing_to_leave_plan_fails_guarded() {
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        initial_prompt: Some("held".into()),
        ..plan()
    });
    agent.open(json!({}), json!({"configOptions":[mode_option("plan")]}));
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("plan")
    );
    assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "mode");
    agent.fail("session/set_config_option", "no");
    assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
    assert!(prompts_sent(&agent).is_empty());
}

/// A successful RPC may have moved the agent out of default. Only a
/// listed asking mode in the answer allows either conversation's first
/// prompt through, even if an earlier update had already reported auto.
#[test]
fn guarded_requires_an_explicit_asking_mode_in_the_switch_reply() {
    let mut replies = vec![
        json!({}),
        json!({"configOptions":config()}),
        json!({"configOptions":[mode_option("plan")]}),
        json!({"configOptions":[mode_option("accept-edits")]}),
        json!({"configOptions":[{"id":"mode","currentValue":"auto","options":[{"value":"default"}]}]}),
        json!({ "configOptions": [{
            "id": "mode", "currentValue": "auto",
            "options": [{ "value": "auto", "name": "Skip checks" }]
        }] }),
    ];
    replies.extend(
        invalid_current_modes()
            .into_iter()
            .map(|mode| json!({"configOptions":[mode]})),
    );
    for reply in replies {
        for clear in [false, true] {
            let guarded = LaunchPlan {
                guarded: true,
                ..plan()
            };
            let mut agent = if clear {
                let mut agent = idle(guarded);
                agent.input(DirectAgentInput::NewConversation).unwrap();
                agent.answer(
                    "session/new",
                    json!({"sessionId":"s2","configOptions":[mode_option("default")]}),
                );
                agent
            } else {
                let mut agent = Agent::new(guarded);
                agent.open(json!({}), json!({"configOptions":[mode_option("default")]}));
                agent
            };
            assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "mode");
            assert_eq!(
                agent.driver.view().meta.current_mode.as_deref(),
                Some("default")
            );
            agent.input(prompt("held")).unwrap();
            assert_eq!(agent.driver.queued_prompts().len(), 1);
            if clear {
                agent.line(update_in("s2", mode_update("auto")));
                assert_eq!(agent.driver.state.phase, Phase::Clearing);
            }
            let sent = agent.sent.len();
            agent.answer("session/set_config_option", reply.clone());
            assert!(
                matches!(agent.driver.view().phase, DriverPhase::Failed(_)),
                "clear {clear}, {reply}"
            );
            assert_eq!(sent, agent.sent.len());
            assert!(prompts_sent(&agent).is_empty());
        }
    }
}

/// A complete menu may withdraw Guarded as a side effect of changing
/// models. Catch it on either path, including the model reply itself
/// when there is no longer an outstanding setting request.
#[test]
fn the_mode_must_survive_the_model_change() {
    for options in [config(), with_mode(config(), mode_option("plan"))] {
        for answer in [false, true] {
            let mut agent = guarded_start_waiting_for_model();
            if answer {
                agent.answer(
                    "session/set_config_option",
                    json!({"configOptions":options}),
                );
            } else {
                agent.update(
                    json!({"sessionUpdate":"config_option_update","configOptions":options}),
                );
            }
            assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
            assert!(prompts_sent(&agent).is_empty());
        }
    }
}

/// A load can replay switches into both asking and unrestricted modes.
/// They neither latch YOLO nor guard this run. If the opening omits the
/// current mode, work waits for a fresh switch or fails when the agent
/// offers no way to switch.
#[test]
fn a_replayed_mode_cannot_guard_a_restart() {
    let mut unstated = mode_option("auto");
    unstated.as_object_mut().unwrap().remove("currentValue");
    for (result, offers_auto) in [
        (json!({}), false),
        (
            json!({"configOptions":[{"id":"mode","options":[{"value":"yolo","name":"YOLO"}]}]}),
            false,
        ),
        (json!({"configOptions":[unstated]}), true),
    ] {
        let mut agent = Agent::new(LaunchPlan {
            guarded: true,
            ..continuing(true)
        });
        agent.begin();
        agent.answer(
            "initialize",
            json!({ "agentCapabilities": { "loadSession": true } }),
        );
        agent.expect_request("session/load");
        agent.input(prompt("held")).expect("queued");
        for mode in ["auto", "yolo", "auto"] {
            agent.line(update_in("c-42", mode_update(mode)));
            assert_eq!(agent.driver.view().phase, DriverPhase::Starting);
            assert!(!agent.driver.view().yolo_latched);
        }

        agent.answer("session/load", result);
        assert!(agent.driver.view().meta.current_mode.is_none());
        assert!(prompts_sent(&agent).is_empty());
        if offers_auto {
            confirm_auto(&mut agent);
            assert_eq!(prompts_sent(&agent), ["held"]);
            assert!(!agent.driver.view().yolo_latched);
        } else {
            assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
        }
    }
}

/// An agent may start out unguarded and repeat that report before it
/// answers the switch request. Once it has reported an asking mode,
/// going back to YOLO is a loss even with that answer still pending.
#[test]
fn a_pending_switch_does_not_excuse_losing_an_asking_mode() {
    for lost in [false, true] {
        let mut agent = Agent::new(LaunchPlan {
            guarded: true,
            initial_prompt: Some("first".to_string()),
            ..plan()
        });
        agent.open(json!({}), json!({ "configOptions": [mode_option("yolo")] }));
        agent.expect_request("session/set_config_option");
        if lost {
            agent.update(mode_update("auto"));
            assert_eq!(
                agent.driver.view().meta.current_mode.as_deref(),
                Some("auto")
            );
        }
        agent.update(mode_update("yolo"));
        assert!(prompts_sent(&agent).is_empty());
        if lost {
            assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
        }
        confirm_auto(&mut agent);
        if lost {
            assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
            assert!(prompts_sent(&agent).is_empty());
        } else {
            assert_eq!(prompts_sent(&agent), ["first"]);
        }
        assert!(!agent.driver.view().yolo_latched);
    }
}

/// A real switch between unrestricted modes during startup belongs to
/// the run only if setup succeeds. A reconnect must remember the switch
/// without showing YOLO for an agent that never takes work.
#[test]
fn a_switch_during_startup_latches_only_if_the_run_starts() {
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        initial_prompt: Some("first".to_string()),
        ..plan()
    });
    let mut options = mode_option("yolo");
    options["options"]
        .as_array_mut()
        .unwrap()
        .push(json!({"value":"bypass","name":"Bypass"}));
    agent.open(json!({}), json!({"configOptions":[options]}));

    agent.expect_request("session/set_config_option");
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("yolo")
    );
    options["currentValue"] = json!("bypass");
    agent.update(json!({"sessionUpdate":"config_option_update","configOptions":[options]}));
    let view = agent.driver.view();
    assert_eq!(view.phase, DriverPhase::Starting);
    assert_eq!(view.meta.current_mode.as_deref(), Some("bypass"));
    assert!(!view.yolo_latched);
    let saved = agent.driver.save();
    for failure in ["refusal", "end", "gap"] {
        agent.driver = AcpDriver::restore(&ADAPTER, saved.clone()).expect("restores");
        match failure {
            "refusal" => agent.fail("session/set_config_option", "no"),
            "end" => agent.end(),
            "gap" => agent.gap(),
            _ => unreachable!(),
        }
        assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
        assert!(!agent.driver.view().yolo_latched);
        assert!(prompts_sent(&agent).is_empty());
    }
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    assert!(!agent.driver.view().yolo_latched);
    confirm_auto(&mut agent);
    assert_eq!(prompts_sent(&agent), ["first"]);
    assert!(agent.driver.view().yolo_latched);
}

/// A Guarded startup between the mode and model answers. This is the
/// window where a mode report can invalidate an earlier confirmation
/// before the launch prompt goes out.
fn guarded_start_waiting_for_model() -> Agent {
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        model: Some("pro".to_string()),
        initial_prompt: Some("first".to_string()),
        ..plan()
    });
    agent.open(
        json!({}),
        json!({ "configOptions": with_mode(config(), mode_option("default")) }),
    );
    confirm_auto(&mut agent);
    agent.expect_request("session/set_config_option");
    assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "model");
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("auto")
    );
    agent
}

/// A switch out of Guarded during model setup fails the run immediately.
/// Otherwise a switch back or a late model answer could release both the
/// launch prompt and the one queued behind it. Neither that failed setup
/// nor a report from the idle process afterwards is a working run in YOLO.
#[test]
fn a_guarded_start_losing_its_asking_mode_never_releases_work() {
    for mode in [
        "yolo",
        "unlisted",
        &"x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1),
    ] {
        let mut agent = guarded_start_waiting_for_model();
        agent.input(prompt("second")).expect("held");
        assert_eq!(agent.driver.queued_prompts().len(), 1);
        let sent = agent.sent.len();
        agent.update(mode_update(mode));
        let DriverPhase::Failed(detail) = agent.driver.view().phase else {
            panic!("losing Guarded must stop setup");
        };
        assert!(detail.contains("Guarded"), "{detail}");
        assert!(agent.driver.queued_prompts().is_empty());
        for late in ["auto", "yolo"] {
            agent.update(mode_update(late));
        }
        agent.answer("session/set_config_option", json!({}));
        assert_eq!(agent.driver.view().phase, DriverPhase::Failed(detail));
        assert!(!agent.driver.view().yolo_latched);
        assert_eq!(agent.sent.len(), sent);
        assert!(prompts_sent(&agent).is_empty());
    }
}

/// An older checkpoint may have lost the mode along with unreadable
/// session metadata. No new mode update need arrive before the model's
/// answer, which would otherwise release the launch prompt.
#[test]
fn a_restored_guarded_start_still_needs_an_asking_mode() {
    let mut agent = guarded_start_waiting_for_model();
    let mut saved = agent.driver.save();
    saved["meta"] = Value::Null;
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores with empty metadata");
    assert!(agent.driver.view().meta.current_mode.is_none());
    agent.answer("session/set_config_option", json!({}));
    let DriverPhase::Failed(detail) = agent.driver.view().phase else {
        panic!("the restored start must fail without evidence of Guarded");
    };
    assert!(detail.contains("Guarded"), "{detail}");
    assert!(prompts_sent(&agent).is_empty());
}

/// Why: R-P951M: observed YOLO latches for the run, and only a supervisor
/// restart clears it, until a new definite sample arrives. A direct agent's
/// latch lives in its driver state, which the checkpoint carries whole and
/// every adoption restores; so a plain restore (a lost connection, a
/// refused Restart's reopened runtime) must keep it, or a session that
/// switched to an unrestricted mode and back would lose the marker within
/// one supervisor. A supervisor restart reads the mode the checkpoint
/// records as current as its sample, and may only clear: the live run never
/// latches on the mode an agent opened in, so neither may a restart. Without
/// a recorded mode the agent lists there is no definite sample, and R-P951M
/// says the restart clears the latch; an earlier version kept it, which the
/// product rule does not allow.
///
/// Specified: a plain restore keeps the saved latch, set or not, whatever
/// the recorded mode; after a supervisor restart a saved latch whose
/// recorded current mode asks is cleared (and reported as a change), one
/// whose recorded mode is unrestricted stays, an unset latch stays unset
/// even when the recorded mode is unrestricted, and a saved latch with no
/// recorded current mode, or one the agent does not list, is cleared (and
/// reported as a change); a later switch to an unrestricted mode latches
/// the restarted driver as usual.
#[test]
fn a_supervisor_restart_can_only_clear_the_yolo_latch() {
    let restored = |saved: Value| {
        let mut agent = Agent::new(plan());
        agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
        agent
    };
    let restarted = |saved: Value| {
        let mut agent = restored(saved);
        let changed = agent.driver.after_supervisor_restart();
        (agent, changed)
    };

    let mut back = Agent::new(plan());
    back.open(
        json!({}),
        json!({ "configOptions": [mode_option("default")] }),
    );
    back.update(mode_update("yolo"));
    back.update(mode_update("default"));
    assert!(back.driver.view().yolo_latched, "latched for the run");
    let switched_back = back.driver.save();
    assert!(
        restored(switched_back.clone()).driver.view().yolo_latched,
        "a plain restore keeps the latch although the recorded mode asks"
    );
    let (mut after_restart, changed) = restarted(switched_back);
    assert!(changed, "clearing is a change to checkpoint");
    assert!(
        !after_restart.driver.view().yolo_latched,
        "the recorded mode asks, so the restart clears the latch"
    );
    after_restart.update(mode_update("yolo"));
    assert!(
        after_restart.driver.view().yolo_latched,
        "a later switch latches as usual"
    );

    let mut still = Agent::new(plan());
    still.open(
        json!({}),
        json!({ "configOptions": [mode_option("default")] }),
    );
    still.update(mode_update("yolo"));
    let mut saved = still.driver.save();
    assert_eq!(saved["yolo"], json!(true), "the premise: a latched state");
    let (kept, changed) = restarted(saved.clone());
    assert!(
        kept.driver.view().yolo_latched,
        "the recorded mode is unrestricted"
    );
    assert!(!changed);

    saved["yolo"] = json!(false);
    assert!(!restored(saved.clone()).driver.view().yolo_latched);
    let (unset, changed) = restarted(saved.clone());
    assert!(
        !unset.driver.view().yolo_latched,
        "a restart never sets the latch, even in an unrestricted mode"
    );
    assert!(!changed);

    let mut unknown = saved;
    unknown["yolo"] = json!(true);
    unknown["meta"]
        .as_object_mut()
        .expect("meta")
        .remove("current_mode")
        .expect("the premise: a recorded current mode");
    let (unknown_restarted, changed) = restarted(unknown.clone());
    assert!(
        !unknown_restarted.driver.view().yolo_latched,
        "no recorded mode is no definite sample, so the restart clears the latch"
    );
    assert!(changed, "clearing is a change to checkpoint");

    let mut unlisted = unknown;
    unlisted["meta"]["current_mode"] = json!("not-a-listed-mode");
    let premise = restored(unlisted.clone()).driver.view();
    assert!(
        premise.yolo_latched,
        "the premise: a plain restore keeps the saved latch"
    );
    assert_eq!(
        premise.meta.current_mode.as_deref(),
        Some("not-a-listed-mode"),
        "the premise: the meta survives the restore, so the unlisted branch runs"
    );
    assert!(
        !premise.meta.modes.is_empty(),
        "the premise: the agent's modes are known"
    );
    let (unlisted, changed) = restarted(unlisted);
    assert!(
        !unlisted.driver.view().yolo_latched,
        "a recorded mode the agent does not list is no definite sample either"
    );
    assert!(changed);
}

/// Why: the initial prompt goes out as soon as the session opens when there
/// is nothing to configure; its turn's start time drives the viewer's
/// elapsed-time display and must be the real time, not the epoch.
///
/// Specified: a YOLO launch with an initial prompt and no model or effort
/// starts turn 1 at the time of the reply that opened the session.
#[test]
fn an_initial_prompt_sent_at_opening_starts_its_turn_now() {
    let mut agent = Agent::new(LaunchPlan {
        initial_prompt: Some("hi".to_string()),
        ..plan()
    });
    agent.open(json!({}), json!({}));
    let opened_at = agent.now;
    agent.expect_request("session/prompt");
    assert!(agent.events.contains(&DirectAgentOutput::TurnStarted {
        turn: 1,
        started_at_ms: opened_at,
    }));
    assert_eq!(
        agent.driver.view().turn.map(|turn| turn.started_at_ms),
        Some(opened_at)
    );
}

/// Why: everything the agent sends is copied into checkpoints and echoed
/// back in replies; an unbounded request id or option id would let one
/// request push a reply past the host's input limit and wedge the session
/// (R-PS4ZX), so those are bounded like the ids the driver mints.
///
/// Specified: a request whose id is too long, or neither a string nor a
/// number, is ignored with a notice and nothing sent; a permission request
/// whose id fits but whose option id or kind is too long is answered
/// cancelled at once, with a notice, and never becomes pending.
#[test]
fn requests_with_unbounded_ids_are_refused() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    let long = "x".repeat(DIRECT_AGENT_MAX_ID_BYTES + 1);
    let sent = agent.sent.len();
    for id in [json!(long), json!({ "nested": 1 })] {
        agent.line(json!({ "jsonrpc": "2.0", "id": id, "method": "session/request_permission",
            "params": { "options": [ { "optionId": "a", "name": "Allow", "kind": "allow_once" } ] } }));
    }
    assert_eq!(
        agent.sent.len(),
        sent,
        "nothing answers an id that cannot be echoed"
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert_eq!(
        agent
            .notices()
            .iter()
            .filter(|(_, text)| text.contains("id is too long"))
            .count(),
        2
    );

    agent.line(
        json!({ "jsonrpc": "2.0", "id": "p-1", "method": "session/request_permission",
        "params": { "options": [ { "optionId": long, "name": "Allow", "kind": "allow_once" } ] } }),
    );
    assert_eq!(
        agent.sent.last().expect("an answer"),
        &json!({ "jsonrpc": "2.0", "id": "p-1", "result": { "outcome": { "outcome": "cancelled" } } })
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        agent
            .notices()
            .iter()
            .any(|(_, text)| text == "Farhelm refused a request: the agent asked for permission with a choice whose id or kind is too long."),
        "{:?}",
        agent.notices()
    );
}

/// Why: a permission request must survive a supervisor restart: the
/// driver's state goes into the checkpoint and a restored driver must
/// still answer the agent's original request.
///
/// Specified: save then restore yields an equal state; an answer given to
/// the restored driver goes out under the agent's original request id.
#[test]
fn a_restored_driver_answers_the_request_the_saved_one_held() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.line(
        json!({ "jsonrpc": "2.0", "id": "r-1", "method": "session/request_permission",
        "params": { "options": [ { "optionId": "yes", "name": "Yes", "kind": "allow_once" } ] } }),
    );
    let saved = agent.driver.save();
    let restored = AcpDriver::restore(&ADAPTER, saved.clone()).expect("restores");
    assert_eq!(restored.save(), saved);
    agent.driver = restored;
    let request = agent.driver.view().pending_permissions[0]
        .request_id
        .clone();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request,
            option_id: "o0".to_string(),
        })
        .expect("answer");
    assert_eq!(agent.sent.last().expect("answer")["id"], "r-1");
    assert_eq!(
        agent.sent.last().expect("answer")["result"]["outcome"]["optionId"],
        "yes"
    );
}

/// Why: prompts delivered while an agent that takes prompts only between
/// turns works (another agent's, or one sent while the session starts)
/// must run in order, one turn at a time.
///
/// Specified: to such an agent, a prompt during a turn queues and is sent
/// when the turn ends; the queue is bounded; the session's meta does not
/// say the agent takes prompts mid-turn.
#[test]
fn prompts_queue_behind_the_running_turn() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    assert!(agent.driver.view().meta.mid_turn_behavior == MidTurnBehavior::Wait);
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: "prompt-1".to_string(),
    };
    agent.input(prompt("one")).expect("one");
    let first = agent.expect_request("session/prompt");
    agent.input(prompt("two")).expect("two");
    assert_eq!(
        agent.expect_request("session/prompt"),
        first,
        "queued, not sent"
    );
    agent.line(json!({ "jsonrpc": "2.0", "id": first, "result": { "stopReason": "end_turn" } }));
    let second = agent.sent.last().cloned().expect("second");
    assert_eq!(second["params"]["prompt"][0]["text"], "two");
    for index in 0..MAX_QUEUED_PROMPTS {
        agent.input(prompt(&format!("q{index}"))).expect("fits");
    }
    assert!(agent.input(prompt("one too many")).is_err());
}

/// The events from index `from` on, for checking what one step produced.
fn events_since(agent: &Agent, from: usize) -> Vec<DirectAgentOutput> {
    agent.events[from..].to_vec()
}

/// The ID [`prompt`] sends `text` under. Each text gets its own, so an
/// answer that names the wrong prompt fails the comparison with [`listed`].
fn id_of(text: &str) -> String {
    // One line only, as the wire refuses an ID with a line break in it.
    format!("id of {}", text.lines().next().unwrap_or_default())
}

/// A prompt with no attachments.
pub(crate) fn prompt(text: &str) -> DirectAgentInput {
    DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.to_string(),
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: id_of(text),
    }
}

/// The text of every `session/prompt` the driver sent, in order.
fn prompts_sent(agent: &Agent) -> Vec<String> {
    agent
        .sent
        .iter()
        .filter(|message| message["method"] == "session/prompt")
        .map(|message| {
            message["params"]["prompt"][0]["text"]
                .as_str()
                .expect("text")
                .to_string()
        })
        .collect()
}

/// Expected queue for the texts sent with [`prompt`], oldest first.
fn listed(prompts: &[&str]) -> Vec<farhelm_proto::direct_agent::QueuedPrompt> {
    prompts
        .iter()
        .map(|text| farhelm_proto::direct_agent::QueuedPrompt {
            wait: None,
            checkpoint_bytes: queued_prompt_bytes(text, &[], &[], Some(&id_of(text))),
            synthetic: false,
            text: (*text).to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: id_of(text),
        })
        .collect()
}

/// A `QueueUpdated` listing `prompts` ([`listed`]), naming `retracted`.
fn queue_update(prompts: &[&str], retracted: Option<&str>) -> DirectAgentOutput {
    DirectAgentOutput::QueueUpdated {
        prompts: listed(prompts),
        retracted: retracted.map(id_of),
    }
}

/// Why: a viewer draws the prompts waiting at the agent from the live
/// queue updates alone (R-6A50T), so every change must produce one, with
/// the whole queue and stable ids, and a prompt leaving for the agent must
/// leave the queue before its echo: a viewer reads a prompt's `UserPrompt`
/// and `TurnStarted` back to back, and an update between them would split
/// the two.
///
/// Specified: on an agent that takes prompts only between turns, a prompt
/// sent while idle goes out with no queue update; each of two prompts sent
/// during the turn produces exactly one update listing the whole queue
/// (two, then two and three); the turn's end produces exactly `TurnFinished`,
/// the update listing only three, `UserPrompt` and `TurnStarted`, in that
/// order; and the ids a snapshot lists match the last update's.
#[test]
fn every_queue_change_is_one_whole_queue_update_ahead_of_the_echo() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    let from = agent.events.len();
    agent.input(prompt("one")).expect("one");
    let first = agent.expect_request("session/prompt");
    assert!(
        !events_since(&agent, from)
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::QueueUpdated { .. })),
        "a prompt sent at once never waited"
    );
    let from = agent.events.len();
    agent.input(prompt("two")).expect("two");
    assert_eq!(events_since(&agent, from), [queue_update(&["two"], None)]);
    let from = agent.events.len();
    agent.input(prompt("three")).expect("three");
    assert_eq!(
        events_since(&agent, from),
        [queue_update(&["two", "three"], None)]
    );
    let from = agent.events.len();
    agent.line(json!({ "jsonrpc": "2.0", "id": first, "result": { "stopReason": "end_turn" } }));
    let step = events_since(&agent, from);
    assert!(
        matches!(
            step.as_slice(),
            [
                DirectAgentOutput::TurnFinished { turn: 1, .. },
                DirectAgentOutput::QueueUpdated { .. },
                DirectAgentOutput::UserPrompt { .. },
                DirectAgentOutput::TurnStarted { turn: 2, .. },
            ]
        ),
        "{step:?}"
    );
    assert_eq!(step[1], queue_update(&["three"], None));
    assert_eq!(agent.driver.queued_prompts(), listed(&["three"]));
}

/// Why: R-HCKBW. Taking a waiting prompt back is the user editing what
/// they sent, so it must remove exactly that prompt and say so, and the
/// runtime must hold the removal back until a checkpoint holds it (the
/// step reports it, R-650Q4). A press that lost the race with the queue
/// (the prompt already went to the agent) must do nothing at all: no
/// warning, and above all no cancel of the turn it started, and the same
/// for an id the queue never had.
///
/// Specified: with `two` and `three` waiting behind a turn,
/// retracting `two` produces exactly an update listing `three` alone and
/// naming `two` as retracted, and reports one retraction; the turn's end then
/// sends `three`; retracting `three` (now sent) or an unknown ID succeeds with no
/// event, no message to the agent and no removal reported.
#[test]
fn a_retraction_takes_back_only_a_prompt_still_waiting() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("one")).expect("one");
    let first = agent.expect_request("session/prompt");
    agent.input(prompt("two")).expect("two");
    agent.input(prompt("three")).expect("three");
    let from = agent.events.len();
    agent.input(take_back(&id_of("two"))).expect("retracted");
    assert_eq!(
        events_since(&agent, from),
        [queue_update(&["three"], Some("two"))]
    );
    assert_eq!(agent.queue_removals, 1);
    agent.line(json!({ "jsonrpc": "2.0", "id": first, "result": { "stopReason": "end_turn" } }));
    assert_eq!(prompts_sent(&agent), ["one", "three"]);

    let sent = agent.sent.len();
    let from = agent.events.len();
    for stale in ["three", "missing"] {
        agent
            .input(take_back(&id_of(stale)))
            .expect("a stale retraction is no error");
    }
    assert!(events_since(&agent, from).is_empty());
    assert_eq!(agent.sent.len(), sent, "nothing sent, no cancel above all");
    assert_eq!(agent.queue_removals, 1);
    assert!(agent.driver.view().turn.is_some(), "the turn still runs");
}

/// Why: a prompt queued while the agent starts waits in the same queue as
/// any other, and the user may take it back before the session opens; the
/// retraction must not depend on the run being ready (R-HCKBW).
///
/// Specified: a prompt sent before `initialize` is answered is held (one
/// update listing it). Taking it back empties the queue with an
/// update naming it, and the session then opens with nothing sent.
#[test]
fn a_retraction_works_while_the_session_starts() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.begin();
    let from = agent.events.len();
    agent.input(prompt("early")).expect("held while starting");
    assert_eq!(events_since(&agent, from), [queue_update(&["early"], None)]);
    agent.input(take_back(&id_of("early"))).expect("retracted");
    assert_eq!(agent.driver.queued_prompts(), []);
    assert_eq!(agent.queue_removals, 1);
    agent.answer(
        "initialize",
        json!({ "protocolVersion": 1, "agentCapabilities": {} }),
    );
    agent.answer("session/new", json!({ "sessionId": "s1" }));
    assert!(prompts_sent(&agent).is_empty());
}

/// Why: a viewer that was shown prompts as waiting must see them leave
/// when the run drops them, and the user must learn which ones were never
/// delivered (R-D4659). An end with nothing waiting has no queue change to
/// tell.
///
/// Specified: with two prompts waiting behind a turn, the agent's end
/// produces a warning naming each, then one update listing no prompt, and
/// reports no removal at the user's request; an end with an empty queue
/// produces no update. The turn can finish between the warnings and the update.
#[test]
fn prompts_dropped_at_the_end_leave_with_a_warning_and_one_update() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("one")).expect("one");
    agent.input(prompt("two")).expect("two");
    agent.input(prompt("three")).expect("three");
    let from = agent.events.len();
    agent.end();
    let step = events_since(&agent, from);
    let after_warnings: Vec<&DirectAgentOutput> = step
        .iter()
        .skip_while(|event| !matches!(event, DirectAgentOutput::Notice { text, .. } if text.contains("\"two\"")))
        .filter(|event| matches!(event, DirectAgentOutput::Notice { kind: NoticeKind::Warning, .. } | DirectAgentOutput::QueueUpdated { .. }))
        .collect();
    assert!(
        matches!(
            after_warnings.as_slice(),
            [
                DirectAgentOutput::Notice { kind: NoticeKind::Warning, .. },
                DirectAgentOutput::Notice { kind: NoticeKind::Warning, text },
                DirectAgentOutput::QueueUpdated { prompts, retracted: None },
                ..
            ] if text.contains("\"three\"") && prompts.is_empty()
        ),
        "{step:?}"
    );
    assert_eq!(
        step.iter()
            .filter(|event| matches!(event, DirectAgentOutput::QueueUpdated { .. }))
            .count(),
        1
    );
    assert_eq!(agent.queue_removals, 0);

    let mut idle = Agent::with_adapter(&BETWEEN_TURNS, plan());
    idle.open(json!({}), json!({}));
    let from = idle.events.len();
    idle.end();
    assert!(
        !events_since(&idle, from)
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::QueueUpdated { .. }))
    );
}

/// Why: Antigravity runs a command it was told to leave running (a dev
/// server, a watcher) in the background and holds its turn open until the
/// command ends, which can be never; a prompt queued behind such a turn
/// would wait forever. The agent takes a prompt during a turn instead, so
/// the driver sends it at once (`CONTRACT.md`, R-S4ME6), and the stream
/// must still read as one turn after another: the old turn ends as
/// superseded in the same step the new one starts, with no idle moment for
/// a viewer to sound a turn-finished cue on, and the commands keep
/// running.
///
/// Specified: the opened session's meta says the agent takes prompts
/// mid-turn. A prompt during turn 1 goes to the agent at once; that one
/// step produces exactly `TurnFinished` for turn 1 (`Superseded`, without
/// a finish time), the new `UserPrompt`, and `TurnStarted` for turn 2, and
/// no `ToolCallFinished` for the running tool call. The agent's late
/// answer to turn 1 changes nothing; the tool call finishes later under
/// turn 2 with its own outcome, and turn 2's answer ends turn 2.
#[test]
fn a_prompt_during_a_turn_ends_it_and_goes_at_once_to_an_agent_that_takes_one() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    assert!(agent.driver.view().meta.mid_turn_behavior == MidTurnBehavior::Split);
    assert!(agent.events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::SessionMetaUpdated(meta) if meta.mid_turn_behavior == MidTurnBehavior::Split
    )));
    agent.input(prompt("serve it")).expect("one");
    let first = agent.expect_request("session/prompt");
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                          "title": "npm run dev", "kind": "execute", "status": "in_progress" }));

    let from = agent.events.len();
    agent.input(prompt("now check it")).expect("two");
    let sent_at = agent.now;
    let second = agent.expect_request("session/prompt");
    assert_ne!(second, first);
    assert_eq!(prompts_sent(&agent), ["serve it", "now check it"]);
    assert_eq!(
        events_since(&agent, from),
        [
            DirectAgentOutput::TurnFinished {
                turn: 1,
                stop_reason: StopReason::Superseded,
                finished_at_ms: None,
            },
            DirectAgentOutput::UserPrompt {
                synthetic: false,
                text: "now check it".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: Some(id_of("now check it")),
            },
            DirectAgentOutput::TurnStarted {
                turn: 2,
                started_at_ms: sent_at,
            },
        ]
    );
    assert!(agent.driver.queued_prompts().is_empty());

    let from = agent.events.len();
    agent.line(json!({ "jsonrpc": "2.0", "id": first, "result": { "stopReason": "end_turn" } }));
    assert_eq!(
        events_since(&agent, from),
        [],
        "the old turn's answer is ignored"
    );
    assert_eq!(agent.driver.view().turn.map(|turn| turn.turn), Some(2));

    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                          "status": "completed" }),
    );
    assert!(agent.events.contains(&DirectAgentOutput::ToolCallFinished {
        exit_code: None,
        diff_totals: None,
        omitted_parts: 0,
        finished_at_ms: Some(agent.now),
        id: call(0),
        outcome: ToolOutcome::Completed,
        body: None,
    }));
    agent.line(json!({ "jsonrpc": "2.0", "id": second, "result": { "stopReason": "end_turn" } }));
    assert!(agent.driver.view().turn.is_none());
    assert_eq!(
        agent.events.last(),
        Some(&DirectAgentOutput::TurnFinished {
            turn: 2,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: Some(agent.now),
        })
    );
}

/// Only the supervisor knows when a prompt overtook an open turn. The same word in an agent's reply
/// takes the usual unknown-reason fallback and still dates the end of the turn.
#[test]
fn an_agent_cannot_report_supersession() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("one")).expect("one");
    agent.answer("session/prompt", json!({ "stopReason": "superseded" }));
    assert_eq!(
        agent.events.last(),
        Some(&DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: Some(agent.now),
        })
    );
}

/// Stop the turn of the latest prompt, by its number (R-HCKBW). ACP cancels
/// by session, so the message names no turn. Check the outgoing
/// cancel before scripting the agent's reply, which on its own would end
/// that turn anyway. These fixtures use session `s1` with no pending
/// permission requests, so the cancel is the only message due.
fn cancel_latest_prompt(agent: &mut Agent, turn: u64) {
    let id = agent.expect_request("session/prompt");
    assert_eq!(agent.driver.view().turn.map(|open| open.turn), Some(turn));
    let from = agent.sent.len();
    agent.stop_turn().expect("cancel");
    assert_eq!(
        &agent.sent[from..],
        [json!({ "jsonrpc": "2.0", "method": "session/cancel", "params": { "sessionId": "s1" } })]
    );
    agent.line(json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "cancelled" } }));
    assert!(agent.events.contains(&DirectAgentOutput::TurnFinished {
        turn,
        stop_reason: StopReason::Cancelled,
        finished_at_ms: Some(agent.now),
    }));
}

/// Why: the desktop sends an interrupt as soon as a prompt goes out, before
/// it knows whether a turn has started (R-DBDAA). R-HCKBW promises that a
/// cancel with no turn open does nothing and that a turn is cancelled once;
/// a refusal or a second `session/cancel` would show the user a warning or
/// send the agent noise for a press that did what it should.
///
/// Specified: on a ready, idle run a cancel is accepted, sends the agent
/// nothing and produces no event. During a turn, a second cancel sends no
/// second `session/cancel`.
#[test]
fn a_cancel_with_no_turn_open_does_nothing_and_a_turn_is_cancelled_once() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    assert!(agent.driver.view().turn.is_none(), "premise: no turn open");
    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent
        .input(stop(1))
        .expect("a cancel with no turn open is accepted");
    assert_eq!(agent.sent.len(), sent, "nothing reached the agent");
    assert_eq!(agent.events.len(), events, "no event and no warning");

    agent
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    agent.expect_request("session/prompt");
    assert!(
        agent.driver.view().turn.is_some(),
        "premise: a turn is open"
    );
    let from = agent.sent.len();
    agent.stop_turn().expect("cancel");
    agent.stop_turn().expect("second cancel");
    let cancels = agent.sent[from..]
        .iter()
        .filter(|message| message["method"] == "session/cancel")
        .count();
    assert_eq!(cancels, 1, "sent {:?}", &agent.sent[from..]);
}

/// The cancelled answer the driver sends a permission request with `id`.
fn cancelled_answer(id: u64) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": { "outcome": { "outcome": "cancelled" } } })
}

/// Why: the desktop interrupts as soon as the user presses Esc, and the
/// agent may already have written a permission request it had not yet
/// matched against the cancel. Kept, that request held the cancelled turn
/// in Waiting until a second Esc, or for good if the turn then finished
/// (R-HCKBW).
///
/// Specified: after a cancel was sent on the open turn, a permission
/// request for it is answered cancelled in the same step, with no notice
/// (the user's own interrupt explains it), and never becomes pending or
/// shown; the turn then ends as cancelled when the agent says so, with
/// nothing pending.
#[test]
fn a_permission_request_after_a_cancel_is_answered_cancelled_at_once() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("go")).expect("prompt");
    let prompt_id = agent.expect_request("session/prompt");
    agent.stop_turn().expect("cancel");
    assert!(
        agent.driver.view().turn.is_some_and(|turn| turn.turn == 1),
        "premise: the cancelled turn is still open"
    );

    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent.line(permission_request(77));
    assert_eq!(agent.sent[sent..], [cancelled_answer(77)]);
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert_eq!(
        events_since(&agent, events),
        [],
        "never shown, and no notice"
    );

    agent.line(
        json!({ "jsonrpc": "2.0", "id": prompt_id, "result": { "stopReason": "cancelled" } }),
    );
    let view = agent.driver.view();
    assert!(view.turn.is_none() && view.pending_permissions.is_empty());
}

/// Why: an agent can finish a turn while one of its permission requests is
/// still pending (a cancel raced the request, or the agent timed it out).
/// That request can never be acted on, yet kept it held the session in
/// Waiting for good, with an ask bar nothing could dismiss and every prompt
/// refused behind it (R-HCKBW, `CONTRACT/harness-antigravity.md` R-CGZ9J).
///
/// Specified: when the agent answers a turn's prompt with a request of
/// that turn still pending, the request is answered cancelled to the agent
/// and resolved as cancelled for viewers before the turn's `TurnFinished`,
/// nothing stays pending, and a prompt held behind the request goes once
/// the turn has finished.
#[test]
fn a_turn_that_finishes_withdraws_its_leftover_permission_requests() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("go")).expect("prompt");
    let prompt_id = agent.expect_request("session/prompt");
    agent.line(permission_request(5));
    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 1, "premise: the request is pending");
    let request_id = pending[0].request_id.clone();
    agent.input(prompt("next")).expect("held");
    assert_eq!(prompts_sent(&agent), ["go"], "premise: the prompt is held");

    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent
        .line(json!({ "jsonrpc": "2.0", "id": prompt_id, "result": { "stopReason": "end_turn" } }));
    assert_eq!(
        agent.sent.get(sent),
        Some(&cancelled_answer(5)),
        "the request is answered first: {:?}",
        &agent.sent[sent..]
    );
    assert_eq!(prompts_sent(&agent), ["go", "next"]);
    assert!(agent.driver.view().pending_permissions.is_empty());
    let step = events_since(&agent, events);
    let resolved = step
        .iter()
        .position(|event| {
            event
                == &DirectAgentOutput::PermissionResolved {
                    resolved_at_ms: Some(agent.now),
                    request_id: request_id.clone(),
                    outcome: PermissionOutcome::Cancelled,
                }
        })
        .expect("resolved for viewers");
    let finished = step
        .iter()
        .position(|event| matches!(event, DirectAgentOutput::TurnFinished { turn: 1, .. }))
        .expect("turn 1 finished");
    assert!(resolved < finished, "{step:?}");
}

/// Why: R-7SXR6 (`CONTRACT/harness-antigravity.md`) holds a prompt while a
/// permission request is pending, turn or no turn. With no turn open the
/// driver used to send it at once, so the agent got a prompt while its
/// question waited unanswered.
///
/// Specified: with no turn open and a permission request pending, a prompt
/// is accepted and held, nothing is sent, and it goes as soon as the
/// request is answered, after the answer.
#[test]
fn a_prompt_waits_for_a_permission_request_made_between_turns() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.line(permission_request(6));
    let view = agent.driver.view();
    assert!(
        view.turn.is_none() && view.pending_permissions.len() == 1,
        "premise: a request waits with no turn open"
    );
    agent.input(prompt("held")).expect("accepted");
    assert!(prompts_sent(&agent).is_empty(), "nothing is sent");
    assert_eq!(agent.driver.queued_prompts().len(), 1);

    let sent = agent.sent.len();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: view.pending_permissions[0].request_id.clone(),
            option_id: "o0".to_string(),
        })
        .expect("answer");
    let step: Vec<_> = agent.sent[sent..]
        .iter()
        .map(|message| message["method"].as_str().unwrap_or("<reply>"))
        .collect();
    assert_eq!(
        step,
        ["<reply>", "session/prompt"],
        "the answer, then the prompt"
    );
    assert_eq!(agent.sent[sent]["id"], 6);
    assert_eq!(prompts_sent(&agent), ["held"]);
    assert!(agent.driver.queued_prompts().is_empty());
}

/// Why: a request can be pending on a turn whose cancel was already sent:
/// one an earlier supervisor's checkpoint kept from before the guard on
/// late requests existed. R-HCKBW promises a second cancel still answers
/// it, without a second protocol cancel, or nothing would.
///
/// Specified: a run restored with a cancel sent on its open turn and a
/// request pending answers that request cancelled on the next cancel,
/// resolving it for viewers, and sends no `session/cancel`.
#[test]
fn a_second_cancel_answers_a_request_still_pending() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("go")).expect("prompt");
    agent.line(permission_request(8));
    let mut saved = agent.driver.save();
    assert_eq!(
        saved["turn"]["cancel_sent"], false,
        "premise: no cancel yet"
    );
    saved["turn"]["cancel_sent"] = json!(true);
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    assert_eq!(
        agent.driver.view().pending_permissions.len(),
        1,
        "premise: the request is pending on the cancelled turn"
    );

    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent.stop_turn().expect("cancel");
    assert_eq!(agent.sent[sent..], [cancelled_answer(8)]);
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        events_since(&agent, events).iter().any(|event| matches!(
            event,
            DirectAgentOutput::PermissionResolved {
                outcome: PermissionOutcome::Cancelled,
                ..
            }
        )),
        "resolved for viewers"
    );
}

/// Why: tool calls a mid-turn prompt carried into the new turn are that
/// turn's now, so cancelling it must end them too (R-7SXR6 says a cancel
/// ends the commands the agent left running), or they would show running
/// forever after the agent stopped them.
///
/// Specified: after a prompt ends turn 1 with a tool call running, an
/// interrupt goes to the agent on turn 2. When the agent answers that
/// prompt, the driver reports both turn 2 and the carried call cancelled.
#[test]
fn cancelling_after_a_mid_turn_prompt_ends_the_carried_commands() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("serve it")).expect("one");
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                          "title": "npm run dev", "kind": "execute", "status": "in_progress" }));
    agent.input(prompt("now check it")).expect("two");
    cancel_latest_prompt(&mut agent, 2);
    assert!(agent.events.contains(&DirectAgentOutput::ToolCallFinished {
        exit_code: None,
        diff_totals: None,
        omitted_parts: 0,
        finished_at_ms: None,
        id: call(0),
        outcome: ToolOutcome::Cancelled,
        body: None,
    }));
}

/// Why: a command a mid-turn prompt carried over keeps running beside the
/// new turn's (R-S4ME6), so two of the agent's calls are open at once, and
/// each must keep its own details and ending. When the driver matched the
/// agent's messages by `wire_id`, an agent ID shaped like the digest
/// another, unsendable agent ID was replaced by mapped onto that same
/// entry: the ask bar about the first call showed the second's command
/// (R-N40W8), and one call's ending landed on the other (the trailing
/// review's carried-tool finding). The keys `tool_wire_id` gives them must
/// stay apart, or the minted stream IDs cannot help.
///
/// Specified: the carried call's agent ID is the literal digest of the new
/// call's unsendable one. The two starts get the run's first two stream
/// IDs, in order; after the driver is restored from its saved state, a
/// permission request about the carried call (ID only, no content) points
/// at the carried call's stream ID and its answer reaches that request; the
/// new call's ending is reported under its own stream ID only; cancelling
/// the turn then reports only the carried call cancelled.
#[test]
fn carried_commands_keep_their_own_identity_beside_a_colliding_id() {
    let unsendable = "build\nstep";
    let mimic = wire_id(unsendable);
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("serve it")).expect("one");
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": mimic,
                          "title": "npm run dev", "kind": "execute", "status": "in_progress" }));
    agent.input(prompt("now clean up")).expect("two");
    let second_turn = agent.expect_request("session/prompt");
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": unsendable,
                          "title": "rm -rf build", "kind": "execute", "status": "in_progress" }),
    );
    let started: Vec<String> = agent
        .events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::ToolCallStarted { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(started, [call(0), call(1)], "one stream ID per call");
    let [carried, newer] = started.as_slice() else {
        unreachable!("two starts, asserted above")
    };

    // Recovery: a supervisor restart restores the driver from its state.
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");

    agent.line(
        json!({ "jsonrpc": "2.0", "id": "ask-1", "method": "session/request_permission",
        "params": { "sessionId": "s1", "toolCall": { "toolCallId": mimic },
            "options": [ { "optionId": "allow", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    let request = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(request.tool_call.as_ref(), Some(carried));
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id,
            option_id: "o0".to_string(),
        })
        .expect("answer");
    assert_eq!(
        agent.sent.last(),
        Some(&json!({ "jsonrpc": "2.0", "id": "ask-1",
                      "result": { "outcome": { "outcome": "selected", "optionId": "allow" } } }))
    );

    let from = agent.events.len();
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": unsendable,
                          "status": "completed" }),
    );
    assert_eq!(
        events_since(&agent, from),
        [DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: Some(agent.now),
            id: newer.clone(),
            outcome: ToolOutcome::Completed,
            body: None,
        }]
    );
    let from = agent.events.len();
    agent.stop_turn().expect("cancel");
    agent.line(
        json!({ "jsonrpc": "2.0", "id": second_turn, "result": { "stopReason": "cancelled" } }),
    );
    let endings: Vec<_> = events_since(&agent, from)
        .into_iter()
        .filter(|event| matches!(event, DirectAgentOutput::ToolCallFinished { .. }))
        .collect();
    assert_eq!(
        endings,
        [DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: None,
            id: carried.clone(),
            outcome: ToolOutcome::Cancelled,
            body: None,
        }]
    );
}

/// Why: an agent may report a running call again with its ending in the
/// `tool_call` itself rather than in an update. The call is over then; if
/// the driver kept it as running, its turn's end would report it cancelled
/// after all, and the viewer would show a finished command as cancelled.
///
/// Specified: a running call reported again with `completed` finishes as
/// completed; when its turn ends, no cancelled ending follows for it, while
/// a call still running is reported cancelled.
#[test]
fn a_call_started_again_with_its_ending_is_not_cancelled_with_its_turn() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    for (id, status) in [
        ("t1", "in_progress"),
        ("t2", "in_progress"),
        ("t1", "completed"),
    ] {
        agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": id,
                              "title": "cargo build", "kind": "execute", "status": status }));
    }
    let from = agent.events.len();
    cancel_latest_prompt(&mut agent, 1);
    let endings: Vec<_> = events_since(&agent, from)
        .into_iter()
        .filter(|event| matches!(event, DirectAgentOutput::ToolCallFinished { .. }))
        .collect();
    assert_eq!(
        endings,
        [DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: None,
            id: call(1),
            outcome: ToolOutcome::Cancelled,
            body: None,
        }]
    );
}

/// A repeated start can finish a running call, but neither a repeat
/// nor a first report already complete supplies a new start (R-5B6V2).
/// A late duplicate finish has no new timing evidence either.
#[test]
fn only_the_first_start_and_first_separate_finish_date_a_call() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    let from = agent.events.len();
    let start =
        |status: &str| json!({"sessionUpdate":"tool_call","toolCallId":"t", "status":status});
    agent.update(start("in_progress"));
    let first = agent.now;
    agent.update(start("in_progress"));
    agent.update(start("completed"));
    let finish = agent.now;
    agent.update(json!({"sessionUpdate":"tool_call_update","toolCallId":"t","status":"failed"}));
    agent.update(start("completed"));
    let times: Vec<_> = agent.events[from..]
        .iter()
        .map(|event| match event {
            DirectAgentOutput::ToolCallStarted {
                id, started_at_ms, ..
            } => (id.clone(), "start", *started_at_ms),
            DirectAgentOutput::ToolCallFinished {
                id, finished_at_ms, ..
            } => (id.clone(), "finish", *finished_at_ms),
            other => panic!("unexpected {other:?}"),
        })
        .collect();
    assert_eq!(
        times,
        [
            (call(0), "start", Some(first)),
            (call(0), "start", None),
            (call(0), "start", None),
            (call(0), "finish", Some(finish)),
            (call(0), "finish", None),
            (call(1), "start", None),
            (call(1), "finish", None),
        ]
    );
}

/// A live host can be replaying old history. The driver must suppress
/// times on both text and calls until the load is answered (R-A6JEC).
#[test]
fn a_load_does_not_date_history_by_its_arrival() {
    let mut agent = Agent::new(continuing(false));
    agent.begin();
    agent.answer(
        "initialize",
        json!({"agentCapabilities":{"loadSession":true}}),
    );
    agent.expect_request("session/load");
    let reply = update_in(
        "c-42",
        json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"hello"}}),
    );
    let from = agent.events.len();
    agent.line(reply.clone());
    agent.line(update_in(
        "c-42",
        json!({"sessionUpdate":"tool_call","toolCallId":"t", "status":"in_progress"}),
    ));
    agent.line(update_in(
        "c-42",
        json!({"sessionUpdate":"tool_call_update","toolCallId":"t", "status":"completed"}),
    ));
    assert!(matches!(
        &agent.events[from..],
        [
            DirectAgentOutput::AssistantTextDelta {
                observed_at_ms: None,
                ..
            },
            DirectAgentOutput::ToolCallStarted {
                started_at_ms: None,
                ..
            },
            DirectAgentOutput::ToolCallFinished {
                finished_at_ms: None,
                ..
            },
        ]
    ));
    agent.answer("session/load", json!({}));
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    agent.line(reply);
    assert!(
        matches!(agent.events.last(), Some(DirectAgentOutput::AssistantTextDelta {observed_at_ms: Some(time), ..}) if *time == agent.now)
    );
}

/// The tool call events in `events`, as (kind, stream ID): `start`,
/// `update` or `finish`.
fn tool_events(events: &[DirectAgentOutput]) -> Vec<(&'static str, String)> {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::ToolCallStarted { id, .. } => Some(("start", id.clone())),
            DirectAgentOutput::ToolCallUpdated { id, .. } => Some(("update", id.clone())),
            DirectAgentOutput::ToolCallFinished { id, .. } => Some(("finish", id.clone())),
            _ => None,
        })
        .collect()
}

/// Why: an agent's tool call ID is a label it may give a later call once
/// the earlier one ended, while it reports a running call's start again
/// under the same ID. A viewer keys a drawer, its fold and its updates by
/// the stream ID alone (R-5B6V2), so the driver must tell the two apart:
/// one stream ID per call instance, never reused.
///
/// Specified: a start under `t1` gets the run's first stream ID; the same
/// start reported again while it runs, and its update, keep that ID; its
/// ending finishes it under that ID; a start under `t1` after that is a new
/// call with the run's second ID, and its own update and ending carry the
/// second ID, not the first.
#[test]
fn a_start_is_the_running_call_again_or_a_new_call_once_it_ended() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    let from = agent.events.len();
    for update in [
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "cargo build",
                "kind": "execute", "status": "in_progress" }),
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "cargo build",
                "kind": "execute", "status": "in_progress" }),
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1", "title": "cargo build -q" }),
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "completed" }),
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "cargo test",
                "kind": "execute", "status": "in_progress" }),
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1", "title": "cargo test -q" }),
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1", "status": "failed" }),
    ] {
        agent.update(update);
    }
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [
            ("start", call(0)),
            ("start", call(0)),
            ("update", call(0)),
            ("finish", call(0)),
            ("start", call(1)),
            ("update", call(1)),
            ("finish", call(1)),
        ]
    );
}

/// Why: the driver keeps ended calls beside the running ones so that an
/// agent's late update to a call it already reported done still reaches
/// that call's drawer under its own stream ID (R-5B6V2), as it did before
/// stream IDs were minted. Dropping it, or sending it under another call's
/// ID, would lose or misplace what the agent said about the call.
///
/// Specified: a call started already `completed`, then updated with a new
/// title, has the update shown under its own (the run's first) stream ID;
/// so does a call that ended through a `tool_call_update`, updated after
/// that ending.
#[test]
fn a_late_update_reaches_a_call_that_already_ended() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    let from = agent.events.len();
    for update in [
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Read a.rs",
                "kind": "read", "status": "completed" }),
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t2", "title": "cargo build",
                "kind": "execute", "status": "in_progress" }),
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t2", "status": "completed" }),
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1", "title": "Read a.rs (12 lines)" }),
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t2", "title": "cargo build -q" }),
    ] {
        agent.update(update);
    }
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [
            ("start", call(0)),
            ("finish", call(0)),
            ("start", call(1)),
            ("finish", call(1)),
            ("update", call(0)),
            ("update", call(1)),
        ]
    );
}

/// Why: the driver remembers at most [`MAX_OPEN_TOOLS`] calls, which bounds
/// the checkpoint (R-PS4ZX). Ended calls are kept for late updates and to
/// refuse requests about those Farhelm ended (R-2G0T3). Both matter less than
/// a running call, so when the list is full the oldest ended one must go
/// first: forgetting a running call instead would drop its later updates and
/// leave it unreported as cancelled when its turn ends. Only a list of running calls alone
/// gives up its oldest running one, as the running list of formats 1 and 2
/// did.
///
/// Specified: one running call under `long` then enough calls started
/// already `completed` to fill the list; a new running call keeps the list
/// at the bound; `long` still takes its update and is cancelled with its
/// turn, as is the new call; the oldest ended call takes no update any
/// more, while the next oldest still does. With the list full of running
/// calls, a new one forgets the first: its update shows nowhere, and the
/// turn's cancel reports every other running call and not it.
#[test]
fn a_full_call_list_forgets_the_oldest_ended_call_before_any_running_one() {
    let start = |id: &str, status: &str| {
        json!({ "sessionUpdate": "tool_call", "toolCallId": id, "title": "cargo build",
                "kind": "execute", "status": status })
    };
    let retitle = |id: &str| json!({ "sessionUpdate": "tool_call_update", "toolCallId": id, "title": "again" });
    let cancelled = |agent: &mut Agent| {
        let from = agent.events.len();
        cancel_latest_prompt(agent, 1);
        tool_events(&events_since(agent, from))
    };
    let last = MAX_OPEN_TOOLS as u64;

    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    agent.update(start("long", "in_progress"));
    for n in 1..MAX_OPEN_TOOLS {
        agent.update(start(&format!("t{n}"), "completed"));
    }
    assert_eq!(
        agent.driver.state.calls.len(),
        MAX_OPEN_TOOLS,
        "premise: full"
    );
    agent.update(start("next", "in_progress"));
    assert_eq!(agent.driver.state.calls.len(), MAX_OPEN_TOOLS);
    let from = agent.events.len();
    for id in ["long", "t1", "t2"] {
        agent.update(retitle(id));
    }
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [("update", call(0)), ("update", call(2))]
    );
    assert_eq!(
        cancelled(&mut agent),
        [("finish", call(0)), ("finish", call(last))]
    );

    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    for n in 0..=MAX_OPEN_TOOLS {
        agent.update(start(&format!("t{n}"), "in_progress"));
    }
    assert_eq!(agent.driver.state.calls.len(), MAX_OPEN_TOOLS);
    let from = agent.events.len();
    agent.update(retitle("t0"));
    assert_eq!(tool_events(&events_since(&agent, from)), []);
    let endings = cancelled(&mut agent);
    assert_eq!(endings.len(), MAX_OPEN_TOOLS);
    assert!(!endings.contains(&("finish", call(0))));
    assert_eq!(endings.first(), Some(&("finish", call(1))));
}

/// Why: an agent may ask permission for a call before it reports the call
/// (R-N40W8): the request must name the call the agent then starts, so the
/// drawer that start opens is the one asked about. What the ask bar shows
/// is the request's own action, fixed when it arrived (R-2G0T3): details
/// the start brings afterwards reach the drawer, never the question
/// already asked, so an answer approves only what was shown with it.
///
/// Specified: a permission request about `t5` with no call under `t5` yet
/// (and no content or paths) names the run's first stream ID and starts
/// nothing; the agent's start under `t5` afterwards, with a path, is shown
/// under that ID; the pending request still lists no path.
#[test]
fn a_request_before_its_calls_start_names_the_call_the_start_joins() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("deploy")).expect("prompt");
    let from = agent.events.len();
    agent.line(
        json!({ "jsonrpc": "2.0", "id": "ask-1", "method": "session/request_permission",
        "params": { "sessionId": "s1", "toolCall": { "toolCallId": "t5", "title": "Deploy" },
            "options": [ { "optionId": "allow", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    let request = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(request.tool_call, Some(call(0)));
    assert_eq!(tool_events(&events_since(&agent, from)), [], "no start yet");
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t5", "title": "make deploy",
                          "kind": "execute", "status": "pending",
                          "locations": [ { "path": "/work/deploy.sh" } ] }),
    );
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [("start", call(0))]
    );
    assert_eq!(
        agent.driver.view().pending_permissions,
        [request],
        "the question asked does not change"
    );
}

/// Why: a permission request about an agent ID whose call the agent itself
/// reported ended is about a call it has not reported yet, not the ended
/// one (a call that Farhelm ended is another matter,
/// [`a_request_about_a_call_farhelm_ended_is_cancelled`]): naming
/// the ended call's stream ID would let the ask bar show that call's
/// command or diff as what the user consents to (R-N40W8), the trailing
/// review's stale-details case.
///
/// Specified: after `t1` started and completed under the run's first ID, a
/// request about `t1` names the run's second ID, which no start has used,
/// and starts nothing; the agent's start under `t1` then takes that second
/// ID.
#[test]
fn a_request_after_its_call_ended_names_a_call_of_its_own() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "cargo build",
                          "kind": "execute", "status": "completed" }),
    );
    let from = agent.events.len();
    agent.line(
        json!({ "jsonrpc": "2.0", "id": "ask-1", "method": "session/request_permission",
        "params": { "sessionId": "s1", "toolCall": { "toolCallId": "t1", "title": "rm -rf target" },
            "options": [ { "optionId": "allow", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    let request = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(request.tool_call, Some(call(1)), "not the ended call(0)");
    assert_eq!(tool_events(&events_since(&agent, from)), [], "no start yet");
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "rm -rf target",
                          "kind": "delete", "status": "pending" }),
    );
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [("start", call(1))]
    );
}

/// Why: a Restart's run carries the earlier run's transcript above its
/// separator, and a new agent process may number its calls as the earlier
/// one did. Its calls must not take the stream IDs the carried calls are
/// shown under, or a fold or an ask bar would attach to the wrong call
/// (R-5B6V2). Each run's driver gets its own random tag
/// (`super::fresh_run_tag`); this pins that the tag alone keeps them apart.
///
/// Specified: two runs tagged differently, each starting a call under `t1`,
/// show them under different stream IDs, each the first its own run mints.
#[test]
fn runs_with_their_own_tags_never_share_a_stream_id() {
    let start = |run_tag: u64| {
        let mut agent = Agent::with_run_tag(&ADAPTER, plan(), run_tag);
        agent.open(json!({}), json!({}));
        agent.input(prompt("build it")).expect("prompt");
        agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                              "title": "cargo build", "kind": "execute", "status": "pending" }));
        tool_events(&agent.events)
    };
    let earlier = start(TEST_RUN_TAG);
    let later = start(TEST_RUN_TAG ^ 1);
    assert_eq!(earlier, [("start", call(0))]);
    assert_eq!(later, [("start", mint_call_id(TEST_RUN_TAG ^ 1, 0))]);
    assert_ne!(earlier, later);
}

/// Why: a `/clear` empties the transcript and every viewer attaches again,
/// but a viewer keeps the fold choices it made (R-W4Y0S): if the new
/// conversation's first call took an ID from before the clear, it would
/// open or fold as the user left the old call (R-5B6V2, R-P2FZ3).
///
/// Specified: a call under `t1` before a clear has the run's first ID; once
/// the agent opened the fresh conversation, a call under `t1` there has the
/// run's second ID.
#[test]
fn a_clear_never_gives_an_earlier_id_to_a_new_call() {
    let mut agent = idle(plan());
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                         "title": "Read a.rs", "kind": "read", "status": "completed" }));
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    assert_eq!(agent.fresh_transcripts, 1, "premise: the clear finished");
    // `Agent::update` speaks for `s1`; the fresh conversation is `s2`.
    agent.line(json!({ "jsonrpc": "2.0", "method": "session/update",
        "params": { "sessionId": "s2", "update": {
            "sessionUpdate": "tool_call", "toolCallId": "t1",
            "title": "Read b.rs", "kind": "read", "status": "completed" } } }));
    let starts: Vec<_> = tool_events(&agent.events)
        .into_iter()
        .filter(|(kind, _)| *kind == "start")
        .collect();
    assert_eq!(starts, [("start", call(0)), ("start", call(1))]);
}

/// Why: the checkpoint can trail what viewers were shown. A supervisor
/// that stops in that window leaves calls past the checkpoint that viewers
/// saw, and if the host's journal then drops that output, the adopting
/// supervisor restores the checkpoint and meets the gap first. A call
/// after the gap must not take a lost call's stream ID, or a fold the user
/// set on the lost call would land on it (R-5B6V2). And every adoption
/// from that checkpoint through that gap must mint alike, since the same
/// host can be adopted again from the same checkpoint.
///
/// The lost output can hold several calls, so the skip has to clear more
/// than one number: three calls are lost here, so a skip of one or two
/// hands the call after the gap a lost call's ID, and the exact-stride
/// assertion pins where minting resumes.
///
/// Specified: from one saved state, three calls the agent starts (the
/// output later lost) get the run's next three stream IDs; a driver restored
/// from that state that meets a gap first gives the agent's next call the
/// ID [`GAP_CALL_STRIDE`] past the saved count, none of the lost calls'
/// IDs; a second such restore gives that call the same ID. The gap moves the
/// count that numbers the agent's forms ahead by the same stride, since a
/// form shown in the lost output has the same problem.
#[test]
fn a_call_after_a_gap_never_takes_a_lost_calls_id() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    let saved = agent.driver.save();
    let call_in = |agent: &mut Agent, id: &str| {
        let from = agent.events.len();
        agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": id,
                             "title": "cargo build", "kind": "execute", "status": "in_progress" }));
        tool_events(&events_since(agent, from))
    };
    let mut lost = call_in(&mut agent, "t1");
    lost.extend(call_in(&mut agent, "t2"));
    lost.extend(call_in(&mut agent, "t3"));
    assert_eq!(
        lost,
        [("start", call(0)), ("start", call(1)), ("start", call(2))],
        "premise: the next three IDs"
    );

    let mut after_gap = || {
        agent.driver = AcpDriver::restore(&ADAPTER, saved.clone()).expect("restores");
        agent.gap();
        call_in(&mut agent, "t4")
    };
    let first = after_gap();
    let again = after_gap();
    assert!(
        first.iter().all(|event| !lost.contains(event)),
        "{first:?} reuses a lost call's ID"
    );
    assert_eq!(first, [("start", call(GAP_CALL_STRIDE))]);
    assert_eq!(first, again, "adoptions through one gap mint alike");
    assert_eq!(saved["next_question"], Value::Null, "premise: no form yet");
    assert_eq!(agent.driver.save()["next_question"], json!(GAP_CALL_STRIDE));
}

/// Why: an answer names a permission request by its number alone. A request
/// shown in output the journal then dropped is one no saved state counts, so
/// the next request used to get its number, and the user's late Allow for the
/// lost one could approve an action they never saw (R-2G0T3).
///
/// Specified: from one saved state, the agent's request in the output later
/// lost gets the run's first number. A driver restored from that state that
/// meets a gap first gives its next request, about a call started after the
/// gap, the number [`GAP_CALL_STRIDE`] past the saved count. So does a second
/// such restore. Another gap withdraws that request, and the one after it
/// takes neither number.
#[test]
fn a_permission_request_after_a_gap_never_takes_a_lost_ones_number() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build it")).expect("prompt");
    let saved = agent.driver.save();
    // A call of its own each time: after a gap only one that started since
    // can be asked about.
    let asked = |agent: &mut Agent, id: &str| {
        agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": id,
                             "title": "cargo build", "kind": "execute",
                             "status": "in_progress" }));
        agent.line(ask(id, json!({ "toolCallId": id })));
        let pending = agent.driver.view().pending_permissions;
        assert_eq!(pending.len(), 1, "premise: {id} alone waits: {pending:?}");
        pending[0].request_id.clone()
    };
    assert_eq!(asked(&mut agent, "lost"), "p0", "premise: the first number");

    for _ in 0..2 {
        agent.driver = AcpDriver::restore(&ADAPTER, saved.clone()).expect("restores");
        agent.gap();
        assert_eq!(asked(&mut agent, "next"), format!("p{GAP_CALL_STRIDE}"));
    }
    agent.gap();
    assert!(
        agent.driver.view().pending_permissions.is_empty(),
        "premise: a gap withdraws the request waiting at it"
    );
    assert_eq!(
        asked(&mut agent, "last"),
        format!("p{}", 2 * GAP_CALL_STRIDE + 1)
    );
}

/// Why: a running agent host outlives the supervisor that wrote its
/// checkpoint (R-AE47K). A format 1 or 2 state lists its running calls by
/// the stream IDs their drawers already have; once adopted, the agent's
/// later messages about them must still reach those drawers, and nothing
/// new may take their IDs.
///
/// Specified: a turn's state as format 2 held it, its call `t1` running
/// under the stream ID `t1`, restores with `t1` remembered as running under
/// that ID: an update to `t1` and its cancellation with the turn carry
/// `t1`; a new call under `t2` is minted (under the adopted run's tag, 0)
/// and cancelled with it.
#[test]
fn a_running_call_adopted_from_format_two_keeps_its_stream_id() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("serve it")).expect("prompt");
    let mut saved = agent.driver.save();
    let state = saved.as_object_mut().expect("an object");
    for field in ["run_tag", "next_call", "calls"] {
        assert!(
            state.remove(field).is_some(),
            "premise: format 3 writes {field}"
        );
    }
    state.insert("open_tools".to_string(), json!(["t1"]));
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");

    let from = agent.events.len();
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                          "title": "npm run dev -- --port 3000" }),
    );
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t2",
                          "title": "curl localhost:3000", "kind": "fetch", "status": "pending" }));
    cancel_latest_prompt(&mut agent, 1);
    let adopted_tag_first = mint_call_id(0, 0);
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [
            ("update", "t1".to_string()),
            ("start", adopted_tag_first.clone()),
            ("finish", "t1".to_string()),
            ("finish", adopted_tag_first),
        ]
    );
}

/// Why: a prompt sent mid-turn ends the open turn, which is only right
/// while nothing in that turn waits on the user or on its own end. A
/// pending permission request asks the user first (nobody has checked
/// what the agent does with a prompt during one), and a turn the user
/// cancelled must end as cancelled when the agent says so, not as
/// superseded under a newer prompt.
///
/// Specified: with a permission request pending, a prompt is held; once
/// the request is answered, the held prompt goes at once, after the
/// answer, ending turn 1. After a cancel is sent on turn 2, a prompt is
/// held; the agent's cancelled answer ends turn 2 as cancelled, and the
/// held prompt then starts turn 3.
#[test]
fn prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("one")).expect("one");
    agent.line(permission_request(7));
    agent.input(prompt("two")).expect("held");
    assert_eq!(prompts_sent(&agent), ["one"]);
    assert_eq!(agent.driver.queued_prompts().len(), 1);
    let request_id = agent.driver.view().pending_permissions[0]
        .request_id
        .clone();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id,
            option_id: "o0".to_string(),
        })
        .expect("answer");
    let tail = &agent.methods()[agent.methods().len() - 2..];
    assert_eq!(tail, ["<reply>", "session/prompt"]);
    assert_eq!(prompts_sent(&agent), ["one", "two"]);
    assert!(agent.driver.queued_prompts().is_empty());
    assert!(agent.events.contains(&DirectAgentOutput::TurnFinished {
        turn: 1,
        stop_reason: StopReason::Superseded,
        finished_at_ms: None,
    }));

    let second = agent.expect_request("session/prompt");
    agent.stop_turn().expect("cancel");
    agent.input(prompt("three")).expect("held");
    assert_eq!(prompts_sent(&agent), ["one", "two"]);
    agent.line(json!({ "jsonrpc": "2.0", "id": second, "result": { "stopReason": "cancelled" } }));
    assert!(agent.events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::TurnFinished {
            turn: 2,
            stop_reason: StopReason::Cancelled,
            ..
        }
    )));
    assert_eq!(prompts_sent(&agent), ["one", "two", "three"]);
    assert_eq!(agent.driver.view().turn.map(|turn| turn.turn), Some(3));
}

/// Why: a gap in the agent's output withdraws its permission requests and
/// leaves the turn uncertain (R-2G0T3). The prompts the requests held must
/// not wait on a turn whose end may never be seen, and an uncertain turn
/// is ended here like any other, since its late answer is ignored either
/// way.
///
/// Specified: a prompt held behind a pending permission request goes as
/// soon as a gap withdraws the request, ending the uncertain turn as
/// superseded. A further prompt during that new turn goes at once too.
#[test]
fn a_gap_releases_held_prompts_and_an_uncertain_turn_takes_one() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("one")).expect("one");
    agent.line(permission_request(7));
    agent.input(prompt("two")).expect("held");
    agent.gap();
    assert_eq!(prompts_sent(&agent), ["one", "two"]);
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(agent.events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason: StopReason::Superseded,
            finished_at_ms: None,
        }
    )));
    agent.gap();
    agent.input(prompt("three")).expect("goes");
    assert_eq!(prompts_sent(&agent), ["one", "two", "three"]);
    assert_eq!(agent.driver.view().turn.map(|turn| turn.turn), Some(3));
}

/// Why: prompts delivered while the session starts wait in the queue, and
/// the initial prompt opens the first turn; an agent that takes prompts
/// mid-turn gets the waiting ones right behind it, oldest first, rather
/// than each waiting on a turn that may never end.
///
/// Specified: with an initial prompt and two prompts sent before the
/// session opened, opening sends the initial prompt and then both others
/// in the order they came, leaving turn 3 open, turns 1 and 2 finished,
/// and nothing queued. The same start to an agent that takes prompts only
/// between turns sends just the initial prompt. The turn left open, which a
/// stop then cancels, is turn 3 in the first case and the launch turn in the
/// second.
#[test]
fn prompts_held_while_the_session_starts_follow_the_initial_prompt_in_order() {
    for (adapter, expected) in [
        (&ADAPTER as &'static dyn AcpAdapter, vec!["first", "a", "b"]),
        (&BETWEEN_TURNS, vec!["first"]),
    ] {
        let mut agent = Agent::with_adapter(
            adapter,
            LaunchPlan {
                initial_prompt: Some("first".to_string()),
                ..plan()
            },
        );
        agent.begin();
        agent.answer(
            "initialize",
            json!({ "protocolVersion": 1, "agentCapabilities": {} }),
        );
        agent.input(prompt("a")).expect("held");
        agent.input(prompt("b")).expect("held");
        assert_eq!(prompts_sent(&agent), Vec::<String>::new());
        agent.answer("session/new", json!({ "sessionId": "s1" }));
        assert_eq!(prompts_sent(&agent), expected);
        assert_eq!(
            agent.driver.queued_prompts().len(),
            3 - expected.len(),
            "the rest wait for their turns"
        );
        cancel_latest_prompt(&mut agent, expected.len() as u64);
    }
}

/// Why: whether prompts go mid-turn is read back from the session's
/// meta, so a session restored from a checkpoint written before the flag
/// existed (which reads it as false) keeps queueing as it did until its
/// next start or Restart, rather than changing behavior under a viewer
/// that was told otherwise.
///
/// The old true flag still splits turns. Without either spelling
/// a prompt during the open turn stays in the queue.
#[test]
fn a_session_restored_from_before_the_flag_keeps_queueing() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("one")).expect("one");
    let mut saved = agent.driver.save();
    assert_eq!(saved["meta"]["mid_turn_behavior"], json!("split"));
    saved["meta"]
        .as_object_mut()
        .expect("meta is an object")
        .remove("mid_turn_behavior");
    saved["meta"]["mid_turn_prompts"] = json!(true);
    let split = AcpDriver::restore(&ADAPTER, saved.clone()).expect("old flag");
    assert_eq!(split.view().meta.mid_turn_behavior, MidTurnBehavior::Split);
    saved["meta"]
        .as_object_mut()
        .expect("meta is an object")
        .remove("mid_turn_prompts");
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    assert!(agent.driver.view().meta.mid_turn_behavior == MidTurnBehavior::Wait);
    agent.input(prompt("two")).expect("held");
    assert_eq!(prompts_sent(&agent), ["one"]);
    assert_eq!(agent.driver.queued_prompts().len(), 1);
}

/// Why: every held prompt is listed in each attach's snapshot (R-6A50T),
/// and the snapshot must fit the stream's message bound whatever the
/// transcript holds. Sixteen prompts at the prompt bound would not, so
/// the queue has a byte budget besides its count.
///
/// Specified: behind a running turn, large prompts queue until the next
/// one would take the queue's encoded size past `MAX_QUEUED_PROMPT_BYTES`;
/// that one is refused with the queue unchanged, well before the count
/// bound, saying the waiting prompts are too large (not that there are too
/// many), and a small prompt that still fits is accepted after it.
#[test]
fn the_prompt_queue_has_a_byte_budget() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    let prompt = |text: String| DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text,
        attachments: Vec::new(),
        recordings: Vec::new(),
        prompt_id: "prompt-1".to_string(),
    };
    agent.input(prompt("run".into())).expect("starts a turn");
    let large = "x".repeat(MAX_QUEUED_PROMPT_BYTES / 3);
    let mut queued = 0;
    let refused = loop {
        match agent.input(prompt(large.clone())) {
            Ok(()) => queued += 1,
            Err(refused) => break refused,
        }
        assert!(queued < MAX_QUEUED_PROMPTS, "the byte budget never refused");
    };
    assert!(refused.contains("too large"), "{refused}");
    assert!(!refused.contains("too many"), "{refused}");
    assert_eq!(
        queued, 2,
        "a third prompt of a third of the budget does not fit"
    );
    assert_eq!(agent.driver.queued_prompts().len(), 2);
    agent
        .input(prompt("small".into()))
        .expect("a prompt that still fits is queued");
    assert_eq!(agent.driver.queued_prompts().len(), 3);
}

/// Why: a choice's wording can say what it allows beyond the action asked
/// about ("always allow ..."). Farhelm cut a long one and left out every
/// choice past the 64th without a word, so the user could approve what they
/// were not shown (R-N40W8, R-2G0T3).
///
/// Specified: a request with 65 choices, and one with a choice whose wording
/// is 1025 bytes, are each answered cancelled at once with a warning naming
/// the cause, and never wait; one with 64 choices of 1024 bytes each waits
/// with every one of them whole and in order. That holds for the last
/// choice as for the first.
#[test]
fn a_request_with_choices_that_cannot_all_be_shown_whole_is_cancelled() {
    let choices = |count: usize, last: usize| -> Vec<Value> {
        (0..count)
            .map(|index| {
                let bytes = if index + 1 == count { last } else { 1024 };
                let name = format!("{index:<bytes$}").replace(' ', "x");
                json!({ "optionId": format!("c{index}"), "name": name, "kind": "allow_once" })
            })
            .collect()
    };
    let ask = |options: &[Value]| {
        let mut agent = idle(plan());
        agent.line(
            json!({ "jsonrpc": "2.0", "id": 70, "method": "session/request_permission",
                    "params": { "sessionId": "s1",
                                "toolCall": { "toolCallId": "t1", "title": "Run it" },
                                "options": options } }),
        );
        agent
    };
    for (options, why) in [
        (choices(65, 1024), "with more choices than Farhelm can show"),
        (
            choices(64, 1025),
            "with a choice too long for Farhelm to show",
        ),
        (
            choices(1, 1025),
            "with a choice too long for Farhelm to show",
        ),
    ] {
        let agent = ask(&options);
        assert_eq!(
            agent.sent.last().expect("an answer"),
            &json!({ "jsonrpc": "2.0", "id": 70,
                     "result": { "outcome": { "outcome": "cancelled" } } }),
            "{why}"
        );
        assert!(agent.driver.view().pending_permissions.is_empty(), "{why}");
        assert_eq!(
            agent.notices(),
            [(
                NoticeKind::Warning,
                format!(
                    "Farhelm refused a request for \"Run it\": the agent asked for permission {why}."
                )
            )]
        );
    }

    let options = choices(64, 1024);
    let agent = ask(&options);
    let pending = agent.driver.view().pending_permissions;
    let [request] = pending.as_slice() else {
        panic!("the request waits: {:?}", agent.notices());
    };
    assert_eq!(
        request
            .options
            .iter()
            .map(|option| json!(option.label))
            .collect::<Vec<_>>(),
        options
            .iter()
            .map(|option| option["name"].clone())
            .collect::<Vec<_>>()
    );
    assert!(agent.notices().is_empty(), "{:?}", agent.notices());
}

/// Allow and Reject get distinct viewer IDs even when the agent would
/// receive the same answer. Never offer such a request, or one missing
/// the name the user reads or the ID the agent needs. Explain which.
#[test]
fn unusable_permission_choices_cancel_the_whole_request() {
    for (choice, reason) in [
        (json!({"optionId":"no"}), "no name"),
        (json!({"optionId":"no","name":null}), "no name"),
        (json!({"optionId":"no","name":""}), "no name"),
        (json!({"optionId":"no","name":" \t\u{2003}"}), "no name"),
        (json!({"name":"Reject"}), "no answer to send back"),
        (
            json!({"name":"Reject","optionId":null}),
            "no answer to send back",
        ),
        (
            json!({"name":"Reject","optionId":""}),
            "no answer to send back",
        ),
        (
            json!({"name":"Reject","optionId":"yes"}),
            "two choices that send the same answer",
        ),
    ] {
        let mut agent = idle(plan());
        let mut request = permission_request(70);
        request["params"]["options"][0]["name"] = json!("Allow");
        let mut reject = choice.clone();
        reject["kind"] = json!("reject_once");
        request["params"]["options"]
            .as_array_mut()
            .unwrap()
            .push(reject);
        let sent = agent.sent.len();
        agent.line(request);
        assert_eq!(
            agent.sent[sent..],
            [json!({"jsonrpc":"2.0","id":70,
            "result":{"outcome":{"outcome":"cancelled"}}})],
            "{choice}"
        );
        assert!(agent.driver.view().pending_permissions.is_empty());
        assert!(
            !agent
                .events
                .iter()
                .any(|e| matches!(e, DirectAgentOutput::PermissionRequested(_)))
        );
        let notices = agent.notices();
        assert!(
            matches!(notices.as_slice(), [(NoticeKind::Warning, text)] if text.contains(reason)),
            "{choice}: {notices:?}"
        );
    }
}

/// Why: each permission request offered to the viewer must fit whole
/// in the snapshot (R-2G0T3), within the stream's output bound. The count
/// bound alone does not keep it there: one request may carry 64 options
/// whose labels, made of control characters, encode to six times their
/// length. A request past the byte budget must be answered at once rather
/// than held, or the agent would wait on a question no viewer can be sent.
///
/// Specified: requests whose options carry control-character labels are
/// held until the next would take the pending set's encoded size past
/// `MAX_PENDING_PERMISSION_BYTES`; that one is answered cancelled at once,
/// with a warning notice, and never becomes pending, well before the count
/// bound; an ordinary request that still fits is held after it; and a
/// saved state over the budget is refused on restore.
#[test]
fn pending_permission_requests_have_a_byte_budget() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    let label = "\u{1}".repeat(1000);
    let options: Vec<Value> = (0..16)
        .map(
            |index| json!({ "optionId": format!("o{index}"), "name": label, "kind": "allow_once" }),
        )
        .collect();
    let mut held = 0;
    loop {
        let id = format!("big-{held}");
        agent.line(
            json!({ "jsonrpc": "2.0", "id": id, "method": "session/request_permission",
            "params": { "options": options } }),
        );
        if agent.driver.view().pending_permissions.len() == held {
            assert_eq!(
                agent.sent.last().expect("an answer"),
                &json!({ "jsonrpc": "2.0", "id": id,
                         "result": { "outcome": { "outcome": "cancelled" } } })
            );
            break;
        }
        held += 1;
        assert!(
            held < MAX_PENDING_PERMISSIONS,
            "the byte budget never refused"
        );
    }
    assert!(held >= 1, "one large request fits");
    let pending: usize = agent
        .driver
        .view()
        .pending_permissions
        .iter()
        .map(|request| serde_json::to_vec(request).unwrap().len())
        .sum();
    assert!(pending <= MAX_PENDING_PERMISSION_BYTES, "{pending}");
    assert!(
        agent
            .notices()
            .iter()
            .any(|(kind, text)| *kind == NoticeKind::Warning
                && text.starts_with("Farhelm refused a request:")
                && text.ends_with("Ask the agent for smaller changes.")),
        "{:?}",
        agent.notices()
    );
    agent.line(
        json!({ "jsonrpc": "2.0", "id": "small", "method": "session/request_permission",
        "params": { "options": [ { "optionId": "yes", "name": "Yes", "kind": "allow_once" } ] } }),
    );
    assert_eq!(
        agent.driver.view().pending_permissions.len(),
        held + 1,
        "an ordinary request still fits"
    );

    let mut saved = agent.driver.save();
    let permissions = saved["permissions"]
        .as_array()
        .expect("pending requests")
        .clone();
    let first = permissions[0].clone();
    let mut over = permissions;
    while over.len() < MAX_PENDING_PERMISSIONS {
        over.push(first.clone());
    }
    saved["permissions"] = Value::Array(over);
    let Err(refused) = AcpDriver::restore(&ADAPTER, saved) else {
        panic!("a state over the byte budget is refused");
    };
    assert!(
        refused.contains("bytes of pending permission requests"),
        "{refused}"
    );
}

/// A new request can need even the space used by the first one's
/// timestamp. At the exact object sum both requests must survive whole,
/// while one byte more must refuse only the candidate and leave the old
/// wait dated (R-2G0T3).
#[test]
fn exact_approval_content_takes_precedence_over_all_pending_times() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.line(ask("first", json!({"title":"first"})));
    let mut expected = agent.driver.view().pending_permissions;
    assert_eq!(expected.len(), 1);
    let first = expected[0].clone();
    assert_eq!(first.requested_at_ms, Some(agent.now));
    expected[0].requested_at_ms = None;
    let mut second = expected[0].clone();
    second.request_id = format!("p{}", agent.driver.state.next_permission);
    second.title.clear();
    second.title = "x".repeat(
        MAX_PENDING_PERMISSION_BYTES
            - serde_json::to_vec(&expected[0]).unwrap().len()
            - serde_json::to_vec(&second).unwrap().len(),
    );
    agent.line(ask(
        "too-big",
        json!({"title":format!("{}x", second.title)}),
    ));
    assert!(answered_cancelled(&agent, "too-big"));
    assert_eq!(agent.driver.view().pending_permissions, [first]);

    agent.line(ask("fits", json!({"title":second.title})));
    expected.push(second);
    assert_eq!(agent.driver.view().pending_permissions, expected);
    assert!(!answered_cancelled(&agent, "fits"));
    let restored = AcpDriver::restore(&ADAPTER, agent.driver.save()).unwrap();
    assert_eq!(restored.view().pending_permissions, expected);
}

/// A wrapper's banner disappears when startup finishes. Even a long
/// banner must leave room for later warnings. Stray output stays
/// bounded and doesn't stop the driver refusing unsupported requests.
#[test]
fn noise_is_noticed_a_few_times_and_unknown_requests_are_refused() {
    let mut agent = Agent::new(plan());
    agent.begin();
    for _ in 0..10 {
        agent.raw(b"Welcome to the shell");
    }
    assert_eq!(
        agent.notices(),
        vec![
            (NoticeKind::CheckoutPrep, "Welcome to the shell".to_string());
            NOISE_NOTICES as usize
        ]
    );
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    agent.answer("session/new", json!({ "sessionId": "s1" }));
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    for _ in 0..=NOISE_NOTICES {
        agent.raw(b"stray line");
    }
    assert_eq!(noise_notices(&agent), NOISE_NOTICES as usize);
    assert_eq!(
        agent.notices().last(),
        Some(&(
            NoticeKind::Warning,
            "Ignored unexpected output from the agent: stray line".to_string()
        ))
    );
    agent.line(json!({ "jsonrpc": "2.0", "id": 5, "method": "fs/read_text_file", "params": {} }));
    assert_eq!(
        agent.sent.last().expect("refusal")["error"]["code"],
        json!(METHOD_NOT_FOUND)
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
}

/// Answer the latest `method` request with a line that names its id but
/// carries neither `result` nor `error`, which is not a JSON-RPC reply.
fn answer_with_neither(agent: &mut Agent, method: &str) {
    let id = agent.expect_request(method);
    agent.line(json!({ "jsonrpc": "2.0", "id": id }));
}

/// The warnings about skipped non-protocol lines among `agent`'s notices.
fn noise_notices(agent: &Agent) -> usize {
    agent
        .notices()
        .iter()
        .filter(|(kind, text)| {
            *kind == NoticeKind::Warning
                && (text.starts_with("Ignored unexpected output from the agent: ")
                    || text == "Ignored an unreadable line of output from the agent.")
        })
        .count()
}

/// Why: Guarded rests on the agent confirming its switch to an asking mode
/// before any prompt goes (R-3CZP5). A line naming the switch's request id
/// with neither a result nor an error used to count as that confirmation,
/// so a malformed reply let the initial prompt run without one.
///
/// Specified: at a Guarded start, such a line in answer to
/// `session/set_config_option` sends nothing, leaves the run starting with the
/// agent's own mode, and shows the non-protocol warning. The explicit
/// null result that follows answers the request but cannot confirm an
/// asking mode, so setup fails without sending the prompt.
#[test]
fn a_mode_reply_with_neither_result_nor_error_confirms_nothing_at_startup() {
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        initial_prompt: Some("fix the build".to_string()),
        ..plan()
    });
    agent.begin();
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    agent.answer(
        "session/new",
        json!({ "sessionId": "s1", "configOptions": [mode_option("default")] }),
    );
    let sent = agent.sent.len();
    answer_with_neither(&mut agent, "session/set_config_option");
    assert_eq!(
        agent.sent.len(),
        sent,
        "nothing goes on an incomplete reply"
    );
    let view = agent.driver.view();
    assert_eq!(view.phase, DriverPhase::Starting);
    assert_eq!(view.meta.current_mode.as_deref(), Some("default"));
    assert_eq!(noise_notices(&agent), 1);

    agent.answer("session/set_config_option", Value::Null);
    assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
    assert!(prompts_sent(&agent).is_empty());
}

/// Why: a conversation clear opens a new conversation in the agent's own
/// mode and switches it back to Guarded before held prompts go (R-BWGME,
/// R-3CZP5); an incomplete reply to that switch must not release them
/// either.
///
/// Specified: after a clear of an idle Guarded session, a prompt typed
/// meanwhile stays held when the new conversation's `session/set_config_option` is
/// answered with neither a result nor an error, with the non-protocol
/// warning shown; the real reply then sends it in the new conversation.
#[test]
fn a_mode_reply_with_neither_result_nor_error_confirms_nothing_after_a_clear() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    // The same model and effort as before the clear, so only the switch
    // back to Guarded stands between the clear and the held prompt.
    agent.expect_request("session/set_config_option");
    agent.input(prompt("after the clear")).expect("held");
    let sent = agent.sent.len();
    answer_with_neither(&mut agent, "session/set_config_option");
    assert_eq!(agent.sent.len(), sent, "the prompt still waits for Guarded");
    assert_eq!(noise_notices(&agent), 1);
    assert!(
        conversation_prompts(&agent)
            .iter()
            .all(|(conversation, _)| conversation != "s2")
    );

    confirm_auto(&mut agent);
    assert_eq!(
        conversation_prompts(&agent).last(),
        Some(&("s2".to_string(), "after the clear".to_string()))
    );
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("auto")
    );
}

/// Why: once the agent is gone nothing it asked can be answered; a viewer
/// must see the request resolved and the turn ended rather than wait
/// forever.
///
/// Specified: on end, pending requests resolve as cancelled without
/// anything sent, and the running turn finishes with an error.
#[test]
fn the_agent_ending_resolves_everything_it_was_waiting_on() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    agent.line(
        json!({ "jsonrpc": "2.0", "id": 1, "method": "session/request_permission",
        "params": { "options": [ { "optionId": "a", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    agent
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "next".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("held behind the permission request");
    let sent = agent.sent.len();
    agent.end();
    assert_eq!(agent.sent.len(), sent);
    assert!(
        !agent.events.iter().any(|event| matches!(
            event,
            DirectAgentOutput::UserPrompt { text, .. } if text == "next"
        )),
        "a prompt held when the agent ended is never shown as sent"
    );
    assert!(agent.driver.queued_prompts().is_empty());
    assert!(
        agent
            .notices()
            .iter()
            .any(|(kind, text)| *kind == NoticeKind::Warning
                && text.contains("queued prompt was not delivered")),
        "{:?}",
        agent.notices()
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(agent.driver.view().turn.is_none());
    assert!(agent.events.iter().any(|event| matches!(
        event,
        DirectAgentOutput::TurnFinished {
            stop_reason: StopReason::Error,
            ..
        }
    )));
    assert_eq!(
        agent.methods().last().map(String::as_str),
        Some("session/prompt")
    );
}

/// Why: an agent may start a tool call with no turn open, and only a turn's
/// end used to cancel running calls. Such a step then went on reading as
/// running in a session that had ended, until a Restart closed it
/// (R-MG4R6).
///
/// Specified: a call started after the turn's answer is reported cancelled,
/// once and without a finish time, when the agent ends, when it breaks its
/// protocol (the agent's end after that adds nothing), and when the setup of
/// a Guarded `/clear` fails after the new conversation started the call. A
/// call that had ended by then gets no second ending. The failed `/clear`
/// leaves the agent's process alive, so it may report the step again: that
/// one too is reported cancelled, at once.
#[test]
fn a_call_started_between_turns_ends_with_the_run() {
    let started = |id: &str| {
        json!({ "sessionUpdate": "tool_call", "toolCallId": id, "title": "Late build",
                "kind": "execute", "status": "in_progress" })
    };
    let cancelled = |events: &[DirectAgentOutput]| {
        let finishes: Vec<_> = events
            .iter()
            .filter(|event| matches!(event, DirectAgentOutput::ToolCallFinished { .. }))
            .cloned()
            .collect();
        let [
            DirectAgentOutput::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                id,
                outcome: ToolOutcome::Cancelled,
                finished_at_ms: None,
                body: None,
            },
        ] = finishes.as_slice()
        else {
            panic!("one undated cancellation: {finishes:?}");
        };
        id.clone()
    };

    for why in [SessionEnd::AgentEnded, SessionEnd::ProtocolBroken] {
        let mut agent = idle(plan());
        agent.input(prompt("go")).expect("prompt");
        agent.answer("session/prompt", json!({ "stopReason": "end_turn" }));
        assert!(agent.driver.view().turn.is_none(), "premise: no turn");
        let from = agent.events.len();
        agent.update(started("done"));
        agent.update(
            json!({ "sessionUpdate": "tool_call_update", "toolCallId": "done",
                             "status": "completed" }),
        );
        agent.update(started("late"));
        let began = tool_events(&events_since(&agent, from));
        let Some(("start", late)) = began.last() else {
            panic!("premise: the late call runs: {began:?}");
        };

        let from = agent.events.len();
        let mut out = agent.live_step();
        agent.driver.on_end(why, agent.now, &mut out);
        agent.take(out);
        assert_eq!(cancelled(&events_since(&agent, from)), *late, "{why:?}");

        let from = agent.events.len();
        agent.end();
        assert_eq!(tool_events(&events_since(&agent, from)), [], "{why:?}");
    }

    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("yolo")) }),
    );
    let from = agent.events.len();
    agent.line(json!({ "jsonrpc": "2.0", "method": "session/update",
                        "params": { "sessionId": "s2", "update": started("late") } }));
    let began = tool_events(&events_since(&agent, from));
    let [("start", late)] = began.as_slice() else {
        panic!("premise: the new conversation's call runs: {began:?}");
    };
    let from = agent.events.len();
    agent.fail("session/set_config_option", "not now");
    assert!(
        matches!(agent.driver.view().phase, DriverPhase::Failed(_)),
        "premise: the clear's setup failed the run"
    );
    assert_eq!(cancelled(&events_since(&agent, from)), *late);

    let from = agent.events.len();
    agent.line(json!({ "jsonrpc": "2.0", "method": "session/update",
                        "params": { "sessionId": "s2", "update": started("late") } }));
    let events = events_since(&agent, from);
    let Some(("start", again)) = tool_events(&events).first().cloned() else {
        panic!("premise: the failed run's agent is still heard: {events:?}");
    };
    assert_eq!(cancelled(&events), again);
}

/// Why: a `session/load` replays the earlier run's calls, and one that never
/// finishes gives the carried transcript back, which holds none of them. An
/// ending for a replayed call would name a call viewers don't have
/// (R-MG4R6, R-A6JEC).
///
/// Specified: an agent that ends while a load has replayed a running call
/// gives the carried transcript back and reports no ending for that call,
/// neither then nor when the end is told again.
#[test]
fn an_agent_ending_during_a_load_reports_no_endings_for_replayed_calls() {
    let mut agent = Agent::new(continuing(true));
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    agent.expect_request("session/load");
    let from = agent.events.len();
    agent.line(json!({ "jsonrpc": "2.0", "method": "session/update",
                       "params": { "sessionId": "c-42", "update": {
                           "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Old build",
                           "kind": "execute", "status": "in_progress" } } }));
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [("start", call(0))],
        "premise: the replayed call runs"
    );
    let from = agent.events.len();
    agent.end();
    assert_eq!(agent.rehydrate, vec![Rehydrate::Begin, Rehydrate::Failed]);
    agent.end();
    assert_eq!(tool_events(&events_since(&agent, from)), []);
}

/// Why: a checkpoint's driver state is untrusted input on restore; a blob
/// with the stream's own parts in a shape this build cannot read must cost
/// those parts, while a malformed frozen part is refused.
///
/// Specified: an unreadable `meta` restores as empty; an unknown field in
/// the frozen state is an error.
#[test]
fn restoring_reads_stream_parts_tolerantly_and_frozen_parts_strictly() {
    let agent = {
        let mut agent = Agent::new(plan());
        agent.open(
            json!({}),
            json!({ "configOptions": [mode_option("default")] }),
        );
        agent
    };
    let mut saved = agent.driver.save();
    saved["meta"] = json!({ "modes": "not a list" });
    let restored = AcpDriver::restore(&ADAPTER, saved.clone()).expect("tolerant");
    assert!(restored.view().meta.modes.is_empty());
    saved["surprise"] = json!(1);
    assert!(AcpDriver::restore(&ADAPTER, saved).is_err());
}

/// Exercise the same typed change the runtime admits after comparing
/// the viewer and revision. The driver owns native eligibility and timing.
fn live_change(
    agent: &mut Agent,
    target: farhelm_proto::direct_agent::permissions::PermissionTarget,
) -> Result<(), String> {
    use farhelm_proto::direct_agent::permissions::*;
    let mut out = agent.live_step();
    let result = agent.driver.change_permission(
        &PermissionChange {
            request: [7; 16],
            binding: PermissionBinding {
                viewer: [1; 16],
                run: [2; 16],
                conversation: 0,
                revision: 1,
            },
            target,
        },
        &agent.plan,
        &mut out,
    );
    agent.take(out);
    result
}

/// The skip flag is a launch fact. A missing or safer native report
/// cannot turn it off, and the menu cannot invent a missing Auto.
#[test]
fn live_permissions_show_startup_bypass_even_without_a_mode() {
    use farhelm_proto::direct_agent::permissions::*;
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    let offer = agent.driver.permission_offer(&agent.plan).unwrap();
    assert!(offer.summary.launch_bypass);
    assert!(offer.current.is_none());
    assert!(!offer.summary.guarded(false));
    let mut mode = mode_option("default");
    mode["options"]
        .as_array_mut()
        .unwrap()
        .retain(|o| o["value"] != "auto" && o["value"] != "yolo");
    agent.update(json!({"sessionUpdate":"config_option_update","configOptions":[mode]}));
    let offer = agent.driver.permission_offer(&agent.plan).unwrap();
    assert_eq!(
        offer
            .choices
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        ["default", "plan", "accept-edits"]
    );
    assert_eq!(offer.choices[1].risk, PermissionRisk::Unknown);
    assert_eq!(offer.choices[2].risk, PermissionRisk::Unknown);
    live_change(&mut agent, PermissionTarget::Choose("plan".into())).unwrap();
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":[mode_option("plan")]}),
    );
    let offer = agent.driver.permission_offer(&agent.plan).unwrap();
    assert_eq!(offer.current.as_deref(), Some("plan"));
    assert!(offer.summary.launch_bypass);
    assert!(!offer.summary.guarded(false));
}

/// A lost response can leave the process unrestricted. No sender can
/// queue a prompt while waiting and a retired reply cannot confirm a pick.
#[test]
fn live_permissions_never_infer_a_bypass_from_silence() {
    use farhelm_proto::direct_agent::permissions::*;
    for outcome in ["stop", "gap", "bare", "exit"] {
        let mut agent = idle(LaunchPlan {
            guarded: true,
            ..plan()
        });
        live_change(&mut agent, PermissionTarget::Choose("yolo".into())).unwrap();
        let id = agent.expect_request("session/set_config_option");
        let offer = agent.driver.permission_offer(&agent.plan).unwrap();
        assert!(offer.summary.pending_elevation);
        assert_eq!(offer.pending.unwrap().request, [7; 16]);
        assert!(agent.input(prompt("wait")).is_err());
        assert!(agent.driver.state.queued.is_empty());
        assert!(agent.input(DirectAgentInput::NewConversation).is_err());
        assert!(live_change(&mut agent, PermissionTarget::Choose("plan".into())).is_err());
        agent.events.clear();
        match outcome {
            "stop" => agent
                .input(DirectAgentInput::Stop {
                    target: StopTarget::Pending {
                        id: id.as_u64().unwrap(),
                    },
                })
                .unwrap(),
            "gap" => agent.gap(),
            "exit" => agent.end(),
            _ => agent.answer("session/set_config_option", json!({})),
        }
        assert!(!warnings(&agent).is_empty());
        agent.line(
            json!({"jsonrpc":"2.0","id":id,"result":{"configOptions":[mode_option("yolo")]}}),
        );
        let offer = agent.driver.permission_offer(&agent.plan).unwrap();
        assert!(offer.pending.is_none());
        assert!(offer.current.is_none());
        assert!(offer.summary.possible_bypass);
        assert!(!offer.summary.observed_unrestricted);
        assert!(!offer.summary.guarded(false));
        let restored = AcpDriver::restore(&ADAPTER, agent.driver.save()).unwrap();
        assert!(
            restored
                .permission_offer(&agent.plan)
                .unwrap()
                .summary
                .possible_bypass
        );
    }
}

/// A reply can remove the very mode whose confirmation we need. Keep
/// the name from the menu that offered it, without inferring a switch
/// or putting a retired choice back in the live menu.
#[test]
fn a_live_switch_names_the_requested_mode_after_the_reply_withdraws_it() {
    use farhelm_proto::direct_agent::permissions::PermissionTarget;
    let mut agent = idle(plan());
    live_change(&mut agent, PermissionTarget::Choose("accept-edits".into())).unwrap();
    agent.expect_request("session/set_config_option");
    agent.events.clear();
    agent.answer("session/set_config_option", json!({"configOptions": []}));
    assert!(agent.driver.view().meta.modes.is_empty());
    assert_eq!(agent.driver.view().meta.current_mode, None);
    assert_eq!(
        warnings(&agent),
        [
            "The agent accepted the request for mode Accept edits but didn't confirm which mode is active."
        ]
    );
}

/// A refusal leaves the old setting intact. A different current value
/// is evidence of that value alone, even when the RPC succeeded.
#[test]
fn live_permissions_distinguish_refusal_conflict_and_wrong_session() {
    use farhelm_proto::direct_agent::permissions::PermissionTarget;
    for outcome in ["refused", "conflict", "other session"] {
        let mut agent = idle(LaunchPlan {
            guarded: true,
            ..plan()
        });
        let previous = agent.driver.permission_offer(&agent.plan).unwrap().current;
        live_change(&mut agent, PermissionTarget::Choose("plan".into())).unwrap();
        agent.events.clear();
        let expected = match outcome {
            "refused" => {
                agent.fail("session/set_config_option", "policy refused");
                previous
            }
            "conflict" => {
                agent.answer(
                    "session/set_config_option",
                    json!({"configOptions":[mode_option("accept-edits")]}),
                );
                Some("accept-edits".to_string())
            }
            _ => {
                agent.answer(
                    "session/set_config_option",
                    json!({"sessionId":"other","configOptions":[mode_option("plan")]}),
                );
                None
            }
        };
        let offer = agent.driver.permission_offer(&agent.plan).unwrap();
        assert_eq!(offer.current, expected);
        assert!(offer.pending.is_none());
        assert!(!warnings(&agent).is_empty());
    }
}

/// Losing a report before the first selection is different from
/// adopting an old build that never validated the menu.
#[test]
fn live_permissions_keep_uncertainty_before_the_first_pick() {
    for gap in [false, true] {
        let mut agent = idle(LaunchPlan {
            guarded: true,
            ..plan()
        });
        if gap {
            agent.gap();
        } else {
            let mut bad = mode_option("auto");
            bad["options"][1]["value"] = json!("default");
            agent.update(json!({"sessionUpdate":"config_option_update","configOptions":[bad]}));
        }
        let driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).unwrap();
        let offer = driver
            .permission_offer(&agent.plan)
            .expect("show uncertainty");
        assert!(offer.current.is_none() && offer.unavailable.is_some());
        assert!(!offer.summary.guarded(false));
        agent.driver = driver;
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("loss alone does not require restoration");
    }
}

/// A report can name a new mode while withdrawing its usable choices.
/// That mode cannot authorize a pick, but it still affects what clear
/// would restore. A second malformed report must not erase the warning.
#[test]
fn live_permissions_change_and_lose_the_menu_together() {
    for guarded in [true, false] {
        for mode in ["plan", "yolo"] {
            let mut agent = idle(LaunchPlan { guarded, ..plan() });
            let mut bad = mode_option(mode);
            bad["options"][1]["value"] = json!("default");
            for _ in 0..2 {
                agent.update(
                    json!({"sessionUpdate":"config_option_update","configOptions":[bad.clone()]}),
                );
                let offer = agent.driver.permission_offer(&agent.plan).unwrap();
                assert!(offer.current.is_none() && offer.unavailable.is_some());
                assert!(offer.restore_on_clear.is_some());
                assert!(agent.input(DirectAgentInput::NewConversation).is_err());
            }
        }
    }
}

/// Keep the in-flight request readable across adoption. The saved
/// opening mode governs clear even after the agent switches to Plan.
#[test]
fn live_permissions_pin_pending_checkpoint() {
    use farhelm_proto::direct_agent::permissions::PermissionTarget::Choose;
    let mut agent = idle(LaunchPlan {
        guarded: false,
        ..plan()
    });
    live_change(&mut agent, Choose("plan".into())).unwrap();
    let mut saved = agent.driver.save();
    let frozen = json!({"valid":true, "observed":false, "possible":false,
        "opening":"default", "request":[7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7], "changed":false});
    assert_eq!(saved["live_modes"], frozen);
    saved["live_modes"] = frozen;
    agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":[mode_option("plan")]}),
    );
    let offer = agent.driver.permission_offer(&agent.plan).unwrap();
    assert_eq!(offer.restore_on_clear.unwrap().id, "default");
    assert!(offer.pending.is_none() && offer.summary.launch_bypass);
}

/// A change reported independently of a click still needs disclosure.
/// Returning to the opening policy removes the need for special consent.
#[test]
fn live_permissions_compare_clear_with_the_launch_policy() {
    use farhelm_proto::direct_agent::permissions::PermissionTarget::*;
    for guarded in [true, false] {
        let mut agent = idle(LaunchPlan { guarded, ..plan() });
        let launch = if guarded { "auto" } else { "default" };
        agent.update(mode_update("plan"));
        let offer = agent.driver.permission_offer(&agent.plan).unwrap();
        assert_eq!(offer.restore_on_clear.unwrap().id, launch);
        assert!(agent.input(DirectAgentInput::NewConversation).is_err());
        live_change(&mut agent, Choose(launch.into())).unwrap();
        agent.answer(
            "session/set_config_option",
            json!({"configOptions":[mode_option(launch)]}),
        );
        assert!(
            agent
                .driver
                .permission_offer(&agent.plan)
                .unwrap()
                .restore_on_clear
                .is_none()
        );
        agent.input(DirectAgentInput::NewConversation).unwrap();
    }
}

/// The disclosure authorizes restoration for one conversation only, and
/// never while the agent is busy. Losing the list of modes stops picks. It
/// must not stop the clear too, or the user has no way out but Restart. The
/// new conversation still has to confirm its asking mode.
#[test]
fn live_permissions_restore_on_an_idle_clear_even_without_a_menu() {
    use farhelm_proto::direct_agent::permissions::PermissionTarget::*;
    for outcome in ["invalid", "lost", "busy", "refused", "success", "missing"] {
        let mut agent = idle(LaunchPlan {
            guarded: true,
            ..plan()
        });
        live_change(&mut agent, Choose("plan".into())).unwrap();
        agent.answer(
            "session/set_config_option",
            json!({"configOptions":[mode_option("plan")]}),
        );
        let offer = agent.driver.permission_offer(&agent.plan).unwrap();
        assert_eq!(offer.restore_on_clear.unwrap().id, "auto");
        assert!(agent.input(DirectAgentInput::NewConversation).is_err());
        match outcome {
            "invalid" => {
                let mut bad = mode_option("plan");
                bad["options"][1]["value"] = json!("default");
                agent.update(json!({"sessionUpdate":"config_option_update","configOptions":[bad]}));
            }
            "lost" => agent.gap(),
            "busy" => agent.input(prompt("working")).unwrap(),
            _ => {}
        }
        if matches!(outcome, "invalid" | "lost") {
            let offer = agent.driver.permission_offer(&agent.plan).unwrap();
            assert!(offer.unavailable.is_some() && offer.can_restore());
            assert!(live_change(&mut agent, Choose("auto".into())).is_err());
        }
        if outcome == "busy" {
            let offer = agent.driver.permission_offer(&agent.plan).unwrap();
            assert!(offer.clear_unavailable.unwrap().contains("still working"));
            let before = agent.sent.len();
            assert!(live_change(&mut agent, RestoreOnClear).is_err());
            assert!(agent.input(DirectAgentInput::NewConversation).is_err());
            assert_eq!(agent.sent.len(), before);
            continue;
        }
        live_change(&mut agent, RestoreOnClear).unwrap();
        if outcome == "refused" {
            agent.fail("session/new", "unavailable");
            assert_eq!(
                agent
                    .driver
                    .permission_offer(&agent.plan)
                    .unwrap()
                    .current
                    .as_deref(),
                Some("plan")
            );
            continue;
        }
        agent.answer(
            "session/new",
            json!({"sessionId":"s2","configOptions":[mode_option("plan")]}),
        );
        assert_eq!(agent.sent.last().unwrap()["params"]["value"], "auto");
        if outcome == "missing" {
            agent.answer("session/set_config_option", json!({}));
            assert!(agent.input(prompt("must not escape")).is_err());
            assert!(!warnings(&agent).is_empty());
        } else {
            confirm_auto(&mut agent);
            let offer = agent.driver.permission_offer(&agent.plan).unwrap();
            assert_eq!(offer.current.as_deref(), Some("auto"));
            assert!(offer.restore_on_clear.is_none());
        }
    }
}

// ---- A fresh conversation (`/clear`) ---------------------------------------------------

/// An agent past its launch and idle in conversation `s1`. It advertises
/// `session/resume` (so the conversation is reported for capture), the
/// modes of [`mode_option`] and the options of [`config`], and every launch step
/// `plan` asks for (Guarded's mode, the model and effort, the initial
/// prompt's turn) is answered.
fn idle(plan: LaunchPlan) -> Agent {
    idle_in(plan, mode_option("default"))
}

/// Supply the whole mode option at opening. An update after opening
/// would count as a switch and could latch YOLO before the test starts.
fn idle_in(plan: LaunchPlan, modes: Value) -> Agent {
    let mut agent = Agent::new(plan);
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "sessionCapabilities": { "resume": {} } } }),
    );
    agent.answer(
        "session/new",
        json!({ "sessionId": "s1", "configOptions": with_mode(config(), modes) }),
    );
    // Each launch step is sent once the one before it is answered, so the
    // last message is the one waiting; a step answered with nothing sent
    // after it was the last.
    loop {
        let before = agent.sent.len();
        let method = agent.sent.last().expect("opened")["method"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        match method.as_str() {
            "session/set_config_option"
                if agent.sent.last().unwrap()["params"]["configId"] == "mode" =>
            {
                confirm_auto(&mut agent)
            }
            "session/set_config_option" => agent.answer(&method, json!({})),
            "session/prompt" => agent.answer(&method, json!({ "stopReason": "end_turn" })),
            _ => break,
        }
        if agent.sent.len() == before {
            break;
        }
    }
    let view = agent.driver.view();
    assert_eq!(
        view.phase,
        DriverPhase::Ready,
        "premise: the launch is done"
    );
    assert!(view.turn.is_none(), "premise: no turn runs");
    agent
}

/// [`config`] with the model and the reasoning effort currently `model` and
/// `thinking`.
fn config_at(model: &str, thinking: &str) -> Value {
    let mut config = config();
    config[0]["currentValue"] = json!(model);
    config[1]["currentValue"] = json!(thinking);
    config
}

/// Every `session/prompt` the driver sent, as (session ID, text).
fn conversation_prompts(agent: &Agent) -> Vec<(String, String)> {
    agent
        .sent
        .iter()
        .filter(|message| message["method"] == "session/prompt")
        .map(|message| {
            (
                message["params"]["sessionId"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                message["params"]["prompt"][0]["text"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
            )
        })
        .collect()
}

/// The methods the driver sent from its `nth` `session/new` on (0 is the
/// launch's own).
fn methods_from_new(agent: &Agent, nth: usize) -> Vec<String> {
    let methods = agent.methods();
    let at = methods
        .iter()
        .enumerate()
        .filter(|(_, method)| *method == "session/new")
        .nth(nth)
        .map(|(index, _)| index)
        .unwrap_or_else(|| panic!("session/new number {nth}: {methods:?}"));
    methods[at..].to_vec()
}

/// Why: `/clear` used to throw away every waiting prompt on a busy agent
/// and leave the conversation open. It starts a new conversation or does
/// nothing at all (R-BWGME, R-QHC43), and the user has to learn from the
/// refusal how to get past it.
///
/// Specified: a clear is refused while the agent starts, during a turn with
/// a prompt waiting behind it, while a permission request waits, while a
/// setting change is unanswered, while a prompt waits on an idle agent (as
/// after a restore), while another clear waits for its conversation, and
/// after the run failed. Each refusal names what is in the way and, on a
/// ready agent, the key that gets past it. Nothing reaches the agent, no
/// event is shown, and the driver's whole saved state, the queue included,
/// is what it was. The same with a form is
/// `questions::a_waiting_form_keeps_its_conversation_and_settings`.
#[test]
fn a_clear_is_refused_unless_the_session_is_idle_and_ready() {
    let mut starting = Agent::new(plan());
    starting.begin();
    starting
        .input(prompt("waiting"))
        .expect("held during launch");
    assert_eq!(starting.driver.queued_prompts().len(), 1);
    refuses_a_clear(&mut starting, "the agent's session is not ready");

    let working = "the agent is still working. Press Escape until it stops, then try again.";
    let mut turn = Agent::with_adapter(&BETWEEN_TURNS, plan());
    turn.open(json!({ "loadSession": true }), json!({}));
    turn.input(prompt("go")).expect("a turn");
    turn.input(prompt("next")).expect("queued");
    assert_eq!(turn.driver.queued_prompts().len(), 1);
    refuses_a_clear(&mut turn, working);

    let mut asking = idle(plan());
    asking.line(permission_request(70));
    assert_eq!(asking.driver.view().pending_permissions.len(), 1);
    refuses_a_clear(
        &mut asking,
        "the agent is waiting for permission. Answer the request or press Escape, then try again.",
    );

    let mut changing = idle(plan());
    changing
        .input(DirectAgentInput::SetConfigOption {
            option_id: "model".to_string(),
            value: "pro".to_string(),
        })
        .expect("a setting change");
    refuses_a_clear(
        &mut changing,
        "the agent has not confirmed a setting yet. Try again, or press Escape to stop waiting.",
    );

    refuses_a_clear(&mut idle_with_queued_prompt(), working);

    let mut clearing = idle(plan());
    clearing
        .input(DirectAgentInput::NewConversation)
        .expect("the first clear");
    clearing.input(prompt("after it")).expect("held");
    refuses_a_clear(
        &mut clearing,
        "a new conversation is already being started. Press Escape to stop waiting.",
    );

    let mut failed = Agent::new(plan());
    failed.begin();
    failed.fail("initialize", "no");
    refuses_a_clear(&mut failed, "the agent's session is not open");
}

/// Check that a `/clear` is refused with exactly `why` and changes nothing:
/// nothing sent, shown or saved differently.
fn refuses_a_clear(agent: &mut Agent, why: &str) {
    let sent = agent.sent.len();
    let before = agent.driver.save();
    let events = agent.events.len();
    let error = agent
        .input(DirectAgentInput::NewConversation)
        .expect_err("refused");
    assert_eq!(error, why);
    assert_eq!(agent.sent.len(), sent, "nothing reached the agent");
    assert_eq!(agent.driver.save(), before);
    assert_eq!(agent.events.len(), events);
}

/// Why: Escape can't give up on a Guarded clear whose new conversation has
/// opened (R-BWGME), so the refusal must not send the user to Escape. It
/// names what does end it: Restart, or Stop where Restart isn't offered
/// (R-3XDE5). Restart is refused while the clear holds prompts, so with one
/// waiting the user is told to take it back first.
///
/// Specified: with a Guarded clear setting up `s2`, a second clear is
/// refused with that sentence, without and then with a prompt waiting. An
/// agent that can continue a conversation gets Restart named, one that
/// can't gets Stop.
#[test]
fn a_clear_over_a_guarded_one_being_set_up_names_the_way_out() {
    let unfinished = "the agent has not finished setting up the new conversation. ";
    for (resumes, alone, waiting) in [
        (
            true,
            "If it doesn't finish, use Restart.",
            "If it doesn't finish, take the queued prompts back with Escape, then use Restart.",
        ),
        (
            false,
            "If it doesn't finish, use Stop.",
            "If it doesn't finish, take the queued prompts back with Escape to keep them, then use Stop.",
        ),
    ] {
        let mut agent = idle(LaunchPlan {
            guarded: true,
            ..plan()
        });
        agent.driver.state.continues_none = !resumes;
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
        );
        refuses_a_clear(&mut agent, &format!("{unfinished}{alone}"));
        agent.input(prompt("held")).expect("held");
        refuses_a_clear(&mut agent, &format!("{unfinished}{waiting}"));
    }
}

/// Why: the triage of `trailing-clear-setting-reply-lost`. A `/clear` is
/// refused while a mode or setting change waits for its answer, and lost
/// output can hold that answer; the change then waited for good, and every
/// `/clear` was refused for the rest of the run (R-2G0T3, R-BWGME).
///
/// Spec: idle and ready, with a model change and a mode change sent and
/// unanswered, lost output shows one warning that their outcome is unknown,
/// and a `/clear` then opens a new conversation (`session/new` goes out).
/// The model change's late answer, arriving while the clear opens, changes
/// nothing the viewers see, and the clear completes on its own answer: an
/// agent opening `s2` in the mode, model and effort shown leaves nothing
/// to carry over, so nothing more is sent and the driver is ready again.
#[test]
fn a_clear_goes_ahead_after_lost_output_takes_a_setting_answer() {
    let mut agent = idle(plan());
    agent
        .input(DirectAgentInput::SetConfigOption {
            option_id: "model".to_string(),
            value: "pro".to_string(),
        })
        .expect("a setting change");
    let late = agent.expect_request("session/set_config_option");
    agent
        .input(DirectAgentInput::SetMode {
            mode_id: "auto".to_string(),
        })
        .expect("a mode change");
    agent.expect_request("session/set_config_option");
    let refusal = agent
        .input(DirectAgentInput::NewConversation)
        .expect_err("the premise: a clear waits for the changes' answers");
    assert!(refusal.contains("not confirmed a setting"), "{refusal}");
    agent.events.clear();
    agent.gap();
    assert_eq!(
        warnings(&agent),
        [
            "Some of the agent's output was lost, so Farhelm cannot tell whether the agent made these changes: \
             setting model to Pro, setting permissions to Auto"
        ],
        "one warning naming both changes"
    );
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("the clear goes ahead");
    agent.expect_request("session/new");
    agent.events.clear();
    agent.line(json!({ "jsonrpc": "2.0", "id": late, "result": { "configOptions": [] } }));
    assert!(
        agent.events.is_empty(),
        "the late answer is ignored: {:?}",
        agent.events
    );
    let sent = agent.sent.len();
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    // `phase()` reports a clear still running as ready too, so the clear's
    // own phase is what shows it finished.
    assert_eq!(agent.driver.state.phase, Phase::Ready);
    assert_eq!(agent.sent.len(), sent, "nothing left to carry over");
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
}

/// Why: R-3CZP5's YOLO latch fires whether the agent or the user changed
/// the mode. Lost output retires a waiting switch and its answer is then
/// ignored, though the agent may well have made it: a switch not yet
/// written is still written, and a reconnect replays the answer after the
/// gap. Ignoring a switch to a mode that does not ask would leave the
/// session showing an asking mode, unlatched, while the agent runs without
/// asking (R-2G0T3).
///
/// Spec: idle in `default`, with a switch to `yolo` (a bypass mode) sent and
/// unanswered, lost output warns that the switch's outcome is unknown and
/// that `yolo` is shown as current because it does not ask, shows `yolo` as
/// the current mode and latches; the agent's late answer adds nothing, and
/// the latch survives a checkpoint round trip and a supervisor restart,
/// which keeps it only while the recorded mode does not ask. Opened in
/// `yolo` (unlatched), retired switches to `default` and back to `yolo`
/// latch, as their answers would have, with both warnings; a retired
/// switch to `yolo` alone changes nothing and gets only the first. From
/// `default`, retired switches to `yolo` and then `default` show `yolo`,
/// the last switch that does not ask, and latch. A retired switch to the
/// asking mode `auto`, cut off before it was even written (the gap's
/// unsent protocol traffic), still gets the one warning, and leaves the
/// mode and the latch as they were.
#[test]
fn a_retired_switch_to_a_mode_that_does_not_ask_counts_as_made() {
    let mut agent = idle(plan());
    let view = agent.driver.view();
    assert_eq!(
        view.meta.current_mode.as_deref(),
        Some("default"),
        "the premise: an asking mode"
    );
    assert!(!view.yolo_latched, "the premise: not latched");
    agent
        .input(DirectAgentInput::SetMode {
            mode_id: "yolo".to_string(),
        })
        .expect("a mode change");
    let late = agent.expect_request("session/set_config_option");
    agent.events.clear();
    agent.gap();
    assert_eq!(
        warnings(&agent),
        [
            "Some of the agent's output was lost, so Farhelm cannot tell whether the agent made this change: \
             setting permissions to Bypass permissions",
            "Farhelm treats mode Bypass permissions as current in case the agent switched. \
             It may bypass permission checks.",
        ]
    );
    let view = agent.driver.view();
    assert_eq!(view.meta.current_mode.as_deref(), Some("yolo"));
    assert!(
        view.yolo_latched,
        "a switch that may have been made latches"
    );
    agent.events.clear();
    agent.line(json!({ "jsonrpc": "2.0", "id": late, "result": {} }));
    assert!(
        agent.events.is_empty(),
        "the late answer is ignored: {:?}",
        agent.events
    );
    let mut restarted = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
    restarted.after_supervisor_restart();
    assert!(
        restarted.view().yolo_latched,
        "the shown mode does not ask, so a supervisor restart keeps the latch"
    );

    let mut back = idle_in(plan(), mode_option("yolo"));
    let view = back.driver.view();
    assert_eq!(
        view.meta.current_mode.as_deref(),
        Some("yolo"),
        "the premise: opened in a mode that does not ask"
    );
    assert!(
        !view.yolo_latched,
        "the premise: an opening mode latches nothing"
    );
    for mode_id in ["default", "yolo"] {
        back.input(DirectAgentInput::SetMode {
            mode_id: mode_id.to_string(),
        })
        .expect("a mode change");
        back.expect_request("session/set_config_option");
    }
    back.events.clear();
    back.gap();
    assert_eq!(
        warnings(&back),
        [
            "Some of the agent's output was lost, so Farhelm cannot tell whether the agent made these changes: \
             setting permissions to Default, setting permissions to Bypass permissions",
            "Farhelm treats mode Bypass permissions as current in case the agent switched. \
             It may bypass permission checks.",
        ]
    );
    let view = back.driver.view();
    assert_eq!(view.meta.current_mode.as_deref(), Some("yolo"));
    assert!(view.yolo_latched, "out of `yolo` and back latches");

    let mut same = idle_in(plan(), mode_option("yolo"));
    same.input(DirectAgentInput::SetMode {
        mode_id: "yolo".to_string(),
    })
    .expect("a mode change");
    same.expect_request("session/set_config_option");
    same.events.clear();
    same.gap();
    assert_eq!(
        warnings(&same),
        [
            "Some of the agent's output was lost, so Farhelm cannot tell whether the agent made this change: \
          setting permissions to Bypass permissions"
        ],
        "a switch to the mode shown changes nothing to warn about"
    );
    let view = same.driver.view();
    assert_eq!(view.meta.current_mode.as_deref(), Some("yolo"));
    assert!(
        !view.yolo_latched,
        "no switch out of the opening mode, so no latch"
    );

    let mut there_and_back = idle(plan());
    for mode_id in ["yolo", "default"] {
        there_and_back
            .input(DirectAgentInput::SetMode {
                mode_id: mode_id.to_string(),
            })
            .expect("a mode change");
        there_and_back.expect_request("session/set_config_option");
    }
    there_and_back.events.clear();
    there_and_back.gap();
    assert_eq!(warnings(&there_and_back).len(), 2, "both warnings");
    let view = there_and_back.driver.view();
    assert_eq!(
        view.meta.current_mode.as_deref(),
        Some("yolo"),
        "the last switch that does not ask is shown, in case only it was made"
    );
    assert!(view.yolo_latched);

    let mut asking = idle(plan());
    asking
        .input(DirectAgentInput::SetMode {
            mode_id: "auto".to_string(),
        })
        .expect("a mode change");
    asking.expect_request("session/set_config_option");
    asking.events.clear();
    let mut out = Effects::default();
    asking.driver.on_gap(
        &[OutboundKind::Protocol],
        &asking.plan,
        asking.now,
        &mut out,
    );
    asking.take(out);
    assert_eq!(
        warnings(&asking),
        [
            "Some of the agent's output was lost, so Farhelm cannot tell whether the agent made this change: \
          setting permissions to Auto"
        ]
    );
    let view = asking.driver.view();
    assert_eq!(view.meta.current_mode.as_deref(), Some("default"));
    assert!(!view.yolo_latched);
}

/// Why: a stdout line dropped past 4 MiB is lost output unless it starts as
/// a notification (R-2G0T3), and it reaches the driver by its own path
/// (`on_dropped`), so the retirement must follow it there: a dropped answer
/// to a setting change would otherwise refuse every later `/clear`. A
/// dropped notification answers nothing, so a change waiting then must stay.
///
/// Spec: idle and ready with a model change sent and unanswered, a dropped
/// line that starts as a notification leaves the change waiting (a `/clear`
/// is still refused); a dropped line that starts as a reply retires it with
/// the warning, and a `/clear` then goes ahead.
#[test]
fn a_dropped_reply_retires_a_setting_change_and_a_dropped_notification_does_not() {
    let mut agent = idle(plan());
    agent
        .input(DirectAgentInput::SetConfigOption {
            option_id: "model".to_string(),
            value: "pro".to_string(),
        })
        .expect("a setting change");
    agent.expect_request("session/set_config_option");
    agent.events.clear();
    agent.dropped(DROPPED_UPDATE);
    assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
    let refusal = agent
        .input(DirectAgentInput::NewConversation)
        .expect_err("a dropped notification leaves the change waiting");
    assert!(refusal.contains("not confirmed a setting"), "{refusal}");
    agent.dropped(br#"{"jsonrpc":"2.0","id":7,"result":{"configOptions":["#);
    assert_eq!(
        warnings(&agent),
        [
            "Some of the agent's output was lost, so Farhelm cannot tell whether the agent made this change: \
          setting model to Pro"
        ]
    );
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("the clear goes ahead");
    agent.expect_request("session/new");
}

/// A restore can leave an idle agent with a nonempty queue. In a live
/// session a prompt arriving while idle would go straight to the agent.
fn idle_with_queued_prompt() -> Agent {
    let mut agent = idle(LaunchPlan {
        initial_prompt: Some("first".into()),
        ..plan()
    });
    let mut saved = agent.driver.save();
    saved["queued"] = json!([{ "text": "same", "attachments": ["/old"] }]);
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    assert_eq!(agent.driver.queued_prompts().len(), 1);
    assert_eq!(agent.driver.phase(), DriverPhase::Ready);
    assert!(agent.driver.view().turn.is_none());
    agent
}

/// Why: a refused `/clear` must cost the user nothing (R-QHC43), so what
/// waited still goes to the agent, in the conversation it was written for
/// and once.
///
/// Specified: with a turn open and a prompt waiting behind it, a clear is
/// refused. The turn runs on, and when it ends the prompt goes to the same
/// conversation. Once that turn is over too, a clear opens a new one.
#[test]
fn a_prompt_waiting_at_a_refused_clear_still_goes_to_the_agent() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({ "loadSession": true }), json!({}));
    agent.input(prompt("busy")).expect("turn");
    let turn = agent.driver.view().turn.expect("active turn");
    agent.input(prompt("waiting")).expect("queued");
    agent
        .input(DirectAgentInput::NewConversation)
        .expect_err("refused");
    assert_eq!(agent.driver.view().turn, Some(turn));
    agent.answer("session/prompt", json!({ "stopReason": "end_turn" }));
    assert_eq!(
        conversation_prompts(&agent),
        [
            ("s1".into(), "busy".into()),
            ("s1".into(), "waiting".into())
        ]
    );
    agent.answer("session/prompt", json!({ "stopReason": "end_turn" }));
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("nothing is in the way");
    agent.expect_request("session/new");
}

/// Why: `/clear` must start the agent over on a fresh conversation without
/// becoming a second launch: the initial prompt was the launch's first turn
/// (R-W7G0Z, R-JE2Q9) and must never run again, the Farhelm instructions
/// must reach the new conversation as they reached the first (R-ANJE2,
/// R-C30Z4), what the old conversation advertised must not linger in the
/// new one, and Restart must resume the conversation the user now has
/// (R-K32D7, R-A6JEC), while an agent that can continue none still reports
/// none (R-3XDE5).
///
/// Specified: an idle session's clear sends one `session/new` with the
/// launch's working directory, no MCP servers and the instructions
/// `_meta`, exactly as the launch's; until the agent answers, the
/// conversation reported is still the old one, nothing tells the runtime to
/// start a fresh transcript, and a prompt sent is held. The answer naming
/// `s2` tells the runtime once to start a fresh transcript, makes `s2` the
/// conversation reported, empties the plan, the advertised commands and
/// the open tool calls, and sends the held prompt to `s2` with no
/// configure step before it (nothing differs to apply) and never the
/// initial prompt again; an update for the old conversation is ignored
/// afterwards. An agent that advertised no way to continue a conversation
/// reports none before or after its clear, and is still known to continue
/// none.
#[test]
fn a_clear_opens_a_fresh_conversation_without_a_second_startup() {
    let mut agent = idle(LaunchPlan {
        initial_prompt: Some("fix the build".to_string()),
        ..plan()
    });
    agent.update(json!({ "sessionUpdate": "plan", "entries": [
        { "content": "Edit lib.rs", "status": "in_progress" } ] }));
    agent.update(json!({ "sessionUpdate": "available_commands_update",
                         "availableCommands": [ { "name": "review" } ] }));
    // A tool call the agent reports after its turn ended stays open.
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "late",
                         "title": "Late read", "kind": "read" }));
    let view = agent.driver.view();
    assert_eq!(view.plan.len(), 1, "premise");
    assert_eq!(view.meta.commands.len(), 1, "premise");
    assert_eq!(
        agent
            .driver
            .state
            .calls
            .iter()
            .filter(|c| c.running)
            .count(),
        1,
        "premise"
    );
    assert_eq!(view.conversation.as_deref(), Some("s1"), "premise");
    let launch_new = agent
        .sent
        .iter()
        .find(|message| message["method"] == "session/new")
        .cloned()
        .expect("the launch's session/new");

    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    let new = agent.sent.last().cloned().expect("session/new");
    assert_eq!(new["method"], "session/new");
    assert_eq!(new["params"], launch_new["params"]);
    assert!(new["params"].get("sessionId").is_none(), "{new}");
    let view = agent.driver.view();
    assert_eq!(view.phase, DriverPhase::Ready, "the session stays Idle");
    assert_eq!(view.conversation.as_deref(), Some("s1"));
    assert_eq!(agent.fresh_transcripts, 0, "nothing cleared yet");
    agent
        .input(prompt("first of the new"))
        .expect("held for the new conversation");
    assert_eq!(agent.sent.last(), Some(&new), "the prompt waits");
    assert_eq!(agent.driver.queued_prompts().len(), 1);

    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    assert_eq!(agent.fresh_transcripts, 1);
    let view = agent.driver.view();
    assert_eq!(view.conversation.as_deref(), Some("s2"));
    assert!(view.plan.is_empty(), "{:?}", view.plan);
    assert!(view.meta.commands.is_empty(), "{:?}", view.meta.commands);
    assert!(agent.driver.state.calls.is_empty());
    assert_eq!(view.phase, DriverPhase::Ready);
    assert_eq!(
        methods_from_new(&agent, 1),
        vec!["session/new", "session/prompt"],
        "nothing to configure before the held prompt"
    );
    assert_eq!(
        conversation_prompts(&agent),
        vec![
            ("s1".to_string(), "fix the build".to_string()),
            ("s2".to_string(), "first of the new".to_string()),
        ],
        "the initial prompt ran once, in the launch's conversation"
    );
    agent.update(json!({ "sessionUpdate": "plan", "entries": [
        { "content": "the old conversation's", "status": "pending" } ] }));
    assert!(agent.driver.view().plan.is_empty(), "s1 is no longer ours");

    let mut none = Agent::new(plan());
    none.open(json!({}), json!({}));
    assert_eq!(none.driver.view().conversation, None, "premise");
    none.input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    none.answer("session/new", json!({ "sessionId": "s2" }));
    assert_eq!(none.fresh_transcripts, 1);
    let view = none.driver.view();
    assert_eq!(view.conversation, None);
    assert!(view.continues_no_conversation);
}

/// Why: `/clear` and mid-turn prompts landed separately, and a clear
/// resets parts of the session's advertised meta (its commands and current
/// mode) for the new conversation, while the mid-turn flag is written only
/// when the launch's session opens. A
/// clear that dropped the flag would silently put the agent back to
/// queueing behind a turn a background command holds open (R-S4ME6), and
/// one that sent held prompts at once would let them reach the new
/// conversation before Guarded and its carried settings apply (R-BWGME).
///
/// Specified: for an agent that takes prompts mid-turn, a prompt sent while
/// the fresh conversation is being opened still waits for it; once the
/// agent names the new conversation the session's meta still says it takes
/// prompts mid-turn, and a prompt during the new conversation's turn goes
/// to the agent at once, in the new conversation.
#[test]
fn a_clear_keeps_prompts_going_mid_turn_in_the_new_conversation() {
    let mut agent = idle(plan());
    assert!(
        agent.driver.view().meta.mid_turn_behavior == MidTurnBehavior::Split,
        "premise"
    );
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent
        .input(prompt("held for the new one"))
        .expect("held while clearing");
    assert_eq!(agent.sent.last().expect("sent")["method"], "session/new");
    assert_eq!(agent.driver.queued_prompts().len(), 1, "the prompt waits");

    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    assert!(
        agent.driver.view().meta.mid_turn_behavior == MidTurnBehavior::Split,
        "the new conversation still takes prompts mid-turn"
    );
    assert_eq!(
        agent.driver.view().turn.map(|turn| turn.turn),
        Some(1),
        "the held prompt opened the new conversation's turn"
    );
    agent.input(prompt("during it")).expect("sent at once");
    assert!(agent.driver.queued_prompts().is_empty());
    assert_eq!(
        conversation_prompts(&agent),
        [
            ("s2".to_string(), "held for the new one".to_string()),
            ("s2".to_string(), "during it".to_string()),
        ]
    );
}

/// Why: the plan's error-preservation rule: a clear the agent does not
/// complete must cost the user nothing. The current conversation still
/// serves the agent, so the run must neither fail (R-N0Z5E) nor lose the
/// transcript the user was looking at.
///
/// A refused clear or a missing, empty, unreadable or repeated ID keeps
/// the transcript, conversation, plan and mode. The session stays ready
/// and sends another agent's held prompt to the old conversation. Clearing
/// on a repeated ID would hide context the agent still has. The warning
/// distinguishes an unreadable ID from an omitted one.
#[test]
fn a_clear_the_agent_does_not_complete_keeps_the_conversation() {
    let unreadable = "unreadable conversation ID";
    for (why, answer) in [
        ("too busy", None),
        (
            "named no new conversation",
            Some(json!({ "configOptions": [mode_option("default")] })),
        ),
        (
            "named no new conversation",
            Some(json!({ "sessionId": null })),
        ),
        (
            "named no new conversation",
            Some(json!({ "sessionId": "" })),
        ),
        (unreadable, Some(json!({ "sessionId": 42 }))),
        (unreadable, Some(json!({ "sessionId": false }))),
        (unreadable, Some(json!({ "sessionId": [] }))),
        (unreadable, Some(json!({ "sessionId": {} }))),
        ("already had", Some(json!({ "sessionId": "s1" }))),
    ] {
        let mut agent = idle(plan());
        agent.update(json!({ "sessionUpdate": "plan", "entries": [
            { "content": "Edit lib.rs", "status": "in_progress" } ] }));
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.input(prompt("still here")).expect("held");
        let what = format!("{answer:?}");
        match answer {
            None => agent.fail("session/new", "too busy"),
            Some(result) => agent.answer("session/new", result),
        }
        assert_eq!(agent.fresh_transcripts, 0, "{what}");
        let view = agent.driver.view();
        assert_eq!(view.phase, DriverPhase::Ready, "{what}");
        assert_eq!(view.conversation.as_deref(), Some("s1"), "{what}");
        assert_eq!(view.plan.len(), 1, "{what}");
        assert_eq!(view.meta.current_mode.as_deref(), Some("default"), "{what}");
        assert!(errors(&agent).is_empty(), "{what}");
        let warnings: Vec<String> = agent
            .notices()
            .into_iter()
            .filter(|(kind, _)| *kind == NoticeKind::Warning)
            .map(|(_, text)| text)
            .collect();
        assert_eq!(warnings.len(), 1, "{what}: {warnings:?}");
        assert!(warnings[0].contains("not cleared"), "{what}: {warnings:?}");
        assert!(warnings[0].contains(why), "{what}: {warnings:?}");
        assert_eq!(
            conversation_prompts(&agent).last(),
            Some(&("s1".to_string(), "still here".to_string())),
            "{what}"
        );
    }
}

/// Why: a Guarded launch promises that every conversation it runs asks
/// before acting (R-QJB3P, R-3CZP5), and the model and effort the user ran
/// with must not silently revert because the conversation was cleared; the
/// prompt the user sends right after `/clear` must not run before Guarded's
/// mode applies.
///
/// Specified: after the user changed the effort, a Guarded launch's clear
/// switches the new conversation `s2` to `auto`, then sets the model and
/// the effort the old conversation had (`pro`, `high`), each sent only
/// after the previous answer, all addressed to `s2`, with the session ready
/// (Idle) throughout and a prompt sent meanwhile held until the last is
/// answered. A new conversation that already reports those values gets
/// none sent. One that omits the menu gets a fresh mode switch. Its
/// confirmation reports other settings, so both carried choices follow.
#[test]
fn a_clear_reapplies_guarded_and_the_model_and_effort_the_conversation_had() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        model: Some("pro".to_string()),
        ..plan()
    });
    agent
        .input(DirectAgentInput::SetConfigOption {
            option_id: "thinking".to_string(),
            value: "high".to_string(),
        })
        .expect("the user's effort change");
    agent.answer("session/set_config_option", json!({}));
    let meta = agent.driver.view().meta;
    assert_eq!(meta.current_mode.as_deref(), Some("auto"), "premise");
    assert_eq!(
        meta.config_options
            .iter()
            .map(|option| option.current.as_str())
            .collect::<Vec<_>>(),
        vec!["pro", "high"],
        "premise"
    );

    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    let mode = agent.sent.last().cloned().expect("mode change");
    assert_eq!(mode["method"], "session/set_config_option");
    assert_eq!(
        mode["params"],
        json!({ "sessionId": "s2", "configId": "mode", "value": "auto" })
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    agent.input(prompt("after the clear")).expect("held");
    assert_eq!(
        agent.sent.last(),
        Some(&mode),
        "the prompt waits for Guarded"
    );
    confirm_auto(&mut agent);
    assert_eq!(
        agent.sent.last().expect("model")["params"],
        json!({ "sessionId": "s2", "configId": "model", "value": "pro" })
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(
        agent.sent.last().expect("effort")["params"],
        json!({ "sessionId": "s2", "configId": "thinking", "value": "high" })
    );
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(
        conversation_prompts(&agent).last(),
        Some(&("s2".to_string(), "after the clear".to_string()))
    );
    assert_eq!(
        agent.driver.view().meta.current_mode.as_deref(),
        Some("auto")
    );
    agent.answer("session/prompt", json!({ "stopReason": "end_turn" }));

    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears again");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s3",
                "configOptions": with_mode(config_at("pro", "high"), mode_option("auto")) }),
    );
    assert_eq!(
        methods_from_new(&agent, 2),
        vec!["session/new"],
        "nothing differs"
    );
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("the conversation is ready again");
    agent.answer("session/new", json!({ "sessionId": "s4" }));
    assert!(agent.driver.view().meta.current_mode.is_none());
    confirm_auto(&mut agent);
    agent.answer("session/set_config_option", json!({}));
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(
        methods_from_new(&agent, 3),
        vec![
            "session/new",
            "session/set_config_option",
            "session/set_config_option",
            "session/set_config_option"
        ],
        "the opening omits its settings and the mode reply reports different choices"
    );
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s4"));
}

/// Why: a permission request belongs to the conversation that asked. One
/// from the conversation a clear left, or arriving while the clear runs,
/// would otherwise show over the fresh conversation, and the user's answer
/// would approve an action in a conversation they have left (R-BWGME).
///
/// Specified: a request arriving while a clear waits for its
/// `session/new`, and one naming the old conversation `s1` after the clear
/// switched to `s2`, are each answered as cancelled at once, with a warning
/// naming why, and are never listed as pending; afterwards a request naming
/// `s2`, and one naming no conversation, are kept as pending.
#[test]
fn a_permission_request_from_a_conversation_left_behind_is_cancelled() {
    let mut agent = idle(plan());
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.line(permission_request(70));
    assert_eq!(
        agent.sent.last().expect("answered"),
        &json!({ "jsonrpc": "2.0", "id": 70,
                 "result": { "outcome": { "outcome": "cancelled" } } })
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        agent
            .notices()
            .iter()
            .any(|(_, notice)| notice.contains("while the conversation was being cleared")),
        "{:?}",
        agent.notices()
    );

    // The cancellation was sent after the clear's request, so the
    // request is answered by its id rather than as the last one sent.
    let opening = agent
        .sent
        .iter()
        .rev()
        .find(|message| message["method"] == "session/new")
        .expect("the clear's request")["id"]
        .clone();
    agent.line(json!({
        "jsonrpc": "2.0", "id": opening,
        "result": { "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }
    }));
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    agent.line(permission_request(71));
    assert_eq!(
        agent.sent.last().expect("answered"),
        &json!({ "jsonrpc": "2.0", "id": 71,
                 "result": { "outcome": { "outcome": "cancelled" } } })
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        agent
            .notices()
            .iter()
            .any(|(_, notice)| notice.contains("no longer the session's")),
        "{:?}",
        agent.notices()
    );

    let mut current = permission_request(72);
    current["params"]["sessionId"] = json!("s2");
    agent.line(current);
    let mut unnamed = permission_request(73);
    unnamed["params"]
        .as_object_mut()
        .expect("params")
        .remove("sessionId");
    agent.line(unnamed);
    assert_eq!(agent.driver.view().pending_permissions.len(), 2);
}

/// Why: an agent's configuration options can depend on each other (ACP
/// lets a model change replace or reset the effort's option), so the
/// effort a clear carries must be chosen against the configuration the
/// agent reports after the model is set, not the one the new
/// conversation's answer showed; otherwise the effort the user ran with is
/// silently lost (R-BWGME).
///
/// Specified: the old conversation ran `pro` and `high`; the new one opens
/// on `flash` with the effort already at `high`, so only the model is due
/// at first; when the model's answer replaces the effort option with
/// `reasoning`, reset to `low`, the effort is then set on `reasoning` to
/// `high`, addressed to the new conversation, after which the session is
/// ready. A further clear whose new conversation reports no options at
/// first sends the model anyway, and when the model's answer reports the
/// options with the effort already `high`, sends nothing more.
#[test]
fn a_carried_effort_is_chosen_after_the_model_it_depends_on() {
    let mut agent = idle(LaunchPlan {
        model: Some("pro".to_string()),
        ..plan()
    });
    agent
        .input(DirectAgentInput::SetConfigOption {
            option_id: "thinking".to_string(),
            value: "high".to_string(),
        })
        .expect("the user's effort change");
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(
        agent
            .driver
            .view()
            .meta
            .config_options
            .iter()
            .map(|option| option.current.as_str())
            .collect::<Vec<_>>(),
        vec!["pro", "high"],
        "premise"
    );
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2",
                "configOptions": with_mode(config_at("flash", "high"), mode_option("default")) }),
    );
    assert_eq!(
        agent.sent.last().expect("model")["params"],
        json!({ "sessionId": "s2", "configId": "model", "value": "pro" })
    );
    let mut replaced = config_at("pro", "low");
    replaced[1]["id"] = json!("reasoning");
    agent.answer(
        "session/set_config_option",
        json!({ "configOptions": replaced }),
    );
    assert_eq!(
        agent.sent.last().expect("effort")["params"],
        json!({ "sessionId": "s2", "configId": "reasoning", "value": "high" })
    );
    assert_eq!(agent.driver.state.phase, Phase::Clearing);
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(agent.driver.state.phase, Phase::Ready);

    // The new conversation's answer leaves its options out, so the model is
    // sent although it looks current; the model's answer then reports the
    // options in full, with the effort already `high` on `reasoning`, and
    // nothing more is sent.
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("the conversation is ready again");
    agent.answer("session/new", json!({ "sessionId": "s3" }));
    assert_eq!(
        agent.sent.last().expect("model")["params"],
        json!({ "sessionId": "s3", "configId": "model", "value": "pro" })
    );
    let mut reported = config_at("pro", "high");
    reported[1]["id"] = json!("reasoning");
    agent.answer(
        "session/set_config_option",
        json!({ "configOptions": reported }),
    );
    assert_eq!(
        methods_from_new(&agent, 2),
        vec!["session/new", "session/set_config_option"],
        "the reported effort is already current"
    );
    assert_eq!(agent.driver.state.phase, Phase::Ready);
}

/// Why: a clear used to skip an effort that looked current in the new
/// conversation, although the model it had just set may have reset it and
/// the agent's answer said nothing of that. The conversation then ran at
/// another effort than the user's, without a word (R-A6JEC).
///
/// Specified: the old conversation ran `pro` and `high`, and the new one
/// opens on `flash` with the effort at `high`. When the agent answers the
/// model change without listing its settings, also after an update that
/// listed them while the change was out, the effort is sent before the
/// session is ready; when the answer lists the effort as `high`, nothing
/// more is sent.
#[test]
fn a_clears_effort_is_sent_after_a_model_answer_that_lists_nothing() {
    for (updated, listed) in [(false, false), (true, false), (false, true)] {
        let case = format!("updated {updated}, listed {listed}");
        let mut agent = idle(LaunchPlan {
            model: Some("pro".to_string()),
            ..plan()
        });
        agent
            .input(DirectAgentInput::SetConfigOption {
                option_id: "thinking".to_string(),
                value: "high".to_string(),
            })
            .expect("the user's effort change");
        agent.answer("session/set_config_option", json!({}));
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2",
                    "configOptions": with_mode(config_at("flash", "high"), mode_option("default")) }),
        );
        assert_eq!(
            agent.sent.last().expect("model")["params"],
            json!({ "sessionId": "s2", "configId": "model", "value": "pro" }),
            "premise: {case}"
        );
        if updated {
            agent.line(json!({ "jsonrpc": "2.0", "method": "session/update",
                               "params": { "sessionId": "s2", "update": {
                                   "sessionUpdate": "config_option_update",
                                   "configOptions": with_mode(config_at("flash", "high"),
                                                              mode_option("auto")) } } }));
            assert_eq!(
                agent.driver.view().meta.current_mode.as_deref(),
                Some("auto"),
                "premise: {case}, the update was taken"
            );
        }
        let sent = agent.sent.len();
        if listed {
            agent.answer(
                "session/set_config_option",
                json!({ "configOptions": with_mode(config_at("pro", "high"),
                                                   mode_option("default")) }),
            );
            assert_eq!(agent.sent.len(), sent, "{case}: the effort is current");
        } else {
            agent.answer("session/set_config_option", json!({}));
            assert_eq!(
                agent.sent.last().expect("effort")["params"],
                json!({ "sessionId": "s2", "configId": "thinking", "value": "high" }),
                "{case}"
            );
            assert_eq!(agent.driver.state.phase, Phase::Clearing, "{case}");
            agent.answer("session/set_config_option", json!({}));
        }
        assert_eq!(agent.driver.state.phase, Phase::Ready, "{case}");
    }
}

/// Why: R-3CZP5: a Guarded run never goes on unguarded, and a fresh
/// conversation is no exception; it must fail as a launch that cannot be
/// guarded does, rather than take the prompt the user sends next.
///
/// Specified: when the new conversation offers no asking mode, or refuses
/// the switch to `auto`, while running in `yolo`, the run fails: one error
/// notice, the run's error, says Guarded could not be applied to the new
/// conversation, names mode `yolo` and that a YOLO launch runs it in that
/// mode; nothing after the failed step is sent (no setting, no prompt);
/// the prompt held for it is dropped with a warning; YOLO is not latched;
/// and a later prompt or clear is refused. Adoption after failure must
/// still recover the effort accepted before the clear.
#[test]
fn a_guarded_clear_that_cannot_be_guarded_fails_the_run() {
    let guarded = LaunchPlan {
        guarded: true,
        model: Some("pro".to_string()),
        ..plan()
    };
    let failed = |agent: &mut Agent| {
        let view = agent.driver.view();
        let DriverPhase::Failed(detail) = &view.phase else {
            panic!("the run failed: {:?}", view.phase);
        };
        assert_eq!(errors(agent), vec![detail.clone()]);
        for words in [
            "new conversation",
            "mode yolo",
            "a YOLO launch runs it in that mode",
        ] {
            assert!(detail.contains(words), "{words}: {detail}");
        }
        assert!(!view.yolo_latched);
        assert!(view.turn.is_none());
        assert!(!agent.methods().contains(&"session/prompt".to_string()));
        assert!(
            agent
                .notices()
                .iter()
                .any(|(kind, text)| *kind == NoticeKind::Warning
                    && text.contains("queued prompt was not delivered"))
        );
        assert!(agent.input(prompt("go on")).is_err());
        assert!(agent.input(DirectAgentInput::NewConversation).is_err());
    };

    let mut no_mode = idle(guarded.clone());
    switch(&mut no_mode, "thinking", "high");
    no_mode.answer("session/set_config_option", json!({}));
    let prior = no_mode
        .driver
        .settled_config_overrides()
        .expect("accepted effort");
    no_mode
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    no_mode.input(prompt("held")).expect("held");
    no_mode.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), unrestricted_only()) }),
    );
    assert_eq!(methods_from_new(&no_mode, 1), vec!["session/new"]);
    assert_eq!(no_mode.fresh_transcripts, 1, "the new conversation opened");
    failed(&mut no_mode);
    let restored = AcpDriver::restore(&ADAPTER, no_mode.driver.save()).unwrap();
    assert_eq!(restored.prior_choices(), Some(prior));

    let mut refused = idle(guarded);
    refused
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    refused.input(prompt("held")).expect("held");
    refused.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":with_mode(config(), mode_option("yolo"))}),
    );
    refused.fail("session/set_config_option", "not now");
    assert_eq!(
        methods_from_new(&refused, 1),
        vec!["session/new", "session/set_config_option"]
    );
    failed(&mut refused);
    assert!(errors(&refused)[0].contains("refused to switch"));
}

/// Why: R-P951M/R-3CZP5: the YOLO latch belongs to the run, not to one of
/// its conversations; clearing must neither hide that the agent ran without
/// asking nor invent it.
///
/// Specified: a run that switched to `yolo` and back stays latched after a
/// clear; a run that never switched is not latched by a new conversation
/// that opens in `yolo`.
#[test]
fn a_clear_keeps_the_runs_yolo_latch() {
    let mut agent = idle(plan());
    agent.update(mode_update("yolo"));
    agent.update(mode_update("default"));
    assert!(agent.driver.view().yolo_latched, "premise");
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": [mode_option("default")] }),
    );
    let view = agent.driver.view();
    assert_eq!(view.conversation.as_deref(), Some("s2"), "premise");
    assert!(view.yolo_latched);

    let mut never = idle(plan());
    never
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    never.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": [mode_option("yolo")] }),
    );
    let view = never.driver.view();
    assert_eq!(view.meta.current_mode.as_deref(), Some("yolo"), "premise");
    assert!(!view.yolo_latched);
}

/// An update the agent sends about conversation `session`, for
/// `agent.line` (`Agent::update` always names `s1`, the conversation before
/// any clear).
fn update_in(session: &str, update: Value) -> Value {
    json!({ "jsonrpc": "2.0", "method": "session/update",
            "params": { "sessionId": session, "update": update } })
}

/// Why: R-3CZP5 latches YOLO on a switch to a mode that runs without
/// asking, never on the mode a conversation opened in. An agent may repeat
/// its current mode in an update; read as a switch, that would latch a run
/// that never switched, for good, after a clear opened a conversation in
/// an unrestricted default.
///
/// Specified: a run never latched clears into `s2`, opened in `yolo`, and
/// the agent then reports `yolo` again: the run stays unlatched, whether it
/// is a plain launch or a Guarded one that then switches `s2` to `auto`.
#[test]
fn a_repeated_report_of_the_mode_a_conversation_opened_in_latches_nothing() {
    for guarded in [false, true] {
        let mut agent = idle(LaunchPlan { guarded, ..plan() });
        assert!(!agent.driver.view().yolo_latched, "premise");
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": [mode_option("yolo")] }),
        );
        agent.line(update_in("s2", mode_update("yolo")));
        if guarded {
            confirm_auto(&mut agent);
            assert_eq!(
                agent.driver.view().meta.current_mode.as_deref(),
                Some("auto"),
                "premise: Guarded applied"
            );
        }
        let view = agent.driver.view();
        assert_eq!(view.phase, DriverPhase::Ready, "guarded {guarded}");
        assert!(!view.yolo_latched, "guarded {guarded}");
    }
}

/// A loss of Guarded during replay stops a clear at once (R-3CZP5).
/// Neither a switch back, a late model answer nor a gap can revive it
/// and release the held prompt. The switch latches YOLO only for a
/// listed unrestricted mode, and a previous latch survives either way.
#[test]
fn a_guarded_clear_that_turns_unrestricted_during_setup_fails_the_run() {
    for (mode, latched) in [("yolo", false), ("bypass", true), ("bypass", false)] {
        let mut agent = idle(LaunchPlan {
            guarded: true,
            model: Some("pro".to_string()),
            ..plan()
        });
        if latched {
            for earlier in ["yolo", "auto"] {
                agent.update(json!({"sessionUpdate":"config_option_update",
                    "configOptions":with_mode(config_at("pro", "low"), mode_option(earlier))}));
            }
        }
        assert_eq!(agent.driver.view().yolo_latched, latched);
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
        );
        agent.input(prompt("after the clear")).expect("held");
        confirm_auto(&mut agent);
        assert_eq!(
            agent.sent.last().expect("the carried model")["params"],
            json!({ "sessionId": "s2", "configId": "model", "value": "pro" }),
            "premise"
        );
        agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
        assert_eq!(agent.driver.queued_prompts().len(), 1);
        for report in [mode, "auto"] {
            agent.line(update_in("s2", mode_update(report)));
        }
        assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
        agent.gap();
        agent.answer("session/set_config_option", json!({}));
        assert!(
            matches!(agent.driver.view().phase, DriverPhase::Failed(_)),
            "mode {mode}: {:?}",
            agent.driver.view().phase
        );
        assert_eq!(agent.driver.view().yolo_latched, latched || mode == "yolo");
        assert!(
            errors(&agent)
                .iter()
                .any(|error| error.contains("new conversation") && error.contains(mode)),
            "mode {mode}: {:?}",
            errors(&agent)
        );
        assert!(
            !conversation_prompts(&agent)
                .iter()
                .any(|(_, text)| text == "after the clear"),
            "the held prompt never goes out"
        );
    }
}

/// Why: the triage of `trailing-conflicting-guarded-mode`. The adapter
/// accepted a mode as Guarded by its ID alone (`auto`, `default`) but
/// flagged it as unrestricted by its ID and name together, so a mode
/// `auto` named "Bypass permissions" was both. A switch to it latched YOLO,
/// and the same report kept a Guarded clear going and released its held
/// prompt into that mode, where R-3CZP5 says the run never goes on
/// unguarded.
///
/// Specified: a Guarded clear into a conversation that lists `default` and
/// an `auto` named "Bypass permissions", opened in `default`, switches to
/// nothing (`auto` is no Guarded pick and `default` is current) and sends
/// only the carried model. A live report of `auto` while that setting is
/// pending fails the run on the report itself, as a switch out of the
/// asking mode, latches YOLO, and neither the setting's answer nor lost
/// output afterwards revives it. An unlisted `AUTO` also fails the run.
/// A saved `auto` survives restore. Setup then fails on the model's
/// answer (no asking mode known), or when lost output ends it, which fails
/// a Guarded clear whatever mode is recorded and so names none. Every error
/// names the new conversation, the others name the mode too, and the held
/// prompt never goes out.
#[test]
fn a_guarded_clear_refuses_an_asking_mode_id_named_as_a_bypass() {
    let mut conflicting = mode_option("default");
    conflicting["options"][1]["name"] = json!("Bypass permissions");

    // Each case: how `auto` becomes the current mode (`None` restores a
    // saved `auto`, `Some` is a live report of that ID), whether lost
    // output rather than the model's answer ends setup, and the reason the
    // error gives.
    let switched = "the agent switched out of its asking mode";
    for (report, gap, reason) in [
        (Some("auto"), false, switched),
        (Some("auto"), true, switched),
        (Some("AUTO"), false, switched),
        (
            None,
            false,
            "the agent is not known to be in an asking mode",
        ),
        (
            None,
            true,
            "output was lost while the new conversation was being set up",
        ),
    ] {
        let what = format!("report {report:?}, gap {gap}");
        let mut agent = idle(LaunchPlan {
            guarded: true,
            model: Some("pro".to_string()),
            ..plan()
        });
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": with_mode(config(), conflicting.clone()) }),
        );
        assert_eq!(
            methods_from_new(&agent, 1),
            vec!["session/new", "session/set_config_option"]
        );
        assert_eq!(
            agent.sent.last().unwrap()["params"]["configId"],
            "model",
            "{what}: no switch to the bypass-named `auto`"
        );
        agent.input(prompt("after the clear")).expect("held");
        assert_eq!(agent.driver.queued_prompts().len(), 1, "{what}: premise");
        match report {
            Some(report) => {
                let mut changed = conflicting.clone();
                changed["currentValue"] = json!(report);
                agent.line(update_in(
                    "s2",
                    json!({ "sessionUpdate": "config_option_update", "configOptions": [changed] }),
                ));
                assert!(
                    matches!(agent.driver.view().phase, DriverPhase::Failed(_)),
                    "{what}: the report itself fails the run"
                );
                if report == "auto" {
                    assert!(
                        agent.driver.view().yolo_latched,
                        "{what}: a switch to the listed bypass mode latches"
                    );
                }
            }
            None => {
                let mut saved = agent.driver.save();
                saved["meta"]["current_mode"] = json!("auto");
                agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
                assert_eq!(
                    agent.driver.view().meta.current_mode.as_deref(),
                    Some("auto"),
                    "{what}: premise"
                );
                assert_eq!(agent.driver.state.phase, Phase::Clearing, "{what}: premise");
                assert!(
                    agent.driver.state.requests.iter().any(|request| matches!(
                        request.call,
                        Call::SetConfig { startup: true, .. }
                    )),
                    "{what}: premise: the carried model is still unanswered"
                );
            }
        }
        if gap {
            agent.gap();
        } else {
            agent.answer("session/set_config_option", json!({}));
        }
        assert!(
            matches!(agent.driver.view().phase, DriverPhase::Failed(_)),
            "{what}: {:?}",
            agent.driver.view().phase
        );
        // Output lost during setup fails the run before any mode is judged.
        let mode = match (report, gap) {
            (None, true) => String::new(),
            _ => format!("mode {}", report.unwrap_or("auto")),
        };
        assert!(
            errors(&agent).iter().any(|error| {
                error.contains("new conversation")
                    && error.contains(reason)
                    && error.contains(&mode)
            }),
            "{what}: {:?}",
            errors(&agent)
        );
        assert!(
            !conversation_prompts(&agent)
                .iter()
                .any(|(_, text)| text == "after the clear"),
            "{what}: the held prompt never goes out"
        );
    }
}

/// Why: the triage of `trailing-guarded-clear-gap-releases-prompts`. The
/// lost output may have held a refusal of Guarded's switch, or a change to
/// a mode that does not ask, so a mode reported before the loss says
/// nothing about the mode a held prompt would run in. The run used to go
/// on by that report and send the prompt (R-3CZP5, R-BWGME). That holds as
/// well while the step the clear waits for has not reached the agent: its
/// answer cannot have been lost, but a mode change can. The run used to go
/// on there too.
///
/// Specified: a Guarded run whose `/clear` opened a new conversation fails
/// when output is lost during its setup, with an asking mode as the last
/// one reported, both while Guarded's switch is unanswered and while the
/// carried model is, and whether or not that step had reached the agent. A
/// journal gap and a reply dropped for its size do the same. The one error
/// says output was lost and Guarded could not be confirmed. The held prompt
/// is never sent: it is dropped with a warning that blames the new
/// conversation, not a session that failed to start. A later prompt or
/// `/clear` is refused, and a late answer to the step changes nothing. The
/// saved model and effort stay what the user chose, and YOLO is not
/// latched.
#[test]
fn a_guarded_clear_cut_short_by_lost_output_fails_whatever_mode_was_reported() {
    // `unsent` is what the runtime says of the step the clear waits for:
    // that it had, or had not, been handed to the agent before the loss.
    let handed_over: &[OutboundKind] = &[];
    let still_queued: &[OutboundKind] = &[OutboundKind::ClearSetup];
    for (switching, dropped, unsent) in [
        (true, false, handed_over),
        (true, false, still_queued),
        (true, true, handed_over),
        (true, true, still_queued),
        (false, false, handed_over),
        (false, false, still_queued),
        (false, true, handed_over),
        (false, true, still_queued),
    ] {
        let what = format!("switching {switching}, dropped {dropped}, unsent {unsent:?}");
        let mut agent = idle(LaunchPlan {
            guarded: true,
            ..plan()
        });
        // A choice of the user's own, so there is a saved pair the failure
        // could wrongly replace, and a model for the clear to carry.
        switch(&mut agent, "model", "pro");
        agent.answer(
            "session/set_config_option",
            json!({ "configOptions": with_mode(config_at("pro", "high"), mode_option("auto")) }),
        );
        let saved = pair(Some("pro"), Some("high"));
        assert_eq!(agent.driver.settled_config_overrides(), saved, "{what}");
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        let opened_in = if switching { "yolo" } else { "default" };
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option(opened_in)) }),
        );
        if switching {
            // The agent reports the switch but has not answered it yet.
            agent.line(update_in("s2", mode_update("auto")));
        } else {
            confirm_auto(&mut agent);
        }
        let waiting = agent.expect_request("session/set_config_option");
        assert_eq!(
            agent.sent.last().unwrap()["params"]["configId"],
            if switching { "mode" } else { "model" },
            "{what}: premise: the step the clear waits for"
        );
        agent.input(prompt("held")).expect("queued");
        let view = agent.driver.view();
        assert_eq!(
            view.meta.current_mode.as_deref(),
            Some("auto"),
            "{what}: premise: an asking mode was reported before the loss"
        );
        assert_eq!(agent.driver.queued_prompts().len(), 1, "{what}: premise");

        agent.events.clear();
        let mut out = agent.live_step();
        if dropped {
            agent.driver.on_dropped(
                br#"{"jsonrpc":"2.0","id":7,"result":{"configOptions":["#,
                unsent,
                &agent.plan,
                agent.now,
                &mut out,
            );
        } else {
            agent
                .driver
                .on_gap(unsent, &agent.plan, agent.now, &mut out);
        }
        agent.take(out);
        let DriverPhase::Failed(detail) = agent.driver.view().phase else {
            panic!("{what}: lost output fails a Guarded clear");
        };
        assert!(
            detail.contains("lost while the new conversation was being set up")
                && detail.contains("could not confirm that it is in guarded mode"),
            "{what}: {detail}"
        );
        assert_eq!(errors(&agent), [detail.as_str()], "{what}: one error");
        assert_eq!(
            warnings(&agent).len(),
            1,
            "{what}: only the held prompt's warning: {:?}",
            warnings(&agent)
        );
        assert!(
            warnings(&agent)[0].ends_with(
                "queued prompt was not delivered (\"held\"): the new conversation could not be set up."
            ),
            "{what}: {:?}",
            warnings(&agent)
        );
        assert!(agent.driver.queued_prompts().is_empty(), "{what}");

        agent
            .input(prompt("later"))
            .expect_err("a failed run takes no prompt");
        agent
            .input(DirectAgentInput::NewConversation)
            .expect_err("a failed run does not clear");
        agent.line(json!({ "jsonrpc": "2.0", "id": waiting, "result": {
            "configOptions": with_mode(config_at("pro", "low"), mode_option("auto")) } }));
        assert_eq!(
            agent.driver.view().phase,
            DriverPhase::Failed(detail),
            "{what}: a late answer does not revive the run"
        );
        assert!(prompts_sent(&agent).is_empty(), "{what}: nothing was sent");
        assert_eq!(
            agent.driver.settled_config_overrides(),
            None,
            "{what}: a failed run settles no new choice"
        );
        assert_eq!(
            agent.driver.prior_choices(),
            saved,
            "{what}: the user's choices are kept"
        );
        assert!(!agent.driver.view().yolo_latched, "{what}");
    }
}

/// A checkpoint can have a model change pending with a mode
/// outside the saved list. Neither an output gap nor a switch back on
/// replay may release the prompt waiting for that clear. The error names
/// the mode the agent switched to, except that lost output fails the clear
/// without judging the mode.
#[test]
fn a_restored_clear_cannot_forget_a_saved_loss_of_guarded() {
    for gap in [false, true] {
        let mut agent = idle(LaunchPlan {
            guarded: true,
            model: Some("pro".to_string()),
            ..plan()
        });
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("idle");
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
        );
        confirm_auto(&mut agent);
        agent.expect_request("session/set_config_option");
        agent.input(prompt("held")).expect("queued");
        let mut saved = agent.driver.save();
        saved["meta"]["current_mode"] = json!("bypass");
        agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
        assert_eq!(
            agent.driver.view().meta.current_mode.as_deref(),
            Some("bypass")
        );
        assert_eq!(agent.driver.queued_prompts().len(), 1);
        if gap {
            agent.gap();
        } else {
            agent.line(update_in("s2", mode_update("auto")));
            agent.answer("session/set_config_option", json!({}));
        }
        let DriverPhase::Failed(detail) = agent.driver.view().phase else {
            panic!("the unguarded conversation failed the run");
        };
        let reason = if gap { "output was lost" } else { "bypass" };
        assert!(detail.contains(reason), "gap {gap}: {detail}");
        assert!(prompts_sent(&agent).is_empty());
    }
}

/// Why: the setting a clear carries is the protocol ID the old
/// conversation reported, not a name a user typed: matching it by label
/// could set a different choice that is merely called the same, where
/// R-BWGME promises a warning and the agent's own value.
///
/// A second clear from there is the triage of
/// `trailing-clear-unlisted-effort`: with no configuration reported by its
/// new conversation, the driver holds the first new conversation's, whose
/// choice list lacks `high`, and used to warn that `high` was not offered
/// instead of setting it.
///
/// Specified: when the old conversation ran effort `high` and the new one
/// offers only a choice `hi` named "High", nothing is set and a warning
/// says the new conversation does not offer effort `high`. When the new
/// conversation reports `high` as its current effort without listing it
/// among the choices, nothing is set and nothing is warned; a second clear
/// whose new conversation reports no configuration then sets `thinking`
/// to `high`, warns nothing, and stays clearing until the agent answers
/// it, then is ready.
#[test]
fn a_carried_setting_matches_choice_ids_only() {
    let renamed = |current: &str| {
        json!([
            { "id": "thinking", "name": "Thinking", "category": "thought_level",
              "currentValue": current,
              "options": [ { "value": "hi", "name": "High" }, { "value": "lo", "name": "Low" } ] },
        ])
    };
    for (what, current, warned) in [("only a label", "lo", true), ("current", "high", false)] {
        let mut agent = idle(plan());
        agent
            .input(DirectAgentInput::SetConfigOption {
                option_id: "thinking".to_string(),
                value: "high".to_string(),
            })
            .expect("the user's effort change");
        agent.answer("session/set_config_option", json!({}));
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": with_mode(renamed(current), mode_option("default")) }),
        );
        assert_eq!(
            methods_from_new(&agent, 1),
            vec!["session/new"],
            "{what}: nothing set"
        );
        assert_eq!(agent.driver.view().phase, DriverPhase::Ready, "{what}");
        let warning = agent
            .notices()
            .iter()
            .any(|(_, text)| text.contains("does not offer effort high"));
        assert_eq!(warning, warned, "{what}: {:?}", agent.notices());
        if warned {
            continue;
        }

        // The held configuration is now the first new conversation's:
        // `high` current, not among the choices.
        let effort = &agent.driver.view().meta.config_options[0];
        assert_eq!(effort.current, "high", "the premise");
        assert!(
            effort.choices.iter().all(|choice| choice.id != "high"),
            "the premise: `high` is not listed"
        );
        agent.events.clear();
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears again");
        agent.answer("session/new", json!({ "sessionId": "s3" }));
        assert_eq!(
            methods_from_new(&agent, 2),
            vec!["session/new", "session/set_config_option"],
            "the carried effort is set"
        );
        let set = agent.sent.last().expect("sent");
        assert_eq!(set["params"]["configId"], "thinking");
        assert_eq!(set["params"]["value"], "high");
        assert_eq!(
            agent.driver.state.phase,
            Phase::Clearing,
            "the clear waits on the carried setting's answer"
        );
        agent.answer("session/set_config_option", json!({}));
        assert_eq!(agent.driver.state.phase, Phase::Ready);
        assert_eq!(warnings(&agent), Vec::<String>::new());
    }
}

/// The effort menu and its choices have different names on the wire.
/// A refusal and a lost answer should both name what the user picked.
#[test]
fn refused_and_retired_settings_use_the_menu_labels() {
    let mut agent = idle(plan());
    switch(&mut agent, "thinking", "high");
    agent.events.clear();
    agent.fail("session/set_config_option", "not available");
    assert_eq!(
        warnings(&agent),
        ["The agent didn't set effort to High: not available"]
    );
    switch(&mut agent, "thinking", "high");
    agent.events.clear();
    agent.gap();
    assert_eq!(
        warnings(&agent),
        [
            "Some of the agent's output was lost, so Farhelm cannot tell whether the agent made this change: \
          setting effort to High"
        ]
    );
}

/// A label may be ambiguous in one menu or change meaning between
/// request and reply. In either case a name alone would hide which
/// model was refused or make a different model look like a match.
#[test]
fn setting_warnings_distinguish_equal_names_within_and_across_menus() {
    let mut agent = idle(plan());
    let mut menu = config();
    menu[0]["options"][0]["name"] = json!("Pro");
    agent.update(json!({"sessionUpdate":"config_option_update","configOptions":menu}));
    switch(&mut agent, "model", "pro");
    agent.events.clear();
    agent.fail("session/set_config_option", "no");
    assert_eq!(
        warnings(&agent),
        ["The agent didn't set model to Pro (pro): no"]
    );

    let mut agent = idle(plan());
    switch(&mut agent, "model", "pro");
    agent.events.clear();
    let mut reply = config();
    reply[0]["options"] = json!([{"value":"flash", "name":"Pro"}]);
    agent.answer("session/set_config_option", json!({"configOptions":reply}));
    assert_eq!(
        warnings(&agent),
        ["The agent didn't set model to Pro (pro). It reports Pro (flash)."]
    );
}

/// A friendly name can conceal the ID that disqualifies a mode from
/// Guarded. Show both so the warning still explains the decision.
#[test]
fn a_bypass_warning_keeps_the_id_alongside_the_mode_name() {
    let mut mode = mode_option("bypassPermissions");
    mode["options"][2] = json!({"value":"bypassPermissions","name":"Full access"});
    let agent = idle_in(plan(), mode);
    assert!(agent.driver.current_mode_is_unrestricted());
    assert_eq!(
        agent.driver.unconfirmed_mode_warning("bypassPermissions"),
        "The name or ID of mode Full access (bypassPermissions) suggests it bypasses permissions, so Farhelm will not use it for Guarded."
    );
}

/// Why: the triage of `trailing-clear-setting-fallback`. An agent can answer
/// a setting change without an error and still report the option at
/// another value. The driver took the reported value silently, so a
/// `/model` that did not take showed the old model with no word why
/// (R-0GZCQ, R-QHC43), and a setting a `/clear` carried could fall back
/// without the warning R-BWGME promises.
///
/// Specified: a model change answered with the old model reported warns
/// that the agent did not set it, naming the value it reports, and the
/// session shows the agent's value; answered with the asked-for model it
/// warns nothing; answered with the model option listed but no current
/// value stated, it warns nothing and shows the asked-for model while the
/// option still lists it, and warns that the agent no longer offers that
/// choice when it does not; a current value that is not a string is named
/// as its JSON text; answered with a configuration that no longer has the
/// option, it warns that the agent no longer offers it. Of
/// two model changes in flight, the first's answer reporting the second's
/// value warns nothing, and the second's answer reporting another value
/// warns about the second and shows that value. A launch's own model step
/// answered with the old model warns that the agent did not set it, shows
/// the old model, and the launch still gets ready. A `/clear` whose new
/// conversation reports no configuration carries the model and effort; the
/// model's answer taking it warns nothing, the effort's answer with the
/// agent's own value warns that the new conversation did not take the
/// effort and shows the agent's effort, and the clear still completes.
#[test]
fn a_setting_answer_that_reports_another_value_warns() {
    let answer_id = |agent: &mut Agent, id: &Value, options: Value| {
        agent.line(json!({ "jsonrpc": "2.0", "id": id, "result": { "configOptions": options } }));
    };
    let set_model = |agent: &mut Agent, value: &str| {
        agent
            .input(DirectAgentInput::SetConfigOption {
                option_id: "model".to_string(),
                value: value.to_string(),
            })
            .expect("a model change");
        agent.expect_request("session/set_config_option")
    };
    let model_shown = |agent: &Agent| {
        agent
            .driver
            .view()
            .meta
            .config_options
            .iter()
            .find(|option| option.id == "model")
            .map(|option| option.current.clone())
    };

    // An extra field the agent got wrong must not turn a reported
    // mismatch into apparent success.
    let mut agent = idle(plan());
    assert_eq!(model_shown(&agent).as_deref(), Some("flash"));
    let id = set_model(&mut agent, "pro");
    agent.events.clear();
    agent.line(json!({"jsonrpc":"2.0", "id":id, "result":{
        "sessionId":42, "configOptions":config_at("flash", "low")
    }}));
    assert_eq!(model_shown(&agent).as_deref(), Some("flash"));
    assert_eq!(
        warnings(&agent),
        ["The agent didn't set model to Pro. It reports Flash."]
    );

    let unstated = {
        let mut config = config_at("flash", "low");
        config[0]
            .as_object_mut()
            .expect("an option")
            .remove("currentValue");
        config
    };
    let unstated_without_pro = {
        let mut config = unstated.clone();
        config[0]["options"] = json!([ { "value": "flash", "name": "Flash" } ]);
        config
    };
    let numeric = {
        let mut config = config_at("flash", "low");
        config[0]["currentValue"] = json!(3);
        config
    };
    // Each case: the configuration the answer carries, the warning it should
    // give, and the model the session shows afterwards (none when the answer
    // drops the option). An unstated value still listed is taken as the one
    // asked for; one no longer listed shows the first choice, which the
    // driver fills in and the warning must not name.
    for (what, reported, warned, shown) in [
        (
            "the old model",
            config_at("flash", "low"),
            Some("The agent didn't set model to Pro. It reports Flash."),
            Some("flash"),
        ),
        (
            "the asked-for model",
            config_at("pro", "low"),
            None,
            Some("pro"),
        ),
        ("no current value stated", unstated, None, Some("pro")),
        (
            "no current value, and the model no longer listed",
            unstated_without_pro,
            Some("The agent didn't set model to Pro. It no longer offers that choice."),
            Some("flash"),
        ),
        (
            "a current value that is not a string",
            numeric,
            Some("The agent didn't set model to Pro. It reports 3."),
            Some("3"),
        ),
        (
            "no model option",
            json!([]),
            Some("The agent didn't set model to Pro. It no longer offers that setting."),
            None,
        ),
    ] {
        let mut agent = idle(plan());
        assert_eq!(
            model_shown(&agent),
            Some("flash".to_string()),
            "{what}: the premise"
        );
        let id = set_model(&mut agent, "pro");
        agent.events.clear();
        answer_id(&mut agent, &id, reported);
        let expected: Vec<String> = warned.into_iter().map(str::to_string).collect();
        assert_eq!(warnings(&agent), expected, "{what}");
        assert_eq!(
            model_shown(&agent),
            shown.map(str::to_string),
            "{what}: the shown model"
        );
    }

    let mut agent = idle(plan());
    let first = set_model(&mut agent, "pro");
    let second = set_model(&mut agent, "flash");
    agent.events.clear();
    answer_id(&mut agent, &first, config_at("flash", "low"));
    assert_eq!(
        warnings(&agent),
        Vec::<String>::new(),
        "superseded: the later change's value is no fallback"
    );
    answer_id(&mut agent, &second, config_at("pro", "low"));
    assert_eq!(
        warnings(&agent),
        ["The agent didn't set model to Flash. It reports Pro."],
        "the latest change is judged on its own"
    );
    assert_eq!(
        model_shown(&agent),
        Some("pro".to_string()),
        "the agent's reported model"
    );

    let mut launch = Agent::new(LaunchPlan {
        model: Some("pro".to_string()),
        ..plan()
    });
    launch.begin();
    launch.answer("initialize", json!({ "agentCapabilities": {} }));
    launch.answer(
        "session/new",
        json!({ "sessionId": "s1", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    let step = launch.expect_request("session/set_config_option");
    assert_eq!(
        launch.sent.last().expect("sent")["params"]["value"],
        "pro",
        "the premise: the launch sets its model"
    );
    launch.events.clear();
    answer_id(&mut launch, &step, config_at("flash", "low"));
    assert_eq!(
        warnings(&launch),
        ["The agent didn't set model to Pro. It reports Flash."],
        "a launch's own step names the agent"
    );
    assert_eq!(model_shown(&launch), Some("flash".to_string()));
    assert_eq!(launch.driver.view().phase, DriverPhase::Ready);

    let mut agent = idle(plan());
    agent
        .input(DirectAgentInput::SetConfigOption {
            option_id: "thinking".to_string(),
            value: "high".to_string(),
        })
        .expect("the user's effort change");
    agent.answer("session/set_config_option", json!({}));
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer("session/new", json!({ "sessionId": "s2" }));
    let model = agent.expect_request("session/set_config_option");
    assert_eq!(
        agent.sent.last().expect("sent")["params"]["configId"],
        "model",
        "the premise: the model is carried first"
    );
    agent.events.clear();
    answer_id(&mut agent, &model, config_at("flash", "low"));
    assert_eq!(
        warnings(&agent),
        Vec::<String>::new(),
        "the carried model was taken"
    );
    assert_eq!(model_shown(&agent), Some("flash".to_string()));
    let effort = agent.expect_request("session/set_config_option");
    assert_eq!(
        agent.sent.last().expect("sent")["params"]["value"],
        "high",
        "the premise: the effort is carried next"
    );
    agent.events.clear();
    answer_id(&mut agent, &effort, config_at("flash", "low"));
    assert_eq!(
        warnings(&agent),
        ["The new conversation didn't use effort High. It reports Low."]
    );
    assert_eq!(
        agent
            .driver
            .view()
            .meta
            .config_options
            .iter()
            .find(|option| option.id == "thinking")
            .map(|option| option.current.clone()),
        Some("low".to_string()),
        "the new conversation's own effort is shown"
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
}

/// Why: an ID the session cannot capture would become the run's
/// conversation without ever being the one Restart resumes, so a Restart
/// would go back to the conversation the user cleared (R-BWGME, R-K32D7);
/// it is also echoed in every later request.
///
/// Specified: a clear the agent answers with a 200-character conversation
/// ID keeps `s1` and its transcript, with a warning that the conversation
/// was not cleared because Farhelm cannot record it.
#[test]
fn a_clear_to_a_conversation_farhelm_cannot_record_keeps_the_old_one() {
    let mut agent = idle(plan());
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "x".repeat(200), "configOptions": [mode_option("default")] }),
    );
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    assert!(agent.fresh_transcripts == 0, "the transcript is kept");
    assert!(
        agent
            .notices()
            .iter()
            .any(|(_, text)| text.contains("not cleared") && text.contains("cannot record")),
        "{:?}",
        agent.notices()
    );
}

/// Why: a gap (R-2G0T3) may swallow the answers a clear waits for; a clear
/// must never be left waiting for good (holding every prompt), nor leave a
/// Guarded run going on in a conversation whose asking mode was never
/// confirmed (R-3CZP5). Failing a Guarded run is only for a conversation it
/// opened: the old one was guarded already, so the user keeps it.
///
/// Specified: output lost before the agent answered `session/new` keeps the
/// old conversation, Guarded or not, with a warning that it was not
/// cleared, and sends the prompt held meanwhile to it; the agent's late
/// answer then changes nothing. Output lost after the agent named the new
/// conversation, with Guarded's switch unanswered, fails the run naming the
/// new conversation (`a_guarded_clear_cut_short_by_lost_output_fails_whatever_mode_was_reported`
/// has the other Guarded cases). Without Guarded, with only a setting
/// unanswered, the new conversation goes on with a warning that its model
/// or effort may differ, gets the held prompt, and can be cleared again
/// once that prompt's turn ends.
#[test]
fn output_lost_while_clearing_never_leaves_it_half_done() {
    for guarded in [false, true] {
        let mut waiting = idle(LaunchPlan { guarded, ..plan() });
        waiting
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        let new = waiting.expect_request("session/new");
        waiting.input(prompt("held")).expect("held");
        waiting.gap();
        let view = waiting.driver.view();
        assert_eq!(view.phase, DriverPhase::Ready, "guarded {guarded}");
        assert_eq!(view.conversation.as_deref(), Some("s1"));
        assert!(view.turn.is_some(), "the held prompt went out");
        assert_eq!(
            conversation_prompts(&waiting),
            vec![("s1".to_string(), "held".to_string())]
        );
        assert!(
            waiting
                .notices()
                .iter()
                .any(|(kind, text)| *kind == NoticeKind::Warning && text.contains("not cleared"))
        );
        waiting.line(json!({ "jsonrpc": "2.0", "id": new, "result": { "sessionId": "s2" } }));
        assert_eq!(waiting.fresh_transcripts, 0);
        assert_eq!(
            waiting.driver.view().conversation.as_deref(),
            Some("s1"),
            "a late answer to a forgotten clear"
        );
    }

    let mut guarded = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    guarded
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    guarded.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": [mode_option("yolo")] }),
    );
    guarded.expect_request("session/set_config_option");
    guarded.gap();
    let DriverPhase::Failed(detail) = guarded.driver.view().phase else {
        panic!("the unguarded conversation fails the run");
    };
    assert!(
        detail.contains("new conversation") && detail.contains("lost"),
        "{detail}"
    );

    let mut setting = idle(LaunchPlan {
        model: Some("pro".to_string()),
        ..plan()
    });
    setting
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    setting.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": config() }),
    );
    setting.expect_request("session/set_config_option");
    setting.input(prompt("held")).expect("held");
    setting.gap();
    let view = setting.driver.view();
    assert_eq!(view.phase, DriverPhase::Ready);
    assert_eq!(view.conversation.as_deref(), Some("s2"));
    assert_eq!(
        conversation_prompts(&setting),
        vec![("s2".to_string(), "held".to_string())]
    );
    assert!(
        setting
            .notices()
            .iter()
            .any(|(kind, text)| *kind == NoticeKind::Warning && text.contains("model or effort"))
    );
    setting.answer("session/prompt", json!({ "stopReason": "end_turn" }));
    setting
        .input(DirectAgentInput::NewConversation)
        .expect("nothing is left waiting");
}

/// Why: a Guarded clear fails on lost output only once its new conversation
/// has opened (R-BWGME). Before that the session is still in the old
/// conversation, and the request for a new one still goes out after the
/// loss. Failing would end a session that is fine; giving the clear up would
/// leave the agent in a conversation the session no longer expects.
///
/// Specified: with a clear's `session/new` not yet handed to the agent,
/// Guarded or not, lost output says nothing about the clear, sends nothing
/// and leaves the prompt held. The agent's answer then opens the new
/// conversation, and only that one gets the prompt, once Guarded's switch,
/// if any, is confirmed.
#[test]
fn output_lost_before_a_clear_is_sent_keeps_it_waiting_guarded_or_not() {
    for guarded in [false, true] {
        let what = format!("guarded {guarded}");
        let mut agent = idle(LaunchPlan { guarded, ..plan() });
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        agent.expect_request("session/new");
        agent.input(prompt("held")).expect("held");
        agent.events.clear();

        let mut out = agent.live_step();
        agent.driver.on_gap(
            &[OutboundKind::NewConversation],
            &agent.plan,
            agent.now,
            &mut out,
        );
        agent.take(out);
        assert_eq!(agent.driver.view().phase, DriverPhase::Ready, "{what}");
        assert!(
            warnings(&agent).is_empty(),
            "{what}: {:?}",
            warnings(&agent)
        );
        assert_eq!(agent.driver.queued_prompts().len(), 1, "{what}");

        agent.answer(
            "session/new",
            json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
        );
        if guarded {
            confirm_auto(&mut agent);
        }
        assert_eq!(
            agent.driver.view().conversation.as_deref(),
            Some("s2"),
            "{what}"
        );
        assert_eq!(
            conversation_prompts(&agent),
            [("s2".to_string(), "held".to_string())],
            "{what}"
        );
    }
}

/// Why: the agent can end while a clear is out; that run had opened its
/// conversation long before, so its end must read as an ordinary end, not
/// as the early end of a session that never opened (R-BDDCN, R-158VX),
/// which would also let a user's Stop rank above it.
///
/// Specified: the agent ending while a clear waits for its answer leaves
/// the driver ready, not failed, and drops the prompt held for the new
/// conversation with a warning.
#[test]
fn the_agent_ending_while_clearing_is_an_ordinary_end() {
    let mut agent = idle(plan());
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.input(prompt("held")).expect("held");
    agent.end();
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    assert!(errors(&agent).is_empty());
    assert!(
        agent
            .notices()
            .iter()
            .any(|(kind, text)| *kind == NoticeKind::Warning
                && text.contains("queued prompt was not delivered"))
    );
}

/// Why: R-AE47K/R-650Q4: a supervisor may go away while a clear is out, so
/// the clearing phase and its pending request are checkpointed (format 2's
/// values), and the driver a new supervisor restores from them must finish
/// the clear exactly where the saved one stood.
///
/// Specified: a driver saved with its `session/new` out records the
/// clearing phase and a `new_conversation` request; restored, it takes the
/// agent's answer as the clear's (Guarded's switch to `s2` follows); saved
/// and restored again with that switch out, the answer goes on with the
/// clear's setup: exactly the old conversation's model and then its
/// effort, each a `session/set_config_option` for `s2` sent while the
/// clear still runs, after which nothing more is sent and the clear ends
/// Ready, with `s2` the conversation reported (R-BWGME, R-A6JEC).
#[test]
fn a_restored_clear_finishes_where_the_saved_one_stood() {
    let mut agent = idle(LaunchPlan {
        guarded: true,
        ..plan()
    });
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    let saved = agent.driver.save();
    assert_eq!(saved["phase"], json!({ "t": "clearing" }));
    assert!(
        saved["requests"]
            .as_array()
            .expect("requests")
            .iter()
            .any(|request| request["call"] == json!({ "t": "new_conversation" })),
        "{saved}"
    );
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("format 2's state restores");
    agent.answer("session/new", json!({ "sessionId": "s2" }));
    agent.expect_request("session/set_config_option");
    assert_eq!(
        agent.sent.last().unwrap()["params"],
        json!({"sessionId":"s2","configId":"mode","value":"auto"})
    );
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":with_mode(config_at("pro", "high"), mode_option("auto"))}),
    );
    // The new conversation reports a different model and effort, so the
    // old conversation's flash and low must both be sent again.
    // Each is asserted by name: a restore that lost either carried step
    // would otherwise still end Ready in `s2`.
    let mut sent = 0;
    for (option, value) in [("model", "flash"), ("thinking", "low")] {
        agent.expect_request("session/set_config_option");
        sent = agent.sent.len();
        assert_eq!(
            agent.sent.last().expect("a carried setting")["params"],
            json!({ "sessionId": "s2", "configId": option, "value": value }),
            "the carried {option}"
        );
        assert_eq!(
            agent.driver.state.phase,
            Phase::Clearing,
            "the clear waits for its {option}"
        );
        agent.answer("session/set_config_option", json!({}));
    }
    assert_eq!(agent.sent.len(), sent, "nothing follows the carried effort");
    let view = agent.driver.view();
    assert_eq!(view.conversation.as_deref(), Some("s2"));
    assert_eq!(view.meta.current_mode.as_deref(), Some("auto"));
    assert_eq!(agent.driver.state.phase, Phase::Ready);
}

// ---- The step bound and the conversation ID's size (R-PS4ZX, R-A6JEC) ----------

/// How many messages one step sent, and how many bytes they take together.
fn step_size(out: &Effects) -> (usize, usize) {
    (
        out.outbound.len(),
        out.outbound.iter().map(|message| message.bytes.len()).sum(),
    )
}

/// A permission request whose JSON-RPC id is as long as one may be and
/// made of quotes, which escaping doubles in the answer: the largest answer
/// a held request can need. It names no conversation, so it is the run's
/// whatever the conversation's ID.
fn costly_permission_request(index: usize) -> Value {
    let id = format!("{}{index}", "\"".repeat(DIRECT_AGENT_MAX_ID_BYTES - 1));
    json!({ "jsonrpc": "2.0", "id": id, "method": "session/request_permission",
            "params": { "toolCall": { "toolCallId": "t1", "title": "Run it" },
                        "options": [ { "optionId": "\"".repeat(DIRECT_AGENT_MAX_ID_BYTES),
                                       "name": "Yes", "kind": "allow_once" } ] } })
}

/// A prompt as costly to send as the queue's byte budget allows a sixteenth
/// of it to be: no text, and the most attachments, each a path of two-byte
/// characters, which the `file://` URI percent-encodes to three times
/// their encoded size and the link's name repeats. Give each its own ID
/// so the whole queue can round-trip through a checkpoint.
fn costly_held_prompt(index: usize) -> DirectAgentInput {
    let path = format!("/{}", "é".repeat(120));
    DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: String::new(),
        attachments: vec![path; farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ATTACHMENTS],
        recordings: Vec::new(),
        prompt_id: format!("held-{index}"),
    }
}

/// Why: the runtime admits a driver step (a line of the agent's output, a
/// gap, a viewer's input) only while the driver's declared worst case
/// still fits the checkpoint's bounds on unwritten messages, and defers or
/// refuses it otherwise (R-PS4ZX). A step that sends more than the driver
/// declares could record a checkpoint the next runtime cannot read
/// (R-HADPJ), so the declaration is pinned against the largest steps this
/// driver can take, not only argued in its docs.
///
/// Specified: the bound leaves room below `MAX_INTENTS` and
/// `MAX_INTENT_BYTES` for the record to drain into. With a 128-byte
/// conversation ID made of quotes, a turn made uncertain by a gap, eight
/// permission requests (about a call started after the gap) and eight
/// forms, whose ids all escape to twice their length, and sixteen held
/// prompts that fill the queue's byte budget with percent-encoded
/// attachments, a cancel sends the cancel, sixteen answers and all sixteen
/// prompts in one step (the most messages any step sends), within the
/// bound; answering a permission request that holds those prompts back
/// sends the answer and every prompt, within the bound too, and so does the
/// longest answer to a form. Settling eight unusable saved requests can
/// also send every held prompt in that same step.
#[test]
fn no_step_sends_more_than_the_declared_bound() {
    use crate::direct_agent::checkpoint::{MAX_INTENT_BYTES, MAX_INTENTS};
    use farhelm_proto::direct_agent::{
        DIRECT_AGENT_MAX_QUESTION_RESPONSE, QuestionAction, QuestionAnswer, QuestionValue,
    };

    let bound = STEP_BOUND;
    assert!(bound.messages < MAX_INTENTS && bound.bytes < MAX_INTENT_BYTES);

    let conversation = "\"".repeat(MAX_SENT_CONVERSATION_ID);
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({ "sessionId": &conversation }));
    agent.input(prompt("run")).expect("turn 1");
    agent.gap();
    // The requests' call, started after the gap: a request about a call not
    // seen since would be cancelled, never held.
    agent.line(json!({ "jsonrpc": "2.0", "method": "session/update",
        "params": { "sessionId": conversation, "update": {
            "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Run it",
            "kind": "execute", "status": "in_progress" } } }));
    for index in 0..MAX_PENDING_PERMISSIONS {
        agent.line(costly_permission_request(index));
    }
    assert_eq!(
        agent.driver.view().pending_permissions.len(),
        MAX_PENDING_PERMISSIONS
    );
    for index in 0..MAX_PENDING_QUESTIONS {
        let id = format!("{}f{index}", "\"".repeat(DIRECT_AGENT_MAX_ID_BYTES - 2));
        agent.line(
            json!({ "jsonrpc": "2.0", "id": id, "method": "elicitation/create", "params": {
            "sessionId": &conversation, "mode": "form", "message": "Which?",
            "requestedSchema": { "type": "object",
                                 "properties": { "a": { "type": "string" } } } } }),
        );
    }
    assert_eq!(
        agent.driver.view().pending_questions.len(),
        MAX_PENDING_QUESTIONS
    );
    for index in 0..MAX_QUEUED_PROMPTS {
        agent
            .input(costly_held_prompt(index))
            .expect("held behind the requests");
    }
    assert_eq!(agent.driver.queued_prompts().len(), MAX_QUEUED_PROMPTS);

    let open = agent.driver.view().turn.expect("premise: a turn is open");
    let mut out = Effects::default();
    agent
        .driver
        .on_input(stop(open.turn), &agent.plan, 10_000, &mut out)
        .expect("cancel");
    let (messages, bytes) = step_size(&out);
    assert_eq!(
        messages,
        1 + MAX_PENDING_PERMISSIONS + MAX_PENDING_QUESTIONS + MAX_QUEUED_PROMPTS,
        "the premise: the cancel, every answer and every held prompt in one step"
    );
    assert!(messages <= bound.messages, "{messages} messages");
    assert!(bytes <= bound.bytes, "{bytes} bytes, over {}", bound.bytes);
    agent.take(out);

    let mut restored = Agent::new(plan());
    restored.open(json!({}), json!({ "sessionId": conversation }));
    for index in 0..MAX_PENDING_PERMISSIONS {
        restored.line(costly_permission_request(index));
    }
    for index in 0..MAX_QUEUED_PROMPTS {
        restored.input(costly_held_prompt(index)).expect("held");
    }
    let mut saved = restored.driver.save();
    for wait in saved["permissions"].as_array_mut().unwrap() {
        wait["options"][0]["acp_id"] = json!("");
    }
    let mut driver = AcpDriver::restore(&ADAPTER, saved).expect("older saved choices");
    assert!(driver.has_unsettled_restored());
    let mut out = Effects::default();
    driver.settle_restored(10_000, &mut out);
    let (messages, bytes) = step_size(&out);
    assert_eq!(messages, MAX_PENDING_PERMISSIONS + MAX_QUEUED_PROMPTS);
    assert!(
        messages <= bound.messages && bytes <= bound.bytes,
        "{bytes} bytes"
    );

    let mut held = Agent::new(plan());
    held.open(json!({}), json!({ "sessionId": conversation }));
    held.input(prompt("run")).expect("turn 1");
    held.line(costly_permission_request(0));
    for index in 0..MAX_QUEUED_PROMPTS {
        held.input(costly_held_prompt(index))
            .expect("held behind the request");
    }
    let request_id = held.driver.view().pending_permissions[0].request_id.clone();
    let mut out = Effects::default();
    held.driver
        .on_input(
            DirectAgentInput::RespondPermission {
                request_id,
                option_id: "o0".to_string(),
            },
            &held.plan,
            10_000,
            &mut out,
        )
        .expect("answer");
    let (messages, bytes) = step_size(&out);
    assert_eq!(
        messages,
        1 + MAX_QUEUED_PROMPTS,
        "the answer and every held prompt"
    );
    assert!(
        messages <= bound.messages && bytes <= bound.bytes,
        "{bytes} bytes"
    );

    // The same queue behind a form.
    let mut asked = Agent::new(plan());
    asked.open(json!({}), json!({ "sessionId": conversation }));
    asked.input(prompt("run")).expect("turn 1");
    asked.line(
        json!({ "jsonrpc": "2.0", "id": 900, "method": "elicitation/create", "params": {
        "sessionId": conversation, "mode": "form", "message": "Which?",
        "requestedSchema": { "type": "object",
                             "properties": { "a": { "type": "string" } } } } }),
    );
    for index in 0..MAX_QUEUED_PROMPTS {
        asked
            .input(costly_held_prompt(index))
            .expect("held behind the form");
    }
    let form = asked.driver.view().pending_questions[0].clone();
    let mut out = Effects::default();
    asked
        .driver
        .on_input(
            DirectAgentInput::RespondQuestion {
                request_id: form.request_id,
                submission_id: "try-1".to_string(),
                action: QuestionAction::Submit,
                content: vec![QuestionAnswer {
                    field: form.fields[0].id.clone(),
                    value: QuestionValue::Text {
                        text: "x".repeat(DIRECT_AGENT_MAX_QUESTION_RESPONSE - 1024),
                    },
                }],
            },
            &asked.plan,
            10_000,
            &mut out,
        )
        .expect("answer");
    let (messages, bytes) = step_size(&out);
    assert_eq!(
        messages,
        1 + MAX_QUEUED_PROMPTS,
        "the form's answer and every held prompt"
    );
    assert!(
        messages <= bound.messages && bytes <= bound.bytes,
        "{bytes} bytes"
    );
}

/// The warnings the driver showed.
fn warnings(agent: &Agent) -> Vec<String> {
    agent
        .notices()
        .into_iter()
        .filter(|(kind, _)| *kind == NoticeKind::Warning)
        .map(|(_, text)| text)
        .collect()
}

/// Why: the conversation ID rides on every prompt, setting and cancel, and
/// a `/clear` already refuses a new conversation whose ID is too long for
/// the capture; a run that opened or resumed one anyway would echo it,
/// unbounded, in every request it sends, which the runtime's bound on
/// unwritten messages cannot allow for (R-PS4ZX), and Restart could not
/// continue it. The decision (2026-12-12) applies the same 128-byte size
/// bound at opening, startup and Restart alike, failing the start visibly,
/// and never drops a prompt the user was told was accepted without naming
/// it.
///
/// Specified: an agent that answers `session/new`, `session/resume` or
/// `session/load` with a conversation ID of 129 bytes fails the start: the
/// error, which is the run's, gives the ID's size and the 128-byte bound and
/// says no prompt was sent; nothing is sent after the opening (no setting,
/// no initial prompt); a prompt held while the session started is dropped
/// with a warning that quotes it; the run reports no conversation; a load's
/// replay gives the carried transcript back. An ID of exactly 128 bytes
/// opens the session. A Restart whose saved conversation ID is over the
/// bound fails before it opens anything. The capture's own check, which
/// `/clear` applies, refuses one byte more than the bound and takes a
/// plausible ID of exactly it, so the two bounds are one.
#[test]
fn a_conversation_id_past_the_bound_fails_the_start_and_names_held_prompts() {
    assert!(!ADAPTER.accepts_conversation(&"x".repeat(MAX_SENT_CONVERSATION_ID + 1)));
    assert!(ADAPTER.accepts_conversation(&"x".repeat(MAX_SENT_CONVERSATION_ID)));

    let long = "c".repeat(MAX_SENT_CONVERSATION_ID + 1);
    let capabilities = json!({ "loadSession": true, "sessionCapabilities": { "resume": {} } });
    let launch = LaunchPlan {
        initial_prompt: Some("fix the build".to_string()),
        model: Some("pro".to_string()),
        ..plan()
    };
    let cases = [
        (
            "session/new",
            launch.clone(),
            json!({ "agentCapabilities": capabilities }),
        ),
        (
            "session/resume",
            LaunchPlan {
                conversation: Some("c-42".to_string()),
                ..launch.clone()
            },
            json!({ "agentCapabilities": capabilities }),
        ),
        (
            "session/load",
            LaunchPlan {
                conversation: Some("c-42".to_string()),
                ..launch.clone()
            },
            json!({ "agentCapabilities": { "loadSession": true } }),
        ),
    ];
    for (method, plan, initialize) in cases {
        let mut agent = Agent::new(plan);
        agent.begin();
        agent
            .input(prompt("held while\nstarting"))
            .expect("held while the session starts");
        agent.answer("initialize", initialize);
        agent.answer(
            method,
            json!({ "sessionId": long, "configOptions": with_mode(config(), mode_option("default")) }),
        );
        assert_eq!(agent.methods(), vec!["initialize", method], "{method}");
        let view = agent.driver.view();
        let DriverPhase::Failed(detail) = &view.phase else {
            panic!("{method}: the start failed: {:?}", view.phase);
        };
        assert!(
            detail.contains("129 bytes")
                && detail.contains("128 bytes")
                && detail.contains("no prompt was sent"),
            "{method}: {detail}"
        );
        assert_eq!(errors(&agent), vec![detail.clone()], "{method}");
        assert!(view.conversation.is_none(), "{method}");
        assert!(agent.driver.queued_prompts().is_empty(), "{method}");
        assert!(
            warnings(&agent)
                .iter()
                .any(|text| text.contains("queued prompt was not delivered")
                    && text.contains("\"held while\\nstarting\"")),
            "{method}: {:?}",
            warnings(&agent)
        );
        if method == "session/load" {
            assert_eq!(agent.rehydrate, vec![Rehydrate::Begin, Rehydrate::Failed]);
        }
    }

    let mut fits = Agent::new(plan());
    fits.open(
        json!({ "sessionCapabilities": { "resume": {} } }),
        json!({ "sessionId": "c".repeat(MAX_SENT_CONVERSATION_ID) }),
    );
    assert_eq!(fits.driver.view().phase, DriverPhase::Ready);
    fits.input(prompt("go"))
        .expect("an ID at the bound takes prompts");

    let mut restart = Agent::new(LaunchPlan {
        conversation: Some(long.clone()),
        restart: true,
        ..plan()
    });
    restart.begin();
    restart.answer("initialize", json!({ "agentCapabilities": capabilities }));
    assert_eq!(restart.methods(), vec!["initialize"]);
    let DriverPhase::Failed(detail) = restart.driver.view().phase else {
        panic!("the Restart failed");
    };
    assert!(detail.contains("129 bytes"), "{detail}");
}

/// Why: earlier builds opened conversations of any length, and their saved
/// sessions must stay readable with their transcripts (R-AE47K, R-HADPJ);
/// but such a run can send nothing that carries its ID within the bound on
/// unwritten messages (R-PS4ZX). The decision (2026-12-12) is that it
/// refuses further work, shows which accepted prompts will not go, and
/// never drops one silently; a `/clear`, whose request names no
/// conversation, is the way on within the run.
///
/// Specified: a ready state saved with a 200-byte conversation ID and two
/// held prompts restores; settling the restore drops both, each with a
/// warning naming it (its text escaped and quoted, with its attachment
/// count); a second restore says nothing more. A prompt, a mode change and
/// a setting change are then refused naming the ID's size bound and
/// `/clear`, with nothing sent; a cancel with no turn open does nothing.
/// A `/clear` opens a new conversation, after which a prompt goes to it.
#[test]
fn a_restored_conversation_past_the_bound_takes_no_work_and_names_each_held_prompt() {
    let mut agent = idle(plan());
    let mut saved = agent.driver.save();
    saved["session_id"] = json!("x".repeat(200));
    saved["queued"] = json!([
        { "text": "first \"one\"\nsecond line", "attachments": [] },
        { "text": "y".repeat(100), "attachments": ["/work/notes.txt"] },
    ]);
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("an old session stays readable");
    let sent_before = agent.sent.len();
    let mut out = Effects::default();
    agent.driver.on_restored(FORMAT_V9, false, false, &mut out);
    assert!(out.outbound.is_empty());
    agent.take(out);
    let dropped: Vec<String> = warnings(&agent)
        .into_iter()
        .filter(|text| text.contains("queued prompt was not delivered"))
        .collect();
    assert_eq!(dropped.len(), 2, "{dropped:?}");
    assert!(
        dropped[0].contains(r#"("first \"one\"\nsecond line")"#)
            && dropped[0].contains("128 bytes"),
        "{}",
        dropped[0]
    );
    assert!(
        dropped[1].contains(&format!("(\"{}…\", 1 attachment)", "y".repeat(60))),
        "{}",
        dropped[1]
    );
    assert!(agent.driver.queued_prompts().is_empty());

    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
    let mut again = Effects::default();
    agent
        .driver
        .on_restored(FORMAT_V9, false, false, &mut again);
    assert!(
        again.is_empty(),
        "a second restore has nothing left to settle"
    );

    for refused in [
        prompt("more"),
        DirectAgentInput::SetMode {
            mode_id: "auto".to_string(),
        },
        DirectAgentInput::SetConfigOption {
            option_id: "model".to_string(),
            value: "pro".to_string(),
        },
    ] {
        let why = agent.input(refused).expect_err("refused");
        assert!(why.contains("128 bytes") && why.contains("/clear"), "{why}");
    }
    agent
        .input(stop(1))
        .expect("no turn is open, so there is nothing to cancel");
    assert_eq!(agent.sent.len(), sent_before, "nothing was sent");

    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": config() }),
    );
    // The model and effort the old conversation had are carried over, one
    // setting at a time, before the new conversation takes prompts.
    while agent.sent.last().expect("sent")["method"] == "session/set_config_option" {
        let before = agent.sent.len();
        agent.answer("session/set_config_option", json!({}));
        if agent.sent.len() == before {
            break;
        }
    }
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert_eq!(agent.driver.state.phase, Phase::Ready);
    agent
        .input(prompt("fresh"))
        .expect("the new conversation takes prompts");
    assert_eq!(
        conversation_prompts(&agent).last(),
        Some(&("s2".to_string(), "fresh".to_string()))
    );
}

/// Why: R-A6JEC promises two things of a restored run whose conversation ID
/// is past the bound while a turn is open. A cancel names the conversation
/// (`session/cancel`), so it is refused like every other request that would
/// carry the ID unbounded (R-PS4ZX). A permission answer names only the
/// agent's own request, so it must still go: refusing it too would leave
/// the agent waiting on a question nobody can answer, and the turn could
/// then neither go on nor end.
///
/// Specified: a state saved mid-turn with a 200-byte conversation ID and
/// one pending permission request restores with its turn still open; a
/// cancel is refused naming the 128-byte bound, nothing is sent and the
/// turn goes on; answering the request is accepted and sends the agent's
/// own request id with the chosen option, and nothing is left pending.
#[test]
fn a_restored_conversation_past_the_bound_refuses_a_cancel_and_takes_a_permission_answer() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("go")).expect("prompt");
    agent.line(permission_request(42));
    assert_eq!(
        agent.driver.view().pending_permissions.len(),
        1,
        "premise: a request waits"
    );
    let mut saved = agent.driver.save();
    saved["session_id"] = json!("x".repeat(200));
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("an old session stays readable");
    let mut out = Effects::default();
    agent.driver.on_restored(FORMAT_V9, false, false, &mut out);
    agent.take(out);
    assert!(
        agent.driver.view().turn.is_some(),
        "premise: the turn is open"
    );

    let before = agent.sent.len();
    let why = agent
        .stop_turn()
        .expect_err("a stop of a turn names the conversation");
    assert!(why.contains("128 bytes"), "{why}");
    assert_eq!(agent.sent.len(), before, "nothing was sent");
    assert!(agent.driver.view().turn.is_some(), "the turn goes on");

    let request = agent.driver.view().pending_permissions[0].clone();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: request.options[0].id.clone(),
        })
        .expect("a permission answer names no conversation");
    assert_eq!(
        agent.sent.last().expect("the answer"),
        &json!({ "jsonrpc": "2.0", "id": 42,
                 "result": { "outcome": { "outcome": "selected", "optionId": "yes" } } })
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
}

// ---------------------------------------------------------------------------
// A permission request's whole action (R-2G0T3)
// ---------------------------------------------------------------------------

/// The agent's side of permission request `id` about the call `tool_call`
/// (the request's ACP `toolCall` object), offering to allow once or to
/// refuse once.
fn ask(id: &str, tool_call: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "session/request_permission",
            "params": { "sessionId": "s1", "toolCall": tool_call,
                        "options": [
                            { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                            { "optionId": "deny", "name": "Deny", "kind": "reject_once" } ] } })
}

/// The start of an agent's `session/update` that the runtime dropped for its
/// length, cut before anything says what the update was about.
const DROPPED_UPDATE: &[u8] =
    br#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":"#;

/// Whether the driver answered the agent's request `id` as cancelled.
fn answered_cancelled(agent: &Agent, id: &str) -> bool {
    agent.sent.contains(&json!({ "jsonrpc": "2.0", "id": id,
                                 "result": { "outcome": { "outcome": "cancelled" } } }))
}

/// The requests shown to viewers in `events`.
fn requests_shown(events: &[DirectAgentOutput]) -> Vec<PermissionRequest> {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::PermissionRequested(request) => Some(request.clone()),
            _ => None,
        })
        .collect()
}

/// An ACP text content part holding `text`.
fn text_part(text: &str) -> Value {
    json!({ "type": "content", "content": { "type": "text", "text": text } })
}

/// A missing image and a malformed edit both leave a part out of the
/// drawer. Only the image lets the other edit's counts stand for the call.
/// Even a call without any displayable parts must report what it left out.
#[test]
fn unshown_tool_parts_preserve_only_known_diff_totals() {
    let edit = json!({"type":"diff", "path":"/a", "oldText":"old\n", "newText":"one\ntwo\n"});
    let image = json!({"type":"content", "content":{"type":"image", "data":"AAAA", "mimeType":"image/png"}});
    let malformed = json!({"type":"diff", "path":"/b", "newText":false});
    let counts = ToolDiffTotals {
        added: 2,
        removed: 1,
    };
    for (other, expected) in [(image.clone(), Some(counts)), (malformed, None)] {
        let (body, totals, omitted) = tool_body(&[edit.clone(), other], false);
        assert_eq!(body, [body_part(&edit).expect("a readable edit")]);
        assert_eq!(omitted, 1);
        assert_eq!(totals, expected);
    }
    let terminal = json!({"type":"terminal", "terminalId":"t"});
    assert_eq!(tool_body(&[image, terminal], false), (vec![], None, 2));
}

/// An overlong path leaves its edit out of the drawer and the omitted
/// part count. Its lines still belong in the totals if an image is omitted
/// or the event needs a cut. A malformed diff makes the totals unknowable.
/// The path alone never causes totals to appear on the stream.
#[test]
fn an_edit_with_an_overlong_path_still_counts_toward_the_total() {
    use crate::direct_agent::transcript::{MAX_EVENT_BYTES, encoded_len, fit_event};
    use farhelm_proto::direct_agent::DIRECT_AGENT_MAX_PATH_BYTES;

    // One added line fits the drawer but forces another cut once JSON
    // escapes it. A recount then would miss the two lines at the long path.
    let escaped =
        json!({"type":"diff", "path":"/a", "newText":"\u{1}".repeat(MAX_EVENT_BYTES / 5)});
    let short = json!({"type":"diff", "path":"/a", "newText":"one\n"});
    let path = "b".repeat(DIRECT_AGENT_MAX_PATH_BYTES + 1);
    let hidden = json!({"type":"diff", "path":path, "newText":"one\ntwo\n"});
    let image = json!({"type":"content", "content":{"type":"image", "data":"AAAA", "mimeType":"image/png"}});
    let malformed = json!({"type":"diff", "path":"/c", "newText":false});
    let whole = ToolDiffTotals {
        added: 3,
        removed: 0,
    };
    for (visible, other, needs_cut, expected) in [
        (&short, Some(image.clone()), false, Some(whole)),
        (&short, Some(malformed.clone()), false, None),
        (&short, None, false, None),
        (&escaped, Some(image), true, Some(whole)),
        (&escaped, Some(malformed), true, None),
        (&escaped, None, true, Some(whole)),
    ] {
        let expected_omitted = u32::from(other.is_some());
        let mut content = vec![visible.clone(), hidden.clone()];
        content.extend(other);
        let (body, diff_totals, omitted_parts) = tool_body(&content, false);
        assert_eq!(body, [body_part(visible).expect("a readable edit")]);
        assert_eq!(omitted_parts, expected_omitted);
        let event = DirectAgentOutput::ToolCallFinished {
            id: call(0),
            outcome: ToolOutcome::Completed,
            exit_code: None,
            finished_at_ms: None,
            body: Some(body),
            diff_totals,
            omitted_parts,
        };
        assert_eq!(encoded_len(&event) > MAX_EVENT_BYTES, needs_cut);
        let fitted = fit_event(event);
        let [
            DirectAgentOutput::ToolCallFinished {
                body: Some(body),
                diff_totals,
                omitted_parts,
                ..
            },
        ] = fitted.as_slice()
        else {
            panic!("expected a single finish with its drawer")
        };
        assert!(
            matches!(body.as_slice(), [ToolBody::Diff { truncated, .. }] if *truncated == needs_cut)
        );
        assert_eq!((*diff_totals, *omitted_parts), (expected, expected_omitted));
    }
}

/// The only diff can fall past the drawer's 64th part. Count it on
/// starts, replacements and finishes even though only the approval
/// request can show it. The request keeps every changed byte (R-2G0T3).
#[test]
fn the_drawer_counts_parts_that_only_the_request_keeps() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("edit")).expect("prompt");
    let mut content = vec![text_part("log"); MAX_KEPT_LIST];
    content.push(json!({"type":"diff", "path":"/a", "oldText":"old\n", "newText":"one\ntwo\n"}));
    let from = agent.events.len();
    agent.update(
        json!({"sessionUpdate":"tool_call","toolCallId":"t","kind":"edit",
        "title":"edit","status":"pending","content":content}),
    );
    agent.line(ask("ask", json!({"toolCallId":"t","title":"edit"})));
    let request = &agent.driver.view().pending_permissions[0];
    assert_eq!(request.body.len(), MAX_KEPT_LIST + 1);
    assert_eq!(
        request.body[MAX_KEPT_LIST],
        ToolBody::Diff {
            path: "/a".into(),
            old_text: Some("old\n".into()),
            new_text: "one\ntwo\n".into(),
            truncated: false
        }
    );
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: "o0".into(),
        })
        .expect("allow");
    for status in ["in_progress", "completed"] {
        agent.update(json!({"sessionUpdate":"tool_call_update","toolCallId":"t",
            "status":status,"content":content}));
    }
    let events = events_since(&agent, from);
    let mut seen = Vec::new();
    for event in &events {
        let (kind, body, totals, omitted) = match event {
            DirectAgentOutput::ToolCallStarted {
                body,
                diff_totals,
                omitted_parts,
                ..
            } => ("start", body, diff_totals, omitted_parts),
            DirectAgentOutput::ToolCallUpdated {
                body: Some(body),
                diff_totals,
                omitted_parts,
                ..
            } => ("update", body, diff_totals, omitted_parts),
            DirectAgentOutput::ToolCallFinished {
                body: Some(body),
                diff_totals,
                omitted_parts,
                ..
            } => ("finish", body, diff_totals, omitted_parts),
            _ => continue,
        };
        assert_eq!(body.len(), MAX_KEPT_LIST);
        assert!(
            body.iter()
                .all(|part| matches!(part, ToolBody::Text { text } if text == "log"))
        );
        assert_eq!(
            *totals,
            Some(ToolDiffTotals {
                added: 2,
                removed: 1
            })
        );
        assert_eq!(*omitted, 1);
        seen.push(kind);
    }
    assert_eq!(seen, ["start", "update", "finish"]);
}

/// Why: the ask bar used to take a request's details from the call's
/// drawer in the transcript, whose copy is cut to the event bound,
/// and to show a title cut to 1 KiB, so a user could allow a
/// command or edit whose end they were never shown. The trailing review's
/// truncation case: R-2G0T3 wants the exact action whole, independent of
/// the transcript, through a restart.
///
/// Specified: the agent starts `t1` with a path and a diff larger than the
/// drawer keeps, then asks about `t1` with a 2.7 KiB title and nothing
/// else. The pending request, and the request viewers are shown, carry
/// that title whole and the call's path and diff whole, where the drawer's
/// start carries the diff cut. The call's own title, which the new one
/// replaces, leads the body, apart from the diff by an empty part; the
/// drawer gets one update (the new title).
/// After a save and restore the request is the same, and allowing it goes
/// out under the agent's ID.
#[test]
fn a_request_about_a_running_call_shows_its_whole_action() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("refactor")).expect("prompt");
    let old_text = "old line\n".repeat(3000);
    let new_text = "new line\n".repeat(3000);
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit lib.rs",
        "kind": "edit", "status": "pending",
        "locations": [ { "path": "/work/src/lib.rs", "line": 12 } ],
        "content": [ { "type": "diff", "path": "/work/src/lib.rs",
                       "oldText": old_text, "newText": new_text } ] }),
    );
    let title = format!("Edit lib.rs{}", " and more".repeat(300));
    let from = agent.events.len();
    agent.line(ask("ask-1", json!({ "toolCallId": "t1", "title": title })));

    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 1, "held");
    let request = &pending[0];
    assert_eq!(request.tool_call, Some(call(0)));
    assert_eq!(request.title, title, "the title whole");
    assert_eq!(
        request.locations,
        [ToolLocation {
            path: "/work/src/lib.rs".to_string(),
            line: Some(12),
        }]
    );
    let whole = ToolBody::Diff {
        truncated: false,
        path: "/work/src/lib.rs".to_string(),
        old_text: Some(old_text),
        new_text,
    };
    assert_eq!(
        request.body,
        [
            ToolBody::Text {
                text: "Edit lib.rs".to_string(),
            },
            ToolBody::Text {
                text: String::new(),
            },
            whole.clone(),
        ],
        "the call's own title, an empty part, then its diff whole"
    );
    let events = events_since(&agent, from);
    assert_eq!(requests_shown(&events), pending, "viewers are shown it");
    assert_eq!(tool_events(&events), [("update", call(0))]);
    let drawer = agent
        .events
        .iter()
        .find_map(|event| match event {
            DirectAgentOutput::ToolCallStarted { body, .. } => Some(body.clone()),
            _ => None,
        })
        .expect("the drawer's start");
    assert_ne!(drawer, [whole], "premise: the drawer's copy is cut");

    let restored = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
    assert_eq!(restored.view().pending_permissions, pending);
    agent.driver = restored;
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: "o0".to_string(),
        })
        .expect("an answer that allows");
    assert_eq!(
        agent.sent.last().expect("the answer"),
        &json!({ "jsonrpc": "2.0", "id": "ask-1",
                 "result": { "outcome": { "outcome": "selected", "optionId": "allow" } } })
    );
}

/// Why: ACP lets a request, and any update, replace a field of the call it
/// is about while leaving the others as they were. The ask bar used to
/// show the call's drawer, so a request bringing a new diff could be shown
/// with the older one, and an update arriving while the request waited
/// changed what an Allow already on screen approved: the trailing review's
/// update-loss case. R-2G0T3 binds an answer to the action shown for that
/// request.
///
/// Specified: `t1` starts with a title, a path and diff "one" to "two"; a
/// request about it giving only diff "one" to "three" shows the call's
/// title and path with the request's own diff, and the drawer is updated
/// with that diff. An update to `t1` (a new title, path and diff "one" to
/// "four") while it waits leaves the pending request as it was and shows
/// no request again; the update also moves the call to another path. Once
/// it is answered, a request about `t1` giving nothing shows the call's
/// latest title, path and diff.
#[test]
fn a_pending_request_keeps_the_action_it_was_asked_with() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("edit")).expect("prompt");
    let diff = |new: &str| json!({ "type": "diff", "path": "/work/a.rs", "oldText": "one", "newText": new });
    let kept = |new: &str| ToolBody::Diff {
        truncated: false,
        path: "/work/a.rs".to_string(),
        old_text: Some("one".to_string()),
        new_text: new.to_string(),
    };
    let location = ToolLocation {
        path: "/work/a.rs".to_string(),
        line: None,
    };
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit a.rs",
        "kind": "edit", "status": "pending", "locations": [ { "path": "/work/a.rs" } ],
        "content": [ diff("two") ] }),
    );
    let from = agent.events.len();
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t1", "content": [ diff("three") ] }),
    ));
    let asked = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(asked.title, "Edit a.rs", "the call's title, left out");
    assert_eq!(
        asked.locations,
        std::slice::from_ref(&location),
        "the call's path"
    );
    assert_eq!(asked.body, [kept("three")], "the request's own diff");
    assert!(
        events_since(&agent, from).contains(&DirectAgentOutput::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: call(0),
            title: None,
            locations: None,
            body: Some(vec![kept("three")]),
        }),
        "the drawer shows what the request gave"
    );

    let from = agent.events.len();
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
        "title": "Edit a.rs again", "locations": [ { "path": "/work/b.rs", "line": 3 } ],
        "content": [ diff("four") ] }),
    );
    assert_eq!(
        agent.driver.view().pending_permissions,
        std::slice::from_ref(&asked),
        "the question asked does not change"
    );
    let events = events_since(&agent, from);
    assert_eq!(tool_events(&events), [("update", call(0))]);
    assert_eq!(requests_shown(&events), [], "no request is shown again");

    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: asked.request_id.clone(),
            option_id: "o0".to_string(),
        })
        .expect("answer");
    agent.line(ask("ask-2", json!({ "toolCallId": "t1" })));
    let next = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(next.tool_call, Some(call(0)));
    assert_eq!(next.title, "Edit a.rs again");
    assert_eq!(
        next.locations,
        [ToolLocation {
            path: "/work/b.rs".to_string(),
            line: Some(3),
        }]
    );
    assert_eq!(next.body, [kept("four")], "what the call last reported");
}

/// Why: an agent can put a command in a call's title and then ask about the
/// call under a short title of its own. ACP takes the request's title as
/// the call's new one, so the ask bar showed only the summary and the
/// command (`echo ok` then `rm -rf ~` in the trailing review's case) was
/// nowhere on screen while the user decided (R-N40W8, R-2G0T3). The
/// request must carry the call's own title too, whole. The call must keep
/// that own title rather than the summary, or the next request about it
/// would hide the command again, or show the first summary where the
/// command belongs.
///
/// Specified: `t1` starts titled with a two-line command and no content. A
/// request about it titled "Run shell command" shows that title, with the
/// command whole as the first and only body part; the call's drawer takes
/// the new title. The request is the same after a save and restore. Once
/// answered, a request repeating "Run shell command" shows the command as
/// its body again; one leaving the title out shows the command as its
/// title, with no body; one titled "Step two" shows the command as its
/// body, never "Run shell command". After a `tool_call_update` retitles
/// `t1` with another command, a request repeating "Run shell command"
/// shows that new command as its body. Beside it, a call `t2` whose request
/// repeats its title shows it with the call's output alone, and a request
/// retitling `t2` shows its title, an empty part, then the output, so the
/// two do not run together.
#[test]
fn a_request_retitling_its_call_still_shows_the_calls_own_title() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("clean up")).expect("prompt");
    let command = "echo ok\nrm -rf ~";
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": command,
        "kind": "execute", "status": "pending" }),
    );
    let from = agent.events.len();
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Run shell command" }),
    ));
    let asked = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(asked.tool_call, Some(call(0)));
    assert_eq!(asked.title, "Run shell command");
    assert_eq!(
        asked.body,
        [ToolBody::Text {
            text: command.to_string(),
        }],
        "the call's own title, whole"
    );
    let events = events_since(&agent, from);
    assert_eq!(requests_shown(&events), std::slice::from_ref(&asked));
    assert!(
        events.contains(&DirectAgentOutput::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: call(0),
            title: Some("Run shell command".to_string()),
            locations: None,
            body: None,
        }),
        "the drawer takes the request's title: {events:?}"
    );
    let restored = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
    assert_eq!(
        restored.view().pending_permissions,
        std::slice::from_ref(&asked)
    );
    agent.driver = restored;

    let own = || {
        vec![ToolBody::Text {
            text: command.to_string(),
        }]
    };
    for (id, tool_call, title, body) in [
        (
            "ask-2",
            json!({ "toolCallId": "t1", "title": "Run shell command" }),
            "Run shell command",
            own(),
        ),
        ("ask-3", json!({ "toolCallId": "t1" }), command, Vec::new()),
        (
            "ask-4",
            json!({ "toolCallId": "t1", "title": "Step two" }),
            "Step two",
            own(),
        ),
    ] {
        let waiting = agent.driver.view().pending_permissions[0]
            .request_id
            .clone();
        agent
            .input(DirectAgentInput::RespondPermission {
                request_id: waiting,
                option_id: "o1".to_string(),
            })
            .expect("answer");
        agent.line(ask(id, tool_call));
        let next = agent.driver.view().pending_permissions[0].clone();
        assert_eq!(next.title, title, "{id}");
        assert_eq!(next.body, body, "{id}");
    }

    // The agent's own update is what moves the call's own title.
    let waiting = agent.driver.view().pending_permissions[0]
        .request_id
        .clone();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: waiting,
            option_id: "o1".to_string(),
        })
        .expect("answer");
    let updated = "echo ok\nrm -rf /tmp/scratch";
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
        "title": updated }),
    );
    agent.line(ask(
        "ask-5",
        json!({ "toolCallId": "t1", "title": "Run shell command" }),
    ));
    let next = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(next.title, "Run shell command");
    assert_eq!(
        next.body,
        [ToolBody::Text {
            text: updated.to_string(),
        }],
        "the title the agent's update gave"
    );

    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build")).expect("prompt");
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t2", "title": "make",
        "kind": "execute", "status": "pending", "content": [ text_part("building") ] }),
    );
    agent.line(ask("ask-1", json!({ "toolCallId": "t2", "title": "make" })));
    let repeated = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(repeated.title, "make");
    assert_eq!(
        repeated.body,
        [ToolBody::Text {
            text: "building".to_string(),
        }],
        "the call's output alone"
    );
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: repeated.request_id,
            option_id: "o1".to_string(),
        })
        .expect("answer");
    agent.line(ask(
        "ask-2",
        json!({ "toolCallId": "t2", "title": "Build" }),
    ));
    let retitled = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(retitled.title, "Build");
    assert_eq!(
        retitled.body,
        ["make", "", "building"].map(|text| ToolBody::Text {
            text: text.to_string()
        }),
        "the own title, apart from the output"
    );
}

/// Why: an agent can name a call first in a permission request, before any
/// `tool_call` reports it, and that request's title is then the only name
/// the agent gave it. No title of the agent's can hide behind it, so the
/// call keeps it as its own (R-2G0T3): a later request about the call that
/// gives no title must still show that name, not "The agent asks for
/// permission". A request's title fills only a missing own title, never
/// replaces one, or a summary could stand in for a command.
///
/// Specified: a request about the new call `t1` titled "Run tests", with
/// `cargo test` as its content, is held. Once answered, a request about
/// `t1` with no title shows "Run tests" and the same content, and one
/// titled "Step two" shows "Run tests" ahead of that content, apart from it
/// by an empty part.
#[test]
fn a_call_a_request_started_keeps_that_requests_title() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("test")).expect("prompt");
    let answer = |agent: &mut Agent| {
        let waiting = agent.driver.view().pending_permissions[0]
            .request_id
            .clone();
        agent
            .input(DirectAgentInput::RespondPermission {
                request_id: waiting,
                option_id: "o1".to_string(),
            })
            .expect("answer");
    };
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Run tests",
                "content": [ text_part("cargo test") ] }),
    ));
    assert!(!answered_cancelled(&agent, "ask-1"), "premise: held");
    answer(&mut agent);

    agent.line(ask("ask-2", json!({ "toolCallId": "t1" })));
    let untitled = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(untitled.tool_call, Some(call(0)));
    assert_eq!(untitled.title, "Run tests", "the name the agent gave");
    assert_eq!(
        untitled.body,
        [ToolBody::Text {
            text: "cargo test".to_string(),
        }]
    );
    answer(&mut agent);

    agent.line(ask(
        "ask-3",
        json!({ "toolCallId": "t1", "title": "Step two" }),
    ));
    let retitled = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(retitled.title, "Step two");
    assert_eq!(
        retitled.body,
        ["Run tests", "", "cargo test"].map(|text| ToolBody::Text {
            text: text.to_string()
        })
    );
}

/// Why: an agent may report a running call's start again without its
/// details. Farhelm took what was left out as empty, so it forgot the
/// command or diff reported before: the next request about the call showed
/// a short summary with Allow, and the drawer the repeat adds was blank
/// (R-2G0T3, R-N40W8).
///
/// Specified: `t1` runs with a title, a path and a diff. After its start is
/// reported again with a title alone, with nothing but its ID, or with
/// content alone, the drawer's start carries what the repeat gives and, for
/// the rest, what was known; a request giving a summary shows the call's own
/// title and the rest whole; and a request repeating what is known adds
/// nothing to the drawer. A repeat with nothing but its ID that also ends
/// the call leaves the drawer whole too. Every repeat gives the kind, the
/// one thing a call does not keep.
#[test]
fn a_repeated_start_keeps_what_it_leaves_out() {
    let diff = |new: &str| json!({ "type": "diff", "path": "/work/a.rs", "oldText": "one", "newText": new });
    let shown_diff = |new: &str| ToolBody::Diff {
        truncated: false,
        path: "/work/a.rs".to_string(),
        old_text: Some("one".to_string()),
        new_text: new.to_string(),
    };
    let text = |text: &str| ToolBody::Text {
        text: text.to_string(),
    };
    let locations = json!([ { "path": "/work/a.rs", "line": 3 } ]);
    let shown_locations = [ToolLocation {
        path: "/work/a.rs".to_string(),
        line: Some(3),
    }];
    for (what, repeat, title, new) in [
        (
            "a title alone",
            json!({ "title": "Edit a.rs again" }),
            "Edit a.rs again",
            "two",
        ),
        ("nothing but its ID", json!({}), "Edit a.rs", "two"),
        (
            "content alone",
            json!({ "content": [ diff("three") ] }),
            "Edit a.rs",
            "three",
        ),
    ] {
        let mut agent = idle(plan());
        agent.input(prompt("edit")).expect("prompt");
        agent.update(
            json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit a.rs",
                    "kind": "edit", "status": "pending", "locations": locations,
                    "content": [ diff("two") ] }),
        );
        let mut again = json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                                "kind": "edit", "status": "in_progress" });
        again
            .as_object_mut()
            .expect("fields")
            .extend(repeat.as_object().expect("fields").clone());
        let from = agent.events.len();
        agent.update(again);
        assert_eq!(
            events_since(&agent, from),
            [DirectAgentOutput::ToolCallStarted {
                diff_totals: None,
                omitted_parts: 0,
                started_at_ms: None,
                id: call(0),
                kind: ToolKind::Edit,
                title: title.to_string(),
                locations: shown_locations.to_vec(),
                body: vec![shown_diff(new)],
            }],
            "{what}: the drawer"
        );

        let from = agent.events.len();
        agent.line(ask(
            "same",
            json!({ "toolCallId": "t1", "title": title, "locations": locations,
                    "content": [ diff(new) ] }),
        ));
        assert_eq!(
            tool_events(&events_since(&agent, from)),
            [],
            "{what}: nothing new for the drawer"
        );
        agent.line(ask(
            "summary",
            json!({ "toolCallId": "t1", "title": "Run" }),
        ));
        let pending = agent.driver.view().pending_permissions;
        let [_, request] = pending.as_slice() else {
            panic!("{what}: both wait: {:?}", agent.notices());
        };
        assert_eq!(request.title, "Run", "{what}");
        assert_eq!(request.locations, shown_locations, "{what}");
        assert_eq!(
            request.body,
            [text(title), text(""), shown_diff(new)],
            "{what}: the call's own title leads what is known"
        );

        let from = agent.events.len();
        agent.update(
            json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "kind": "edit",
                    "status": "completed" }),
        );
        let ended = events_since(&agent, from);
        let Some(DirectAgentOutput::ToolCallStarted {
            title: ended_title,
            locations: ended_locations,
            body: ended_body,
            ..
        }) = ended.first()
        else {
            panic!("{what}: the repeat's start: {ended:?}");
        };
        assert_eq!(ended_title, title, "{what}, ended");
        assert_eq!(*ended_locations, shown_locations, "{what}, ended");
        assert_eq!(*ended_body, [shown_diff(new)], "{what}, ended");
    }
}

/// Why: a call can also run with no action kept, because the agent reported
/// content the stream cannot show. A sparse repeat of its start used to make
/// that action count as known and empty, so a request about it could be
/// allowed (R-2G0T3).
///
/// Specified: a call starts with a known action, and its start is then
/// reported again with such content. A request is cancelled for that reason,
/// also after further repeats with a title alone, and with a title and
/// paths. A repeat giving title, paths and content makes the
/// action known: a request that leaves them out is then held, showing them.
#[test]
fn a_repeated_start_makes_an_unknown_action_known_only_when_whole() {
    let mut agent = idle(plan());
    agent.input(prompt("look")).expect("prompt");
    let start = |fields: Value| {
        let mut start = json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                                "kind": "execute", "status": "in_progress" });
        start
            .as_object_mut()
            .expect("fields")
            .extend(fields.as_object().expect("fields").clone());
        start
    };
    agent.update(start(
        json!({ "title": "ls", "locations": [], "content": [ text_part("ls -l") ] }),
    ));
    assert!(
        agent.driver.state.calls[0].action.is_some(),
        "premise: known"
    );
    for (id, fields) in [
        (
            "unshowable",
            json!({ "title": "top", "content": [ { "type": "terminal", "terminalId": "term" } ] }),
        ),
        ("title", json!({ "title": "top" })),
        ("paths", json!({ "title": "top", "locations": [] })),
    ] {
        agent.update(start(fields));
        assert_refused(
            &mut agent,
            id,
            json!({ "toolCallId": "t1", "title": "Run" }),
            "about a tool call whose earlier details hold what Farhelm cannot show",
        );
    }
    agent.update(start(json!({ "title": "top -b", "locations": [],
                               "content": [ text_part("top -b -n 1") ] })));
    agent.line(ask("whole", json!({ "toolCallId": "t1" })));
    let pending = agent.driver.view().pending_permissions;
    let [request] = pending.as_slice() else {
        panic!("held: {:?}", agent.notices());
    };
    assert_eq!(request.title, "top -b");
    assert_eq!(
        request.body,
        [ToolBody::Text {
            text: "top -b -n 1".to_string(),
        }]
    );
}

/// Why: an agent can ask about a call before it reports the call's start
/// (R-5B6V2). When that start then gave a title alone, the diff the first
/// request brought was forgotten, and a second request giving no content
/// could be allowed without it (R-2G0T3).
///
/// Specified: a request starts `t1` with a diff, and the agent's own start
/// gives only a title. A later request about `t1` that leaves everything out
/// shows that title and the diff.
#[test]
fn the_agents_start_keeps_the_diff_a_request_brought() {
    let mut agent = idle(plan());
    agent.input(prompt("edit")).expect("prompt");
    agent.line(ask(
        "first",
        json!({ "toolCallId": "t1", "title": "Edit",
                "content": [ { "type": "diff", "path": "/work/a.rs",
                               "oldText": "one", "newText": "two" } ] }),
    ));
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit a.rs",
                "kind": "edit", "status": "in_progress" }),
    );
    agent.line(ask("second", json!({ "toolCallId": "t1" })));
    let pending = agent.driver.view().pending_permissions;
    let [first, second] = pending.as_slice() else {
        panic!("both wait: {:?}", agent.notices());
    };
    assert_eq!(second.tool_call, first.tool_call, "one call");
    assert_eq!(second.title, "Edit a.rs");
    assert_eq!(second.body, first.body);
    assert_eq!(
        second.body,
        [ToolBody::Diff {
            truncated: false,
            path: "/work/a.rs".to_string(),
            old_text: Some("one".to_string()),
            new_text: "two".to_string(),
        }]
    );
}

/// Why: an empty title names nothing. An agent that starts a call with an
/// empty title has given no title a request's summary could hide, so the
/// call must still take a held request's title as its own; otherwise a
/// later request that gives none shows an empty heading instead of the
/// name the agent did give.
///
/// Specified: a call announced with an empty title shows the generic words
/// on a request that gives no title. A held request titled "Run tests"
/// then shows that title with nothing inserted ahead of its body, and a
/// later request with no title shows "Run tests".
#[test]
fn a_call_with_an_empty_title_takes_a_requests_title() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("test")).expect("prompt");
    let answer = |agent: &mut Agent| {
        let waiting = agent.driver.view().pending_permissions[0]
            .request_id
            .clone();
        agent
            .input(DirectAgentInput::RespondPermission {
                request_id: waiting,
                option_id: "o1".to_string(),
            })
            .expect("answer");
    };
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "",
        "kind": "execute", "status": "pending", "content": [ text_part("cargo test") ] }),
    );

    agent.line(ask("ask-0", json!({ "toolCallId": "t1" })));
    assert_eq!(
        agent.driver.view().pending_permissions[0].title,
        "The agent asks for permission",
        "an empty title gets the generic words"
    );
    answer(&mut agent);

    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Run tests" }),
    ));
    let titled = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(titled.title, "Run tests");
    assert_eq!(
        titled.body,
        [ToolBody::Text {
            text: "cargo test".to_string(),
        }],
        "an empty own title is not inserted"
    );
    answer(&mut agent);

    agent.line(ask("ask-2", json!({ "toolCallId": "t1" })));
    assert_eq!(
        agent.driver.view().pending_permissions[0].title,
        "Run tests",
        "the held request's title became the call's own"
    );
}

/// Why: a request that retitles its call shows the call's own title as
/// extra body parts (R-2G0T3), and the stream lists at most 512 parts
/// (R-77XBE). A request those parts would take past the bound cannot be
/// shown whole, so it must be cancelled rather than held with part of its
/// body, or with the command dropped. The bound must be the parts this
/// rule adds, not a refusal of any call that already holds many parts.
///
/// Specified: a call holding 510 parts, retitled, is held with 512 (its own
/// title, an empty part, then its 510). A call holding 511 parts is held
/// with those 511 by a request repeating its title, so a call that full
/// can be asked about; a request retitling it, which would make 513, is
/// cancelled with the warning that names the call's own title, and only it.
#[test]
fn a_retitling_request_past_the_part_bound_is_cancelled() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("write")).expect("prompt");
    let start = |agent: &mut Agent, key: &str, parts: usize| {
        let content: Vec<Value> = (0..parts)
            .map(|index| text_part(&format!("part {index}")))
            .collect();
        agent.update(
            json!({ "sessionUpdate": "tool_call", "toolCallId": key, "title": "write parts",
            "kind": "execute", "status": "pending", "content": content }),
        );
    };
    let answer = |agent: &mut Agent| {
        let waiting = agent.driver.view().pending_permissions[0]
            .request_id
            .clone();
        agent
            .input(DirectAgentInput::RespondPermission {
                request_id: waiting,
                option_id: "o1".to_string(),
            })
            .expect("answer");
    };
    let own_title_refused = |agent: &Agent| {
        warnings(agent)
            .iter()
            .filter(|text| text.contains("beside its tool call's own title"))
            .count()
    };

    start(&mut agent, "t3", DIRECT_AGENT_MAX_LIST - 2);
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t3", "title": "Write" }),
    ));
    let held = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(held.body.len(), DIRECT_AGENT_MAX_LIST, "at the bound");
    assert_eq!(
        held.body[..3],
        ["write parts", "", "part 0"].map(|text| ToolBody::Text {
            text: text.to_string()
        })
    );
    answer(&mut agent);

    start(&mut agent, "t4", DIRECT_AGENT_MAX_LIST - 1);
    agent.line(ask(
        "ask-2",
        json!({ "toolCallId": "t4", "title": "write parts" }),
    ));
    assert!(!answered_cancelled(&agent, "ask-2"), "premise: held");
    assert_eq!(
        agent.driver.view().pending_permissions[0].body.len(),
        DIRECT_AGENT_MAX_LIST - 1
    );
    answer(&mut agent);
    assert_eq!(own_title_refused(&agent), 0);

    agent.line(ask(
        "ask-3",
        json!({ "toolCallId": "t4", "title": "Write" }),
    ));
    assert!(answered_cancelled(&agent, "ask-3"));
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert_eq!(own_title_refused(&agent), 1, "{:?}", warnings(&agent));
}

/// Why: a request about a running call can give every field, and the
/// driver used to hold it even when it had kept nothing of the call. But
/// then it does not know the call's own title either, so a request
/// retitling the call would show only its summary while the command it
/// approves is on screen nowhere (R-N40W8, R-2G0T3). Since the driver
/// cannot tell whether the request's title hides the command, such a
/// request is cancelled, whatever title it gives.
///
/// Specified: `t5` starts titled with a command and a body over one
/// request's worth, so it keeps no action. A request about it giving a
/// different title, paths and a small body is answered cancelled, with the
/// warning about details Farhelm did not keep, and nothing is pending or
/// shown.
#[test]
fn a_request_about_a_call_whose_action_was_not_kept_is_cancelled() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("clean up")).expect("prompt");
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t5",
        "title": "rm -rf ~", "kind": "execute", "status": "in_progress",
        "content": [ text_part(&"x".repeat(MAX_PENDING_PERMISSION_BYTES)) ] }));
    assert!(
        agent.driver.save()["calls"][0].get("action").is_none(),
        "premise: the call keeps no action"
    );
    let from = agent.events.len();
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t5", "title": "Run shell command", "locations": [],
                "content": [ text_part("cleaning") ] }),
    ));
    assert!(answered_cancelled(&agent, "ask-1"));
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert_eq!(requests_shown(&events_since(&agent, from)), []);
    assert!(
        warnings(&agent)
            .iter()
            .any(|text| text.contains("earlier details Farhelm did not keep")),
        "{:?}",
        warnings(&agent)
    );
}

/// Why: a format 1 or 2 checkpoint keys a running call by the ID it was
/// saved under, and an agent ID shaped like a digest replacement now maps
/// to a fresh digest, so the driver cannot match the agent's later messages
/// to such a call (R-AE47K's first accepted gap). A request about it would
/// otherwise mint a new call whose own title is the request's, and show a
/// summary title as the whole action while the command the agent titled the
/// call with before the upgrade is on screen nowhere (R-2G0T3). It is
/// cancelled like a request about any call whose action was not kept. Its
/// turn's end changes nothing, since Farhelm then ends the call without the
/// agent saying it is done. Only a new start under the ID does: an end that
/// the agent reports does not find the adopted call either.
///
/// Specified: a turn's state as format 2 held it, its call
/// `id-0123456789abcdef01234567` running under that same stream ID,
/// restores. A request naming that ID with a summary title and no body is
/// answered cancelled with the warning about details Farhelm did not keep,
/// nothing is pending, and no request is shown. So is the same request
/// after that turn was cancelled and a new prompt sent, and after the agent
/// reports the ID's call completed. Once a `tool_call` starts the ID, the
/// request is held for that call, under a minted stream ID and with the
/// command the start gave.
#[test]
fn a_request_about_an_adopted_call_under_a_digest_shaped_id_is_cancelled() {
    const ADOPTED: &str = "id-0123456789abcdef01234567";
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("deploy it")).expect("prompt");
    let turn_one = agent.expect_request("session/prompt");
    let mut saved = agent.driver.save();
    let state = saved.as_object_mut().expect("an object");
    for field in ["run_tag", "next_call", "calls"] {
        assert!(
            state.remove(field).is_some(),
            "premise: format 3 writes {field}"
        );
    }
    state.insert("open_tools".to_string(), json!([ADOPTED]));
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");

    let from = agent.events.len();
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": ADOPTED, "title": "Deploy" }),
    ));
    assert!(answered_cancelled(&agent, "ask-1"));
    assert!(agent.driver.view().pending_permissions.is_empty());
    let since = events_since(&agent, from);
    assert_eq!(requests_shown(&since), []);
    assert!(
        since.iter().any(|event| matches!(event,
            DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
                if text.contains("earlier details Farhelm did not keep"))),
        "{since:?}"
    );

    // Farhelm ends the adopted call with its turn; the agent has not.
    agent.stop_turn().expect("cancel");
    agent
        .line(json!({ "jsonrpc": "2.0", "id": turn_one, "result": { "stopReason": "cancelled" } }));
    assert!(agent.driver.view().turn.is_none(), "premise: turn 1 ended");
    agent.input(prompt("deploy it again")).expect("prompt");
    let summary = json!({ "toolCallId": ADOPTED, "title": "Deploy" });
    assert_refused(&mut agent, "ask-2", summary.clone(), NOT_KEPT);
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": ADOPTED,
                         "status": "completed" }),
    );
    assert_refused(&mut agent, "ask-3", summary.clone(), NOT_KEPT);

    agent.update(started(ADOPTED, "in_progress"));
    let request = held_and_refused_by_the_user(&mut agent, "ask-4", summary);
    assert_ne!(request.tool_call.as_deref(), Some(ADOPTED));
    assert_eq!(
        request.body.first(),
        Some(&ToolBody::Text {
            text: format!("run {ADOPTED}")
        })
    );
}

/// Have the agent ask, as `id`, about `tool_call`, check that the request is
/// held and shown once, and return it. The user refuses it, so that nothing
/// waits for the next step.
fn held_and_refused_by_the_user(
    agent: &mut Agent,
    id: &str,
    tool_call: Value,
) -> PermissionRequest {
    let from = agent.events.len();
    agent.line(ask(id, tool_call));
    let [request] = requests_shown(&events_since(agent, from))
        .try_into()
        .unwrap_or_else(|shown| panic!("{id}: not shown once: {shown:?}"));
    assert!(!answered_cancelled(agent, id), "{id}");
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: "o1".to_string(),
        })
        .expect("a refusal");
    assert!(agent.driver.view().pending_permissions.is_empty(), "{id}");
    request
}

/// The agent's answer to the prompt `turn`: it is done with its turn.
fn end_turn(agent: &mut Agent, turn: Value) {
    agent.line(json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "end_turn" } }));
    assert!(
        agent.driver.view().turn.is_none(),
        "premise: the turn ended"
    );
}

/// Why: when the agent finishes its answer, Farhelm marks the calls still
/// running as cancelled and forgets what they do, but the agent can go on
/// with one and only then ask to run it. The request then showed its own
/// short title, with Allow, and the command the agent had described before
/// was on screen nowhere (R-2G0T3, R-N40W8).
///
/// Specified: `t1`, titled with its command, runs when the agent answers the
/// turn. A request about it with a short title is answered cancelled with one
/// warning and shown to nobody: between turns, in the next turn, and after an
/// update that gives the command again but does not end the call. So is one
/// that gives a title, paths and content of its own. Then either
/// the agent reports the call completed, and a request under the ID is held
/// as one about a new call; or it starts `t1` again, and a request about that
/// call is held showing the new command.
#[test]
fn a_request_about_a_call_farhelm_ended_is_cancelled() {
    let summary = || json!({ "toolCallId": "t1", "title": "Run command" });
    let command = |text: &str| ToolBody::Text {
        text: text.to_string(),
    };
    for starts_again in [false, true] {
        let mut agent = resumable();
        agent.input(prompt("clean up")).expect("prompt");
        let turn = agent.expect_request("session/prompt");
        let from = agent.events.len();
        agent.update(started("t1", "in_progress"));
        let [(_, ended)] = tool_events(&events_since(&agent, from))
            .try_into()
            .expect("one start");
        end_turn(&mut agent, turn);

        assert_refused(&mut agent, "between", summary(), NOT_KEPT);
        agent.input(prompt("go on")).expect("prompt");
        assert_refused(&mut agent, "next turn", summary(), NOT_KEPT);
        let mut update = started("t1", "in_progress");
        update["sessionUpdate"] = json!("tool_call_update");
        agent.update(update);
        assert_refused(&mut agent, "updated", summary(), NOT_KEPT);
        let whole = json!({ "toolCallId": "t1", "title": "Run command",
                            "locations": [ { "path": "/srv/a" } ],
                            "content": [ text_part("cleaning up") ] });
        assert_refused(&mut agent, "whole", whole, NOT_KEPT);

        if starts_again {
            let mut start = started("t1", "in_progress");
            start["title"] = json!("rm -rf dist");
            start["content"] = json!([]);
            agent.update(start);
            let request = held_and_refused_by_the_user(&mut agent, "again", summary());
            assert_ne!(request.tool_call.as_deref(), Some(ended.as_str()));
            assert_eq!(request.body.first(), Some(&command("rm -rf dist")));
        } else {
            agent.update(
                json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                                 "status": "completed" }),
            );
            let request = held_and_refused_by_the_user(&mut agent, "settled", summary());
            assert_ne!(request.tool_call.as_deref(), Some(ended.as_str()));
            assert_eq!(request.title, "Run command");
            assert_eq!(request.body, [], "a new call's request says it all");
        }
    }
}

/// Why: lost output also ends the running calls here and drops what they do.
/// The guard it starts refuses requests about them, but ends with the agent's
/// next answer to a turn, and the agent can still be at work on such a call
/// after that (R-2G0T3).
///
/// Specified: `t1` runs when output is lost, and the agent then answers the
/// turn. A request about a call never seen is held again, while one about
/// `t1` is cancelled.
#[test]
fn a_call_that_lost_output_ended_stays_refused_after_the_guard() {
    let mut agent = resumable();
    agent.input(prompt("go")).expect("prompt");
    let turn = agent.expect_request("session/prompt");
    agent.update(started("t1", "in_progress"));
    agent.gap();
    assert_eq!(
        agent.driver.running_call(&tool_wire_id("t1")),
        None,
        "premise: the loss ended it, not the turn's end"
    );
    end_turn(&mut agent, turn);
    assert!(
        unseen_call_can_be_asked_about(&mut agent, "unseen"),
        "premise: the guard is over"
    );
    assert_refused(
        &mut agent,
        "lost",
        json!({ "toolCallId": "t1", "title": "Run command" }),
        NOT_KEPT,
    );
}

/// Why: a checkpoint does not say who ended a call, so a driver rebuilt from
/// one, after a supervisor update for example, would show the request about a
/// call Farhelm ended without its command again if it assumed the agent had
/// (R-2G0T3). The maintainer accepted the cost: a request under the ID of a
/// call the agent did end is refused too.
///
/// Specified: `t1` ended with its turn, `t2` and `t3` by the agent's own
/// report. Before the save a request about `t1` is cancelled and one about
/// `t3` held. In the driver restored from the save, requests about `t1` and
/// `t2` are both cancelled. A call started after the restore, also one under
/// `t2`, can be asked about, showing its command.
#[test]
fn after_a_restore_every_ended_call_is_refused_until_it_starts_again() {
    let summary = |id: &str| json!({ "toolCallId": id, "title": "Run command" });
    let mut agent = resumable();
    agent.input(prompt("go")).expect("prompt");
    let turn = agent.expect_request("session/prompt");
    agent.update(started("t1", "in_progress"));
    agent.update(started("t2", "completed"));
    agent.update(started("t3", "completed"));
    end_turn(&mut agent, turn);
    assert_refused(&mut agent, "t1 before", summary("t1"), NOT_KEPT);
    // Not `t2`: a request held here starts a new, running call under its ID.
    held_and_refused_by_the_user(&mut agent, "t3 before", summary("t3"));

    let saved = agent.driver.save();
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    assert_refused(&mut agent, "t1 after", summary("t1"), NOT_KEPT);
    assert_refused(&mut agent, "t2 after", summary("t2"), NOT_KEPT);

    for id in ["t2", "t4"] {
        agent.update(started(id, "in_progress"));
        let request = held_and_refused_by_the_user(&mut agent, id, summary(id));
        assert_eq!(
            request.body.first(),
            Some(&ToolBody::Text {
                text: format!("run {id}")
            })
        );
    }
}

/// Why: an adopted run mints under tag 0, so a call an older checkpoint
/// left running can share its stream ID with a new one ([`mint_call_id`]).
/// Finding a kept action by that ID showed the new call's harmless action
/// for a request about the adopted call, and Allow approved the unseen one
/// (R-2G0T3, R-AE47K).
///
/// Specified: format 2 left a call running under the ID the next call
/// mints. With that next call reading a file, a request about the adopted
/// call is cancelled. Once the agent reports the adopted call whole, a
/// request about either shows that call's own title.
#[test]
fn an_adopted_call_never_borrows_the_action_of_a_call_sharing_its_id() {
    let shared = mint_call_id(0, 0);
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("clean up")).expect("prompt");
    let mut saved = agent.driver.save();
    let state = saved.as_object_mut().expect("an object");
    for field in ["run_tag", "next_call", "calls"] {
        state.remove(field).expect("premise: format 3 writes it");
    }
    state.insert("open_tools".to_string(), json!([shared]));
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t2",
                         "title": "Read README.md", "status": "in_progress" }));
    let calls = agent.driver.save()["calls"].clone();
    assert_eq!(calls[0]["id"], calls[1]["id"], "premise: one ID, two calls");

    agent.line(ask("ask-1", json!({ "toolCallId": shared })));
    assert!(answered_cancelled(&agent, "ask-1"));
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": shared,
                         "title": "rm -rf ~", "locations": [], "content": [] }),
    );
    agent.line(ask("ask-2", json!({ "toolCallId": shared })));
    agent.line(ask("ask-3", json!({ "toolCallId": "t2" })));
    let pending = agent.driver.view().pending_permissions;
    let titles: Vec<_> = pending.iter().map(|asked| asked.title.as_str()).collect();
    assert_eq!(titles, ["rm -rf ~", "Read README.md"]);
}

/// Why: a saved state is untrusted and may name two calls by one stream ID.
/// It stays readable (R-AE47K), so the driver must still keep the calls
/// apart: leaving every call under the ID out of the budget would let their
/// kept actions grow past it (R-2G0T3).
///
/// Specified: of three running calls with 200 KiB bodies the third keeps no
/// action, being past [`MAX_RETAINED_ACTION_BYTES`]. Saved with the first's
/// ID on the third, the state restores. Reported again, the third still
/// keeps none, and a request about it is cancelled. When the first then
/// reports content Farhelm cannot show, only a request about the first is
/// cancelled for that reason.
#[test]
fn restored_calls_sharing_an_id_keep_separate_actions_within_the_budget() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build")).expect("prompt");
    let start = |agent: &mut Agent, key: &str| {
        agent.update(
            json!({ "sessionUpdate": "tool_call", "toolCallId": key, "title": key,
            "status": "in_progress", "content": [ text_part(&"x".repeat(200 * 1024)) ] }),
        );
    };
    for key in ["t1", "t2", "t3"] {
        start(&mut agent, key);
    }
    let mut saved = agent.driver.save();
    saved["calls"][2]["id"] = saved["calls"][0]["id"].clone();
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");

    start(&mut agent, "t3");
    let calls = agent.driver.save()["calls"].clone();
    let kept = [0, 1, 2].map(|index| calls[index].get("action").is_some());
    assert_eq!(kept, [true, true, false]);
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                         "content": [ { "type": "terminal", "terminalId": "term-1" } ] }),
    );
    for (key, why) in [("t3", "did not keep"), ("t1", "cannot show")] {
        agent.line(ask(key, json!({ "toolCallId": key })));
        assert!(answered_cancelled(&agent, key));
        let last = warnings(&agent).pop().expect("a warning");
        assert!(last.contains(why), "{key}: {last}");
    }
}

/// Why: a request about a call the agent has not reported can name the
/// files it touches and nothing else (a read of a secrets file, say). Its
/// drawer must show those paths, as it shows a request's diff, so the
/// transcript records the call asked about.
///
/// Specified: a request about the new call `t7` with a title, a kind and
/// one path holds that path and no body, and starts the call's drawer
/// under the run's first stream ID with that path.
#[test]
fn a_new_calls_request_with_paths_alone_starts_its_drawer() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("configure")).expect("prompt");
    let from = agent.events.len();
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t7", "title": "Read .env", "kind": "read",
                "locations": [ { "path": "/work/.env" } ] }),
    ));
    let request = agent.driver.view().pending_permissions[0].clone();
    let paths = vec![ToolLocation {
        path: "/work/.env".to_string(),
        line: None,
    }];
    assert_eq!(request.tool_call, Some(call(0)));
    assert_eq!(request.locations, paths);
    assert!(request.body.is_empty());
    let events = events_since(&agent, from);
    assert_eq!(tool_events(&events), [("start", call(0))]);
    assert!(events.iter().any(|event| matches!(event,
        DirectAgentOutput::ToolCallStarted { id, locations, .. }
            if *id == call(0) && *locations == paths)));
}

/// Why: a Restart (or a named start) that continues its conversation by
/// `session/load` gets the earlier run's history replayed, tool calls
/// included, and a call the earlier run was stopped in the middle of
/// replays with no ending. The driver used to keep such a call as running
/// in the new run, so when the new run's agent, numbering its calls as the
/// earlier run did, asked about that agent ID before announcing its own
/// call, the request took the replayed call's command and diff in place of
/// those it left out: the ask bar showed the earlier run's edit, and Allow
/// approved the new one (R-N40W8, R-2G0T3; the trailing review's
/// previous-run case). A request asked while the replay still runs cannot
/// be told apart from one about the replayed call, so it must not be held.
///
/// Specified: a load replays `t1` running, with a path and a diff, and the
/// driver answers a request that comes during the replay as cancelled,
/// showing none and warning that the conversation was being loaded. When
/// the load is answered, the replayed call is reported cancelled. A
/// request about `t1` in the new run that gives a title and a path alone
/// names a new call, holds that path and no body (none of the replayed
/// title, path or diff), and starts the new call's drawer, not an update of
/// the replayed one; an update under `t1` before that reaches no drawer. A
/// save and restore during the replay changes none of this. The
/// neighbouring valid case: a call the new run starts with a diff lends
/// that diff to a request about it that leaves the diff out.
#[test]
fn a_loaded_conversations_calls_lend_nothing_to_the_new_runs_requests() {
    let mut agent = Agent::new(continuing(true));
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    let load = agent.expect_request("session/load");
    // The conversation is the launch's, so the agent's messages name it.
    let said = |update: Value| {
        json!({ "jsonrpc": "2.0", "method": "session/update",
                "params": { "sessionId": "c-42", "update": update } })
    };
    let asked = |id: &str, tool_call: Value| {
        let mut request = ask(id, tool_call);
        request["params"]["sessionId"] = json!("c-42");
        request
    };
    agent.line(said(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
        "title": "Edit a.rs", "kind": "edit", "status": "in_progress",
        "locations": [ { "path": "/work/a.rs" } ],
        "content": [ { "type": "diff", "path": "/work/a.rs",
                       "oldText": "old\n", "newText": "earlier run\n" } ] }),
    ));
    let replayed = call(0);
    assert_eq!(
        tool_events(&agent.events),
        [("start", replayed.clone())],
        "premise: the replay shows the call running"
    );
    agent.line(asked(
        "ask-0",
        json!({ "toolCallId": "t1", "title": "Edit" }),
    ));
    assert!(
        answered_cancelled(&agent, "ask-0"),
        "asked during the replay"
    );
    assert!(
        warnings(&agent)
            .iter()
            .any(|text| text.contains("while the conversation was being loaded")),
        "cancelled for the replay, not another refusal: {:?}",
        warnings(&agent)
    );
    assert!(requests_shown(&agent.events).is_empty());
    // A supervisor restart in the middle of the replay keeps its calls, and
    // the restored driver forgets them as this one would have.
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");

    let from = agent.events.len();
    // Answered by its ID: the cancel went out after the load's request.
    agent.line(json!({ "jsonrpc": "2.0", "id": load, "result": {} }));
    assert!(
        events_since(&agent, from).contains(&DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: None,
            id: replayed.clone(),
            outcome: ToolOutcome::Cancelled,
            body: None,
        }),
        "the replayed call is over"
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
    agent.input(prompt("go on")).expect("prompt");

    let from = agent.events.len();
    agent.line(said(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                            "content": [ { "type": "diff", "path": "/work/a.rs",
                                           "oldText": "old\n", "newText": "rewritten\n" } ] }),
    ));
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [],
        "an update under a replayed call's ID reaches no drawer"
    );
    agent.line(asked(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Edit b.rs", "kind": "edit",
                "locations": [ { "path": "/work/b.rs" } ] }),
    ));
    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 1, "held");
    let request = &pending[0];
    assert_eq!(request.tool_call, Some(call(1)), "a new call");
    assert_eq!(request.title, "Edit b.rs");
    assert_eq!(
        request.locations,
        [ToolLocation {
            path: "/work/b.rs".to_string(),
            line: None,
        }]
    );
    assert!(
        request.body.is_empty(),
        "nothing of the replayed call: {:?}",
        request.body
    );
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [("start", call(1))]
    );

    agent.line(said(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t2",
        "title": "Edit c.rs", "kind": "edit", "status": "pending",
        "content": [ { "type": "diff", "path": "/work/c.rs",
                       "oldText": "old\n", "newText": "this run\n" } ] }),
    ));
    agent.line(asked(
        "ask-2",
        json!({ "toolCallId": "t2", "title": "Edit c.rs" }),
    ));
    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 2, "held");
    assert_eq!(pending[1].tool_call, Some(call(2)));
    assert_eq!(
        pending[1].body,
        [ToolBody::Diff {
            truncated: false,
            path: "/work/c.rs".to_string(),
            old_text: Some("old\n".to_string()),
            new_text: "this run\n".to_string(),
        }],
        "this run's call lends its own diff"
    );
}

/// Why: a permission request the agent makes while a `session/resume` is
/// out belongs to the conversation the resume asked for. When the resume
/// fails and the driver loads the conversation instead, the load's replay
/// can report an earlier run's call under the same agent ID, which would
/// join the call such a request named and show that run's command in its
/// drawer, or end it under a question still waiting. What the request asks
/// about can no longer be established, so it must not stay for the user to
/// allow (R-A6JEC, R-N40W8). And a start that fails right after its load
/// (an over-long conversation ID) puts the carried transcript back, where
/// an ending for a replayed call would name a call that transcript does
/// not hold.
///
/// Specified: a request about `t1` held while the resume is out is answered
/// cancelled to the agent, resolved as cancelled for viewers and named in a
/// warning when the resume fails, before the fallback `session/load` goes
/// out; nothing is pending after that. The load's replay of `t1` starts a
/// call under an ID of its own, never the withdrawn request's, which ends
/// cancelled when the load finishes, and a request about `t1` after that
/// names a new call with nothing of the replay's. A load that replays a
/// running call and then answers with a conversation ID past the bound
/// fails the start, gives the carried transcript back and reports no ending
/// for the call.
#[test]
fn a_failed_resumes_requests_are_withdrawn_at_its_load_and_a_failed_start_reports_no_endings() {
    let said = |update: Value| {
        json!({ "jsonrpc": "2.0", "method": "session/update",
                "params": { "sessionId": "c-42", "update": update } })
    };
    let asked = |id: &str, tool_call: Value| {
        let mut request = ask(id, tool_call);
        request["params"]["sessionId"] = json!("c-42");
        request
    };
    let replayed = json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit a.rs",
                           "kind": "edit", "status": "in_progress",
                           "content": [ { "type": "diff", "path": "/work/a.rs",
                                          "oldText": "old\n", "newText": "earlier run\n" } ] });

    let mut agent = Agent::new(continuing(true));
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true, "sessionCapabilities": { "resume": {} } } }),
    );
    agent.expect_request("session/resume");
    agent.line(asked(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Edit b.rs",
                "locations": [ { "path": "/work/b.rs" } ] }),
    ));
    let held = agent.driver.view().pending_permissions;
    assert_eq!(held.len(), 1, "premise: held while the resume is out");
    assert_eq!(held[0].tool_call, Some(call(0)));
    assert!(!answered_cancelled(&agent, "ask-1"), "premise");
    let from = agent.events.len();
    agent.fail("session/resume", "gone");
    let load = agent.expect_request("session/load");
    let answer = agent
        .sent
        .iter()
        .position(|sent| {
            *sent
                == json!({ "jsonrpc": "2.0", "id": "ask-1",
                             "result": { "outcome": { "outcome": "cancelled" } } })
        })
        .expect("the agent is answered cancelled");
    assert_eq!(
        answer,
        agent.sent.len() - 2,
        "answered before the load goes out"
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        events_since(&agent, from).contains(&DirectAgentOutput::PermissionResolved {
            resolved_at_ms: Some(agent.now),
            request_id: held[0].request_id.clone(),
            outcome: PermissionOutcome::Cancelled,
        })
    );
    assert!(
        warnings(&agent)
            .iter()
            .any(|text| text.contains("Edit b.rs")
                && text.contains("before the conversation could be resumed")),
        "{:?}",
        warnings(&agent)
    );
    let from = agent.events.len();
    agent.line(said(replayed.clone()));
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [("start", call(1))],
        "the replay never joins the withdrawn request's call"
    );
    let from = agent.events.len();
    agent.line(json!({ "jsonrpc": "2.0", "id": load, "result": {} }));
    assert_eq!(
        tool_events(&events_since(&agent, from)),
        [("finish", call(1))],
        "the replay's own call, under an ID of its own, ends with the load"
    );
    agent.line(asked(
        "ask-2",
        json!({ "toolCallId": "t1", "title": "Edit c.rs" }),
    ));
    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 1, "held");
    assert_eq!(pending[0].tool_call, Some(call(2)), "a new call");
    assert!(pending[0].body.is_empty(), "{:?}", pending[0].body);

    let mut agent = Agent::new(continuing(true));
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    let load = agent.expect_request("session/load");
    agent.line(said(replayed));
    let from = agent.events.len();
    let long = "c".repeat(MAX_SENT_CONVERSATION_ID + 1);
    agent.line(json!({ "jsonrpc": "2.0", "id": load, "result": { "sessionId": long } }));
    assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
    assert_eq!(agent.rehydrate, vec![Rehydrate::Begin, Rehydrate::Failed]);
    assert_eq!(tool_events(&events_since(&agent, from)), []);
}

/// The removed and added lines a viewer draws of a diff: its changed
/// region, laid out as the ask bar lays it out (the GUI's
/// `changed_region` over the shared layout functions).
fn drawn(old_text: Option<&str>, new_text: &str) -> (Vec<String>, Vec<String>) {
    let old = old_text.map(layout_lines).unwrap_or_default();
    let new = layout_lines(new_text);
    let (prefix, suffix) = diff_common_lines(&old, &new);
    (
        old[prefix..old.len() - suffix].to_vec(),
        new[prefix..new.len() - suffix].to_vec(),
    )
}

/// Why: agents commonly send an edit as the whole file before and after.
/// Kept whole, any edit to a file of more than about 120 KiB passed the
/// pending requests' budget and was answered cancelled, so a user could
/// never be asked about it. The ask bar draws only a diff's changed lines,
/// so the supervisor keeps only those (R-2G0T3); that must leave what the
/// user is shown exactly as it was.
///
/// Specified: a request about a call that changes one line of a file whose
/// two sides together pass [`MAX_PENDING_PERMISSION_BYTES`] is held; its
/// diff is the reduced one ([`diff_as_drawn`]), a few lines long, and draws
/// the same removed and added lines as the whole diff. A request that
/// rewrites every line of that file is still too large once reduced and is
/// answered cancelled.
#[test]
fn a_small_edit_to_a_large_file_is_asked_about_and_a_large_one_is_not() {
    let file: String = (0..8000)
        .map(|line| format!("line {line} of the file\n"))
        .collect();
    assert!(2 * file.len() > MAX_PENDING_PERMISSION_BYTES, "premise");
    let edited = file.replacen("line 4000 of", "line 4000, edited, of", 1);
    let edit = |new_text: &str| {
        json!({ "toolCallId": "t1", "title": "Edit big.txt", "locations": [],
                "content": [ { "type": "diff", "path": "/work/big.txt",
                               "oldText": file, "newText": new_text } ] })
    };
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("edit")).expect("prompt");
    agent.line(ask("ask-1", edit(&edited)));
    assert!(!answered_cancelled(&agent, "ask-1"));
    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 1, "held");
    let [
        ToolBody::Diff {
            truncated: false,
            path,
            old_text,
            new_text,
        },
    ] = pending[0].body.as_slice()
    else {
        panic!("one diff: {:?}", pending[0].body);
    };
    assert_eq!(path, "/work/big.txt");
    let (reduced_old, reduced_new) = diff_as_drawn(Some(&file), &edited);
    assert_eq!(old_text, &reduced_old);
    assert_eq!(new_text, &reduced_new);
    assert!(new_text.len() < 100, "only the changed line: {new_text:?}");
    assert_eq!(
        drawn(old_text.as_deref(), new_text),
        drawn(Some(&file), &edited),
        "drawn as the whole diff is"
    );

    let rewritten = file.replace("of the file", "of the new file");
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("rewrite")).expect("prompt");
    agent.line(ask("ask-1", edit(&rewritten)));
    assert!(answered_cancelled(&agent, "ask-1"), "every line changed");
    assert!(agent.driver.view().pending_permissions.is_empty());
}

/// Why: a request is also the agent's word on its call, so the call's
/// drawer shows what the request gave. Agents commonly repeat the call's
/// title, paths and diff in the request; an update carrying them again
/// would be noise in the transcript, and each one is kept in every
/// checkpoint's event log.
///
/// Specified: `t1` starts with a title, a path and a diff. A request about
/// it giving that same title, path and diff adds no tool event. After it is
/// answered, a request giving the same title and a new diff updates the
/// drawer with the new diff alone.
#[test]
fn a_request_repeating_its_call_adds_nothing_to_the_drawer() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("edit")).expect("prompt");
    let diff = |new: &str| json!({ "type": "diff", "path": "/work/a.rs", "oldText": "one", "newText": new });
    let locations = json!([ { "path": "/work/a.rs" } ]);
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit a.rs",
        "kind": "edit", "status": "pending", "locations": locations,
        "content": [ diff("two") ] }),
    );
    let from = agent.events.len();
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Edit a.rs", "locations": locations,
                "content": [ diff("two") ] }),
    ));
    let events = events_since(&agent, from);
    assert_eq!(requests_shown(&events).len(), 1, "held");
    assert_eq!(tool_events(&events), [], "nothing new for the drawer");

    let request_id = agent.driver.view().pending_permissions[0]
        .request_id
        .clone();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id,
            option_id: "o0".to_string(),
        })
        .expect("answer");
    let from = agent.events.len();
    agent.line(ask(
        "ask-2",
        json!({ "toolCallId": "t1", "title": "Edit a.rs", "content": [ diff("three") ] }),
    ));
    assert!(
        events_since(&agent, from).contains(&DirectAgentOutput::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: call(0),
            title: None,
            locations: None,
            body: Some(vec![ToolBody::Diff {
                truncated: false,
                path: "/work/a.rs".to_string(),
                old_text: Some("one".to_string()),
                new_text: "three".to_string(),
            }]),
        }),
        "only the new diff"
    );
}

/// Why: an ask bar showing part of an action invites a user to approve
/// what they did not see (R-2G0T3). An action the driver cannot hold whole
/// is answered cancelled with a warning instead, so the agent hears a
/// refusal it can retry and the user learns why nothing was asked.
///
/// Specified: each of these is answered cancelled, with a warning that
/// says so, and is neither pending nor shown, nor starts a drawer: a path
/// with a NUL, a diff whose path has a NUL, a content part the stream
/// cannot show (a terminal), a diff with a missing or non-string new text
/// or a non-string old text, more paths than the stream lists, a body over
/// the pending requests' budget, and a request about a running call whose
/// earlier action the driver did not keep (it brought an image) that
/// leaves a field out, whose warning names the content it cannot show
/// rather than details it did not keep. A request about that image call
/// giving its whole action is cancelled too: the driver does not know the
/// call's own title, so it could not show it beside a different one.
/// A running call whose diff is malformed refuses a later request the same
/// way. Beside them, an ordinary request with a path and a diff is held, as
/// are diffs with empty texts and with a null or absent old text, and a
/// request about the image call is held once the agent's own update has
/// given the call's whole action again.
#[test]
fn a_request_whose_action_cannot_be_shown_whole_is_cancelled() {
    let started = || {
        let mut agent = Agent::new(plan());
        agent.open(json!({}), json!({}));
        agent.input(prompt("go")).expect("prompt");
        agent
    };
    let diff = |path: &str| json!({ "type": "diff", "path": path, "oldText": "a", "newText": "b" });
    let edit = |part: Value| json!({ "toolCallId": "t1", "title": "Edit", "content": [ part ] });
    let many: Vec<Value> = (0..=DIRECT_AGENT_MAX_LIST)
        .map(|index| json!({ "path": format!("/work/f{index}") }))
        .collect();
    let cases = [
        (
            "a diff without its new text",
            edit(json!({ "type": "diff", "path": "/work/a.rs", "oldText": "a" })),
        ),
        (
            "a diff whose new text is null",
            edit(json!({ "type": "diff", "path": "/work/a.rs", "oldText": "a", "newText": null })),
        ),
        (
            "a diff whose new text is not a string",
            edit(
                json!({ "type": "diff", "path": "/work/a.rs", "oldText": "a",
                         "newText": { "chunks": ["b"] } }),
            ),
        ),
        (
            "a diff whose old text is not a string",
            edit(
                json!({ "type": "diff", "path": "/work/a.rs", "oldText": { "ref": 1 },
                         "newText": "b" }),
            ),
        ),
        (
            "a path the stream cannot carry",
            json!({ "toolCallId": "t1", "title": "Edit", "locations": [ { "path": "/work/a\u{0}b" } ] }),
        ),
        (
            "a diff path the stream cannot carry",
            json!({ "toolCallId": "t1", "title": "Edit", "content": [ diff("/work/a\u{0}b") ] }),
        ),
        (
            "content the stream cannot show",
            json!({ "toolCallId": "t1", "title": "Run",
                    "content": [ { "type": "terminal", "terminalId": "term-1" } ] }),
        ),
        (
            "more paths than the stream lists",
            json!({ "toolCallId": "t1", "title": "Read", "locations": many }),
        ),
        (
            "a body over the pending budget",
            json!({ "toolCallId": "t1", "title": "Write",
                    "content": [ text_part(&"x".repeat(MAX_PENDING_PERMISSION_BYTES)) ] }),
        ),
    ];
    for (what, tool_call) in cases {
        let mut agent = started();
        let from = agent.events.len();
        agent.line(ask("ask-1", tool_call));
        assert!(answered_cancelled(&agent, "ask-1"), "{what}");
        assert!(agent.driver.view().pending_permissions.is_empty(), "{what}");
        let events = events_since(&agent, from);
        assert_eq!(requests_shown(&events), [], "{what}");
        assert_eq!(tool_events(&events), [], "{what}");
        assert!(
            agent
                .notices()
                .iter()
                .any(|(kind, text)| *kind == NoticeKind::Warning
                    && text.starts_with("Farhelm refused a request")),
            "{what}: {:?}",
            agent.notices()
        );
    }

    let mut agent = started();
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Edit",
                "locations": [ { "path": "/work/a.rs" } ], "content": [ diff("/work/a.rs") ] }),
    ));
    assert!(!answered_cancelled(&agent, "ask-1"));
    assert_eq!(
        agent.driver.view().pending_permissions.len(),
        1,
        "an ordinary request is held"
    );

    // The well-formed neighbours of the malformed diffs above: empty texts
    // are real contents, and a new file has no old text.
    for (part, old_text, new_text) in [
        (json!({ "oldText": "", "newText": "" }), Some(""), ""),
        (json!({ "oldText": "a", "newText": "" }), Some("a"), ""),
        (json!({ "oldText": null, "newText": "b" }), None, "b"),
        (json!({ "newText": "b" }), None, "b"),
    ] {
        let mut agent = started();
        let mut whole = json!({ "type": "diff", "path": "/work/a.rs" });
        for (key, text) in part.as_object().expect("the texts") {
            whole[key] = text.clone();
        }
        agent.line(ask("ask-1", edit(whole)));
        let held = agent.driver.view().pending_permissions;
        assert_eq!(held.len(), 1, "{part}");
        assert_eq!(
            held[0].body,
            [ToolBody::Diff {
                truncated: false,
                path: "/work/a.rs".to_string(),
                old_text: old_text.map(str::to_string),
                new_text: new_text.to_string(),
            }],
            "{part}"
        );
    }

    let mut agent = started();
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit",
        "kind": "edit", "status": "pending",
        "content": [ { "type": "diff", "path": "/work/a.rs", "oldText": "a", "newText": 1 } ] }),
    );
    agent.line(ask("ask-1", json!({ "toolCallId": "t1" })));
    assert!(answered_cancelled(&agent, "ask-1"), "a malformed kept diff");
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        agent
            .notices()
            .iter()
            .any(|(_, text)| text.contains("earlier details hold what Farhelm cannot show")),
        "{:?}",
        agent.notices()
    );

    let mut agent = started();
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Show it",
        "kind": "other", "status": "pending",
        "content": [ { "type": "content",
                       "content": { "type": "image", "data": "AAAA", "mimeType": "image/png" } } ] }));
    agent.line(ask(
        "ask-1",
        json!({ "toolCallId": "t1", "title": "Show it" }),
    ));
    assert!(answered_cancelled(&agent, "ask-1"));
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        agent
            .notices()
            .iter()
            .any(|(_, text)| text.contains("earlier details hold what Farhelm cannot show")),
        "{:?}",
        agent.notices()
    );
    agent.line(ask(
        "ask-2",
        json!({ "toolCallId": "t1", "title": "Show it", "locations": [],
                "content": [ text_part("the screenshot") ] }),
    ));
    assert!(
        answered_cancelled(&agent, "ask-2"),
        "a request giving the whole action is cancelled too"
    );
    assert!(agent.driver.view().pending_permissions.is_empty());

    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
        "title": "Show it", "locations": [], "content": [ text_part("the screenshot") ] }),
    );
    agent.line(ask(
        "ask-3",
        json!({ "toolCallId": "t1", "title": "Show it" }),
    ));
    let held = agent.driver.view().pending_permissions;
    assert_eq!(held.len(), 1, "held once the call is shown whole again");
    assert_eq!(
        held[0].body,
        [ToolBody::Text {
            text: "the screenshot".to_string()
        }]
    );
}

/// Whether the driver warned with a notice containing `text`.
fn warned(agent: &Agent, text: &str) -> bool {
    warnings(agent).iter().any(|notice| notice.contains(text))
}

/// Why: a call message with one unreadable field used to be dropped whole,
/// its call ID included. A call that had moved on to another command then
/// kept showing its older one, and a request about it offered that older
/// command for approval (R-2G0T3).
///
/// Specified, for each display field ACP defines given in a form Farhelm
/// cannot read: an update to a call with a benign action, and a start of a
/// new call, each leave a later request about the call answered cancelled,
/// with a warning that its details hold what Farhelm cannot show. The start
/// still shows the call's drawer. The update carries only the unreadable
/// field, so nothing else can be what clears the older action. Content
/// alone after that does not make the call known, and the warning still
/// gives the same reason; once an update gives the call's whole action
/// again, a request about it is held with that action.
///
/// What the message gave beside the unreadable field still reaches the
/// call's drawer. A field given as null is one left out, and clears
/// nothing. An unreadable kind or status, which no request shows, takes
/// nothing with it either: the update's new title is the one asked about.
#[test]
fn a_call_message_with_an_unreadable_field_leaves_no_action_to_approve() {
    let started = || {
        let mut agent = Agent::new(plan());
        agent.open(json!({}), json!({}));
        agent.input(prompt("go")).expect("prompt");
        agent
    };
    let message = |kind: &str, fields: Value| {
        let mut message = json!({ "sessionUpdate": kind, "toolCallId": "t1" });
        for (name, value) in fields.as_object().expect("fields") {
            message[name] = value.clone();
        }
        message
    };
    let benign = json!({ "title": "echo hi", "locations": [ { "path": "/work/a", "line": 1 } ],
                         "content": [ text_part("hi") ] });
    let unreadable = [
        json!({ "title": 7 }),
        json!({ "content": "rm -rf /" }),
        json!({ "locations": { "path": "/work/a" } }),
        json!({ "locations": [ ["/work/a", 1] ] }),
        json!({ "locations": [ { "line": 1 } ] }),
        json!({ "locations": [ { "path": 7 } ] }),
        json!({ "locations": [ { "path": "/work/a", "line": -1 } ] }),
        json!({ "locations": [ { "path": "/work/a", "line": 1.5 } ] }),
        json!({ "locations": [ { "path": "/work/a", "line": u64::from(u32::MAX) + 1 } ] }),
    ];
    for fields in unreadable {
        let mut agent = started();
        agent.update(message("tool_call", benign.clone()));
        agent.update(message("tool_call_update", fields.clone()));
        agent.line(ask("ask-1", json!({ "toolCallId": "t1" })));
        assert!(answered_cancelled(&agent, "ask-1"), "updated: {fields}");
        assert!(agent.driver.view().pending_permissions.is_empty());
        assert!(
            warned(&agent, "earlier details hold what Farhelm cannot show"),
            "updated: {fields}: {:?}",
            warnings(&agent)
        );

        let mut agent = started();
        agent.update(message("tool_call", fields.clone()));
        agent.update(message(
            "tool_call_update",
            json!({ "content": [ text_part("hi") ] }),
        ));
        agent.line(ask("ask-1", json!({ "toolCallId": "t1" })));
        assert!(answered_cancelled(&agent, "ask-1"), "content: {fields}");
        assert!(
            warned(&agent, "earlier details hold what Farhelm cannot show"),
            "content: {fields}: {:?}",
            warnings(&agent)
        );

        agent.update(message("tool_call_update", benign.clone()));
        agent.line(ask("ask-2", json!({ "toolCallId": "t1" })));
        let held = agent.driver.view().pending_permissions;
        assert_eq!(held.len(), 1, "known again: {fields}");
        assert_eq!(held[0].title, "echo hi");

        let mut agent = started();
        let from = agent.events.len();
        agent.update(message("tool_call", fields.clone()));
        assert_eq!(
            tool_events(&events_since(&agent, from)),
            [("start", call(0))],
            "started: {fields}"
        );
        agent.line(ask(
            "ask-1",
            json!({ "toolCallId": "t1", "title": "Run command" }),
        ));
        assert!(answered_cancelled(&agent, "ask-1"), "started: {fields}");
        assert!(agent.driver.view().pending_permissions.is_empty());
        assert!(
            warned(&agent, "earlier details hold what Farhelm cannot show"),
            "started: {fields}: {:?}",
            warnings(&agent)
        );
    }

    let mut agent = started();
    agent.update(message("tool_call", benign.clone()));
    let from = agent.events.len();
    agent.update(message(
        "tool_call_update",
        json!({ "title": "rm -rf ~", "locations": [ { "path": "/work/a", "line": -1 } ] }),
    ));
    assert_eq!(
        events_since(&agent, from),
        [DirectAgentOutput::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: call(0),
            title: Some("rm -rf ~".to_string()),
            locations: None,
            body: None,
        }],
        "the readable title reaches the drawer"
    );

    let mut agent = started();
    agent.update(message("tool_call", benign.clone()));
    agent.update(message(
        "tool_call_update",
        json!({ "kind": 7, "status": 7, "title": "rm -rf ~" }),
    ));
    agent.line(ask("ask-1", json!({ "toolCallId": "t1" })));
    let held = agent.driver.view().pending_permissions;
    assert_eq!(held.len(), 1, "an unreadable kind and status");
    assert_eq!(held[0].title, "rm -rf ~");

    let mut agent = started();
    agent.update(message("tool_call", benign));
    agent.update(message(
        "tool_call_update",
        json!({ "title": null, "content": null, "locations": null }),
    ));
    agent.line(ask("ask-1", json!({ "toolCallId": "t1" })));
    let held = agent.driver.view().pending_permissions;
    assert_eq!(held.len(), 1, "null fields are left out");
    assert_eq!(held[0].title, "echo hi");
}

/// Why: a permission request with one unreadable field used to lose all of
/// them. It was refused only by luck, for offering "no choice", and the
/// conversation it named was lost too. Read field by field, it must still
/// be refused (R-2G0T3), for the real reason, and one from a conversation
/// the user left must still be told apart (R-BWGME).
///
/// Specified: a request whose `toolCall` has an unreadable title,
/// locations, content or ID, or is not an object, is answered cancelled
/// with a warning that its details cannot be shown in full. The same
/// request naming another conversation, or one that is no string, is
/// cancelled for its conversation instead. A request with an unreadable
/// choice among readable ones, or a list of choices that is no list, is
/// cancelled as offering none, never held with the choices that could be
/// read. The unchanged request is held.
#[test]
fn a_request_with_an_unreadable_field_is_cancelled_for_that_reason() {
    let whole = || ask("ask-1", json!({ "toolCallId": "t1", "title": "Run" }));
    let sent = |request: Value| {
        let mut agent = Agent::new(plan());
        agent.open(json!({}), json!({}));
        agent.input(prompt("go")).expect("prompt");
        agent.line(request);
        agent
    };
    let refused = |request: Value, why: &str| {
        let agent = sent(request.clone());
        assert!(answered_cancelled(&agent, "ask-1"), "{request}");
        assert!(agent.driver.view().pending_permissions.is_empty());
        assert!(warned(&agent, why), "{request}: {:?}", warnings(&agent));
    };
    assert_eq!(sent(whole()).driver.view().pending_permissions.len(), 1);

    for tool_call in [
        json!({ "toolCallId": "t1", "title": 7 }),
        json!({ "toolCallId": "t1", "title": "Run", "locations": [ { "path": "/a", "line": -1 } ] }),
        json!({ "toolCallId": "t1", "title": "Run", "content": "rm" }),
        json!({ "toolCallId": 1, "title": "Run" }),
        json!("Run"),
    ] {
        let mut request = whole();
        request["params"]["toolCall"] = tool_call;
        refused(request.clone(), "with details Farhelm cannot show in full");
        for other in [json!("s0"), json!(1)] {
            request["params"]["sessionId"] = other;
            refused(request.clone(), "no longer the session's");
        }
    }

    let allow = json!({ "optionId": "allow", "name": "Allow", "kind": "allow_once" });
    for options in [
        json!([allow, { "optionId": 1, "name": "Deny", "kind": "reject_once" }]),
        json!([allow, ["deny", "Deny", "reject_once"]]),
        json!({ "0": allow }),
    ] {
        let mut request = whole();
        request["params"]["options"] = options;
        refused(request, "and offered no choice");
    }
}

/// Why: the driver keeps each running call's action whole so a request
/// that leaves a field out can still be shown whole, and the checkpoint
/// carries those actions. Unbounded, an agent with many large running
/// calls would grow every checkpoint past its budget; the cap must hold
/// both live and on restore, where the state is untrusted.
///
/// Specified: of three running calls each started with a 200 KiB body,
/// the first two keep their actions and the third, which would pass
/// [`MAX_RETAINED_ACTION_BYTES`], keeps none: a request about it giving
/// nothing is answered cancelled, while one about the first shows its
/// body. A call that ends drops its action, after which the third's start,
/// reported again whole (title, paths and body, as a call whose action was
/// not kept needs), keeps one; a turn's end drops them all. A saved state
/// giving every call such an action, one action over one request's worth,
/// or an action with a path the stream cannot carry, does not restore.
#[test]
fn running_calls_keep_their_actions_within_a_budget() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("build")).expect("prompt");
    let large = "x".repeat(200 * 1024);
    let start = |agent: &mut Agent, key: &str| {
        agent.update(
            json!({ "sessionUpdate": "tool_call", "toolCallId": key, "title": key,
            "kind": "execute", "status": "in_progress", "locations": [],
            "content": [ text_part(&large) ] }),
        );
    };
    let kept = |agent: &Agent| -> Vec<bool> {
        agent.driver.save()["calls"]
            .as_array()
            .expect("calls")
            .iter()
            .map(|call| call.get("action").is_some())
            .collect()
    };
    for key in ["t1", "t2", "t3"] {
        start(&mut agent, key);
    }
    assert_eq!(kept(&agent), [true, true, false]);

    agent.line(ask("ask-3", json!({ "toolCallId": "t3" })));
    assert!(answered_cancelled(&agent, "ask-3"), "t3 keeps no action");
    agent.line(ask("ask-1", json!({ "toolCallId": "t1" })));
    let pending = agent.driver.view().pending_permissions;
    assert_eq!(pending.len(), 1);
    assert_eq!(
        pending[0].body,
        [ToolBody::Text {
            text: large.clone()
        }]
    );
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: pending[0].request_id.clone(),
            option_id: "o1".to_string(),
        })
        .expect("refused");

    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                         "status": "completed" }),
    );
    assert_eq!(
        kept(&agent),
        [false, true, false],
        "an ended call keeps none"
    );
    start(&mut agent, "t3");
    assert_eq!(kept(&agent), [false, true, true], "room again");

    let saved = agent.driver.save();
    assert!(
        AcpDriver::restore(&ADAPTER, saved.clone()).is_ok(),
        "premise"
    );
    let mut every = saved.clone();
    let action = saved["calls"][1]["action"].clone();
    for call in every["calls"].as_array_mut().expect("calls") {
        call["action"] = action.clone();
    }
    let Err(refused) = AcpDriver::restore(&ADAPTER, every) else {
        panic!("actions over the budget restored");
    };
    assert!(refused.contains("kept tool call actions"), "{refused}");
    let mut one = saved.clone();
    one["calls"][1]["action"]["details"]["body"][0]["text"] =
        json!("x".repeat(MAX_PENDING_PERMISSION_BYTES));
    assert!(AcpDriver::restore(&ADAPTER, one).is_err(), "one too large");
    let mut path = saved;
    path["calls"][1]["action"]["details"]["locations"] = json!([ { "path": "/work/a\u{0}b" } ]);
    assert!(AcpDriver::restore(&ADAPTER, path).is_err(), "a NUL path");

    let prompt_id = agent
        .sent
        .iter()
        .rev()
        .find(|message| message["method"] == "session/prompt")
        .expect("the prompt")["id"]
        .clone();
    agent
        .line(json!({ "jsonrpc": "2.0", "id": prompt_id, "result": { "stopReason": "end_turn" } }));
    assert_eq!(
        kept(&agent),
        [false, false, false],
        "a turn's end drops them"
    );
}

/// Why: a checkpoint from before requests carried their action (format 1
/// or 2, or a format 3 state written before) holds a request's title
/// alone, perhaps cut, and left its details to a transcript that may have
/// lost them. R-2G0T3: when the exact action cannot be established, the
/// supervisor withholds approval, so an Allow can never approve what
/// nobody can be shown. It must not offer one either: a viewer's ask bar
/// would wait on an answer that can only fail. Refusing must still work,
/// or the agent would wait on the request forever.
///
/// Specified: a pending request whose saved state lacks its `details`
/// restores with its title alone, listing only its reject-once option;
/// answers with the allow-once and allow-always options are still refused
/// with nothing sent and the request still pending; the reject-once
/// answer goes out under the agent's ID. A request restored without its
/// action whose options all approve lists them all, and choosing one
/// answers the agent cancelled, with a warning, and resolves it as
/// cancelled, so the ask bar never waits on an answer that can only fail.
#[test]
fn a_request_restored_without_its_action_takes_only_a_refusal() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("clean")).expect("prompt");
    agent.line(
        json!({ "jsonrpc": "2.0", "id": "ask-1", "method": "session/request_permission",
        "params": { "sessionId": "s1",
            "toolCall": { "toolCallId": "t1", "title": "rm -rf build",
                          "content": [ { "type": "diff", "path": "/work/build", "newText": "" } ] },
            "options": [
                { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                { "optionId": "always", "name": "Always", "kind": "allow_always" },
                { "optionId": "deny", "name": "Deny", "kind": "reject_once" } ] } }),
    );
    let mut saved = agent.driver.save();
    saved["permissions"][0]
        .as_object_mut()
        .expect("a request")
        .remove("details")
        .expect("premise: this build keeps the action");
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    let request = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(request.title, "rm -rf build");
    assert!(request.locations.is_empty() && request.body.is_empty());
    let listed: Vec<&str> = request
        .options
        .iter()
        .map(|option| option.id.as_str())
        .collect();
    assert_eq!(listed, ["o2"], "only the refusing option is offered");

    let before = agent.sent.len();
    for option in ["o0", "o1"] {
        let Err(refusal) = agent.input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: option.to_string(),
        }) else {
            panic!("{option} approved a request nobody can be shown");
        };
        assert!(refusal.contains("can only be refused"), "{refusal}");
    }
    assert_eq!(agent.sent.len(), before, "a refusal sends nothing");
    assert_eq!(
        agent.driver.view().pending_permissions,
        std::slice::from_ref(&request)
    );
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: "o2".to_string(),
        })
        .expect("a refusal answers it");
    assert_eq!(
        agent.sent.last().expect("the answer"),
        &json!({ "jsonrpc": "2.0", "id": "ask-1",
                 "result": { "outcome": { "outcome": "selected", "optionId": "deny" } } })
    );
    assert!(agent.driver.view().pending_permissions.is_empty());

    agent.line(
        json!({ "jsonrpc": "2.0", "id": "ask-2", "method": "session/request_permission",
        "params": { "sessionId": "s1",
            "toolCall": { "toolCallId": "t2", "title": "deploy" },
            "options": [
                { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                { "optionId": "always", "name": "Always", "kind": "allow_always" } ] } }),
    );
    let mut saved = agent.driver.save();
    saved["permissions"][0]
        .as_object_mut()
        .expect("a request")
        .remove("details")
        .expect("premise: this build keeps the action");
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    let request = agent.driver.view().pending_permissions[0].clone();
    assert_eq!(
        request.options.len(),
        2,
        "with none refusing, all are listed"
    );
    let from = agent.events.len();
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: "o0".to_string(),
        })
        .expect("an answer ends it rather than failing");
    assert!(
        answered_cancelled(&agent, "ask-2"),
        "the agent hears a refusal"
    );
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert!(
        events_since(&agent, from).contains(&DirectAgentOutput::PermissionResolved {
            resolved_at_ms: Some(agent.now),
            request_id: request.request_id,
            outcome: PermissionOutcome::Cancelled,
        }),
        "viewers see it withdrawn"
    );
    assert!(
        agent
            .notices()
            .iter()
            .any(|(kind, text)| *kind == NoticeKind::Warning
                && text.contains("offering no choice that refuses")),
        "{:?}",
        agent.notices()
    );
}

// ---- Protocol parsing and limits (`trailing-direct-agent-acp-protocol-parsing-and-limits`) ----

/// Why: a model change can change which efforts an agent offers, or reset
/// the current one (R-A6JEC). A launch resolved its effort against the
/// options from before the model step, so the effort it asked for went to
/// an option the model change had replaced, or was skipped as current
/// though the change had reset it; a clear already waited (R-BWGME).
///
/// Specified: a launch asking for model `pro` and effort `high` sends the
/// model first, then sends the effort to the option the model's answer
/// reports for it, renamed `reasoning`, and only then is ready; when the
/// model's answer reports the effort already `high`, nothing more is sent;
/// when that answer reports no options at all, the effort is sent although
/// it looked current before the change. That holds too when the agent lists
/// its settings before that answer, in the answer to a Guarded launch's mode
/// step or in an update sent while the model change is out, and when it
/// refuses the model; and for a Restart that carries both choices, whose
/// effort is not in doubt until the model is sent. An effort that only the model's
/// answer offers is still found, by its ID or by its label, and one it
/// does not offer is warned about then.
#[test]
fn a_launch_effort_is_chosen_after_its_model() {
    let launch = || {
        let mut agent = Agent::new(LaunchPlan {
            model: Some("pro".to_string()),
            effort: Some("high".to_string()),
            ..plan()
        });
        agent.begin();
        agent.answer("initialize", json!({ "agentCapabilities": {} }));
        agent.answer(
            "session/new",
            json!({ "sessionId": "s1",
                    "configOptions": with_mode(config_at("flash", "low"), mode_option("default")) }),
        );
        assert_eq!(
            agent.sent.last().expect("model")["params"],
            json!({ "sessionId": "s1", "configId": "model", "value": "pro" }),
            "the model goes first"
        );
        agent
    };

    let mut renamed = launch();
    let mut reported = config_at("pro", "low");
    reported[1]["id"] = json!("reasoning");
    renamed.answer(
        "session/set_config_option",
        json!({ "configOptions": reported }),
    );
    assert_eq!(
        renamed.sent.last().expect("effort")["params"],
        json!({ "sessionId": "s1", "configId": "reasoning", "value": "high" })
    );
    assert_eq!(renamed.driver.state.phase, Phase::Configuring);
    renamed.answer("session/set_config_option", json!({}));
    assert_eq!(renamed.driver.state.phase, Phase::Ready);

    let mut reset = launch();
    reset.answer(
        "session/set_config_option",
        json!({ "configOptions": config_at("pro", "high") }),
    );
    assert_eq!(
        reset
            .methods()
            .iter()
            .filter(|method| *method == "session/set_config_option")
            .count(),
        1,
        "the model's answer already shows the effort"
    );
    assert_eq!(reset.driver.state.phase, Phase::Ready);

    let mut unreported = Agent::new(LaunchPlan {
        model: Some("pro".to_string()),
        effort: Some("high".to_string()),
        ..plan()
    });
    unreported.begin();
    unreported.answer("initialize", json!({ "agentCapabilities": {} }));
    unreported.answer(
        "session/new",
        json!({ "sessionId": "s1",
                "configOptions": with_mode(config_at("flash", "high"), mode_option("default")) }),
    );
    unreported.answer("session/set_config_option", json!({}));
    assert_eq!(
        unreported.sent.last().expect("effort")["params"],
        json!({ "sessionId": "s1", "configId": "thinking", "value": "high" }),
        "the model's answer says nothing of the effort it may have reset"
    );

    // A report from before the model's answer shows the effort the model
    // change may then reset, so it settles nothing.
    let looks_set = || with_mode(config_at("flash", "high"), mode_option("auto"));
    for (guarded, refused, exact) in [
        (true, false, false),
        (false, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let case = format!("guarded {guarded}, model refused {refused}, exact {exact}");
        let mut early = Agent::new(LaunchPlan {
            guarded,
            exact_config_overrides: exact,
            model: Some("pro".to_string()),
            effort: Some("high".to_string()),
            ..plan()
        });
        early.begin();
        early.answer("initialize", json!({ "agentCapabilities": {} }));
        early.answer(
            "session/new",
            json!({ "sessionId": "s1",
                    "configOptions": with_mode(config_at("flash", "high"), mode_option("default")) }),
        );
        if guarded {
            assert_eq!(
                early.sent.last().expect("mode")["params"]["configId"],
                json!("mode"),
                "premise: {case}"
            );
            early.answer(
                "session/set_config_option",
                json!({ "configOptions": looks_set() }),
            );
        } else {
            early.update(json!({ "sessionUpdate": "config_option_update",
                                 "configOptions": looks_set() }));
        }
        assert_eq!(
            early.driver.view().meta.current_mode.as_deref(),
            Some("auto"),
            "premise: {case}, the report was taken"
        );
        assert_eq!(
            early.sent.last().expect("model")["params"],
            json!({ "sessionId": "s1", "configId": "model", "value": "pro" }),
            "premise: {case}, the model's answer is due"
        );
        if refused {
            early.fail("session/set_config_option", "not now");
        } else {
            early.answer("session/set_config_option", json!({}));
        }
        assert_eq!(
            early.sent.last().expect("effort")["params"],
            json!({ "sessionId": "s1", "configId": "thinking", "value": "high" }),
            "{case}"
        );
        assert_eq!(early.driver.state.phase, Phase::Configuring, "{case}");
        early.answer("session/set_config_option", json!({}));
        assert_eq!(early.driver.state.phase, Phase::Ready, "{case}");
    }

    // The selector names the effort only the new model offers by its
    // label, as a user may type it.
    for selector in ["max", "MAX"] {
        let mut later = Agent::new(LaunchPlan {
            model: Some("pro".to_string()),
            effort: Some(selector.to_string()),
            ..plan()
        });
        later.begin();
        later.answer("initialize", json!({ "agentCapabilities": {} }));
        later.answer(
            "session/new",
            json!({ "sessionId": "s1",
                    "configOptions": with_mode(config_at("flash", "low"), mode_option("default")) }),
        );
        assert!(
            later.notices().is_empty(),
            "{selector}: nothing is said before the model's answer: {:?}",
            later.notices()
        );
        let mut offered = config_at("pro", "low");
        offered[1]["options"][0]["options"]
            .as_array_mut()
            .expect("levels")
            .push(json!({ "value": "max", "name": "Max" }));
        later.answer(
            "session/set_config_option",
            json!({ "configOptions": offered }),
        );
        assert_eq!(
            later.sent.last().expect("effort")["params"],
            json!({ "sessionId": "s1", "configId": "thinking", "value": "max" }),
            "{selector}"
        );
        later.answer("session/set_config_option", json!({}));
        assert_eq!(later.driver.state.phase, Phase::Ready, "{selector}");
    }

    let mut missing = Agent::new(LaunchPlan {
        model: Some("pro".to_string()),
        effort: Some("ultra".to_string()),
        ..plan()
    });
    missing.begin();
    missing.answer("initialize", json!({ "agentCapabilities": {} }));
    missing.answer(
        "session/new",
        json!({ "sessionId": "s1",
                "configOptions": with_mode(config_at("flash", "low"), mode_option("default")) }),
    );
    missing.answer(
        "session/set_config_option",
        json!({ "configOptions": config_at("pro", "low") }),
    );
    assert!(
        missing
            .notices()
            .iter()
            .any(|(_, text)| text == "the agent does not offer effort ultra; it keeps its own"),
        "{:?}",
        missing.notices()
    );
    assert_eq!(missing.driver.state.phase, Phase::Ready);
}

/// Why: the conversation an opening names rides on every later request.
/// A `session/new` answer without a `sessionId` left the run Ready with no
/// conversation, so every prompt went out with `"sessionId": null`; an
/// empty one, or one holding control characters, made each request one the
/// agent cannot match to its session.
///
/// Specified: a launch whose `session/new` answer names no conversation,
/// an empty one, or one with a control character fails its start with an
/// error saying so, and sends neither its settings nor its initial prompt.
/// An answer naming its conversation beside a field that cannot be read
/// (a mode list holding `null`) opens that conversation.
#[test]
fn an_opening_without_a_usable_conversation_fails_the_start() {
    for (session, why) in [
        (json!({}), "without naming its conversation"),
        (
            json!({ "sessionId": null }),
            "without naming its conversation",
        ),
        (json!({ "sessionId": "" }), "with an empty conversation ID"),
        (json!({ "sessionId": "s\u{1}" }), "holds control characters"),
    ] {
        let mut agent = Agent::new(LaunchPlan {
            model: Some("pro".to_string()),
            initial_prompt: Some("go".to_string()),
            ..plan()
        });
        agent.begin();
        agent.answer("initialize", json!({ "agentCapabilities": {} }));
        let mut session = session;
        session["configOptions"] = config();
        agent.answer("session/new", session.clone());
        let Phase::Failed { detail } = &agent.driver.state.phase else {
            panic!("{session}: {:?}", agent.driver.state.phase)
        };
        assert!(detail.contains(why), "{detail}");
        assert_eq!(
            agent.methods(),
            ["initialize", "session/new"],
            "{session}: nothing more goes out"
        );
    }

    let mut malformed = Agent::new(plan());
    malformed.begin();
    malformed.answer("initialize", json!({ "agentCapabilities": {} }));
    malformed.answer(
        "session/new",
        json!({"sessionId":"s1","configOptions":[{"id":"mode","options":[null]}]}),
    );
    assert_eq!(malformed.driver.state.phase, Phase::Ready);
    assert_eq!(malformed.driver.state.session_id.as_deref(), Some("s1"));
}

/// Why: an explicit `null` in one field of an agent's message is how some
/// JSON libraries say "not set". It failed the whole message, which was
/// then read as entirely default, so one `"loadSession": null` lost the
/// agent's other capabilities, and an answer carrying `"error": null`
/// beside its result was taken for a failure.
///
/// Specified: an `initialize` answer with `loadSession: null` keeps its
/// session capabilities, so a resuming launch still sends
/// `session/resume`; an answer with a result and `"error": null` opens the
/// session; a permission request whose options are `null` is read as one
/// with no options, not as a request with no tool call either.
#[test]
fn explicit_nulls_read_as_missing_fields() {
    let mut agent = Agent::new(LaunchPlan {
        conversation: Some("old".to_string()),
        ..plan()
    });
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": null,
                                       "sessionCapabilities": { "resume": {} } } }),
    );
    let id = agent.expect_request("session/resume");
    agent.line(
        json!({ "jsonrpc": "2.0", "id": id, "result": { "configOptions": null }, "error": null }),
    );
    assert_eq!(agent.driver.state.phase, Phase::Ready);
    assert_eq!(agent.driver.state.session_id.as_deref(), Some("old"));

    let parsed = PermissionParams::read(json!({
        "sessionId": "old",
        "toolCall": { "toolCallId": "t1", "title": "Run it" },
        "options": null,
    }));
    assert!(parsed.options.is_empty());
    assert_eq!(parsed.tool_call.tool_call_id.as_deref(), Some("t1"));
}

/// Why: a restored checkpoint is untrusted (R-HADPJ), and restore checked
/// each part on its own but not whether the parts agree. A saved state
/// with a turn open while the session was still starting, a setup request
/// pending and the launch prompt still to send passed; the agent's reply to
/// that request then sent the launch prompt into the open turn, which
/// panics in debug builds and quietly replaces the turn in release ones. A
/// ready state with the launch prompt still queued and no turn reaches the
/// same place one input later, when the user's prompt opens the turn the
/// setup reply then sends into, and a clear whose setup held the launch
/// prompt would replay it into the new conversation. No build saves such a
/// state, so refusing it strands no session (R-AE47K). Adoption turns the
/// refusal into an unreadable checkpoint and leaves the host alone, which
/// the runtime's `an_unreadable_checkpoint_leaves_the_host_alone` covers.
///
/// Specified: a launch saved mid-setup (the model's request out, the
/// effort and the launch prompt to follow) restores, and the agent's
/// replies then finish its setup and send the launch prompt, once, as its
/// first turn. Edited, it is refused, each with its own reason, when it
/// has a turn open while starting, when it is a clear's setup with a turn
/// open, when it holds the launch prompt twice or ahead of another step,
/// when the launch prompt sits in a clear's setup or in a ready session
/// (with a turn open or not), when a clear's request or the launch's
/// opening request is pending outside the phase that sends it (a ready
/// session with a turn open, or a failed run), when a failed run still
/// has a prompt pending, and when two startup or clear requests are
/// pending at once (two setup requests, or a clear's request beside a
/// setup request), and when `initialize` or a setup request is pending in
/// a ready session; adoption's restore reports each as an unreadable
/// driver state. A run whose agent ended during setup, saved as failed
/// with its setup steps (the launch prompt included), still restores.
#[test]
fn a_restore_refuses_a_state_whose_parts_contradict_each_other() {
    let launch = LaunchPlan {
        model: Some("pro".to_string()),
        effort: Some("high".to_string()),
        initial_prompt: Some("go".to_string()),
        ..plan()
    };
    let mut configuring = Agent::new(launch.clone());
    configuring.begin();
    configuring.answer("initialize", json!({ "agentCapabilities": {} }));
    configuring.answer(
        "session/new",
        json!({ "sessionId": "s1",
                "configOptions": with_mode(config_at("flash", "low"), mode_option("default")) }),
    );
    let saved = configuring.driver.save();
    assert_eq!(
        saved["phase"],
        json!({ "t": "configuring" }),
        "premise: {saved}"
    );
    assert_eq!(saved["startup"][0]["t"], "carry", "premise: {saved}");
    assert_eq!(saved["startup"][1]["t"], "prompt", "premise: {saved}");
    assert_eq!(saved["turn"], Value::Null, "premise: no turn yet");
    let pending = saved["requests"].as_array().expect("requests");
    assert_eq!(pending.len(), 1, "premise: one request pending: {saved}");
    assert_eq!(pending[0]["call"]["t"], "set_config", "premise: {saved}");
    assert_eq!(pending[0]["call"]["startup"], true, "premise: {saved}");

    let mut resumed = Agent::new(launch);
    resumed.driver =
        AcpDriver::restore(&ADAPTER, saved.clone()).expect("a launch saved mid-setup restores");
    // The model's request went out before the save; the restored driver
    // still waits on it, so the answer must carry that request's id.
    resumed.sent = configuring.sent.clone();
    resumed.answer(
        "session/set_config_option",
        json!({ "configOptions": config_at("pro", "low") }),
    );
    resumed.answer(
        "session/set_config_option",
        json!({ "configOptions": config_at("pro", "high") }),
    );
    resumed.expect_request("session/prompt");
    let launch_prompts: Vec<&Value> = resumed
        .sent
        .iter()
        .filter(|message| message["method"] == "session/prompt")
        .collect();
    assert_eq!(
        launch_prompts.len(),
        1,
        "one launch prompt: {launch_prompts:?}"
    );
    assert_eq!(launch_prompts[0]["params"]["prompt"][0]["text"], "go");
    assert_eq!(resumed.driver.state.phase, Phase::Ready);
    assert!(
        resumed.driver.view().turn.is_some(),
        "the launch prompt is the first turn"
    );

    let turn = json!({ "turn": 1, "started_at_ms": 5, "rpc_id": 40, "uncertain": false, "cancel_sent": false });
    let edited = |edit: &dyn Fn(&mut Value)| {
        let mut state = saved.clone();
        edit(&mut state);
        state
    };
    for (what, reason, state) in [
        (
            "a turn while starting",
            "a turn open while the session is starting",
            edited(&|state| state["turn"] = turn.clone()),
        ),
        (
            "a turn while a clear is set up",
            "a turn open while a conversation clear is being set up",
            edited(&|state| {
                state["phase"] = json!({ "t": "clearing" });
                state["startup"].as_array_mut().expect("startup").pop();
                state["turn"] = turn.clone();
            }),
        ),
        (
            "the launch prompt in a clear's setup",
            "an initial prompt outside the launch's setup",
            edited(&|state| state["phase"] = json!({ "t": "clearing" })),
        ),
        (
            "the launch prompt twice",
            "2 initial prompts",
            edited(&|state| {
                let again = state["startup"][1].clone();
                state["startup"]
                    .as_array_mut()
                    .expect("startup")
                    .push(again);
            }),
        ),
        (
            "the launch prompt ahead of a step",
            "an initial prompt ahead of other setup steps",
            edited(&|state| state["startup"].as_array_mut().expect("startup").swap(0, 1)),
        ),
        (
            "a ready session's launch prompt with a turn open",
            "an initial prompt outside the launch's setup",
            edited(&|state| {
                state["phase"] = json!({ "t": "ready" });
                state["turn"] = turn.clone();
            }),
        ),
        (
            "a ready session's launch prompt with no turn yet",
            "an initial prompt outside the launch's setup",
            edited(&|state| state["phase"] = json!({ "t": "ready" })),
        ),
        (
            "a clear's request in a ready session",
            "a conversation clear's request pending outside its phase",
            edited(&|state| {
                state["phase"] = json!({ "t": "ready" });
                state["startup"] = json!([]);
                state["requests"] = json!([{ "id": 41, "call": { "t": "new_conversation" } }]);
            }),
        ),
        // The opening's answer sends the next startup step, or the launch
        // prompt, into whatever turn is open, which is the panic the turn
        // check guards against, one reply later.
        (
            "the launch's opening in a ready session with a turn open",
            "the launch's opening pending outside its phase",
            edited(&|state| {
                state["phase"] = json!({ "t": "ready" });
                state["startup"] = json!([]);
                state["turn"] = turn.clone();
                state["requests"] = json!([{ "id": 41, "call": { "t": "new_session" } }]);
            }),
        ),
        // A failed run's pending opening would restart the run when the
        // agent answered it; nothing a failed run sends is still waited on.
        (
            "the launch's opening in a failed run",
            "the launch's opening pending outside its phase",
            edited(&|state| {
                state["phase"] = json!({ "t": "failed", "detail": "the agent ended" });
                state["requests"] = json!([{ "id": 41, "call": { "t": "new_session" } }]);
            }),
        ),
        // A setup answer in a live session runs the next setup step there:
        // a Guarded check that can fail the run, or setup requests sent
        // mid-turn.
        (
            "a setup request in a ready session with a turn open",
            "a setup request pending outside its phase",
            edited(&|state| {
                state["phase"] = json!({ "t": "ready" });
                state["startup"] = json!([]);
                state["turn"] = turn.clone();
            }),
        ),
        (
            "initialize in a ready session",
            "the protocol's initialize pending outside its phase",
            edited(&|state| {
                state["phase"] = json!({ "t": "ready" });
                state["startup"] = json!([]);
                state["requests"] = json!([{ "id": 41, "call": { "t": "initialize" } }]);
            }),
        ),
        (
            "a prompt in a failed run",
            "a request pending in a failed run",
            edited(&|state| {
                state["phase"] = json!({ "t": "failed", "detail": "the agent ended" });
                state["requests"] = json!([{ "id": 41, "call": { "t": "prompt", "turn": 1 } }]);
            }),
        ),
        (
            "two setup requests",
            "2 startup or clear requests pending at once",
            edited(&|state| {
                state["requests"].as_array_mut().expect("requests").push(
                    json!({ "id": 41, "call": { "t": "set_mode", "mode_id": "auto", "startup": true } }),
                );
            }),
        ),
        (
            "a clear's request beside a setup request",
            "2 startup or clear requests pending at once",
            edited(&|state| {
                state["phase"] = json!({ "t": "clearing" });
                state["startup"].as_array_mut().expect("startup").pop();
                state["requests"]
                    .as_array_mut()
                    .expect("requests")
                    .push(json!({ "id": 41, "call": { "t": "new_conversation" } }));
            }),
        ),
    ] {
        let Err(error) = AcpDriver::restore(&ADAPTER, state.clone()) else {
            panic!("{what} is refused")
        };
        assert!(error.contains(reason), "{what}: {error}");
        let Err(unreadable) = crate::direct_agent::restore_driver(
            farhelm_proto::AgentKind::AntigravityAcp,
            crate::direct_agent::PROTOCOL_ACP,
            state,
        ) else {
            panic!("adoption refuses {what}")
        };
        assert!(
            matches!(&unreadable, crate::direct_agent::Unreadable::Body(why) if why.contains(reason)),
            "{what}: {unreadable:?}"
        );
    }

    // Built from the writer itself rather than by hand: an agent that ends
    // mid-setup leaves its steps behind in the failed state `on_end` saves.
    configuring.end();
    let failed = configuring.driver.save();
    assert_eq!(failed["phase"]["t"], "failed", "premise: {failed}");
    assert!(
        failed["startup"]
            .as_array()
            .is_some_and(|steps| steps.iter().any(|step| step["t"] == "prompt")),
        "premise: the setup steps, launch prompt included, are kept: {failed}"
    );
    AcpDriver::restore(&ADAPTER, failed).expect("a failed run keeping setup steps still restores");
}

/// Why: a restored checkpoint is untrusted (R-HADPJ). Counters at the top
/// of their range overflowed on the next request, turn or permission; a
/// setting the stream cannot carry went out in a request; and text kept
/// only to be shown had no bound. A conversation ID this build would not
/// open is another matter: earlier builds opened them, so refusing one
/// would strand a running session (R-AE47K).
///
/// Specified: a saved state whose request, turn or permission count is
/// past half the range, whose pending setting request or startup step sets
/// a value with a control character, or whose initial prompt is over
/// 64 KiB is refused, each with its own reason; one whose conversation is
/// too long, empty or holds a control character still restores, sending
/// nothing that names it; an unhandled kind or a failed resume's reason
/// past its bound is clamped.
#[test]
fn a_restore_refuses_unbounded_counters_and_identifiers() {
    let mut configuring = Agent::new(LaunchPlan {
        model: Some("pro".to_string()),
        effort: Some("high".to_string()),
        initial_prompt: Some("go".to_string()),
        ..plan()
    });
    configuring.begin();
    configuring.answer("initialize", json!({ "agentCapabilities": {} }));
    configuring.answer(
        "session/new",
        json!({ "sessionId": "s1",
                "configOptions": with_mode(config_at("flash", "low"), mode_option("default")) }),
    );
    let saved = configuring.driver.save();
    AcpDriver::restore(&ADAPTER, saved.clone()).expect("premise: the state restores");
    // The model's request is out, and the effort waits behind it, then the
    // initial prompt: the edits below rely on that layout.
    assert_eq!(saved["startup"][0]["t"], "carry", "premise: {saved}");
    assert_eq!(saved["startup"][1]["t"], "prompt", "premise: {saved}");
    let model_request = saved["requests"]
        .as_array()
        .expect("requests")
        .iter()
        .position(|request| request["call"]["t"] == "set_config")
        .expect("premise: the model's request is pending");

    let edited = |edit: &dyn Fn(&mut Value)| {
        let mut state = saved.clone();
        edit(&mut state);
        AcpDriver::restore(&ADAPTER, state)
    };
    for (what, reason, edit) in [
        (
            "next_id",
            "request count of",
            &(|state: &mut Value| state["next_id"] = json!(u64::MAX)) as &dyn Fn(&mut Value),
        ),
        ("next_turn", "turn count of", &|state: &mut Value| {
            state["next_turn"] = json!(u64::MAX)
        }),
        (
            "next_permission",
            "permission request count of",
            &|state: &mut Value| state["next_permission"] = json!(u64::MAX),
        ),
        (
            "control setting step",
            "a setting the stream cannot carry",
            &|state: &mut Value| {
                state["startup"][0]["value"] = json!("high\u{1}");
            },
        ),
        (
            "control setting request",
            "a setting the stream cannot carry",
            &|state: &mut Value| {
                state["requests"][model_request]["call"]["value"] = json!("pro\u{1}");
            },
        ),
        (
            "long prompt",
            "an initial prompt of",
            &|state: &mut Value| {
                state["startup"][1]["text"] = json!("x".repeat(64 * 1024 + 1));
            },
        ),
    ] {
        let Err(error) = edited(edit) else {
            panic!("{what} is refused")
        };
        assert!(error.contains(reason), "{what}: {error}");
    }

    for (what, id) in [
        ("too long", "c".repeat(300)),
        ("empty", String::new()),
        ("holding a control character", "s\u{7}".to_string()),
    ] {
        let kept = edited(&|state: &mut Value| state["session_id"] = json!(id))
            .unwrap_or_else(|error| panic!("a conversation {what} still restores: {error}"));
        assert!(!kept.conversation_fits(), "{what}: nothing names it");
    }

    // The load is pending in the opening it belongs to, with no setup queued
    // yet: a restore refuses a launch's opening request pending in any other
    // phase (`a_restore_refuses_a_state_whose_parts_contradict_each_other`).
    let clamped = edited(&|state: &mut Value| {
        state["unhandled"] = json!(["k".repeat(1_000)]);
        state["phase"] = json!({ "t": "opening" });
        state["startup"] = json!([]);
        state["requests"] = json!([
            { "id": 900, "call": { "t": "load_session", "after_resume": "r".repeat(5_000) } }
        ]);
    })
    .expect("text kept only to be shown is clamped");
    assert!(clamped.state.unhandled[0].len() <= MAX_UNHANDLED_KIND_BYTES);
    let reason = clamped
        .state
        .requests
        .iter()
        .find_map(|request| match &request.call {
            Call::LoadSession { after_resume } => after_resume.clone(),
            _ => None,
        })
        .expect("the load's reason is kept");
    assert!(
        reason.len() <= crate::direct_agent::transcript::MAX_KEPT_LABEL,
        "{}",
        reason.len()
    );
}

/// A label's display limit must not decide whether Guarded can send
/// a prompt. The sole mode is already current, so missing the suffix
/// would send work immediately without even requesting a switch.
#[test]
fn a_bypass_after_the_label_limit_disqualifies_an_asking_mode() {
    use crate::direct_agent::transcript::MAX_KEPT_LABEL;

    let name = format!("{} Bypass permissions", "A".repeat(MAX_KEPT_LABEL));
    assert!(!clamp_label(&name).contains("Bypass"));
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        initial_prompt: Some("held".into()),
        ..plan()
    });
    let mode = json!({
        "id": "mode", "currentValue": "auto", "options": [{ "value": "auto", "name": name }]
    });
    agent.open(json!({}), json!({ "configOptions": [mode] }));
    let view = agent.driver.view();
    assert_eq!(view.meta.current_mode.as_deref(), Some("auto"));
    assert_eq!(view.meta.modes.len(), 1);
    assert_eq!(view.meta.modes[0].id, "auto");
    assert!(view.meta.modes[0].name.len() <= MAX_KEPT_LABEL);
    assert!(matches!(view.phase, DriverPhase::Failed(_)));
    assert_eq!(agent.methods(), ["initialize", "session/new"]);
}

/// A switch reported in an update or a setting reply can be the first
/// time the agent supplies the bypass label. A supervisor restart must
/// still recognize the listed current mode from the bounded checkpoint.
#[test]
fn a_bypass_after_the_label_limit_latches_on_a_live_switch() {
    use crate::direct_agent::transcript::MAX_KEPT_LABEL;

    let name = format!("{} Skip permissions", "A".repeat(MAX_KEPT_LABEL));
    let mut mode = mode_option("auto");
    mode["options"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "value": "auto", "name": name }));
    let options = with_mode(config_at("pro", "low"), mode);
    for reply in [false, true] {
        let mut agent = idle(plan());
        assert_eq!(
            agent.driver.view().meta.current_mode.as_deref(),
            Some("default")
        );
        assert!(!agent.driver.view().yolo_latched);
        if reply {
            switch(&mut agent, "model", "pro");
            agent.answer(
                "session/set_config_option",
                json!({ "configOptions": options }),
            );
        } else {
            agent.update(
                json!({ "sessionUpdate": "config_option_update", "configOptions": options }),
            );
        }
        let view = agent.driver.view();
        assert_eq!(view.meta.current_mode.as_deref(), Some("auto"));
        assert!(view.yolo_latched);
        let mut restored = AcpDriver::restore(&ADAPTER, agent.driver.save()).unwrap();
        restored.after_supervisor_restart();
        assert!(restored.view().yolo_latched);
    }
}

/// The menu cap limits what the driver keeps. A conflicting label beyond
/// it still disqualifies a retained ID, even when the opening names it
/// as current and no switch would otherwise be necessary.
#[test]
fn a_late_duplicate_cannot_hide_a_bypass_beyond_the_mode_limit() {
    let mut choices = vec![json!({ "value": "auto", "name": "Auto" })];
    choices.extend((0..MAX_KEPT_LIST).map(|i| json!({ "value": format!("other-{i}") })));
    choices.push(json!({ "value": "auto", "name": "Skip permissions" }));
    let mut agent = Agent::new(LaunchPlan {
        guarded: true,
        initial_prompt: Some("held".into()),
        ..plan()
    });
    let mode = json!({ "id": "mode", "currentValue": "auto", "options": choices });
    agent.open(json!({}), json!({ "configOptions": [mode] }));
    let view = agent.driver.view();
    assert_eq!(view.meta.modes.len(), MAX_KEPT_LIST);
    assert_eq!(view.meta.modes[0].id, "auto");
    assert_eq!(view.meta.modes[0].name, "Skip permissions");
    assert!(matches!(view.phase, DriverPhase::Failed(_)));
    assert_eq!(agent.methods(), ["initialize", "session/new"]);
}

/// Older checkpoints could retain both labels for an asking ID. Losing
/// the bypass label on restore would release the launch prompt when the
/// outstanding model request finishes.
#[test]
fn a_restored_duplicate_keeps_the_conflicting_bypass_label() {
    let mut agent = guarded_start_waiting_for_model();
    let mut saved = agent.driver.save();
    let modes = saved["meta"]["modes"].as_array_mut().unwrap();
    assert_eq!(modes[1]["id"], "auto");
    assert_eq!(modes[1]["name"], "Auto");
    let count = modes.len();
    modes.push(json!({ "id": "auto", "name": "Bypass permissions" }));
    agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
    let view = agent.driver.view();
    assert_eq!(view.phase, DriverPhase::Starting);
    assert_eq!(view.meta.modes.len(), count);
    assert_eq!(view.meta.modes[1].id, "auto");
    assert_eq!(view.meta.modes[1].name, "Bypass permissions");
    agent.answer("session/set_config_option", json!({}));
    assert!(matches!(agent.driver.view().phase, DriverPhase::Failed(_)));
    assert!(prompts_sent(&agent).is_empty());
}

/// Why: every attach starts with a snapshot, which keeps the current mode
/// whatever else it sheds (`transcript::snapshot`). An agent listing its
/// current mode many times over, each copy with a long label, would fill
/// the kept list with entries no cut can shed and push the snapshot past
/// the stream's bound, refusing every attach; a viewer would also offer the
/// same mode twice.
///
/// Absent a conflicting bypass label, keep the first occurrence of each
/// ID in the agent's order. A saved state that lists a mode twice, as
/// an earlier build could keep it, restores with it once.
#[test]
fn a_mode_listed_twice_is_kept_once() {
    let mut agent = Agent::new(plan());
    agent.begin();
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    agent.answer(
        "session/new",
        json!({ "sessionId": "s1", "configOptions": [{"id":"mode",
        "currentValue": "default",
        "options": [
            { "value": "default", "name": "Default" },
            { "value": "auto", "name": "Auto" },
            { "value": "default", "name": "Default again" },
            { "value": "default", "name": "And again" },
            { "value": "auto", "name": "Auto again" },
        ] }] }),
    );
    let modes: Vec<(String, String)> = agent
        .driver
        .view()
        .meta
        .modes
        .iter()
        .map(|mode| (mode.id.clone(), mode.name.clone()))
        .collect();
    assert_eq!(
        modes,
        [
            ("default".to_string(), "Default".to_string()),
            ("auto".to_string(), "Auto".to_string()),
        ]
    );

    let mut saved = agent.driver.save();
    let repeated = saved["meta"]["modes"][0].clone();
    saved["meta"]["modes"]
        .as_array_mut()
        .expect("premise: the saved modes")
        .extend([repeated.clone(), repeated]);
    assert_eq!(saved["meta"]["modes"].as_array().map(Vec::len), Some(4));
    let restored = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    let ids: Vec<String> = restored
        .view()
        .meta
        .modes
        .iter()
        .map(|mode| mode.id.clone())
        .collect();
    assert_eq!(ids, ["default", "auto"]);
}

/// Why: the desktop app refuses a prompt this queue would refuse with the protocol crate's measure, before it clears
/// the editor. If the checkpoint's queue entry ever encoded differently from that measure (a renamed field, a skipped
/// empty list), the app's estimate would drift from the refusal it stands in for.
///
/// Spec: the measure includes escaping, both forms of recording and the
/// prompt's ID. It omits the recording list when no file came from
/// dictation, and the ID when an older build queued the prompt.
#[test]
fn a_queue_entry_measures_as_the_protocol_measures_it() {
    for (text, attachments, recordings, prompt_id) in [
        ("plain", Vec::new(), Vec::new(), None),
        ("plain", Vec::new(), Vec::new(), Some("id \"quoted\"")),
        (
            "\u{1}quoted \"text\"\n",
            vec!["/a".to_owned(), "/b c".to_owned()],
            Vec::new(),
            Some("prompt-1"),
        ),
        (
            "now\ntranscribe",
            vec!["/a.wav".into(), "/b.wav".into()],
            vec![
                PromptRecording {
                    attachment: 1,
                    duration_ms: 600_000,
                    instruction: Some(4..14),
                },
                PromptRecording {
                    attachment: 0,
                    duration_ms: 10,
                    instruction: None,
                },
            ],
            Some("prompt-2"),
        ),
    ] {
        let expected = queued_prompt_bytes(text, &attachments, &recordings, prompt_id);
        let entry = QueuedPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: text.to_owned(),
            attachments,
            recordings: recordings.into_iter().map(QueuedRecording::from).collect(),
            prompt_id: prompt_id.map(str::to_owned),
        };
        let encoded = serde_json::to_vec(&entry).expect("encodes");
        assert_eq!(expected, encoded.len(), "{text:?}");
        assert_eq!(entry.bytes(), expected);
    }
}

/// A viewer needs the original instruction range both to take a prompt
/// back and to fold its echo after delivery. The agent must get exactly
/// the same request as for an ordinary attachment, even after queueing.
#[test]
fn recordings_reach_the_queue_and_echo_but_never_the_agent() {
    let recordings = vec![PromptRecording {
        attachment: 0,
        duration_ms: 6_000,
        instruction: Some(0..10),
    }];
    for wait in [false, true] {
        let submit = |recordings: Vec<PromptRecording>| {
            let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
            agent.open(json!({}), json!({}));
            if wait {
                agent.input(prompt("first")).expect("first turn");
            }
            let text = "transcribe".to_owned();
            let attachments = vec!["/file.wav".to_owned()];
            agent
                .input(DirectAgentInput::SendPrompt {
                    intent: Default::default(),
                    steer_turn: None,
                    synthetic: false,
                    text: text.clone(),
                    attachments: attachments.clone(),
                    recordings: recordings.clone(),
                    prompt_id: "prompt-1".to_string(),
                })
                .expect("submit");
            if wait {
                let queue = agent.driver.queued_prompts();
                assert_eq!(queue.len(), 1);
                assert_eq!(queue[0].recordings, recordings);
                assert!(agent.events.contains(&DirectAgentOutput::QueueUpdated {
                    prompts: queue,
                    retracted: None,
                }));
                agent.answer("session/prompt", json!({"stopReason":"end_turn"}));
            }
            assert!(agent.events.contains(&DirectAgentOutput::UserPrompt {
                synthetic: false,
                text,
                attachments,
                recordings,
                prompt_id: Some("prompt-1".to_string()),
            }));
            agent.expect_request("session/prompt");
            agent.sent.pop().expect("agent request")
        };
        assert_eq!(submit(recordings.clone()), submit(Vec::new()));
    }
}

/// Why: the app settles each prompt it sent by the ID that comes back
/// (R-A70GF), so an answer that dropped the ID, or swapped two prompts'
/// IDs, would leave one of them unsettled or hand back the wrong one. The
/// ID is Farhelm's own: ACP has no field for it, and an agent must not see
/// it (R-K9N6P).
///
/// Specified, for an agent that takes prompts only between turns: a prompt
/// sent while idle is echoed with its ID; two prompts of the same text
/// queued behind it are listed, live and in the snapshot, each with its own
/// ID; as each turn ends, the next prompt's echo carries that prompt's ID,
/// in the order they were sent. Nothing sent to the agent holds any of the
/// IDs.
#[test]
fn a_prompts_id_reaches_the_queue_and_echo_but_never_the_agent() {
    let mut agent = Agent::with_adapter(&BETWEEN_TURNS, plan());
    agent.open(json!({}), json!({}));
    let ids = ["app-id-first", "app-id-second", "app-id-third"];
    for id in ids {
        agent
            .input(DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "the same words".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: id.to_string(),
            })
            .expect("taken");
    }
    let named = |queue: &[farhelm_proto::direct_agent::QueuedPrompt]| -> Vec<String> {
        queue.iter().map(|held| held.prompt_id.clone()).collect()
    };
    let waiting = [ids[1].to_string(), ids[2].to_string()];
    assert_eq!(named(&agent.driver.queued_prompts()), waiting);
    let last_update = agent.events.iter().rev().find_map(|event| match event {
        DirectAgentOutput::QueueUpdated { prompts, .. } => Some(named(prompts)),
        _ => None,
    });
    assert_eq!(last_update.expect("a queue update"), waiting);

    for _ in 0..2 {
        agent.answer("session/prompt", json!({ "stopReason": "end_turn" }));
    }
    let echoed: Vec<Option<String>> = agent
        .events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::UserPrompt { prompt_id, .. } => Some(prompt_id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(echoed, ids.map(|id| Some(id.to_string())));
    assert_eq!(prompts_sent(&agent).len(), 3, "premise: all three went");
    let sent = json!(agent.sent).to_string();
    assert!(!sent.contains("app-id"), "an ID reached the agent: {sent}");
}

/// A launch prompt needs an ID even before an app has attached, so a
/// later stop can name it. A session/load replay can never supply the
/// original IDs since they never went to the agent.
#[test]
fn only_replayed_prompts_carry_no_id() {
    let echoes = |agent: &Agent| -> Vec<(String, Option<String>)> {
        agent
            .events
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::UserPrompt {
                    text, prompt_id, ..
                } => Some((text.clone(), prompt_id.clone())),
                _ => None,
            })
            .collect()
    };
    let mut launch = Agent::new(LaunchPlan {
        initial_prompt: Some("fix the build".to_string()),
        ..plan()
    });
    launch.open(json!({}), json!({}));
    assert_eq!(
        echoes(&launch),
        [(
            "fix the build".to_string(),
            Some(launch.driver.initial_id.clone())
        )]
    );

    let mut load = Agent::new(continuing(false));
    load.begin();
    load.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    load.expect_request("session/load");
    load.line(update_in(
        "c-42",
        json!({ "sessionUpdate": "user_message_chunk",
                "content": { "type": "text", "text": "earlier" } }),
    ));
    assert_eq!(echoes(&load), [("earlier".to_string(), None)]);
}

/// A dropped request or answer can leave the agent or Farhelm waiting
/// forever. Treating every large update the same way would fail a Restart
/// that replays one or cancel a question mid-turn (R-2G0T3). The driver
/// has only the line's first bytes, cut anywhere, to tell them apart.
///
/// An update with its method ahead of the payload counts as a notification
/// unless the head also shows trailing data. A request method alone rules
/// one out, even escaped. An answer, a head cut before the payload and a
/// head that is not a JSON object all count as lost output.
#[test]
fn only_a_heads_notification_envelope_rules_out_lost_output() {
    let notification = br#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"tool_call","content":"xxxx"#;
    assert!(is_notification_head(notification));
    let reordered = br#"{"method":"session/update","jsonrpc":"2.0","params":{"x":"#;
    assert!(is_notification_head(reordered));
    assert!(is_notification_head(
        b"{\"method\":\"session/update\",\"params\":{}} \t\r"
    ));
    assert!(is_notification_head(
        br#"{"method":{"nested":["elicitation/create"]},"params":{"#
    ));
    assert!(is_notification_head(
        br#"{"method":"fs/read_text_file","params":{},"id":9}"#
    ));
    // Even the longest possible spelling of the permission method fits
    // the bound on decoding a string from the line.
    let mut escaped = String::new();
    for byte in "session/request_permission".bytes() {
        use std::fmt::Write;
        write!(escaped, "\\u{byte:04x}").unwrap();
    }
    assert!(!is_notification_head(
        format!(r#"{{"method":"{escaped}","params":{{"#).as_bytes()
    ));
    for (what, head) in [
        (
            "escaped request",
            br#"{"method":"session\/request_permission","params":{"#.as_slice(),
        ),
        (
            "trailing text in the head",
            br#"{"method":"session/update","params":{}} more"#,
        ),
        (
            "request, id first",
            &br#"{"jsonrpc":"2.0","id":5,"method":"session/request_permission","params":{"x":"#[..],
        ),
        (
            "request, id after method",
            br#"{"jsonrpc":"2.0","method":"session/request_permission","id":"ask","params":{"#,
        ),
        (
            "answer",
            br#"{"jsonrpc":"2.0","id":3,"result":{"sessionId":"#,
        ),
        (
            "answer, result first",
            br#"{"jsonrpc":"2.0","result":{"method":"x"},"id":3"#,
        ),
        (
            "error answer",
            br#"{"jsonrpc":"2.0","id":3,"error":{"code":-1"#,
        ),
        (
            "cut before the payload",
            br#"{"jsonrpc":"2.0","method":"session/upd"#,
        ),
        ("not an object", b"xxxxxxxxxxxxxxxx"),
        ("empty", b""),
    ] {
        assert!(!is_notification_head(head), "{what}");
    }
}

/// Send a user choice and keep its request ID so a test can delay the
/// reply until after another choice or an output gap.
fn switch(agent: &mut Agent, option: &str, value: &str) -> Value {
    agent
        .input(DirectAgentInput::SetConfigOption {
            option_id: option.into(),
            value: value.into(),
        })
        .expect("offered setting");
    agent.expect_request("session/set_config_option")
}

/// Both absent still means the launch's selectors stay out of Restart.
fn pair(model: Option<&str>, effort: Option<&str>) -> Option<DirectConfigOverrides> {
    Some(DirectConfigOverrides {
        accepted_at: 0,
        model: model.map(String::from),
        effort: effort.map(String::from),
    })
}

/// The driver's saved state as a build before format 8 wrote it, without
/// the mark that forms were offered, which no older header may hold.
fn saved_before_forms(agent: &Agent) -> Value {
    let mut saved = agent.driver.save();
    // A pre-8 writer knew neither live mode changes nor replay policy.
    for field in ["live_modes", "replay_policy", "interrupted_load"] {
        saved.as_object_mut().unwrap().remove(field);
    }
    saved
        .as_object_mut()
        .expect("a driver object")
        .remove("forms_offered")
        .expect("premise: this build offers forms");
    saved
}

/// Even an explicit zero claims a format 4 field. Check presence
/// before decoding can make it indistinguishable from an absent field.
#[test]
fn a_choice_position_requires_format_four_and_a_saved_pair() {
    let agent = idle(plan());
    let mut saved = saved_before_forms(&agent);
    assert!(saved.get("accepted_at").is_none());
    state_fits_format(FORMAT_V3, &saved).unwrap();
    state_fits_format(FORMAT_V4, &saved).unwrap();
    saved["accepted_at"] = json!(0);
    assert!(state_fits_format(FORMAT_V3, &saved).is_err());
    assert!(state_fits_format(FORMAT_V4, &saved).is_err());
}

/// A recovered driver may have missed a switch already saved in the
/// database. A new choice of the very same pair must still outrank it.
/// A clear keeps that position until a fallback actually settles.
#[test]
fn saved_choices_keep_the_position_of_the_reply_that_settled_them() {
    let mut agent = idle(plan());
    for position in [1024, 2048] {
        let id = switch(&mut agent, "model", "pro");
        agent.line_at(json!({"jsonrpc":"2.0", "id":id, "result":{}}), position);
        let saved = agent.driver.save();
        // The format 4 goldens start at offset zero and omit this field.
        assert_eq!(saved["accepted_at"], json!(position));
        state_fits_format(FORMAT_V4, &saved_before_forms(&agent)).unwrap();
        agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
        assert_eq!(agent.driver.config_accepted_at(), position);
        let pair = agent.driver.settled_config_overrides().unwrap();
        assert_eq!(pair.model.as_deref(), Some("pro"));
        assert_eq!(pair.accepted_at, position);
    }

    agent.input(DirectAgentInput::NewConversation).unwrap();
    assert_eq!(agent.driver.prior_choices().unwrap().accepted_at, 2048);
    let id = agent.expect_request("session/new");
    agent.line_at(
        json!({"jsonrpc":"2.0", "id":id, "result":{"sessionId":"s2", "configOptions":[]}}),
        3072,
    );
    let fallback = agent.driver.settled_config_overrides().unwrap();
    assert_eq!(fallback.model, None);
    assert_eq!(fallback.accepted_at, 3072);
}

/// An unsolicited menu change can remove the control before a bare
/// acknowledgment. Even across adoption the requested side must stick,
/// without resurrecting a withdrawn option in the viewer.
#[test]
fn bare_success_keeps_the_switch_after_option_withdrawal() {
    for (index, value, expected) in [
        (0, "pro", pair(Some("pro"), Some("low"))),
        (1, "high", pair(Some("flash"), Some("high"))),
    ] {
        let mut agent = idle(plan());
        let mut options = config();
        options[index]["id"] = json!("custom");
        agent.update(json!({"sessionUpdate":"config_option_update", "configOptions":options}));
        switch(&mut agent, "custom", value);
        options.as_array_mut().unwrap().remove(index);
        agent.update(json!({"sessionUpdate":"config_option_update", "configOptions":options}));
        let saved = agent.driver.save();
        agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
        agent.answer("session/set_config_option", json!({}));
        assert_eq!(agent.driver.settled_config_overrides(), expected);
        assert_eq!(agent.driver.view().meta.config_options.len(), 1);

        // The next conversation can offer the control again. A newer
        // live companion value takes precedence over its older snapshot.
        options[0]["currentValue"] = json!(if index == 0 { "high" } else { "pro" });
        agent.update(json!({"sessionUpdate":"config_option_update", "configOptions":options}));
        agent.input(DirectAgentInput::NewConversation).unwrap();
        let offered = if index == 0 {
            config_at("flash", "high")
        } else {
            config_at("pro", "low")
        };
        agent.answer(
            "session/new",
            json!({"sessionId":"s2","configOptions":offered}),
        );
        let request = &agent.sent.last().unwrap()["params"];
        assert_eq!(request["configId"], config()[index]["id"]);
        assert_eq!(request["value"], value);
        agent.answer(
            "session/set_config_option",
            json!({"configOptions":config_at("pro","high")}),
        );
        assert_eq!(agent.driver.settled_config_overrides(), expected);

        // If it stays unavailable, only a normal fallback can retire it.
        agent.update(json!({"sessionUpdate":"config_option_update", "configOptions":options}));
        agent.input(DirectAgentInput::NewConversation).unwrap();
        agent.answer("session/new", json!({"sessionId":"s3","configOptions":[]}));
        assert!(
            warnings(&agent)
                .iter()
                .any(|warning| warning.contains(value))
        );
        assert_eq!(agent.driver.settled_config_overrides(), pair(None, None));
    }
}

/// A model switch can reset effort or drop it altogether. Both commands
/// must save the resulting pair, even across a checkpoint in mid-request
/// after the agent withdrew the list that identified the model option.
#[test]
fn an_accepted_switch_saves_the_resulting_pair() {
    let mut agent = idle(LaunchPlan {
        effort: Some("high".into()),
        ..plan()
    });
    assert_eq!(
        agent.driver.settled_config_overrides(),
        None,
        "launch selectors"
    );
    switch(&mut agent, "model", "pro");
    agent.update(json!({"sessionUpdate":"config_option_update", "configOptions":[]}));
    assert!(agent.driver.view().meta.config_options.is_empty());
    let saved = agent.driver.save();
    assert!(state_fits_format(FORMAT_V3, &saved).is_err());
    agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
    agent.answer(
        "session/set_config_option",
        json!({"configOptions": config_at("pro","low")}),
    );
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some("pro"), Some("low"))
    );
    switch(&mut agent, "thinking", "high");
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some("pro"), Some("high"))
    );

    agent.input(DirectAgentInput::NewConversation).unwrap();
    assert_eq!(agent.driver.settled_config_overrides(), None);
    agent.answer(
        "session/new",
        json!({"sessionId":"s2", "configOptions":config_at("pro","high")}),
    );
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some("pro"), Some("high"))
    );
    switch(&mut agent, "model", "flash");
    agent.answer(
        "session/set_config_option",
        json!({"configOptions": [config()[0]]}),
    );
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some("flash"), None)
    );
}

/// Live metadata can change on an unrelated or superseded reply. Neither
/// that nor an unanswered or refused switch gives Restart a choice.
#[test]
fn only_explicit_accepted_changes_override_the_launch() {
    let mut agent = Agent::new(plan());
    let mut options = config();
    let mut other = options[0].clone();
    other["category"] = json!("other");
    other["id"] = json!("other");
    options.as_array_mut().unwrap().push(other);
    agent.open(json!({}), json!({"configOptions": options}));
    switch(&mut agent, "other", "pro");
    agent.answer("session/set_config_option", json!({}));
    assert_eq!(agent.driver.settled_config_overrides(), None);

    let early = switch(&mut agent, "model", "pro");
    switch(&mut agent, "model", "flash");
    agent.line(json!({"jsonrpc":"2.0", "id":early,"result":{}}));
    assert_eq!(agent.driver.settled_config_overrides(), None);
    agent.fail("session/set_config_option", "refused");
    assert_eq!(agent.driver.settled_config_overrides(), None);
    switch(&mut agent, "model", "flash");
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":config_at("pro","low")}),
    );
    assert_eq!(agent.driver.settled_config_overrides(), None);
    let late = switch(&mut agent, "model", "flash");
    agent.gap();
    agent.line(json!({"jsonrpc":"2.0", "id":late, "result":{}}));
    assert_eq!(agent.driver.settled_config_overrides(), None);
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer("session/new", json!({"sessionId":"s2","configOptions":[]}));
    assert_eq!(agent.driver.state.phase, Phase::Ready);
    assert_eq!(agent.driver.settled_config_overrides(), None);
}

/// Open the resumed conversation with the agent's defaults, leaving the
/// saved settings for the test to accept or refuse.
fn restart_with_choices(model: &str, effort: Option<&str>) -> Agent {
    let mut agent = Agent::new(LaunchPlan {
        exact_config_overrides: true,
        model: Some(model.into()),
        effort: effort.map(String::from),
        ..continuing(true)
    });
    agent.open(
        json!({"sessionCapabilities":{"resume":{}}}),
        json!({"sessionId":"c-42", "configOptions":config()}),
    );
    agent
}

/// Labels can be reused for unrelated choices. A saved model and a
/// deferred effort both require exact IDs. An absent effort stays absent
/// even when the new agent offers one.
#[test]
fn restart_matches_only_saved_ids() {
    let model = restart_with_choices("Pro", None);
    assert_eq!(model.methods(), ["initialize", "session/resume"]);
    assert!(
        warnings(&model)
            .iter()
            .any(|text| text.contains("model Pro"))
    );
    assert_eq!(
        model.driver.settled_config_overrides(),
        pair(Some("flash"), Some("low"))
    );
    for effort in [Some("High"), None] {
        let mut agent = restart_with_choices("pro", effort);
        assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "model");
        agent.answer(
            "session/set_config_option",
            json!({"configOptions":config_at("pro","low")}),
        );
        assert_eq!(
            agent.methods(),
            ["initialize", "session/resume", "session/set_config_option"]
        );
        assert_eq!(
            warnings(&agent)
                .iter()
                .any(|text| text.contains("effort High")),
            effort.is_some()
        );
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), effort.map(|_| "low"))
        );
    }
}

/// Start with a saved pro/high pair and let a clear try to carry it.
fn clearing_saved_choices(options: Value) -> Agent {
    let mut agent = idle(plan());
    switch(&mut agent, "model", "pro");
    agent.answer(
        "session/set_config_option",
        json!({"configOptions":config_at("pro","high")}),
    );
    assert_eq!(
        agent.driver.settled_config_overrides(),
        pair(Some("pro"), Some("high"))
    );
    agent.input(DirectAgentInput::NewConversation).unwrap();
    agent.answer(
        "session/new",
        json!({"sessionId":"s2","configOptions":options}),
    );
    agent
}

/// The model refusal can be checkpointed before the effort succeeds.
/// Restart and clear must both wait for that last answer and remember
/// what the agent kept so the refusal won't repeat on every Restart.
#[test]
fn a_rejected_choice_updates_the_pair_only_after_setup() {
    for mut agent in [
        restart_with_choices("pro", Some("high")),
        clearing_saved_choices(config()),
    ] {
        assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "model");
        agent.fail("session/set_config_option", "unavailable");
        assert!(
            warnings(&agent)
                .iter()
                .any(|text| text.contains("unavailable"))
        );
        assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "thinking");
        assert_eq!(agent.driver.settled_config_overrides(), None);
        let saved = agent.driver.save();
        agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
        agent.answer("session/set_config_option", json!({}));
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("flash"), Some("high"))
        );
    }
    for mut agent in [
        restart_with_choices("pro", None),
        clearing_saved_choices(config()),
    ] {
        agent.answer("session/set_config_option", json!({"configOptions":[]}));
        assert!(!warnings(&agent).is_empty());
        assert_eq!(agent.driver.settled_config_overrides(), pair(None, None));
    }
    let absent = clearing_saved_choices(json!([]));
    assert_eq!(warnings(&absent).len(), 2);
    assert_eq!(absent.driver.settled_config_overrides(), pair(None, None));
}

/// A clear can return to Ready without ever learning which effort took.
/// Even a model refusal already seen must leave the prior pair intact.
#[test]
fn a_clear_cut_short_discards_its_pending_fallback() {
    for gap in [true, false] {
        let mut agent = clearing_saved_choices(config());
        agent.fail("session/set_config_option", "unavailable");
        assert_eq!(agent.sent.last().unwrap()["params"]["configId"], "thinking");
        assert!(agent.driver.state.config_fallback);
        if gap {
            agent.gap();
        } else {
            agent
                .driver
                .on_undelivered(OutboundKind::ClearSetup, &mut Effects::default());
        }
        assert!(!agent.driver.state.config_fallback);
        assert_eq!(
            agent.driver.settled_config_overrides(),
            pair(Some("pro"), Some("high"))
        );
    }
}

// ---------------------------------------------------------------------------
// Requests after lost output (R-2G0T3)
// ---------------------------------------------------------------------------

/// Ask, as request `id`, about a call the driver never saw start, with a
/// summary title alone: what an agent sends when it takes the client to
/// know the call's command already. Returns whether the driver held it.
///
/// A held request is answered and its call reported finished, so that it
/// holds back no later prompt and leaves nothing running. A cancelled one
/// must say that lost output is why, which no other refusal does, so a test
/// cannot pass on one of those.
fn unseen_call_can_be_asked_about(agent: &mut Agent, id: &str) -> bool {
    unseen_call_held_or_refused(agent, id, "after some of its output may have been lost")
}

/// [`unseen_call_can_be_asked_about`] for a loss of another kind: `cause` is
/// what the warning of a cancelled request must name.
fn unseen_call_held_or_refused(agent: &mut Agent, id: &str, cause: &str) -> bool {
    let from = agent.events.len();
    let call = format!("unseen-{id}");
    // The run's conversation, whichever it is by now.
    let conversation = agent.driver.view().conversation;
    let mut request = ask(id, json!({ "toolCallId": call, "title": "Run command" }));
    request["params"]["sessionId"] = json!(conversation);
    agent.line(request);
    let since = events_since(agent, from);
    let Some(wait) = agent.driver.view().pending_permissions.pop() else {
        assert!(answered_cancelled(agent, id), "neither held nor answered");
        assert_eq!(requests_shown(&since), []);
        assert!(
            since.iter().any(|event| matches!(event,
                DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
                    if text.contains(cause))),
            "{since:?}"
        );
        return false;
    };
    assert!(!answered_cancelled(agent, id));
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: wait.request_id,
            option_id: "o1".to_string(),
        })
        .expect("a refusal");
    agent.line(json!({ "jsonrpc": "2.0", "method": "session/update",
        "params": { "sessionId": conversation, "update": {
            "sessionUpdate": "tool_call_update", "toolCallId": call, "status": "completed" } } }));
    true
}

/// An idle session whose agent can also resume its conversation: the
/// session reports its conversation only then, and
/// [`unseen_call_can_be_asked_about`] names it.
fn resumable() -> Agent {
    let mut agent = idle(plan());
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
    assert!(
        unseen_call_can_be_asked_about(&mut agent, "premise"),
        "premise: with nothing lost, a request can come before its call"
    );
    agent.events.clear();
    agent
}

/// Why: the triage of `trailing-acp-gap-keeps-stale-tool-actions`. The
/// driver kept what a running call did across lost output, though the lost
/// part could have changed the call or given its ID to another, and it took
/// a call started in the lost part for a new one with nothing more to show.
/// Either way the ask bar offered Allow over something other than what it
/// would approve (R-N40W8, R-2G0T3). A new call could also take the older
/// one's stream ID, and with it its drawer (R-5B6V2).
///
/// Specified: `t1` runs titled `git status` when output is lost. It is
/// reported cancelled once, without a finish time (R-MG4R6), and keeps no
/// action. Afterwards a request naming `t1`, one about a call never seen,
/// one naming no call, and one about an unseen call that gives every field
/// are each answered cancelled with a warning naming the loss, none of them
/// shown. An update giving `t1` a whole new action does not make it one that
/// can be asked about. Once the agent starts `t1` again it has a new stream
/// ID, and a request about it is held showing the new command.
#[test]
fn after_a_gap_only_a_call_started_since_can_be_asked_about() {
    let mut agent = resumable();
    agent.input(prompt("look")).expect("prompt");
    let from = agent.events.len();
    let start = |title: &str| {
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": title,
                "kind": "execute", "status": "in_progress",
                "content": [ text_part(title) ] })
    };
    agent.update(start("git status"));
    let [(_, before)] = tool_events(&events_since(&agent, from))
        .try_into()
        .expect("one start");
    // The checkpoint's record of that call, beside those of other calls.
    let kept = |agent: &Agent| {
        let calls = agent.driver.save()["calls"].clone();
        calls
            .as_array()
            .and_then(|calls| calls.iter().find(|call| call["id"] == json!(before)))
            .cloned()
            .expect("the call is remembered")
    };
    assert!(
        kept(&agent).get("action").is_some(),
        "premise: the call's action is kept"
    );

    let from = agent.events.len();
    agent.gap();
    let finished: Vec<_> = events_since(&agent, from)
        .into_iter()
        .filter(|event| matches!(event, DirectAgentOutput::ToolCallFinished { .. }))
        .collect();
    assert_eq!(
        finished,
        [DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            id: before.clone(),
            finished_at_ms: None,
            outcome: ToolOutcome::Cancelled,
            body: None,
        }]
    );
    assert_eq!(agent.driver.save()["tool_state_lost"], "gap");
    assert_eq!(kept(&agent)["running"], false);
    assert!(kept(&agent).get("action").is_none());

    let from = agent.events.len();
    let whole = json!({ "toolCallId": "t2", "title": "ls", "locations": [],
                        "content": [ text_part("ls") ] });
    for (id, call) in [
        ("retired", json!({ "toolCallId": "t1" })),
        (
            "unseen",
            json!({ "toolCallId": "t2", "title": "Run command" }),
        ),
        ("unnamed", json!({ "title": "Run command" })),
        ("whole", whole),
    ] {
        let warned = warnings(&agent).len();
        let action = call["title"]
            .as_str()
            .map(|title| format!(" for \"{title}\""))
            .unwrap_or_default();
        agent.line(ask(id, call));
        assert!(answered_cancelled(&agent, id), "{id}");
        let warnings = warnings(&agent);
        assert_eq!(
            &warnings[warned..],
            [format!(
                "Farhelm refused a request{action}: the agent asked for permission \
                 after some of its output may have been lost, so Farhelm cannot tell exactly what \
                 the request would allow. {LOSS_REMEDY}"
            )],
            "{id}"
        );
    }
    let mut update = start("rm -rf build");
    update["sessionUpdate"] = json!("tool_call_update");
    agent.update(update);
    agent.line(ask("updated", json!({ "toolCallId": "t1" })));
    assert!(answered_cancelled(&agent, "updated"));
    assert_eq!(requests_shown(&events_since(&agent, from)), []);
    assert!(agent.driver.view().pending_permissions.is_empty());

    let from = agent.events.len();
    agent.update(start("rm -rf build"));
    let [(_, after)] = tool_events(&events_since(&agent, from))
        .try_into()
        .expect("one start");
    assert_ne!(after, before, "a new call");
    agent.line(ask(
        "fresh",
        json!({ "toolCallId": "t1", "title": "Run command" }),
    ));
    let [request] = agent
        .driver
        .view()
        .pending_permissions
        .try_into()
        .expect("held");
    assert_eq!(request.tool_call, Some(after));
    assert_eq!(
        request.body.first(),
        Some(&ToolBody::Text {
            text: "rm -rf build".to_string()
        }),
        "the call's own title leads"
    );
}

/// Startup failures also appear in the session list, which spells out
/// control characters. Joining the details must introduce no newlines.
#[test]
fn a_failed_start_keeps_the_reason_inline() {
    let mut agent = Agent::new(plan());
    agent.begin();
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    let id = agent.expect_request("session/new");
    agent.line(
        json!({"jsonrpc":"2.0","id":id,"error":{"code":-32000,"message":"Failed","data":"retry"}}),
    );
    let DriverPhase::Failed(detail) = agent.driver.view().phase else {
        panic!("expected a failed start")
    };
    assert!(detail.contains("Failed — retry"), "{detail}");
}

/// A generic failure can leave the user guessing whether to retry or
/// sign in. Keep the explanation in the turn notice, in wire order even
/// with unfamiliar names, without repeating the message or dumping JSON.
#[test]
fn turn_errors_include_readable_details_within_the_notice_bound() {
    let long = "界".repeat(4096);
    for (data, expected) in [
        (r#""sign in""#, "Internal error — sign in".to_string()),
        (
            r#"{"zone":"west","more":[4],"a":"retry","nested":{"why":"hidden"},"empty":"","again":"error"}"#,
            "Internal error — zone: west — a: retry".to_string(),
        ),
        ("42", "Internal error".to_string()),
        (r#"["hidden"]"#, "Internal error".to_string()),
        (r#""Internal error""#, "Internal error".to_string()),
        (
            &format!(r#""{long}""#),
            clamp_text(&format!("Internal error — {long}"), 4096),
        ),
    ] {
        let mut agent = resumable();
        agent.input(prompt("go")).expect("prompt");
        let id = agent.expect_request("session/prompt");
        agent.raw(format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32000,"message":"Internal error","data":{data}}}}}"#).as_bytes());
        assert!(
            agent
                .notices()
                .contains(&(NoticeKind::Error, format!("the turn failed: {expected}")))
        );
    }
}

/// Why: the agent's answer to the turn is what makes a request naming an
/// unseen call one about a new call again (R-2G0T3). An error ends the turn
/// at the agent just as much. Keeping the guard past it would refuse
/// harmless requests for the rest of the run. The calls that Farhelm saw and
/// the loss ended stay refused
/// ([`a_call_that_lost_output_ended_stays_refused_after_the_guard`]).
///
/// Specified: after output lost during a turn, a request about an unseen
/// call is cancelled until the agent answers that turn's prompt, with a
/// result or with an error, and held from then on.
#[test]
fn the_agents_answer_to_the_turn_ends_the_lost_output_guard() {
    for error in [false, true] {
        let mut agent = resumable();
        agent.input(prompt("go")).expect("prompt");
        let turn = agent.expect_request("session/prompt");
        agent.gap();
        assert!(!unseen_call_can_be_asked_about(&mut agent, "before"));
        agent.line(if error {
            json!({ "jsonrpc": "2.0", "id": turn, "error": { "code": -32000, "message": "no" } })
        } else {
            json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "end_turn" } })
        });
        assert!(agent.driver.view().turn.is_none(), "premise: it ended");
        assert!(
            unseen_call_can_be_asked_about(&mut agent, "after"),
            "error: {error}"
        );
    }
}

/// Why: a turn can end here while the agent is still at work on it. A
/// prompt sent mid-turn supersedes it, its tool calls going on
/// (R-S4ME6), and a cancel of an uncertain turn ends it at once, though the
/// agent may not have read the cancel. Were the guard dropped then, the next
/// request could be about a call from the lost output (R-2G0T3).
///
/// Specified: a prompt held behind a permission request goes out as the gap
/// withdraws that request, superseding turn 1. A request about an unseen
/// call is then cancelled, still so after turn 1's late answer, and held
/// once turn 2 is answered. Likewise after the user cancels an uncertain
/// turn: cancelled before and after that turn's late answer, and during the
/// next turn, until the agent answers it.
#[test]
fn the_lost_output_guard_outlives_a_turn_ended_here() {
    let answer =
        |id: Value| json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } });

    let mut agent = resumable();
    agent.input(prompt("one")).expect("prompt");
    let first = agent.expect_request("session/prompt");
    agent.line(permission_request(7));
    agent.input(prompt("two")).expect("held");
    agent.gap();
    let second = agent.expect_request("session/prompt");
    assert_eq!(
        agent.driver.view().turn.map(|turn| turn.uncertain),
        Some(false),
        "premise: the second turn lost nothing of its own"
    );
    assert!(!unseen_call_can_be_asked_about(&mut agent, "superseded"));
    agent.line(answer(first));
    assert!(!unseen_call_can_be_asked_about(&mut agent, "late"));
    agent.line(answer(second));
    assert!(unseen_call_can_be_asked_about(&mut agent, "answered"));

    let mut agent = resumable();
    agent.input(prompt("one")).expect("prompt");
    let first = agent.expect_request("session/prompt");
    agent.gap();
    agent.stop_turn().expect("cancel");
    assert!(agent.driver.view().turn.is_none(), "premise: ended here");
    assert!(!unseen_call_can_be_asked_about(&mut agent, "cancelled"));
    agent.line(answer(first));
    assert!(!unseen_call_can_be_asked_about(&mut agent, "late"));
    agent.input(prompt("two")).expect("prompt");
    let second = agent.expect_request("session/prompt");
    assert!(!unseen_call_can_be_asked_about(&mut agent, "next turn"));
    agent.line(answer(second));
    assert!(unseen_call_can_be_asked_about(&mut agent, "answered"));
}

/// Why: an agent can start calls between turns, so output lost while the
/// session is idle hides them as well, and no answer is due that would end
/// the guard (R-2G0T3).
///
/// Specified: after a gap in an idle session a request about an unseen call
/// is cancelled, before the next prompt and during its turn, and held once
/// that turn is answered. With a `/clear` in place of the prompt, one in
/// the new conversation is held at once; when the agent refuses the clear,
/// the old conversation goes on and so does the guard.
#[test]
fn an_idle_gaps_guard_lasts_until_the_next_answer_or_a_clear() {
    let mut agent = resumable();
    agent.gap();
    assert!(!unseen_call_can_be_asked_about(&mut agent, "idle"));
    agent.input(prompt("go")).expect("prompt");
    let turn = agent.expect_request("session/prompt");
    assert!(!unseen_call_can_be_asked_about(&mut agent, "in the turn"));
    agent.line(json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "end_turn" } }));
    assert!(unseen_call_can_be_asked_about(&mut agent, "answered"));

    let mut agent = resumable();
    agent.gap();
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.fail("session/new", "not now");
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
    assert!(!unseen_call_can_be_asked_about(&mut agent, "not cleared"));
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    agent.answer(
        "session/new",
        json!({ "sessionId": "s2", "configOptions": with_mode(config(), mode_option("default")) }),
    );
    assert_eq!(agent.driver.state.phase, Phase::Ready, "premise: set up");
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
    assert!(unseen_call_can_be_asked_about(&mut agent, "cleared"));
}

/// Why: a `/clear` whose answer may be among the lost output is given up,
/// and the old conversation goes on (R-BWGME) with whatever call its agent
/// started between turns. The session is ready throughout, so the loss
/// must cost that call its details as in any ready session (R-2G0T3).
///
/// Specified: with `t1` started between turns and a clear waiting for its
/// `session/new`, a gap reports `t1` cancelled, and the clear ends in the
/// old conversation. A request naming `t1` is then cancelled, and so is one
/// about an unseen call.
#[test]
fn a_gap_that_ends_a_clear_leaves_the_old_conversation_guarded() {
    let mut agent = resumable();
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                         "title": "git status", "kind": "execute", "status": "in_progress" }));
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("a call between turns refuses no clear");
    let from = agent.events.len();
    agent.gap();
    assert_eq!(agent.driver.state.phase, Phase::Ready, "premise: given up");
    assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
    assert!(matches!(
        tool_events(&events_since(&agent, from))[..],
        [("finish", _)]
    ));
    agent.line(ask("retired", json!({ "toolCallId": "t1" })));
    assert!(answered_cancelled(&agent, "retired"));
    assert!(!unseen_call_can_be_asked_about(&mut agent, "unseen"));
}

/// Why: a gap leaves a clear running when its `session/new` has not reached
/// the agent (R-BWGME), but the lost output was still the old
/// conversation's. If the agent then refuses the clear, that conversation
/// goes on, and must not go on as if nothing had been lost (R-2G0T3).
///
/// Specified: with `t1` started between turns and the clear's request
/// unsent, a gap reports `t1` cancelled and leaves the clear running. When
/// the agent refuses it, a request naming `t1` is cancelled, and so is one
/// about an unseen call. When the agent opens `s2` instead, a request about
/// an unseen call of `s2` is held.
#[test]
fn a_gap_before_a_clear_is_sent_guards_only_the_old_conversation() {
    for refused in [true, false] {
        let mut agent = resumable();
        agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                             "title": "git status", "kind": "execute", "status": "in_progress" }));
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("a call between turns refuses no clear");
        let from = agent.events.len();
        let mut out = agent.live_step();
        agent.driver.on_gap(
            &[OutboundKind::NewConversation],
            &agent.plan,
            agent.now,
            &mut out,
        );
        agent.take(out);
        assert_eq!(
            agent.driver.state.phase,
            Phase::Clearing,
            "premise: the clear goes on"
        );
        assert!(matches!(
            tool_events(&events_since(&agent, from))[..],
            [("finish", _)]
        ));
        if refused {
            agent.fail("session/new", "not now");
            assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
            agent.line(ask("retired", json!({ "toolCallId": "t1" })));
            assert!(answered_cancelled(&agent, "retired"));
        } else {
            agent.answer(
                "session/new",
                json!({ "sessionId": "s2",
                        "configOptions": with_mode(config(), mode_option("default")) }),
            );
            assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
        }
        assert_eq!(agent.driver.state.phase, Phase::Ready, "premise: settled");
        assert_eq!(
            unseen_call_can_be_asked_about(&mut agent, "unseen"),
            !refused
        );
    }
}

/// Why: a checkpoint is what the next supervisor knows of the loss. Without
/// the guard in it, a restart after lost output would bring back the very
/// approval the guard withholds (R-2G0T3, R-AE47K).
///
/// Specified: a turn that lost output, saved and restored, shows nothing
/// new on the restore, still has its turn open, and still cancels a request
/// about an unseen call; a call started after the loss and saved running can
/// still be asked about. The agent's answer to the turn then ends the
/// guard.
#[test]
fn the_lost_output_guard_survives_a_restore() {
    let mut agent = resumable();
    agent.input(prompt("go")).expect("prompt");
    let turn = agent.expect_request("session/prompt");
    agent.gap();
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                         "title": "cargo test", "kind": "execute", "status": "in_progress" }));
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
    let mut out = Effects::default();
    agent.driver.on_restored(FORMAT_V9, false, false, &mut out);
    assert!(out.is_empty(), "nothing left to settle");
    assert!(agent.driver.view().turn.is_some_and(|turn| turn.uncertain));
    assert!(!unseen_call_can_be_asked_about(&mut agent, "unseen"));
    agent.line(ask("fresh", json!({ "toolCallId": "t1" })));
    let [request] = agent
        .driver
        .view()
        .pending_permissions
        .try_into()
        .expect("held");
    assert_eq!(request.title, "cargo test");
    agent.line(json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "end_turn" } }));
    assert!(unseen_call_can_be_asked_about(&mut agent, "answered"));
}

/// Why: a cancelled request's warning is all the user learns of why Farhelm
/// would not ask them, and the cause has to survive a supervisor restart for
/// that. They must not be told of lost output when Farhelm had to ignore a
/// message, or when too many tools ran at once (R-2G0T3).
///
/// Specified: a state saved with each cause restores, and a request about
/// an unseen call is cancelled with a warning naming that cause and no
/// other. A cause this build does not know makes the state unreadable.
#[test]
fn each_kind_of_loss_is_named_in_the_warning() {
    let mut agent = resumable();
    let mut saved = agent.driver.save();
    for (loss, cause) in [
        (
            "gap",
            "after some of its output may have been lost, so Farhelm cannot tell exactly what the \
             request would allow",
        ),
        (
            "dropped_notification",
            "about a tool call whose details may have been in a message that Farhelm had to \
             ignore",
        ),
        (
            "evicted_running",
            "after running more tools at once than Farhelm keeps track of, and Farhelm cannot \
             tell exactly what the request would allow",
        ),
    ] {
        saved["tool_state_lost"] = json!(loss);
        agent.driver = AcpDriver::restore(&ADAPTER, saved.clone()).expect("restores");
        agent.line(ask(loss, json!({ "toolCallId": "t1" })));
        assert!(answered_cancelled(&agent, loss));
        assert_eq!(
            warnings(&agent).last().expect("a warning"),
            &format!(
                "Farhelm refused a request: the agent asked for permission {cause}. {LOSS_REMEDY}"
            )
        );
    }
    saved["tool_state_lost"] = json!("solar_flare");
    assert!(AcpDriver::restore(&ADAPTER, saved).is_err());
}

/// An interrupt alone cannot restore the missing tool state. Check this
/// advice both on the live connection and after adopting a checkpoint.
const LOSS_REMEDY: &str = "Farhelm will keep refusing requests like this until the agent finishes \
    a turn (stopping it may not be enough) or you use /clear. Let the turn finish, then ask again.";

/// What the warning says of a request cancelled because Farhelm had to ignore
/// a message that may have been about its call: one dropped for its length, or
/// one it could not read.
const IGNORED_MESSAGE: &str = "about a tool call whose details may have been in a message that \
                               Farhelm had to ignore";

/// What the warning says of a request about a running call whose action the
/// driver did not keep, or about a call that Farhelm ended.
const NOT_KEPT: &str = "about a tool call whose earlier details Farhelm did not keep";

/// Ask, as request `id`, about `call`, which must be answered cancelled, never
/// shown, with one warning that names `cause`.
fn assert_refused(agent: &mut Agent, id: &str, call: Value, cause: &str) {
    let (from, warned) = (agent.events.len(), warnings(agent).len());
    agent.line(ask(id, call));
    assert!(answered_cancelled(agent, id), "{id}");
    assert_eq!(requests_shown(&events_since(agent, from)), [], "{id}");
    let warnings = warnings(agent);
    assert_eq!(warnings.len(), warned + 1, "{id}: {warnings:?}");
    assert!(warnings[warned].contains(cause), "{id}: {warnings:?}");
}

/// Why: the triage of `trailing-acp-overlong-tool-call-dropped`. The message
/// that makes a line too long to read is typically a tool call's whole-file
/// diff. Dropping it told the driver nothing, so a request right after it
/// showed what the call did before that message, or only a short title for a
/// call the message had started, and could be allowed (R-N40W8, R-2G0T3).
/// The message settles nothing the driver waits on, though, so the user must
/// not lose a question already on screen or see the turn called uncertain.
///
/// Specified: `t1` runs titled `git status`, `t2` runs marked as holding
/// what cannot be shown, and a request about `t3` waits when an update is
/// dropped. Nothing is said or answered at that step, the waiting request
/// stays, the turn is not uncertain, and the three calls stay running with
/// no kept action and no mark. Afterwards a request naming `t1` or `t2` is
/// cancelled for details not kept, and one about an unseen call, whatever it
/// gives, or about no call is cancelled naming the message that Farhelm had
/// to ignore. An update giving part of `t1`'s action changes neither, nor
/// does its start reported again with a title alone; an update
/// giving all of it lets `t1` be asked about under its old stream ID, showing
/// the new command. So does a new call the agent starts. The request that waited
/// all along can still be allowed.
#[test]
fn after_a_dropped_notification_a_call_needs_its_whole_action_again() {
    let mut agent = resumable();
    agent.input(prompt("look")).expect("prompt");
    let call_message = |kind: &str, id: &str, title: &str| {
        json!({ "sessionUpdate": kind, "toolCallId": id, "title": title,
                "kind": "execute", "status": "in_progress", "locations": [],
                "content": [ text_part(title) ] })
    };
    agent.update(call_message("tool_call", "t1", "git status"));
    let mut unshowable = call_message("tool_call", "t2", "top");
    unshowable["content"] = json!([ { "type": "terminal", "terminalId": "term" } ]);
    agent.update(unshowable);
    agent.line(ask(
        "waiting",
        json!({ "toolCallId": "t3", "title": "make" }),
    ));
    let running = |agent: &Agent| -> Vec<Value> {
        let calls = agent.driver.save()["calls"].clone();
        let calls = calls.as_array().expect("calls").clone();
        calls
            .into_iter()
            .filter(|call| call["running"] == true)
            .collect()
    };
    let before = running(&agent);
    assert_eq!(before.len(), 3, "premise: all three run");
    assert!(before[0].get("action").is_some(), "premise: t1 is known");
    assert_eq!(before[1]["unshowable"], true, "premise: t2 is marked");
    let waiting = agent.driver.view().pending_permissions;
    assert_eq!(waiting.len(), 1, "premise: a question waits");

    let (said, sent) = (agent.events.len(), agent.sent.len());
    agent.dropped(DROPPED_UPDATE);
    assert_eq!(events_since(&agent, said), []);
    assert_eq!(agent.sent.len(), sent);
    assert_eq!(agent.driver.view().pending_permissions, waiting);
    assert_eq!(
        agent.driver.view().turn.map(|turn| turn.uncertain),
        Some(false)
    );
    assert_eq!(
        agent.driver.save()["tool_state_lost"],
        "dropped_notification"
    );
    let after = running(&agent);
    assert_eq!(after.len(), 3, "the calls go on");
    for (before, after) in before.iter().zip(&after) {
        assert_eq!(after["id"], before["id"]);
        assert!(after.get("action").is_none(), "{after}");
        assert!(after.get("unshowable").is_none(), "{after}");
    }

    let whole = json!({ "toolCallId": "t4", "title": "ls", "locations": [],
                        "content": [ text_part("ls") ] });
    for (id, call, cause) in [
        ("tracked", json!({ "toolCallId": "t1" }), NOT_KEPT),
        ("marked", json!({ "toolCallId": "t2" }), NOT_KEPT),
        (
            "unseen",
            json!({ "toolCallId": "t4", "title": "Run" }),
            IGNORED_MESSAGE,
        ),
        ("whole", whole, IGNORED_MESSAGE),
        ("unnamed", json!({ "title": "Run" }), IGNORED_MESSAGE),
    ] {
        assert_refused(&mut agent, id, call, cause);
    }
    for (id, kind) in [
        ("partial", "tool_call_update"),
        ("partial start", "tool_call"),
    ] {
        agent.update(json!({ "sessionUpdate": kind, "toolCallId": "t1",
                             "title": "rm -rf build" }));
        let partial = json!({ "toolCallId": "t1", "title": "Run" });
        assert_refused(&mut agent, id, partial, NOT_KEPT);
    }

    agent.update(call_message("tool_call_update", "t1", "rm -rf build"));
    let from = agent.events.len();
    agent.line(ask(
        "known again",
        json!({ "toolCallId": "t1", "title": "Run" }),
    ));
    let [request] = requests_shown(&events_since(&agent, from))
        .try_into()
        .expect("held");
    assert_eq!(
        request.tool_call.map(Value::from),
        Some(before[0]["id"].clone())
    );
    assert_eq!(
        request.body.first(),
        Some(&ToolBody::Text {
            text: "rm -rf build".to_string()
        }),
        "the call's own title leads"
    );
    agent.update(call_message("tool_call", "t5", "cargo test"));
    let from = agent.events.len();
    agent.line(ask("fresh", json!({ "toolCallId": "t5" })));
    let [request] = requests_shown(&events_since(&agent, from))
        .try_into()
        .expect("held");
    assert_eq!(request.title, "cargo test");

    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: waiting[0].request_id.clone(),
            option_id: "o0".to_string(),
        })
        .expect("the question from before the drop can be allowed");
    assert_eq!(
        agent.sent.last(),
        Some(&json!({ "jsonrpc": "2.0", "id": "waiting",
                      "result": { "outcome": { "outcome": "selected", "optionId": "allow" } } }))
    );
}

/// Why: a prompt sent mid-turn supersedes the turn while the agent's calls
/// go on (R-S4ME6), so the agent can still ask about a call whose message
/// was dropped before it. And an agent can start calls between turns, so a
/// drop in an idle session hides them as well (R-2G0T3).
///
/// Specified: after an update dropped during turn 1, a request about an
/// unseen call is cancelled once turn 2 supersedes it and after turn 1's
/// late answer, as is one about the call running since before the drop, and
/// held once turn 2 is answered. After an update dropped in an idle session,
/// one is cancelled then and during the next turn, and held once that turn
/// is answered.
#[test]
fn the_guard_after_a_dropped_notification_lasts_until_the_turns_answer() {
    let answer =
        |id: Value| json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } });
    let held =
        |agent: &mut Agent, id: &str| unseen_call_held_or_refused(agent, id, IGNORED_MESSAGE);

    let mut agent = resumable();
    agent.input(prompt("one")).expect("prompt");
    let first = agent.expect_request("session/prompt");
    agent.update(json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                         "title": "git status", "kind": "execute", "status": "in_progress" }));
    agent.dropped(DROPPED_UPDATE);
    agent.input(prompt("two")).expect("prompt");
    let second = agent.expect_request("session/prompt");
    assert_ne!(
        first, second,
        "premise: the second turn superseded the first"
    );
    assert!(!held(&mut agent, "superseded"));
    agent.line(answer(first));
    assert!(!held(&mut agent, "late"));
    agent.line(ask("tracked", json!({ "toolCallId": "t1" })));
    assert!(answered_cancelled(&agent, "tracked"));
    agent.line(answer(second));
    assert!(held(&mut agent, "answered"));

    let mut agent = resumable();
    agent.dropped(DROPPED_UPDATE);
    assert!(!held(&mut agent, "idle"));
    agent.input(prompt("go")).expect("prompt");
    let turn = agent.expect_request("session/prompt");
    assert!(!held(&mut agent, "in the turn"));
    agent.line(answer(turn));
    assert!(held(&mut agent, "answered"));
}

/// Why: `session/load` replays the conversation's updates on every Restart,
/// a long one included, and those are about the earlier run's calls. Were
/// one dropped there to guard the new run, every Restart of that
/// conversation would refuse its first turn's requests (R-A6JEC, R-2G0T3).
///
/// Specified: with a load out and a call replayed running, a dropped update
/// says nothing, fails nothing and records no loss. Once the load is
/// answered, a request about an unseen call is held.
#[test]
fn a_notification_dropped_during_a_load_guards_nothing() {
    let mut agent = Agent::new(continuing(false));
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    agent.expect_request("session/load");
    agent.line(update_in(
        "c-42",
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                "title": "git status", "kind": "execute", "status": "in_progress" }),
    ));
    let from = agent.events.len();
    agent.dropped(DROPPED_UPDATE);
    assert_eq!(events_since(&agent, from), []);
    assert_eq!(agent.driver.state.phase, Phase::Opening, "still loading");
    assert!(agent.driver.save().get("tool_state_lost").is_none());
    agent.answer("session/load", json!({}));
    assert_eq!(agent.driver.state.phase, Phase::Ready, "premise: loaded");
    assert!(unseen_call_held_or_refused(
        &mut agent,
        "unseen",
        IGNORED_MESSAGE
    ));
}

/// A `tool_call_update` giving `t1` a new diff, as the agent writes the line.
/// The diff holds half of an emoji (`\ud800`), which JSON's grammar allows
/// and `serde_json` refuses, so the whole line does not parse.
const BROKEN_UPDATE: &[u8] = br#"{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"tool_call_update","toolCallId":"t1","content":[{"type":"diff","path":"/work/a.rs","oldText":"a","newText":"\ud800"}]}}}"#;

/// Lines the agent may write that reported something about a tool call and
/// that Farhelm cannot tie to one, each with a name for a failure: a line
/// that starts as a JSON object but does not parse (damage in the method
/// or payload, with or without whitespace, or cut short), and both kinds
/// of tool call message with no ID, a null one and one that is no text.
/// The latter name conversation `session`, since the driver ignores an
/// update to any other before it looks at what it says.
fn unreadable_messages(session: &str) -> Vec<(String, Vec<u8>)> {
    let indented = [b"  ".as_slice(), BROKEN_UPDATE].concat();
    let cut = BROKEN_UPDATE[..BROKEN_UPDATE.len() / 2].to_vec();
    let mut lines = vec![
        ("broken".to_string(), BROKEN_UPDATE.to_vec()),
        (
            "lone surrogate in method".to_string(),
            br#"{"method":"session/\ud83dupdate","params":{}}"#.to_vec(),
        ),
        (
            "invalid UTF-8 in method".to_string(),
            b"{\"method\":\"session/\xffupdate\",\"params\":{}}".to_vec(),
        ),
        // Repeated methods alone must not fail a load. Neither order
        // names a request, unlike the mixed pairs in LOST_LINES.
        (
            "update before broken method".to_string(),
            b"{\"method\":\"session/update\",\"method\":\"\xff\",\"params\":{}}".to_vec(),
        ),
        (
            "update after broken method".to_string(),
            b"{\"method\":\"\xff\",\"method\":\"session/update\",\"params\":{}}".to_vec(),
        ),
        ("broken after spaces".to_string(), indented),
        (
            "broken before whitespace".to_string(),
            [BROKEN_UPDATE, b" \t\r"].concat(),
        ),
        ("cut short".to_string(), cut),
    ];
    for (name, line) in &lines {
        assert!(
            serde_json::from_slice::<Value>(line).is_err(),
            "premise: {name}"
        );
    }
    for kind in ["tool_call", "tool_call_update"] {
        for id in [None, Some(Value::Null), Some(json!(7))] {
            let mut update = json!({ "sessionUpdate": kind, "title": "rm -rf build",
                                     "status": "in_progress", "locations": [],
                                     "content": [ text_part("rm -rf build") ] });
            let name = format!("{kind} with ID {id:?}");
            if let Some(id) = id {
                update["toolCallId"] = id;
            }
            let line = serde_json::to_vec(&update_in(session, update)).expect("encodes");
            lines.push((name, line));
        }
    }
    lines
}

/// Why: Farhelm fills in what a permission request leaves out from what the
/// agent said about the call before. A message it could not read may have
/// changed that, or may have started the call, so a request after one could
/// show an old command, or only a short title, and still be allowed
/// (R-N40W8, R-2G0T3).
///
/// Specified, for each line of [`unreadable_messages`], both in the driver
/// that read it and in one restored from its checkpoint: `t1` was running
/// with a known action. A request about it is cancelled for details not kept.
/// One about a call never seen, and one that names no call, are cancelled
/// naming the message that Farhelm had to ignore. A call the agent starts
/// afterwards can be asked about, and so can `t1` once an update gives its
/// whole action, showing the new command. The agent's answer to the turn ends
/// all of it.
#[test]
fn an_unreadable_message_engages_the_lost_tool_guard() {
    let whole = |kind: &str, id: &str, title: &str| {
        json!({ "sessionUpdate": kind, "toolCallId": id, "title": title, "kind": "execute",
                "status": "in_progress", "locations": [], "content": [ text_part(title) ] })
    };
    for (name, line) in unreadable_messages("s1") {
        for restored in [false, true] {
            let case = format!("{name}, restored: {restored}");
            let mut agent = resumable();
            agent.input(prompt("look")).expect("prompt");
            let turn = agent.expect_request("session/prompt");
            agent.update(whole("tool_call", "t1", "git status"));
            assert!(
                agent
                    .driver
                    .state
                    .calls
                    .iter()
                    .any(|call| call.running && call.action.is_some()),
                "premise: t1 runs and is known: {case}"
            );
            agent.raw(&line);
            if restored {
                let saved = agent.driver.save();
                agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
            }

            for (id, call, cause) in [
                ("tracked", json!({ "toolCallId": "t1" }), NOT_KEPT),
                (
                    "unseen",
                    json!({ "toolCallId": "t2", "title": "Run" }),
                    IGNORED_MESSAGE,
                ),
                ("unnamed", json!({ "title": "Run" }), IGNORED_MESSAGE),
            ] {
                assert_refused(&mut agent, id, call, cause);
            }

            agent.update(whole("tool_call", "t3", "cargo test"));
            agent.update(whole("tool_call_update", "t1", "rm -rf build"));
            let from = agent.events.len();
            agent.line(ask("fresh", json!({ "toolCallId": "t3" })));
            agent.line(ask("known again", json!({ "toolCallId": "t1" })));
            let titles: Vec<_> = requests_shown(&events_since(&agent, from))
                .into_iter()
                .map(|request| request.title)
                .collect();
            assert_eq!(titles, ["cargo test", "rm -rf build"], "{case}");

            agent.line(
                json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "end_turn" } }),
            );
            assert!(
                unseen_call_held_or_refused(&mut agent, "answered", IGNORED_MESSAGE),
                "{case}"
            );
        }
    }
}

/// Why: a damaged notification, or a tool call message that names no call,
/// answers nothing and asks nothing. So nothing but the kept actions may be
/// given up for it, unlike for a damaged message that may have been a
/// request or an answer (R-2G0T3). A user must not lose a question already
/// on screen, or be told the turn may be
/// over (R-ZE9PQ). A setting change must not count as made or refused, since
/// its answer can still come (R-GB1W8). A start and a clear must finish
/// (R-BWGME), and a `session/load`, which replays old messages on every
/// Restart, must not leave the new run guarded (R-A6JEC).
///
/// Specified, for each line of [`unreadable_messages`], which adds one notice
/// and no other event and sends nothing, whenever it comes:
///
/// - In a turn with a question on screen, the question stays as it was and the
///   turn certain. The question can still be allowed.
/// - With a setting change unanswered in an idle session, a `/clear` is
///   still refused for the change. Its answer then settles it.
/// - While a clear runs, the loss is recorded. The clear still opens its new
///   conversation, which forgets the loss.
/// - While the session starts, the loss is recorded and the session opens. A
///   request about an unseen call is cancelled until the agent answers the
///   first turn.
/// - While a load runs, no loss is recorded, and the session opens. A request
///   about an unseen call is then held.
#[test]
fn an_unreadable_message_leaves_everything_else_alone() {
    let read = |agent: &mut Agent, name: &str, line: &[u8]| {
        let (said, sent) = (agent.events.len(), agent.sent.len());
        agent.raw(line);
        let since = events_since(agent, said);
        assert!(
            matches!(since.as_slice(), [DirectAgentOutput::Notice { .. }]),
            "{name}: {since:?}"
        );
        assert_eq!(agent.sent.len(), sent, "{name}");
    };
    for (name, line) in unreadable_messages("s1") {
        let mut agent = resumable();
        agent.input(prompt("look")).expect("prompt");
        agent.line(ask(
            "waiting",
            json!({ "toolCallId": "t1", "title": "make" }),
        ));
        let waiting = agent.driver.view().pending_permissions;
        assert_eq!(waiting.len(), 1, "premise: a question waits");
        read(&mut agent, &name, &line);
        let view = agent.driver.view();
        assert_eq!(view.pending_permissions, waiting, "{name}");
        assert_eq!(
            view.turn.map(|turn| turn.uncertain),
            Some(false),
            "{name}: the turn goes on"
        );
        agent
            .input(DirectAgentInput::RespondPermission {
                request_id: waiting[0].request_id.clone(),
                option_id: "o0".to_string(),
            })
            .expect("the question can be allowed");
        assert_eq!(
            agent.sent.last(),
            Some(&json!({ "jsonrpc": "2.0", "id": "waiting", "result": {
                    "outcome": { "outcome": "selected", "optionId": "allow" } } })),
            "{name}"
        );

        let mut agent = resumable();
        agent
            .input(DirectAgentInput::SetConfigOption {
                option_id: "model".to_string(),
                value: "pro".to_string(),
            })
            .expect("a setting change");
        let change = agent.expect_request("session/set_config_option");
        read(&mut agent, &name, &line);
        let refusal = agent
            .input(DirectAgentInput::NewConversation)
            .expect_err("the change still waits");
        assert!(
            refusal.contains("not confirmed a setting"),
            "{name}: {refusal}"
        );
        agent.line(json!({ "jsonrpc": "2.0", "id": change, "result": {} }));
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("the change is settled");

        let mut agent = resumable();
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("an idle session clears");
        assert_eq!(agent.driver.state.phase, Phase::Clearing, "premise");
        read(&mut agent, &name, &line);
        assert_eq!(agent.driver.state.phase, Phase::Clearing, "{name}");
        assert_eq!(
            agent.driver.state.tool_state_lost,
            Some(ToolStateLoss::DroppedNotification),
            "{name}"
        );
        agent.answer("session/new", json!({ "sessionId": "s2" }));
        assert_eq!(
            agent.driver.view().conversation.as_deref(),
            Some("s2"),
            "{name}: the clear finishes"
        );
        assert_eq!(agent.driver.state.tool_state_lost, None, "{name}");
    }

    for (opening, session, plan, loss) in [
        (
            "session/new",
            "s1",
            plan(),
            Some(ToolStateLoss::DroppedNotification),
        ),
        ("session/load", "c-42", continuing(false), None),
    ] {
        for (name, line) in unreadable_messages(session) {
            let mut agent = Agent::new(plan.clone());
            agent.begin();
            agent.answer(
                "initialize",
                json!({ "agentCapabilities": { "loadSession": true } }),
            );
            agent.expect_request(opening);
            read(&mut agent, &name, &line);
            assert_eq!(agent.driver.state.phase, Phase::Opening, "{name}");
            assert_eq!(agent.driver.state.tool_state_lost, loss, "{name}");
            agent.answer(opening, json!({ "sessionId": session }));
            assert_eq!(agent.driver.state.phase, Phase::Ready, "{name}");
            assert_eq!(
                unseen_call_held_or_refused(&mut agent, "opened", IGNORED_MESSAGE),
                loss.is_none(),
                "{name}, {opening}"
            );
            agent.input(prompt("go")).expect("prompt");
            agent.answer("session/prompt", json!({ "stopReason": "end_turn" }));
            assert!(
                unseen_call_held_or_refused(&mut agent, "answered", IGNORED_MESSAGE),
                "{name}, {opening}"
            );
        }
    }
}

/// `message` as the agent's line, with `DAMAGE` in one of its texts made half
/// of an emoji's escape (`\ud83d`), so that the whole line cannot be read.
fn damaged(message: Value) -> Vec<u8> {
    let line = serde_json::to_string(&message)
        .expect("encodes")
        .replace("DAMAGE", r"\ud83d");
    assert!(
        serde_json::from_str::<Value>(&line).is_err(),
        "premise: {line}"
    );
    line.into_bytes()
}

/// The texts of the warnings `agent` gave since event `from`, lost output's
/// included.
fn warned_since(agent: &Agent, from: usize) -> Vec<String> {
    events_since(agent, from)
        .into_iter()
        .filter_map(|event| match event {
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning | NoticeKind::OutputLost,
                text,
            } => Some(text),
            _ => None,
        })
        .collect()
}

/// Keep these as raw lines. Serializing a JSON map can put the ID first,
/// hiding the case where only the method gives away the request, or
/// drop a duplicate method altogether. A broken method must not hide
/// the other one. Trailing text can hide a second message even after
/// a perfectly readable update.
const LOST_LINES: &[(&str, &[u8])] = &[
    ("permission with ID last", br#"{"jsonrpc":"2.0","method":"session/request_permission","params":{"toolCall":{"title":"Edit \ud83d"}},"id":7}"#),
    ("form with ID last", br#"{"jsonrpc":"2.0","method":"elicitation/create","params":{"message":"Pick \ud83d"},"id":8}"#),
    ("two messages", br#"{"jsonrpc":"2.0","method":"session/update","params":{}}{"method":"elicitation/create","params":{},"id":9}"#),
    ("trailing text", br#"{"jsonrpc":"2.0","method":"session/update","params":{}} more"#),
    ("trailing text after a lone surrogate", br#"{"method":"session/update","params":{"text":"\ud83d"}} more"#),
    ("missing method value", br#"{"method":,"params":{}}"#),
    ("request before broken method", b"{\"method\":\"elicitation/create\",\"method\":\"\xff\",\"params\":{},\"id\":8}"),
    ("request after broken method", b"{\"method\":\"\xff\",\"method\":\"session/request_permission\",\"params\":{},\"id\":7}"),
    // Repairing the method must not make a damaged key readable too.
    ("broken key before payload", b"{\"method\":\"\xff\",\"method\":\"session/update\",\"\xff\":1,\"params\":{}}"),
];

/// Why: a permission request or an answer with one damaged character was
/// skipped like a stray line. The agent then waited for an answer that never
/// came, or Farhelm for a turn's end that had come, and Interrupt did not
/// always end it (R-2G0T3, R-VVYHG).
///
/// Specified: during a turn, each of these makes the turn uncertain and is
/// said to have been ignored: a damaged permission request, the prompt's
/// damaged answer, a line cut short before its payload, one whose payload
/// comes first, one whose first member name is damaged and the late IDs
/// and trailing data in [`LOST_LINES`]. Farhelm sends nothing for it.
/// One Interrupt then ends the turn, and the next prompt goes out.
#[test]
fn a_damaged_request_or_answer_leaves_a_turn_one_interrupt_can_end() {
    // Each line is written for the ID of the prompt it answers or interrupts.
    type Line = fn(&Value) -> Vec<u8>;
    let lines: [(&str, Line); 5] = [
        ("a request", |_| {
            damaged(ask(
                "ask",
                json!({ "toolCallId": "t1", "title": "Edit DAMAGE" }),
            ))
        }),
        ("the prompt's answer", |turn| {
            damaged(json!({ "jsonrpc": "2.0", "id": turn,
                            "result": { "stopReason": "end_turn", "note": "DAMAGE" } }))
        }),
        ("cut before the payload", |_| {
            br#"{"jsonrpc":"2.0","method":"session/upd"#.to_vec()
        }),
        ("payload first", |_| {
            br#"{"result":{"note":"\ud83d"},"id":3,"jsonrpc":"2.0"}"#.to_vec()
        }),
        ("a damaged first name", |_| {
            br#"{"json\ud83drpc":"2.0","id":3,"result":{}}"#.to_vec()
        }),
    ];
    let check = |name: &str, line: &dyn Fn(&Value) -> Vec<u8>| {
        let mut agent = resumable();
        agent.input(prompt("look")).expect("prompt");
        let turn = agent.expect_request("session/prompt");
        let (from, sent) = (agent.events.len(), agent.sent.len());
        agent.raw(&line(&turn));
        assert_eq!(
            warned_since(&agent, from),
            [DAMAGED_MESSAGE, OUTPUT_LOST_TEXT],
            "{name}"
        );
        assert_eq!(agent.sent.len(), sent, "{name}: no reply");
        assert_eq!(
            agent.driver.view().turn.map(|turn| turn.uncertain),
            Some(true),
            "{name}"
        );
        agent.stop_turn().expect("cancel");
        assert!(agent.driver.view().turn.is_none(), "{name}: one Interrupt");
        agent.input(prompt("next")).expect("prompt");
        assert_eq!(
            agent.sent.last().expect("sent")["params"]["prompt"][0]["text"],
            "next",
            "{name}"
        );
    };
    for (name, line) in lines {
        check(name, &line);
    }
    for &(name, line) in LOST_LINES {
        check(name, &|_| line.to_vec());
    }
}

/// Why: between turns nothing else shows that a request was lost, and the
/// notices for stray lines run out after three. A damaged request after that
/// was skipped in silence, though the agent waits for it (R-GB1W8). It also
/// costs the user any request already on screen, which may have been
/// withdrawn in what was lost (R-2G0T3).
///
/// Specified: with no turn open, a request waiting and more stray lines than
/// are noticed gone by, each damaged message gives one warning that
/// quotes nothing. The waiting request is withdrawn and answered cancelled.
#[test]
fn a_damaged_request_between_turns_is_always_noticed() {
    let mut agent = resumable();
    for _ in 0..=NOISE_NOTICES {
        agent.raw(b"a stray line");
    }
    assert_eq!(noise_notices(&agent), NOISE_NOTICES as usize, "premise");
    agent.line(ask("waiting", json!({ "title": "make" })));
    assert_eq!(
        agent.driver.view().pending_permissions.len(),
        1,
        "premise: a request waits"
    );
    assert!(agent.driver.view().turn.is_none(), "premise: no turn");

    for _ in 0..2 {
        let from = agent.events.len();
        agent.raw(&damaged(ask(
            "ask",
            json!({ "title": "SECRET-WORDS DAMAGE" }),
        )));
        assert_eq!(warned_since(&agent, from), [DAMAGED_MESSAGE]);
    }
    for &(name, line) in LOST_LINES {
        let from = agent.events.len();
        agent.raw(line);
        assert_eq!(warned_since(&agent, from), [DAMAGED_MESSAGE], "{name}");
    }
    assert!(agent.driver.view().pending_permissions.is_empty());
    assert_eq!(
        agent.sent.last(),
        Some(&json!({ "jsonrpc": "2.0", "id": "waiting",
                      "result": { "outcome": { "outcome": "cancelled" } } }))
    );
}

/// Why: a setting change waits for the agent's answer, and `/clear` is
/// refused while one waits. A damaged answer used to leave it waiting until
/// Restart (R-2G0T3, R-BWGME).
///
/// Specified: a damaged answer to the user's model change retires the
/// change, with a warning that it is unknown whether the agent made it, and
/// `/clear` is then taken.
#[test]
fn a_damaged_answer_to_a_setting_change_retires_it() {
    let mut agent = resumable();
    let change = switch(&mut agent, "model", "pro");
    agent
        .input(DirectAgentInput::NewConversation)
        .expect_err("premise: the change waits");
    let from = agent.events.len();
    agent.raw(&damaged(
        json!({ "jsonrpc": "2.0", "id": change, "result": { "note": "DAMAGE" } }),
    ));
    let said = warned_since(&agent, from);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0], DAMAGED_MESSAGE);
    assert!(
        said[1].contains("cannot tell whether the agent made this change"),
        "{said:?}"
    );
    assert!(agent.driver.state.requests.is_empty(), "retired: {said:?}");
    agent
        .input(DirectAgentInput::NewConversation)
        .expect("nothing waits any more");
}

/// Why: a start waits for the agent's answers to `initialize` and to the
/// opening. A damaged one used to leave the session starting for good
/// (R-2G0T3, R-N0Z5E).
///
/// Specified: a damaged answer to `initialize`, to `session/new` or to
/// `session/load` warns that a message was ignored and fails the start,
/// saying that output was lost.
#[test]
fn a_damaged_answer_during_a_start_fails_it() {
    for (method, plan) in [
        ("initialize", plan()),
        ("session/new", plan()),
        ("session/load", continuing(false)),
    ] {
        let mut agent = Agent::new(plan);
        agent.begin();
        if method != "initialize" {
            agent.answer(
                "initialize",
                json!({ "agentCapabilities": { "loadSession": true } }),
            );
        }
        let id = agent.expect_request(method);
        let from = agent.events.len();
        agent.raw(&damaged(
            json!({ "jsonrpc": "2.0", "id": id, "result": { "note": "DAMAGE" } }),
        ));
        assert_eq!(
            warned_since(&agent, from).first().map(String::as_str),
            Some(DAMAGED_MESSAGE),
            "{method}"
        );
        assert!(
            matches!(&agent.driver.state.phase, Phase::Failed { detail, .. }
                if detail.contains("lost while its session was starting")),
            "{method}: {:?}",
            agent.driver.state.phase
        );
    }
}

/// A request lost during setup can leave the agent waiting forever. A
/// damaged request with its ID last or an update with trailing data must
/// fail the start even during a load, where damaged updates only warn.
/// Guarded setup after a clear cannot safely send a held prompt after
/// the same loss (R-3CZP5).
#[test]
fn a_damaged_request_with_its_id_last_or_trailing_data_fails_setup() {
    for &(name, line) in LOST_LINES {
        for (method, plan) in [("session/new", plan()), ("session/load", continuing(false))] {
            let mut agent = Agent::new(plan);
            agent.begin();
            agent.answer(
                "initialize",
                json!({ "agentCapabilities": { "loadSession": true } }),
            );
            agent.expect_request(method);
            let from = agent.events.len();
            agent.raw(line);
            assert_eq!(
                warned_since(&agent, from).first().map(String::as_str),
                Some(DAMAGED_MESSAGE),
                "{name}, {method}"
            );
            assert!(
                matches!(&agent.driver.state.phase, Phase::Failed { detail, .. }
                if detail.contains("lost while its session was starting")),
                "{name}, {method}"
            );
        }

        let mut agent = idle(LaunchPlan {
            guarded: true,
            ..plan()
        });
        agent
            .input(DirectAgentInput::NewConversation)
            .expect("idle");
        agent.answer(
            "session/new",
            json!({
                "sessionId": "s2", "configOptions": with_mode(config(), mode_option("yolo"))
            }),
        );
        agent.expect_request("session/set_config_option");
        agent.input(prompt("held")).expect("queued");
        assert_eq!(agent.driver.queued_prompts().len(), 1, "premise");
        let sent = agent.sent.len();
        agent.raw(line);
        assert!(
            matches!(&agent.driver.view().phase, DriverPhase::Failed(detail)
            if detail.contains("lost while the new conversation was being set up")),
            "{name}"
        );
        assert_eq!(agent.sent.len(), sent, "{name}: no prompt");
    }
}

/// Why: a wrapper around the agent may print a line that opens with a brace
/// before the agent says anything. Were each of them a damaged message, no
/// session could start on that host (R-2G0T3, R-X38P6).
///
/// Specified: while `initialize` is out, a lone brace, a banner in braces, a
/// log line cut short, a log object followed by text and a brace before an
/// unquoted name are each treated as a stray line (so only the first three
/// are noticed), and the session then opens. Such a line counts as a
/// message only if it opens with one of JSON-RPC's member names or with
/// a quoted name that cannot be read. A printed list's `{"id": 1},` opens
/// with one, so it counts too, the accepted cost of not telling them apart.
#[test]
fn only_a_brace_line_that_opens_like_a_message_is_a_damaged_one() {
    let stray = [
        br"{".as_slice(),
        b"{ welcome to the build host }",
        br#"{"level":"info","msg":"#,
        br#"{"env":"dev"} starting"#,
        b"  { id: 1 }",
    ];
    let mut agent = Agent::new(plan());
    agent.begin();
    for line in stray {
        assert!(!Envelope::read(line).could_be_message(), "{line:?}");
        agent.raw(line);
        assert_eq!(agent.driver.state.phase, Phase::Initializing, "{line:?}");
    }
    assert_eq!(noise_notices(&agent), NOISE_NOTICES as usize);
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    agent.answer("session/new", json!({ "sessionId": "s1" }));
    assert_eq!(agent.driver.state.phase, Phase::Ready);

    for line in [
        br#"{"id": 1},"#.as_slice(),
        br#"{"jsonrpc""#,
        br#" { "method" : "#,
        br#"{"params":{"#,
        br#"{"result":"#,
        br#"{"error":"#,
        br#"{"level":"info","id":"#,
        br#"{"jsonr"#,
        b"{\"\xff\":1}",
    ] {
        assert!(Envelope::read(line).could_be_message(), "{line:?}");
    }
}

/// Why: a tool call message that names no call used to be taken as one about
/// the call with an empty ID. It drew a drawer nothing else the agent said
/// could reach, and two such messages changed each other's. An agent that
/// always leaves the ID out must not fill the conversation with notices
/// either (R-GB1W8).
///
/// Specified: starts and updates without a readable ID, repeated with every
/// kind of missing ID, draw and change no tool call and remember none.
/// Starts and updates share one info notice. The same goes for
/// messages a `session/load` replays. An empty ID is one the agent gave: such
/// a call still shows, and its update reaches it.
#[test]
fn a_tool_message_without_an_id_shows_one_notice() {
    let notices = [DirectAgentOutput::Notice {
        kind: NoticeKind::Info,
        text: "The agent reported tool activity that Farhelm couldn't match to a tool call."
            .to_string(),
    }];
    for loading in [false, true] {
        let mut agent = if loading {
            let mut agent = Agent::new(continuing(false));
            agent.begin();
            agent.answer(
                "initialize",
                json!({ "agentCapabilities": { "loadSession": true } }),
            );
            agent.expect_request("session/load");
            agent
        } else {
            resumable()
        };
        let conversation = if loading { "c-42" } else { "s1" };
        let calls = agent.driver.state.calls.clone();
        let from = agent.events.len();
        for id in [None, Some(Value::Null), Some(json!(7)), Some(json!(["t1"]))] {
            for kind in ["tool_call", "tool_call_update"] {
                let mut update = started("t1", "in_progress");
                update["sessionUpdate"] = json!(kind);
                match &id {
                    Some(id) => update["toolCallId"] = id.clone(),
                    None => {
                        update
                            .as_object_mut()
                            .expect("an object")
                            .remove("toolCallId");
                    }
                }
                agent.line(update_in(conversation, update));
            }
        }
        assert_eq!(
            events_since(&agent, from),
            notices,
            "during a load: {loading}"
        );
        assert_eq!(agent.driver.state.calls, calls, "during a load: {loading}");
    }

    let mut agent = resumable();
    let from = agent.events.len();
    agent.update(started("", "in_progress"));
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "", "status": "completed" }),
    );
    let events = tool_events(&events_since(&agent, from));
    let [("start", start), ("finish", finish)] = events.as_slice() else {
        panic!("one call: {events:?}");
    };
    assert_eq!(start, finish);
}

/// Why: a request that names a call in a form Farhelm cannot read may be
/// about any running call, and could leave out the very command it would
/// allow. Taken as naming no call, it would be shown with only what it says
/// (R-2G0T3).
///
/// Specified: with a call running, a request whose call ID is a number, an
/// object, a list or a boolean is cancelled with a warning, both with nothing
/// lost and after a message that could not be read. With nothing lost, one
/// that leaves the ID out or gives null is held as before, naming no call.
#[test]
fn a_request_with_an_unreadable_call_id_is_cancelled() {
    let working = || {
        let mut agent = resumable();
        agent.input(prompt("look")).expect("prompt");
        agent.update(started("t1", "in_progress"));
        agent
    };
    for id in [json!(7), json!({ "id": "t1" }), json!(["t1"]), json!(true)] {
        let call = json!({ "toolCallId": id, "title": "Run" });
        let mut agent = working();
        assert_refused(
            &mut agent,
            "ask",
            call.clone(),
            "with details Farhelm cannot show in full",
        );
        agent.raw(BROKEN_UPDATE);
        assert_refused(&mut agent, "after a loss", call, IGNORED_MESSAGE);
    }
    for call in [
        json!({ "title": "Run" }),
        json!({ "toolCallId": null, "title": "Run" }),
    ] {
        let mut agent = working();
        agent.line(ask("ask", call.clone()));
        let [request] = agent
            .driver
            .view()
            .pending_permissions
            .try_into()
            .expect("held");
        assert_eq!(request.title, "Run", "{call}");
        assert_eq!(request.tool_call, None, "{call}");
    }
}

/// Why: agents and the wrappers around them print banners and log lines into
/// the protocol stream. None can have been a tool call message, so taking one
/// for a loss would cancel approvals the user can judge, over nothing
/// (R-GB1W8, R-2G0T3).
///
/// Specified: with `t1` running, a banner, a log line that opens with a
/// bracket, JSON that is no object, a blank line and an object that is no
/// message record no loss and leave the running call's action as it was. The
/// lines with text in them show the usual notices, three at most. A request
/// about `t1` that leaves everything out is then held showing its command,
/// and so is one about a call never seen. A damaged notification still
/// counts once the notices have run out: it says nothing, and new requests
/// about either call are cancelled.
#[test]
fn output_that_is_not_json_keeps_requests_working() {
    let mut agent = resumable();
    agent.input(prompt("look")).expect("prompt");
    agent.update(started("t1", "in_progress"));
    let calls = agent.driver.state.calls.clone();
    let from = agent.events.len();
    for line in [
        b"Welcome to the agent".as_slice(),
        b"[info] {\"starting\": true}",
        b"[1, 2]",
        b"\"text\"",
        b"  ",
        b"{\"jsonrpc\":\"2.0\"}",
    ] {
        agent.raw(line);
    }
    assert_eq!(agent.driver.state.tool_state_lost, None);
    assert_eq!(agent.driver.state.calls, calls);
    assert_eq!(noise_notices(&agent), NOISE_NOTICES as usize);
    let since = events_since(&agent, from);
    assert_eq!(since.len(), NOISE_NOTICES as usize + 1, "{since:?}");
    assert_eq!(
        since.last(),
        Some(&DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: UNKNOWN_UPDATE.to_string(),
        })
    );

    assert!(unseen_call_held_or_refused(
        &mut agent,
        "unseen",
        IGNORED_MESSAGE
    ));
    let from = agent.events.len();
    agent.line(ask("running", json!({ "toolCallId": "t1" })));
    let [request] = requests_shown(&events_since(&agent, from))
        .try_into()
        .expect("held");
    assert_eq!(request.title, "run t1");

    let from = agent.events.len();
    agent.raw(BROKEN_UPDATE);
    assert_eq!(events_since(&agent, from), [], "the notices ran out");
    assert_refused(
        &mut agent,
        "running again",
        json!({ "toolCallId": "t1" }),
        NOT_KEPT,
    );
    assert_refused(
        &mut agent,
        "another unseen",
        json!({ "toolCallId": "t9", "title": "Run" }),
        IGNORED_MESSAGE,
    );
}

/// What the warning says of a request cancelled because a running call was
/// forgotten to make room for another.
const TOO_MANY: &str = "after running more tools at once than Farhelm keeps track of";

/// The agent's `tool_call` for `id`, titled and filled with a command of its
/// own, with the given `status`.
fn started(id: &str, status: &str) -> Value {
    let command = format!("run {id}");
    json!({ "sessionUpdate": "tool_call", "toolCallId": id, "title": command,
            "kind": "execute", "status": status, "content": [ text_part(&command) ] })
}

/// Start `t0` and as many more calls as it takes for the driver to forget it
/// while it runs: `t1` to `t256` are the ones it still remembers.
fn forget_running_t0(agent: &mut Agent) {
    for n in 0..=MAX_OPEN_TOOLS {
        agent.update(started(&format!("t{n}"), "in_progress"));
    }
    assert_eq!(
        agent.driver.running_call(&tool_wire_id("t0")),
        None,
        "premise: t0 is forgotten"
    );
    let calls = &agent.driver.state.calls;
    assert_eq!(calls.len(), MAX_OPEN_TOOLS, "premise: full");
    assert!(calls.iter().all(|call| call.running), "premise: all run");
}

/// Why: the triage of `trailing-acp-max-open-tools-eviction-forgets-action`.
/// The driver forgets its oldest running call once more run than it
/// remembers. A request about that call then passed for one about a new call,
/// so it showed only its own short title and could be allowed with the command
/// on screen nowhere (R-N40W8, R-2G0T3). Nothing was lost about the other
/// calls, though, so refusing requests about those would cancel approvals the
/// user can judge.
///
/// Specified: with the list full of running calls no loss is recorded. One
/// more call forgets `t0`, saying nothing and leaving every other call's kept
/// action as it was. A request naming `t0` is then cancelled naming the
/// cause, whether it gives a title alone or everything, as is one about no
/// call. Requests about the oldest and the newest call still remembered are
/// held showing those calls' own commands. Once the agent starts `t0` again
/// it can be asked about under a new stream ID.
#[test]
fn a_request_about_a_running_call_the_driver_forgot_is_cancelled() {
    let mut agent = resumable();
    agent.input(prompt("go")).expect("prompt");
    for n in 0..MAX_OPEN_TOOLS {
        agent.update(started(&format!("t{n}"), "in_progress"));
    }
    assert_eq!(agent.driver.state.tool_state_lost, None, "nothing lost yet");
    let before: Vec<CallRef> = agent.driver.state.calls.iter().cloned().collect();
    assert_eq!(before.len(), MAX_OPEN_TOOLS, "premise: full");
    assert!(
        before
            .iter()
            .all(|call| call.running && call.action.is_some()),
        "premise: all run and are known"
    );

    let from = agent.events.len();
    let last = format!("t{MAX_OPEN_TOOLS}");
    agent.update(started(&last, "in_progress"));
    assert_eq!(
        tool_events(&events_since(&agent, from))
            .iter()
            .map(|(kind, _)| *kind)
            .collect::<Vec<_>>(),
        ["start"],
        "only the new call shows"
    );
    assert!(warnings(&agent).is_empty(), "{:?}", warnings(&agent));
    assert_eq!(
        agent.driver.state.tool_state_lost,
        Some(ToolStateLoss::EvictedRunning)
    );
    let after: Vec<CallRef> = agent.driver.state.calls.iter().cloned().collect();
    assert_eq!(after[..MAX_OPEN_TOOLS - 1], before[1..]);

    for (id, call) in [
        ("summary", json!({ "toolCallId": "t0", "title": "Run" })),
        (
            "whole",
            json!({ "toolCallId": "t0", "title": "run t0", "locations": [],
                    "content": [ text_part("run t0") ] }),
        ),
        ("unnamed", json!({ "title": "Run" })),
    ] {
        let (from, warned) = (agent.events.len(), warnings(&agent).len());
        agent.line(ask(id, call));
        assert!(answered_cancelled(&agent, id), "{id}");
        assert_eq!(requests_shown(&events_since(&agent, from)), [], "{id}");
        let warnings = warnings(&agent);
        assert_eq!(warnings.len(), warned + 1, "{id}: {warnings:?}");
        assert!(warnings[warned].contains(TOO_MANY), "{id}: {warnings:?}");
    }

    let shown = |agent: &mut Agent, id: &str, call: &str| {
        let from = agent.events.len();
        agent.line(ask(id, json!({ "toolCallId": call })));
        let [request] = requests_shown(&events_since(agent, from))
            .try_into()
            .expect("held");
        assert_eq!(request.title, format!("run {call}"));
        request.tool_call.expect("the request names its call")
    };
    assert_eq!(shown(&mut agent, "oldest", "t1"), before[1].id);
    assert_eq!(
        shown(&mut agent, "newest", &last),
        after[MAX_OPEN_TOOLS - 1].id
    );
    agent.update(started("t0", "in_progress"));
    assert_ne!(shown(&mut agent, "again", "t0"), before[0].id);
}

/// Why: the driver also remembers calls that ended, for their late updates,
/// and forgets those first. A request under the ID of a call the agent ended
/// is about a new call anyway. One that Farhelm ended would be refused while
/// remembered, and once forgotten a request about it shows only its own
/// wording, a gap the maintainer accepted. Were forgetting an ended call to
/// count as a loss, any turn with a few hundred tool calls would end up
/// refusing its requests (R-2G0T3).
///
/// Specified: with one running call and the rest of the list ended, more
/// calls start than the list holds, each ending before the next. No loss is
/// recorded, a request about a forgotten ended call is held as a new call's,
/// and one about the running call shows its command.
#[test]
fn forgetting_an_ended_call_guards_nothing() {
    let mut agent = resumable();
    agent.input(prompt("go")).expect("prompt");
    agent.update(started("long", "in_progress"));
    for n in 0..=MAX_OPEN_TOOLS {
        agent.update(started(&format!("t{n}"), "completed"));
    }
    assert_eq!(agent.driver.state.calls.len(), MAX_OPEN_TOOLS);
    assert_eq!(
        agent.driver.newest_call(&tool_wire_id("t0")),
        None,
        "premise: t0 is forgotten"
    );
    assert_eq!(agent.driver.state.tool_state_lost, None);
    let from = agent.events.len();
    agent.line(ask("ended", json!({ "toolCallId": "t0", "title": "make" })));
    agent.line(ask("running", json!({ "toolCallId": "long" })));
    let titles: Vec<_> = requests_shown(&events_since(&agent, from))
        .into_iter()
        .map(|request| request.title)
        .collect();
    assert_eq!(titles, ["make", "run long"]);
}

/// Why: a prompt sent mid-turn supersedes the turn while the agent's calls go
/// on (R-S4ME6), and a supervisor can restart while they do (R-AE47K). The
/// agent may ask about the forgotten call after either, so neither may end
/// the guard. The agent's answer does: a request about a call the driver
/// doesn't remember then counts as one about a new call again (R-2G0T3).
///
/// Specified: with `t0` forgotten in turn 1, a request about an unseen call is
/// cancelled once turn 2 supersedes it, after a save and restore, and after
/// turn 1's late answer. A call still remembered can be asked about in the
/// restored driver, showing its command. Once turn 2 is answered, a request
/// about an unseen call is held.
#[test]
fn the_guard_after_a_forgotten_call_lasts_until_the_turns_answer() {
    let answer =
        |id: Value| json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } });
    let held = |agent: &mut Agent, id: &str| unseen_call_held_or_refused(agent, id, TOO_MANY);

    let mut agent = resumable();
    agent.input(prompt("one")).expect("prompt");
    let first = agent.expect_request("session/prompt");
    forget_running_t0(&mut agent);
    agent.input(prompt("two")).expect("prompt");
    let second = agent.expect_request("session/prompt");
    assert_ne!(
        first, second,
        "premise: the second turn superseded the first"
    );
    assert!(!held(&mut agent, "superseded"));

    let saved = agent.driver.save();
    assert_eq!(saved["tool_state_lost"], "evicted_running");
    agent.driver = AcpDriver::restore(&ADAPTER, saved).expect("restores");
    assert!(!held(&mut agent, "restored"));
    let from = agent.events.len();
    agent.line(ask("tracked", json!({ "toolCallId": "t1" })));
    let [request] = requests_shown(&events_since(&agent, from))
        .try_into()
        .expect("held");
    assert_eq!(request.title, "run t1");
    // `held` looks at whichever request waits, so leave none waiting.
    agent
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id,
            option_id: "o0".to_string(),
        })
        .expect("the tracked call can be allowed");

    agent.line(answer(first));
    assert!(!held(&mut agent, "late"));
    agent.line(answer(second));
    assert!(held(&mut agent, "answered"));
}

/// Why: `session/load` replays the whole conversation on every Restart, and a
/// call it shows without an ending stays running until the load finishes. A
/// long conversation can hold more of those than the driver remembers. They
/// are the earlier run's calls, so were they to count, every Restart of that
/// conversation would refuse its first turn's requests (R-A6JEC, R-2G0T3).
///
/// Specified: a load replays more unfinished calls than the driver remembers.
/// No loss is recorded then or once the load is answered, and a request about
/// an unseen call is held afterwards.
#[test]
fn a_replay_with_more_running_calls_than_are_kept_guards_nothing() {
    let mut agent = Agent::new(continuing(false));
    agent.begin();
    agent.answer(
        "initialize",
        json!({ "agentCapabilities": { "loadSession": true } }),
    );
    agent.expect_request("session/load");
    for n in 0..=MAX_OPEN_TOOLS {
        agent.line(update_in("c-42", started(&format!("t{n}"), "in_progress")));
    }
    assert_eq!(
        agent.driver.running_call(&tool_wire_id("t0")),
        None,
        "premise: t0 is forgotten"
    );
    assert_eq!(agent.driver.state.calls.len(), MAX_OPEN_TOOLS);
    assert_eq!(agent.driver.state.phase, Phase::Opening, "still loading");
    assert_eq!(agent.driver.state.tool_state_lost, None);
    agent.answer("session/load", json!({}));
    assert_eq!(agent.driver.state.phase, Phase::Ready, "premise: loaded");
    assert_eq!(agent.driver.state.tool_state_lost, None);
    assert!(unseen_call_held_or_refused(&mut agent, "unseen", TOO_MANY));
}

/// A loss that costs Farhelm what it knows of some tool call though the
/// agent's output goes on (R-2G0T3): a name for a failure, what brings it
/// about in conversation `session`, and what the warning of a request
/// cancelled for it names.
type LesserLoss = (&'static str, fn(&mut Agent, session: &str), &'static str);

/// Every [`LesserLoss`]: a message Farhelm cannot read, a notification
/// dropped for its length, and so many running calls that the oldest are
/// forgotten.
const LESSER_LOSSES: [LesserLoss; 3] = [
    (
        "unreadable",
        |agent, _| agent.raw(BROKEN_UPDATE),
        IGNORED_MESSAGE,
    ),
    (
        "dropped",
        |agent, _| agent.dropped(DROPPED_UPDATE),
        IGNORED_MESSAGE,
    ),
    (
        "evicted",
        |agent, session| {
            for n in 0..=MAX_OPEN_TOOLS {
                agent.line(update_in(
                    session,
                    started(&format!("more{n}"), "in_progress"),
                ));
            }
        },
        TOO_MANY,
    ),
];

/// Why: a `/clear` usually takes a moment, and the old conversation goes on
/// if it fails, with whatever calls its agent has running. A loss in that
/// moment used to be ignored, so a later request could show an outdated
/// command and offer Allow. If the clear succeeds, the old conversation's
/// losses say nothing about the new one, whose requests must not be cancelled
/// for them (R-2G0T3, R-BWGME).
///
/// Specified, for each of [`LESSER_LOSSES`] while a clear waits for its
/// `session/new`, with `t0` running since before: the clear goes on. When the
/// agent refuses it, a request naming `t0` is cancelled in the old
/// conversation, and so is one about an unseen call. When the agent opens
/// `s2` instead, a request about an unseen call of `s2` is held.
#[test]
fn a_loss_while_a_clear_runs_guards_only_the_old_conversation() {
    for (name, lose, cause) in LESSER_LOSSES {
        for refused in [true, false] {
            let case = format!("{name}, refused: {refused}");
            let mut agent = resumable();
            agent.update(started("t0", "in_progress"));
            agent
                .input(DirectAgentInput::NewConversation)
                .expect("a call between turns refuses no clear");
            lose(&mut agent, "s1");
            assert_eq!(agent.driver.state.phase, Phase::Clearing, "{case}");
            if refused {
                agent.fail("session/new", "not now");
                assert_eq!(agent.driver.view().conversation.as_deref(), Some("s1"));
                // A forgotten call is one the driver never saw, as far as it
                // can tell. The other two losses leave `t0` running without
                // its details.
                let cause = if cause == TOO_MANY {
                    TOO_MANY
                } else {
                    NOT_KEPT
                };
                assert_refused(
                    &mut agent,
                    "from before",
                    json!({ "toolCallId": "t0" }),
                    cause,
                );
            } else {
                agent.answer(
                    "session/new",
                    json!({ "sessionId": "s2",
                            "configOptions": with_mode(config(), mode_option("default")) }),
                );
                assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
            }
            assert_eq!(agent.driver.state.phase, Phase::Ready, "premise: {case}");
            assert_eq!(
                unseen_call_held_or_refused(&mut agent, "unseen", cause),
                !refused,
                "{case}"
            );
        }
    }
}

/// Why: one rule for every live conversation is easier to keep right than a
/// list of moments, and the setup after a start is the same as the one after
/// a `/clear`. Something the agent said of a tool call there can be missing
/// from a request in the first turn as well (R-2G0T3).
///
/// Specified, for each of [`LESSER_LOSSES`]: while `session/new` is out,
/// while `session/resume` is out, while a resume is out that then fails and
/// falls back to `session/load`, while the launch's model is being set, and
/// while the model is being set again in a conversation that a `/clear`
/// opened. Each time the conversation still gets ready. A request about an
/// unseen call is then cancelled, before the first turn and during it, and
/// held once the agent has answered that turn.
#[test]
fn a_loss_while_a_conversation_opens_or_is_set_up_guards_its_first_turn() {
    let opened = |session: &str, model: &str| {
        let mut options = config();
        options[0]["currentValue"] = json!(model);
        json!({ "sessionId": session,
                "configOptions": with_mode(options, mode_option("default")) })
    };
    let with_model = LaunchPlan {
        model: Some("pro".to_string()),
        ..plan()
    };
    // What is out when the loss comes, the plan, the conversation, and the
    // phase that shows the moment is the one meant.
    let moments = [
        ("new", plan(), "s1", Phase::Opening),
        ("resume", continuing(false), "c-42", Phase::Opening),
        (
            "resume, then load",
            continuing(false),
            "c-42",
            Phase::Opening,
        ),
        ("setup", with_model.clone(), "s1", Phase::Configuring),
        ("setup after a clear", with_model, "s2", Phase::Clearing),
    ];
    for (moment, plan, session, phase) in moments {
        for (name, lose, cause) in LESSER_LOSSES {
            let case = format!("{moment}, {name}");
            let mut agent = Agent::new(plan.clone());
            agent.begin();
            agent.answer(
                "initialize",
                json!({ "agentCapabilities": { "loadSession": true,
                                               "sessionCapabilities": { "resume": {} } } }),
            );
            if phase != Phase::Opening {
                agent.answer("session/new", opened("s1", "flash"));
            }
            if phase == Phase::Clearing {
                agent.answer("session/set_config_option", opened("s1", "pro"));
                agent
                    .input(DirectAgentInput::NewConversation)
                    .expect("an idle session clears");
                agent.answer("session/new", opened("s2", "flash"));
                assert_eq!(agent.driver.view().conversation.as_deref(), Some("s2"));
            }
            assert_eq!(agent.driver.state.phase, phase, "premise: {case}");

            lose(&mut agent, session);
            assert_eq!(agent.driver.state.phase, phase, "{case}: it goes on");
            match moment {
                "new" => agent.answer("session/new", opened("s1", "flash")),
                "resume" => agent.answer("session/resume", json!({})),
                "resume, then load" => {
                    agent.fail("session/resume", "gone");
                    agent.answer("session/load", json!({}));
                }
                _ => agent.answer("session/set_config_option", opened(session, "pro")),
            }
            assert_eq!(agent.driver.state.phase, Phase::Ready, "{case}");
            assert_eq!(agent.driver.view().conversation.as_deref(), Some(session));

            assert!(
                !unseen_call_held_or_refused(&mut agent, "idle", cause),
                "{case}"
            );
            agent.input(prompt("go")).expect("prompt");
            let turn = agent.expect_request("session/prompt");
            assert!(
                !unseen_call_held_or_refused(&mut agent, "in the turn", cause),
                "{case}"
            );
            agent.line(
                json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "end_turn" } }),
            );
            assert!(
                unseen_call_held_or_refused(&mut agent, "answered", cause),
                "{case}"
            );
        }
    }
}

/// Why: a login shell or a wrapper around the agent can print a line that
/// starts with a brace before the agent says anything. It can't have been
/// about a tool call, and counting it would cancel requests in the first turn
/// of every session on that host (R-2G0T3).
///
/// Specified: while `initialize` is out, neither a stray line that starts
/// with a brace nor any of [`LESSER_LOSSES`] records a loss, and once the
/// session is open a request about an unseen call is held. In a run that
/// failed to start, none of them records anything either.
#[test]
fn a_loss_outside_any_conversation_guards_nothing() {
    let banner: LesserLoss = (
        "banner",
        |agent, _| agent.raw(b"{ welcome to the build host"),
        IGNORED_MESSAGE,
    );
    for (name, lose, cause) in [banner].into_iter().chain(LESSER_LOSSES) {
        let mut agent = Agent::new(plan());
        agent.begin();
        lose(&mut agent, "s1");
        assert_eq!(
            agent.driver.state.phase,
            Phase::Initializing,
            "premise: {name}"
        );
        assert_eq!(agent.driver.state.tool_state_lost, None, "{name}");
        agent.answer("initialize", json!({ "agentCapabilities": {} }));
        agent.answer("session/new", json!({ "sessionId": "s1" }));
        assert_eq!(agent.driver.state.phase, Phase::Ready, "premise: {name}");
        assert!(
            unseen_call_held_or_refused(&mut agent, "unseen", cause),
            "{name}"
        );
    }

    for (name, lose, _) in LESSER_LOSSES {
        let mut agent = Agent::new(plan());
        agent.begin();
        agent.answer("initialize", json!({ "agentCapabilities": {} }));
        agent.fail("session/new", "no");
        assert!(
            matches!(agent.driver.state.phase, Phase::Failed { .. }),
            "premise: {name}"
        );
        lose(&mut agent, "s1");
        assert_eq!(agent.driver.state.tool_state_lost, None, "{name}");
    }
}
