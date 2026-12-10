//! The ACP driver against scripted agent transcripts: each test plays the
//! agent's side line by line and checks what the driver sends and what it
//! shows. The driver does no I/O, so nothing here waits on anything.

use farhelm_proto::direct_agent::{
    DirectAgentInput, DirectAgentOutput, NoticeKind, PermissionOutcome, StopReason, ToolBody,
    ToolOutcome,
};
use serde_json::{Value, json};

use super::*;
use crate::direct_agent::antigravity::AntigravityAcp;
use crate::direct_agent::driver::{DirectAgentDriver, DriverPhase, Effects, Rehydrate};

static ADAPTER: AntigravityAcp = AntigravityAcp;

/// A launch plan with the given choices and nothing else.
pub(crate) fn plan() -> LaunchPlan {
    LaunchPlan {
        cwd: "/work".to_string(),
        conversation: None,
        model: None,
        effort: None,
        guarded: false,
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
    /// Every event the driver produced.
    events: Vec<DirectAgentOutput>,
    rehydrate: Vec<Rehydrate>,
    now: u64,
}

impl Agent {
    fn new(plan: LaunchPlan) -> Self {
        Agent {
            driver: AcpDriver::new(&ADAPTER),
            plan,
            sent: Vec::new(),
            events: Vec::new(),
            rehydrate: Vec::new(),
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
        }
        self.events.extend(out.events);
        self.rehydrate.extend(out.rehydrate);
    }

    fn begin(&mut self) {
        let mut out = Effects::default();
        self.driver.begin(&self.plan, &mut out);
        self.take(out);
    }

    /// The agent writes one line.
    fn line(&mut self, line: Value) {
        self.now += 1;
        let mut out = Effects::default();
        let bytes = serde_json::to_vec(&line).expect("encodes");
        self.driver.on_line(&bytes, &self.plan, self.now, &mut out);
        self.take(out);
    }

    fn raw(&mut self, bytes: &[u8]) {
        let mut out = Effects::default();
        self.driver.on_line(bytes, &self.plan, self.now, &mut out);
        self.take(out);
    }

    fn input(&mut self, input: DirectAgentInput) -> Result<(), String> {
        self.now += 1;
        let mut out = Effects::default();
        let result = self.driver.on_input(input, self.now, &mut out);
        self.take(out);
        result
    }

    fn gap(&mut self) {
        let mut out = Effects::default();
        self.driver.on_gap(self.now, &mut out);
        self.take(out);
    }

    fn end(&mut self) {
        let mut out = Effects::default();
        self.driver.on_end(self.now, &mut out);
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

fn modes() -> Value {
    json!({
        "currentModeId": "default",
        "availableModes": [
            { "id": "default", "name": "Default" },
            { "id": "auto", "name": "Auto" },
            { "id": "yolo", "name": "Bypass permissions" },
        ],
    })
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

/// Why: a Guarded launch must be in its asking mode before the agent sees
/// the first prompt, and the launch's model and effort apply before it
/// too; sending them together would let the initial prompt run in the
/// agent's default mode while the mode change is still in flight.
///
/// Specified: initialize (protocol 1, no file system or terminal
/// capability), session/new with the working directory, no MCP servers and
/// the instructions `_meta`, then set_mode, set_config for model and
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
        json!({ "fs": { "readTextFile": false, "writeTextFile": false }, "terminal": false })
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
        json!({ "sessionId": "s1", "modes": modes(), "configOptions": config() }),
    );
    let mode = agent.sent.last().cloned().expect("set_mode");
    assert_eq!(mode["method"], "session/set_mode");
    assert_eq!(
        mode["params"],
        json!({ "sessionId": "s1", "modeId": "auto" })
    );
    assert_eq!(agent.sent.len(), 3, "nothing else before the mode is set");
    agent.answer("session/set_mode", json!({}));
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
        text: "fix the build".to_string(),
        attachments: Vec::new(),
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
                text: "hello".to_string(),
                attachments: Vec::new(),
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
        json!({ "result": { "sessionId": "s1", "modes": modes() } }),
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
/// an unknown update kind is one info notice, shown once.
#[test]
fn updates_map_onto_the_stream_and_unknown_ones_show_once() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({ "modes": modes() }));
    agent.events.clear();
    agent.update(json!({ "sessionUpdate": "agent_message_chunk",
                          "content": { "type": "text", "text": "Hello" } }));
    agent.update(json!({ "sessionUpdate": "agent_thought_chunk",
                          "content": { "type": "text", "text": "hmm" } }));
    agent.update(
        json!({ "sessionUpdate": "tool_call", "toolCallId": "t1", "title": "Edit a.rs",
                          "kind": "edit", "status": "pending",
                          "locations": [ { "path": "/work/a.rs", "line": 3 } ],
                          "content": [ { "type": "diff", "path": "/work/a.rs",
                                         "oldText": "a", "newText": "b" } ] }),
    );
    agent.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t1",
                          "status": "completed" }),
    );
    agent.update(json!({ "sessionUpdate": "plan", "entries": [
        { "content": "read", "status": "completed", "priority": "high" },
        { "content": "write", "status": "in_progress", "priority": "high" } ] }));
    agent.update(json!({ "sessionUpdate": "available_commands_update",
                          "availableCommands": [ { "name": "review", "description": "Review" } ] }));
    agent.update(json!({ "sessionUpdate": "brand_new_thing", "x": 1 }));
    agent.update(json!({ "sessionUpdate": "brand_new_thing", "x": 2 }));

    assert_eq!(
        agent.events[0],
        DirectAgentOutput::AssistantTextDelta {
            text: "Hello".to_string()
        }
    );
    assert_eq!(
        agent.events[1],
        DirectAgentOutput::ThoughtDelta {
            text: "hmm".to_string()
        }
    );
    match &agent.events[2] {
        DirectAgentOutput::ToolCallStarted {
            id,
            kind,
            title,
            locations,
            body,
        } => {
            assert_eq!(id, "t1");
            assert_eq!(*kind, farhelm_proto::direct_agent::ToolKind::Edit);
            assert_eq!(title, "Edit a.rs");
            assert_eq!(locations[0].line, Some(3));
            assert_eq!(
                body[0],
                ToolBody::Diff {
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
            id: "t1".to_string(),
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
        .filter(|(_, text)| text.contains("unhandled brand_new_thing"))
        .collect();
    assert_eq!(unhandled.len(), 1, "shown once");
    assert_eq!(unhandled[0].0, NoticeKind::Info);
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
            text: "go".to_string(),
            attachments: vec!["/tmp/up/a b.png".to_string()],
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
/// Specified: CancelTurn sends session/cancel and answers every pending
/// request cancelled; the turn ends when the agent answers the prompt with
/// `cancelled`. After a gap, pending requests are answered cancelled and
/// resolved, and a cancel then ends the turn at once.
#[test]
fn cancelling_answers_pending_requests_and_a_gap_makes_the_turn_cancellable_locally() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent
        .input(DirectAgentInput::SendPrompt {
            text: "go".to_string(),
            attachments: Vec::new(),
        })
        .expect("prompt");
    let prompt_id = agent.expect_request("session/prompt");
    agent.line(
        json!({ "jsonrpc": "2.0", "id": 99, "method": "session/request_permission",
        "params": { "toolCall": { "toolCallId": "t1" },
                    "options": [ { "optionId": "a", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    agent.input(DirectAgentInput::CancelTurn).expect("cancel");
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
            text: "again".to_string(),
            attachments: Vec::new(),
        })
        .expect("prompt");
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
    agent.input(DirectAgentInput::CancelTurn).expect("cancel");
    assert!(
        agent.driver.view().turn.is_none(),
        "an uncertain turn ends here"
    );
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
    agent.open(json!({}), json!({ "modes": modes() }));
    assert!(!agent.driver.view().yolo_latched);
    agent.update(json!({ "sessionUpdate": "current_mode_update", "currentModeId": "yolo" }));
    assert!(agent.driver.view().yolo_latched);
    agent.update(json!({ "sessionUpdate": "current_mode_update", "currentModeId": "default" }));
    assert!(agent.driver.view().yolo_latched, "latched for the run");

    let mut user = Agent::new(plan());
    user.open(json!({}), json!({ "modes": modes() }));
    user.input(DirectAgentInput::SetMode {
        mode_id: "yolo".to_string(),
    })
    .expect("set mode");
    assert!(
        !user.driver.view().yolo_latched,
        "not before the agent accepts"
    );
    user.answer("session/set_mode", json!({}));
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
/// `session/set_mode`, and its current mode is not one of those, the run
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
    let unguarded_only = json!({
        "currentModeId": "yolo",
        "availableModes": [ { "id": "yolo", "name": "Bypass permissions" } ],
    });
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
        for method in ["session/prompt", "session/set_config_option"] {
            assert!(!agent.methods().contains(&method.to_string()), "{method}");
        }
        assert!(!agent.events.iter().any(|event| matches!(
            event,
            DirectAgentOutput::UserPrompt { .. } | DirectAgentOutput::TurnStarted { .. }
        )));
    };

    let mut no_mode = Agent::new(guarded.clone());
    no_mode.open(
        json!({}),
        json!({ "modes": unguarded_only, "configOptions": config() }),
    );
    assert_eq!(no_mode.methods(), vec!["initialize", "session/new"]);
    failed_before_its_first_turn(&no_mode, "mode yolo");
    // Nothing the user sends afterwards reaches the agent.
    let sent = no_mode.sent.len();
    for input in [
        DirectAgentInput::SendPrompt {
            text: "go ahead".to_string(),
            attachments: Vec::new(),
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
    no_mode
        .input(DirectAgentInput::CancelTurn)
        .expect("nothing to cancel");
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
    failed_before_its_first_turn(&silent, "a mode it did not name");

    // The switch refused, with a prompt queued and a permission request
    // held while the launch was still starting.
    let mut refused = Agent::new(guarded.clone());
    refused.begin();
    refused.answer("initialize", json!({ "agentCapabilities": {} }));
    refused.answer(
        "session/new",
        json!({ "sessionId": "s1", "modes": {
            "currentModeId": "yolo",
            "availableModes": [ { "id": "auto", "name": "Auto" }, { "id": "yolo", "name": "Bypass" } ] },
            "configOptions": config() }),
    );
    let set_mode = refused.expect_request("session/set_mode");
    refused
        .input(DirectAgentInput::SendPrompt {
            text: "and then this".to_string(),
            attachments: Vec::new(),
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
                && text.contains("queued prompt was not delivered"))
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
    restart.answer("session/resume", json!({ "modes": unguarded_only }));
    failed_before_its_first_turn(&restart, "mode yolo");

    let mut already = Agent::new(guarded);
    already.begin();
    already.answer("initialize", json!({ "agentCapabilities": {} }));
    already.answer("session/new", json!({ "sessionId": "s1", "modes": {
        "currentModeId": "default",
        "availableModes": [ { "id": "default", "name": "Default" }, { "id": "auto", "name": "Auto" } ] } }));
    already.fail("session/set_mode", "not now");
    assert!(errors(&already).is_empty(), "its mode already asks first");
    assert!(!already.driver.view().yolo_latched);
    already.expect_request("session/prompt");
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
    back.open(json!({}), json!({ "modes": modes() }));
    back.update(json!({ "sessionUpdate": "current_mode_update", "currentModeId": "yolo" }));
    back.update(json!({ "sessionUpdate": "current_mode_update", "currentModeId": "default" }));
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
    after_restart
        .update(json!({ "sessionUpdate": "current_mode_update", "currentModeId": "yolo" }));
    assert!(
        after_restart.driver.view().yolo_latched,
        "a later switch latches as usual"
    );

    let mut still = Agent::new(plan());
    still.open(json!({}), json!({ "modes": modes() }));
    still.update(json!({ "sessionUpdate": "current_mode_update", "currentModeId": "yolo" }));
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
            .any(|(_, text)| text.contains("too long; the request was cancelled")),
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

/// Why: prompts delivered while the agent works (another agent's, or one
/// sent while the session starts) must run in order, one turn at a time.
///
/// Specified: a prompt during a turn queues and is sent when the turn
/// ends; the queue is bounded.
#[test]
fn prompts_queue_behind_the_running_turn() {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        text: text.to_string(),
        attachments: Vec::new(),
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
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    let prompt = |text: String| DirectAgentInput::SendPrompt {
        text,
        attachments: Vec::new(),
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

/// Why: every pending permission request is listed whole in each attach's
/// snapshot (R-2G0T3), which must fit the stream's output bound. The count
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
                && text.contains("the request was cancelled")),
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

/// Why: a launch can print to stdout before the agent speaks (a login
/// shell's banner), and an agent may log a stray line; neither may end the
/// session, and neither may flood the transcript.
///
/// Specified: non-protocol lines become a few warning notices and are
/// otherwise ignored; requests the client does not serve get JSON-RPC
/// "method not found".
#[test]
fn noise_is_noticed_a_few_times_and_unknown_requests_are_refused() {
    let mut agent = Agent::new(plan());
    agent.begin();
    for _ in 0..10 {
        agent.raw(b"Welcome to the shell");
    }
    assert_eq!(agent.notices().len(), NOISE_NOTICES as usize);
    agent.answer("initialize", json!({ "agentCapabilities": {} }));
    agent.answer("session/new", json!({ "sessionId": "s1" }));
    agent.line(json!({ "jsonrpc": "2.0", "id": 5, "method": "fs/read_text_file", "params": {} }));
    assert_eq!(
        agent.sent.last().expect("refusal")["error"]["code"],
        json!(METHOD_NOT_FOUND)
    );
    assert_eq!(agent.driver.view().phase, DriverPhase::Ready);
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
            text: "go".to_string(),
            attachments: Vec::new(),
        })
        .expect("prompt");
    agent.line(
        json!({ "jsonrpc": "2.0", "id": 1, "method": "session/request_permission",
        "params": { "options": [ { "optionId": "a", "name": "Allow", "kind": "allow_once" } ] } }),
    );
    let sent = agent.sent.len();
    agent.end();
    assert_eq!(agent.sent.len(), sent);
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
        agent.open(json!({}), json!({ "modes": modes() }));
        agent
    };
    let mut saved = agent.driver.save();
    saved["meta"] = json!({ "modes": "not a list" });
    let restored = AcpDriver::restore(&ADAPTER, saved.clone()).expect("tolerant");
    assert!(restored.view().meta.modes.is_empty());
    saved["surprise"] = json!(1);
    assert!(AcpDriver::restore(&ADAPTER, saved).is_err());
}
