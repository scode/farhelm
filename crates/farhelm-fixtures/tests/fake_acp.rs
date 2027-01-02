//! The fake ACP agent's own contract, checked against the built binary:
//! the direct agent tests rely on each directive doing what its module
//! docs say, so a fixture bug shows up here rather than as a runtime bug.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

/// How long one expected line may take.
const LINE_WAIT: Duration = Duration::from_secs(20);

/// The fake agent with its stdin, and its stdout lines as they arrive.
struct FakeAcp {
    child: Child,
    stdin: ChildStdin,
    lines: mpsc::Receiver<String>,
}

impl FakeAcp {
    fn start(args: &[&str]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_farhelm-fixtures"))
            .arg("fake-acp")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the fake ACP agent");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { return };
                if sender.send(line).is_err() {
                    return;
                }
            }
        });
        FakeAcp {
            child,
            stdin,
            lines,
        }
    }

    /// Check for an early exit before writing so the failure identifies
    /// the agent's exit status instead of just reporting a broken pipe.
    fn send(&mut self, message: Value) {
        assert_eq!(self.child.try_wait().expect("check agent"), None);
        writeln!(self.stdin, "{message}").expect("write to the agent");
        self.stdin.flush().expect("flush");
    }

    fn line(&mut self) -> String {
        self.lines
            .recv_timeout(LINE_WAIT)
            .expect("the agent wrote a line in time")
    }

    fn message(&mut self) -> Value {
        let line = self.line();
        serde_json::from_str(&line).unwrap_or_else(|_| panic!("not JSON: {line}"))
    }

    /// Messages until the answer to request `id`, which is returned last.
    fn until_answer(&mut self, id: u64) -> Vec<Value> {
        let mut seen = Vec::new();
        loop {
            let message = self.message();
            let done = message["id"] == json!(id) && message.get("method").is_none();
            seen.push(message);
            if done {
                return seen;
            }
        }
    }

    fn open(&mut self) {
        self.send(json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize",
                          "params": { "protocolVersion": 1 } }));
        self.until_answer(0);
        self.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "session/new",
                          "params": { "cwd": "/tmp", "mcpServers": [] } }));
        self.until_answer(1);
    }

    fn prompt(&mut self, id: u64, text: &str) {
        self.send(
            json!({ "jsonrpc": "2.0", "id": id, "method": "session/prompt",
            "params": { "sessionId": "fake-session-1",
                        "prompt": [ { "type": "text", "text": text } ] } }),
        );
    }
}

impl Drop for FakeAcp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn texts(messages: &[Value]) -> Vec<String> {
    messages
        .iter()
        .filter(|m| m["params"]["update"]["sessionUpdate"] == "agent_message_chunk")
        .filter_map(|m| {
            m["params"]["update"]["content"]["text"]
                .as_str()
                .map(str::to_string)
        })
        .collect()
}

/// Mode must be discoverable by ID even when the effort menu is absent
/// and the positions of the remaining options change.
fn mode_option(report: &Value) -> &Value {
    report["configOptions"]
        .as_array()
        .expect("configuration menu")
        .iter()
        .find(|option| option["id"] == "mode")
        .expect("permission mode")
}

/// Why: tests of a client's startup (noise before the first message,
/// which continuation it picks) depend on what the agent advertises.
///
/// Specified: `--noise` lines come first and are not JSON; `initialize`
/// advertises load and resume unless switched off; `session/new` answers
/// with the configured session id and offers Auto through configuration alone.
#[test]
fn startup_noise_and_capabilities_follow_the_flags() {
    let mut agent = FakeAcp::start(&["--noise", "2", "--no-load"]);
    for _ in 0..2 {
        assert!(serde_json::from_str::<Value>(&agent.line()).is_err());
    }
    agent.send(json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {} }));
    let init = agent.message();
    assert_eq!(init["result"]["agentCapabilities"]["loadSession"], false);
    assert!(init["result"]["agentCapabilities"]["sessionCapabilities"]["resume"].is_object());
    agent.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "session/new", "params": {} }));
    let new = agent.message();
    assert_eq!(new["result"]["sessionId"], "fake-session-1");
    assert!(new["result"].get("modes").is_none());
    let mode = mode_option(&new["result"]);
    assert_eq!(mode["currentValue"], "default");
    assert!(
        mode["options"]
            .as_array()
            .expect("mode choices")
            .iter()
            .any(|choice| choice["value"] == "auto")
    );
}

/// Why: the permission tests need the agent to wait for the answer and
/// report exactly the option chosen.
///
/// Specified: `ask` sends a permission request, and after the client's
/// answer says `chose <optionId>` and ends the turn.
#[test]
fn ask_waits_for_the_answer_and_reports_it() {
    let mut agent = FakeAcp::start(&[]);
    agent.open();
    agent.prompt(2, "ask Run the tests");
    let request = agent.message();
    assert_eq!(request["method"], "session/request_permission");
    assert_eq!(request["params"]["toolCall"]["title"], "Run the tests");
    agent.send(json!({ "jsonrpc": "2.0", "id": request["id"],
        "result": { "outcome": { "outcome": "selected", "optionId": "always" } } }));
    let seen = agent.until_answer(2);
    assert_eq!(texts(&seen), ["chose always"]);
    assert_eq!(
        seen.last().expect("answer")["result"]["stopReason"],
        "end_turn"
    );
}

/// Why: the form tests judge the order a client shows fields in and what it
/// answered, so the agent has to send a form as written and report the
/// answer as received, and a client that never offered forms must not be
/// able to pass them.
///
/// Specified: `form` sends its JSON unchanged inside an `elicitation/create`
/// that names the conversation, says `form <action> <content>` once
/// answered and goes on with the turn. `session/cancel` ends the turn as
/// cancelled while it waits. For a client that offered no form mode it says
/// `form not offered` instead.
#[test]
fn form_is_sent_as_written_and_reports_its_answer() {
    let open = |capabilities: Value| {
        let mut agent = FakeAcp::start(&[]);
        agent.send(json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize",
            "params": { "protocolVersion": 1, "clientCapabilities": capabilities } }));
        agent.until_answer(0);
        agent.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "session/new", "params": {} }));
        agent.until_answer(1);
        agent
    };
    let script = r#"form {"message":"Which?","requestedSchema":{"z":1,"a":2}}"#;

    let mut agent = open(json!({ "elicitation": { "form": {} } }));
    agent.prompt(2, &format!("{script}\ntext after\n{script}"));
    let line = agent.line();
    assert_eq!(
        line,
        r#"{"jsonrpc":"2.0","id":"form-1","method":"elicitation/create","params":{"sessionId":"fake-session-1","mode":"form","message":"Which?","requestedSchema":{"z":1,"a":2}}}"#
    );
    agent.send(json!({ "jsonrpc": "2.0", "id": "form-1",
        "result": { "action": "accept", "content": { "z": "x" } } }));
    let said = [agent.message(), agent.message()];
    assert_eq!(texts(&said), [r#"form accept {"z":"x"}"#, "after"]);
    assert_eq!(agent.message()["id"], "form-2");
    agent.send(json!({ "jsonrpc": "2.0", "method": "session/cancel", "params": {} }));
    let seen = agent.until_answer(2);
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(seen[0]["result"]["stopReason"], "cancelled");

    let mut agent = open(json!({ "elicitation": { "form": null } }));
    agent.prompt(2, script);
    assert_eq!(texts(&agent.until_answer(2)), ["form not offered"]);
}

/// Why: cancel tests need a turn that runs until cancelled.
///
/// Specified: `slow` sends progress dots and a `session/cancel` ends the
/// turn with stop reason `cancelled`.
#[test]
fn slow_turns_end_on_cancel() {
    let mut agent = FakeAcp::start(&[]);
    agent.open();
    agent.prompt(2, "slow 60000");
    let dot = agent.message();
    assert_eq!(dot["params"]["update"]["content"]["text"], ".");
    agent.send(json!({ "jsonrpc": "2.0", "method": "session/cancel",
                       "params": { "sessionId": "fake-session-1" } }));
    let seen = agent.until_answer(2);
    assert_eq!(
        seen.last().expect("answer")["result"]["stopReason"],
        "cancelled"
    );
}

/// Why: the driver's mid-turn tests stand in for Antigravity, which ends
/// an open turn when a new prompt arrives and keeps that turn's background
/// commands running; the fake must do the same, on cue, for those tests to
/// show what a real session shows.
///
/// Specified: with `--prompt-mid-turn`, a prompt during a turn held on an
/// `await` gate the test never opens gets the open prompt answered
/// `end_turn` first, then runs; the open turn's
/// running command completes under the new turn before the new turn's
/// answer; the old turn sends nothing more (no second answer), so the
/// next prompt's turn holds only its own output.
#[test]
fn with_the_flag_a_prompt_mid_turn_ends_the_open_turn_and_carries_its_commands() {
    let dir = tempfile::tempdir().expect("a gate directory");
    let gate = dir.path().join("never-opened");
    let mut agent = FakeAcp::start(&["--prompt-mid-turn"]);
    agent.open();
    agent.prompt(2, &format!("run npm run dev\nawait {}", gate.display()));
    let started = agent.message();
    assert_eq!(started["params"]["update"]["sessionUpdate"], "tool_call");
    let call = started["params"]["update"]["toolCallId"].clone();
    assert!(!gate.exists(), "the open turn is still held");
    agent.prompt(3, "text hi");
    let seen = agent.until_answer(3);
    let first_answer = seen
        .iter()
        .position(|m| m["id"] == json!(2) && m.get("method").is_none())
        .expect("the open prompt is answered");
    assert_eq!(seen[first_answer]["result"]["stopReason"], "end_turn");
    let after = &seen[first_answer + 1..];
    assert_eq!(texts(after), ["hi"]);
    assert!(
        after.iter().any(
            |m| m["params"]["update"]["sessionUpdate"] == "tool_call_update"
                && m["params"]["update"]["toolCallId"] == call
                && m["params"]["update"]["status"] == "completed"
        ),
        "the carried command completes under the new turn: {after:?}"
    );
    assert_eq!(
        seen.last().expect("answer")["result"]["stopReason"],
        "end_turn"
    );

    agent.prompt(4, "text bye");
    let next = agent.until_answer(4);
    assert_eq!(texts(&next), ["bye"], "the old turn stays quiet: {next:?}");
    assert!(!next.iter().any(|m| m["id"] == json!(2)));
}

/// Why: Antigravity reports a command a cancel stopped as failed (its
/// harness part, R-7SXR6), including one a mid-turn prompt carried into the
/// cancelled turn. Before this was fixed the fake reported such commands
/// completed, so an end-to-end cancel test saw a stopped command shown as a
/// success and could not check what the client does with a real agent's
/// report.
///
/// Specified: with `--prompt-mid-turn`, a turn held on a closed `await`
/// gate with a running command is superseded by a prompt that starts its
/// own command and waits on the same gate; a `session/cancel` then ends the
/// new turn with stop reason `cancelled`, after a `failed` update for both
/// the carried command and the new turn's own, and no `completed` update
/// for either.
#[test]
fn a_cancel_reports_the_turns_running_and_carried_commands_failed() {
    let dir = tempfile::tempdir().expect("a gate directory");
    let gate = dir.path().join("never-opened");
    let mut agent = FakeAcp::start(&["--prompt-mid-turn"]);
    agent.open();
    agent.prompt(2, &format!("run npm run dev\nawait {}", gate.display()));
    let started = agent.message();
    assert_eq!(started["params"]["update"]["sessionUpdate"], "tool_call");
    let carried = started["params"]["update"]["toolCallId"].clone();
    agent.prompt(3, &format!("run make\nawait {}", gate.display()));
    // The superseded prompt's answer, then the new turn's own command.
    let mut seen = agent.until_answer(2);
    let own = loop {
        let message = agent.message();
        let update = &message["params"]["update"];
        let call = (update["sessionUpdate"] == "tool_call").then(|| update["toolCallId"].clone());
        seen.push(message);
        if let Some(call) = call {
            break call;
        }
    };
    assert_ne!(own, carried);
    assert!(!gate.exists(), "the new turn is still held");

    agent.send(json!({ "jsonrpc": "2.0", "method": "session/cancel",
                       "params": { "sessionId": "fake-session-1" } }));
    let ended = agent.until_answer(3);
    let status_of = |call: &Value| -> Vec<Value> {
        ended
            .iter()
            .filter(|m| {
                m["params"]["update"]["sessionUpdate"] == "tool_call_update"
                    && m["params"]["update"]["toolCallId"] == *call
            })
            .map(|m| m["params"]["update"]["status"].clone())
            .collect()
    };
    assert_eq!(status_of(&carried), [json!("failed")], "{ended:?}");
    assert_eq!(status_of(&own), [json!("failed")], "{ended:?}");
    assert_eq!(
        ended.last().expect("answer")["result"]["stopReason"],
        "cancelled"
    );
    assert!(
        !seen
            .iter()
            .chain(&ended)
            .any(|m| m["params"]["update"]["status"] == "completed"),
        "nothing completed: {seen:?} {ended:?}"
    );
}

/// Why: without the flag the fake keeps its older shape, which the other
/// direct agent tests were written against: a prompt during a turn runs
/// inside it and the open turn finishes afterwards on its own.
///
/// Specified: without `--prompt-mid-turn`, a prompt during a turn held on
/// an `await` gate is answered while the gate is still closed, and the open
/// turn is not; once the test opens the gate, the open turn completes its
/// own running command and is answered `end_turn`.
#[test]
fn without_the_flag_a_prompt_mid_turn_runs_inside_the_open_turn() {
    let dir = tempfile::tempdir().expect("a gate directory");
    let gate = dir.path().join("gate");
    let mut agent = FakeAcp::start(&[]);
    agent.open();
    agent.prompt(2, &format!("run make\nawait {}", gate.display()));
    let started = agent.message();
    assert_eq!(started["params"]["update"]["sessionUpdate"], "tool_call");
    let call = started["params"]["update"]["toolCallId"].clone();
    assert!(!gate.exists(), "the open turn is still held");
    agent.prompt(3, "text hi");
    let inner = agent.until_answer(3);
    assert!(
        !inner
            .iter()
            .any(|m| m["id"] == json!(2) && m.get("method").is_none()),
        "{inner:?}"
    );
    assert_eq!(texts(&inner), ["hi"]);
    std::fs::write(&gate, b"").expect("open the gate");
    let outer = agent.until_answer(2);
    assert!(
        outer
            .iter()
            .any(|m| m["params"]["update"]["toolCallId"] == call
                && m["params"]["update"]["status"] == "completed")
    );
    assert_eq!(
        outer.last().expect("answer")["result"]["stopReason"],
        "end_turn"
    );
}

/// Why: the transcript tests rely on each content directive's shape.
///
/// Specified: a prompt's lines run in order (text, an edit with a diff, a
/// plan, a mode switch); a prompt without directives is echoed; settings
/// changes are echoed back.
#[test]
fn directives_run_in_order_and_settings_echo() {
    let mut agent = FakeAcp::start(&[]);
    agent.open();
    agent.prompt(
        2,
        "text hello\nedit /tmp/a.rs\nplan one;two\nmode yolo\nunknown",
    );
    let seen = agent.until_answer(2);
    let kinds: Vec<&str> = seen
        .iter()
        .filter_map(|m| m["params"]["update"]["sessionUpdate"].as_str())
        .collect();
    assert_eq!(
        kinds,
        [
            "agent_message_chunk",
            "tool_call",
            "tool_call_update",
            "plan",
            "config_option_update",
            "fake_future_update"
        ]
    );
    assert_eq!(seen[1]["params"]["update"]["content"][0]["type"], "diff");
    assert_eq!(
        mode_option(&seen[4]["params"]["update"])["currentValue"],
        "yolo"
    );
    agent.prompt(3, "just a question");
    assert_eq!(texts(&agent.until_answer(3)), ["echo: just a question"]);
    agent.send(
        json!({ "jsonrpc": "2.0", "id": 4, "method": "session/set_config_option",
                       "params": { "sessionId": "fake-session-1", "configId": "model", "value": "pro" } }),
    );
    let reply = agent.message();
    assert_eq!(reply["result"]["configOptions"][0]["currentValue"], "pro");
    assert_eq!(mode_option(&reply["result"])["currentValue"], "yolo");
}

/// Why: the `/clear` tests tell a fresh conversation from the old one by
/// its id, and see whether the client set the launch's settings again only
/// if the fresh conversation does not keep the old one's.
///
/// Specified: a second `session/new` answers `<session-id>-2`, with the
/// model and mode back at their defaults. The client sees a mode update
/// before the reply confirming its switch in the first conversation.
/// Until Farhelm commits the clear, it can still need that conversation.
/// A prompt addressed to it must find its own settings intact.
#[test]
fn a_second_session_new_is_a_fresh_conversation() {
    let mut agent = FakeAcp::start(&[]);
    agent.open();
    agent.send(
        json!({ "jsonrpc": "2.0", "id": 2, "method": "session/set_config_option",
                       "params": { "sessionId": "fake-session-1", "configId": "model", "value": "pro" } }),
    );
    assert_eq!(
        agent.message()["result"]["configOptions"][0]["currentValue"],
        "pro"
    );
    agent.send(
        json!({ "jsonrpc": "2.0", "id": 3, "method": "session/set_config_option",
                       "params": { "sessionId": "fake-session-1", "configId": "mode", "value": "auto" } }),
    );
    let notification = agent.message();
    assert_eq!(notification["method"], "session/update");
    let update = &notification["params"]["update"];
    assert_eq!(update["sessionUpdate"], "config_option_update");
    assert_eq!(mode_option(update)["currentValue"], "auto");
    let reply = agent.message();
    assert_eq!(reply["id"], 3);
    assert_eq!(reply["result"]["configOptions"], update["configOptions"]);
    assert_eq!(reply["result"]["configOptions"][0]["currentValue"], "pro");
    agent.send(json!({ "jsonrpc": "2.0", "id": 4, "method": "session/new", "params": {} }));
    let new = agent.message();
    assert_eq!(new["result"]["sessionId"], "fake-session-1-2");
    assert_eq!(new["result"]["configOptions"][0]["currentValue"], "flash");
    assert_eq!(mode_option(&new["result"])["currentValue"], "default");
    agent.prompt(5, "settings");
    let seen = agent.until_answer(5);
    assert_eq!(seen[0]["params"]["sessionId"], "fake-session-1");
    assert_eq!(texts(&seen), ["auto pro low"]);
}

/// Why: a process started by Restart resumes or loads the conversation it
/// was launched with and opens none, so a `/clear` there must still name a
/// fresh conversation. Answering the resumed id instead is a clear the
/// client refuses (direct-agent R-BWGME), which would make every Restart
/// then `/clear` test fail for a reason no real agent shares.
///
/// Resume and load both offer Guarded the same mode option as a fresh
/// start. After `session/resume` or `session/load` of `--session-id`,
/// `session/new` answers `<session-id>-2`; after one of `<session-id>-2`
/// (a Restart following a `/clear`), it answers `<session-id>-3`, never the
/// `--session-id` an earlier process opened and the user cleared away.
#[test]
fn session_new_never_answers_a_resumed_or_loaded_id() {
    for method in ["session/resume", "session/load"] {
        for (resumed, fresh) in [
            ("fake-session-1", "fake-session-1-2"),
            ("fake-session-1-2", "fake-session-1-3"),
        ] {
            let mut agent = FakeAcp::start(&[]);
            agent.send(json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize",
                               "params": { "protocolVersion": 1 } }));
            agent.until_answer(0);
            agent.send(json!({ "jsonrpc": "2.0", "id": 1, "method": method,
                               "params": { "sessionId": resumed } }));
            let opened = agent.until_answer(1).pop().expect("opening reply");
            assert_eq!(mode_option(&opened["result"])["currentValue"], "default");
            assert!(opened["result"].get("modes").is_none());
            agent.send(json!({ "jsonrpc": "2.0", "id": 2, "method": "session/new", "params": {} }));
            let new = agent.until_answer(2).pop().expect("the answer");
            assert_eq!(new["result"]["sessionId"], fresh, "{method} of {resumed}");
        }
    }
}

/// Why: crash tests need the agent to die on cue with a chosen status.
///
/// Specified: `crash <code>` exits with that code.
#[test]
fn crash_exits_with_its_code() {
    let mut agent = FakeAcp::start(&[]);
    agent.open();
    agent.prompt(2, "crash 7");
    let status = agent.child.wait().expect("exits");
    assert_eq!(status.code(), Some(7));
}
