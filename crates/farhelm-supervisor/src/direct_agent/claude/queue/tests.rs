//! Prompts sent while Claude works. The replayed runs are what Claude Code
//! 2.1.354 did behind the v5 adapter, with a stand-in for the model. The
//! other tests put the driver in states those runs can't reach.

use super::super::{
    compact::tests::{adopt_with, ready},
    tests::{approve, root_write, send, step},
};
use super::*;
use crate::direct_agent::driver::{DirectAgentDriver, UnreadWait};
use crate::direct_agent::prompts::{PromptRecord, PromptState};
use farhelm_proto::direct_agent::PromptIntent as Intent;
use serde_json::json;
use std::collections::HashMap;

/// A driver in a conversation with one open turn, which [`Self::prompt`]
/// started as `W`. It remembers the message ID of every prompt it sent, so
/// that tests can name prompts the way Claude does.
struct Live {
    plan: LaunchPlan,
    q: Query,
    sdk: HashMap<String, String>,
    /// What the runtime would have on record about the prompts sent.
    record: PromptRecord,
    /// Adopt the driver from its saved state before every step.
    adopts: bool,
}

impl Live {
    /// An idle conversation behind this adapter version.
    fn idle(version: u8) -> Self {
        let (plan, q) = ready(version);
        let record = PromptRecord::new(q.prompt_ledger());
        Self {
            plan,
            q,
            sdk: HashMap::new(),
            record,
            adopts: false,
        }
    }

    fn working(version: u8) -> Self {
        let mut live = Self::idle(version);
        assert_eq!(live.prompt("W"), ["send W", "W", "turn 1"]);
        live
    }

    /// What the step did, in words: writes first, then what viewers see.
    /// Leaves out the reading of the context size after each turn.
    fn told(&mut self, out: Effects) -> Vec<String> {
        let mut told = Vec::new();
        for write in &out.outbound {
            let sent: Value = serde_json::from_slice(&write.bytes).unwrap();
            let op = sent["op"].as_str().unwrap();
            told.push(match op {
                "send" => {
                    let ids: Vec<_> = write
                        .prompt_id
                        .iter()
                        .chain(&write.joined)
                        .cloned()
                        .collect();
                    for id in &ids {
                        let sdk = sent["id"].as_str().unwrap().to_owned();
                        self.sdk.insert(id.clone(), sdk);
                        self.record.accept(id.clone(), 0);
                        self.record.change(id, PromptState::Sent, 0);
                    }
                    format!("send {}", ids.join("+"))
                }
                "background" => format!("move {}", sent["ids"]),
                "summary" => continue,
                op => op.to_owned(),
            });
        }
        told.extend(out.events.iter().filter_map(|event| {
            Some(match event {
                Event::QueueUpdated { prompts, .. } => {
                    let names = prompts.iter().map(|prompt| {
                        let handed = prompt.wait.is_some_and(|w| w.on == WaitsOn::CurrentStep);
                        format!("{}{}", prompt.prompt_id, if handed { "*" } else { "" })
                    });
                    format!("waiting [{}]", names.collect::<Vec<_>>().join(" "))
                }
                Event::UserPrompt { prompt_id, .. } => prompt_id.clone().unwrap(),
                Event::TurnStarted { turn, .. } => format!("turn {turn}"),
                Event::TurnFinished { stop_reason, .. } => format!("end {stop_reason:?}"),
                Event::AssistantTextDelta { text, .. } => format!("reply {text}"),
                Event::ToolCallStarted { .. } => "tool".into(),
                Event::Notice { text, .. } => text.clone(),
                _ => return None,
            })
        }));
        for id in &out.read_prompts {
            self.record.read(id);
            told.push(format!("read {id}"));
        }
        for (prompt, _) in &out.dropped_prompts {
            told.push(format!("dropped {}", prompt.prompt_id));
        }
        for prompt in &out.abandoned_prompts {
            told.push(format!("in doubt {}", prompt.prompt_id));
        }
        told
    }

    fn before_step(&mut self) {
        if self.adopts {
            self.q = adopt_with(&self.plan, &self.q, &self.record);
        }
    }

    fn input(&mut self, input: Input) -> Result<Vec<String>, String> {
        self.before_step();
        let mut out = Effects::observed(30);
        self.q.input(input, 30, &mut out)?;
        Ok(self.told(out))
    }

    fn prompt(&mut self, id: &str) -> Vec<String> {
        self.input(send(id)).expect("accepted")
    }

    fn queue_for_next_turn(&mut self, id: &str) -> Vec<String> {
        let mut input = send(id);
        let Input::SendPrompt { intent, .. } = &mut input else {
            unreachable!()
        };
        *intent = Intent::Queue;
        self.input(input).expect("accepted")
    }

    fn escape(&mut self) -> Vec<String> {
        let turn = self.q.turns.active().expect("an open turn").turn;
        self.input(Input::Stop {
            target: StopTarget::Turn { turn },
        })
        .expect("accepted")
    }

    /// One line from the adapter. `<name>` stands for the message ID of a
    /// prompt, and `<SESSION>` and `<CWD>` for this conversation's.
    fn frame(&mut self, frame: &Value) -> Vec<String> {
        self.before_step();
        let mut text = frame.to_string();
        for (id, sdk) in &self.sdk {
            text = text.replace(&format!("<{id}>"), sdk);
        }
        text = text
            .replace("<SESSION>", &self.q.session)
            .replace("<CWD>", &self.plan.cwd);
        let out = step(
            &mut self.q,
            &self.plan,
            serde_json::from_str(&text).unwrap(),
        );
        assert_eq!(self.q.failure, None);
        self.told(out)
    }

    fn event(&mut self, mut event: Value) -> Vec<String> {
        event["session_id"] = json!("<SESSION>");
        self.frame(&json!({"type":"event","event":event}))
    }

    /// Claude repeats the message at the moment it reads it.
    fn repeats(&mut self, id: &str) -> Vec<String> {
        self.event(json!({"type":"user","uuid":format!("<{id}>"),"isReplay":true,"blocks":[]}))
    }

    /// The end of a turn that answered these messages.
    fn result(&mut self, index: u64, ids: &[&str]) -> Vec<String> {
        let ids: Vec<_> = ids.iter().map(|id| format!("<{id}>")).collect();
        self.event(
            json!({"type":"result","uuid":"r","subtype":"success","is_error":false,
            "result_index":index,"queued_turn_count":0,
            "user_message_uuid":ids.last(),"user_message_uuids":ids}),
        )
    }

    /// Start a tool of Claude's own, as opposed to a subagent's.
    fn tool(&mut self, name: &str, id: &str) -> Vec<String> {
        self.event(json!({"type":"assistant","uuid":id,"message_id":id,
            "blocks":[{"type":"tool_use","id":id,"name":name,"input":{}}]}))
    }

    /// Replay a captured run, with or without a new supervisor taking over
    /// before every step. Both must do the same.
    fn replay(run: &str) -> Vec<String> {
        let logs = [false, true].map(|adopts| {
            let mut live = Self::idle(STEERS);
            live.adopts = adopts;
            let mut log = Vec::new();
            for line in run.lines() {
                let line: Value = serde_json::from_str(line).unwrap();
                log.extend(if let Some(id) = line["send"].as_str() {
                    live.prompt(id)
                } else if line["escape"] == true {
                    live.escape()
                } else {
                    live.frame(&line)
                });
            }
            assert!(live.q.available() && live.q.listing().is_empty());
            log
        });
        assert_eq!(logs[0], logs[1]);
        logs.into_iter().next().unwrap()
    }
}

/// Why: R-S4ME6. Messages sent during a long command used to wait until it
/// and the whole turn ended. Claude must get them at once, and the
/// conversation must show them where Claude read them.
///
/// Specified, for a captured run with two messages during a `sleep`: each
/// goes out as it is sent, and the command is asked to move to the
/// background. Both read as waiting for the current step until Claude
/// repeats them, then get their rows in the same turn, ahead of the reply.
/// The command's end later starts a turn of Claude's own.
#[farhelm_testtrace::test]
fn messages_during_a_command_join_its_turn() {
    let run = include_str!("../../../../tests/fixtures/claude-mid-turn/command.jsonl");
    assert_eq!(
        Live::replay(run),
        [
            "send W",
            "W",
            "turn 1",
            "read W",
            "tool",
            "send A",
            r#"move ["toolu_2_0"]"#,
            "waiting [A*]",
            "send B",
            r#"move ["toolu_2_0"]"#,
            "waiting [A* B*]",
            "waiting [B*]",
            "A",
            "read A",
            "waiting []",
            "B",
            "read B",
            "reply ok",
            "end EndTurn",
            "turn 2",
            "reply ok",
            "end EndTurn",
        ]
    );
}

/// Why: Claude refuses to move a command in its first seconds. A message
/// sent then would wait for the whole command after all.
///
/// Specified, for a captured run with messages half a second into a command:
/// when Claude announces the command as a task, it is asked again.
#[farhelm_testtrace::test]
fn a_command_that_just_started_moves_as_soon_as_it_can() {
    let run = include_str!("../../../../tests/fixtures/claude-mid-turn/early.jsonl");
    let log = Live::replay(run);
    let asked = |entry: &&String| entry.starts_with("move ");
    assert_eq!(log.iter().filter(asked).count(), 3, "{log:?}");
    let sent = log.iter().position(|entry| entry == "send B").unwrap();
    assert_eq!(
        log[sent..sent + 4],
        [
            "send B",
            r#"move ["toolu_2_0"]"#,
            "waiting [A* B*]",
            r#"move ["toolu_2_0"]"#
        ]
    );
}

/// Why: Claude Code keeps the messages it has across an interrupt and goes
/// on with them. The user has to see that as the new turn it is, and not as
/// a warning about work that may continue.
///
/// Specified, for a captured run with Escape right after two messages: the
/// interrupted turn ends, and the next one opens with the first message in
/// the same step. The second gets its row in that turn when Claude reads
/// it.
#[farhelm_testtrace::test]
fn after_an_interrupt_claude_goes_on_with_what_it_has() {
    let run = include_str!("../../../../tests/fixtures/claude-mid-turn/escape.jsonl");
    let log = Live::replay(run);
    let escape = log.iter().position(|entry| entry == "interrupt").unwrap();
    assert_eq!(
        log[escape..],
        [
            "interrupt",
            "end Cancelled",
            "waiting [B*]",
            "A",
            "turn 2",
            "waiting []",
            "B",
            "read B",
            "read A",
            "reply ok",
            "end EndTurn",
            "turn 3",
            "reply ok",
            "end EndTurn",
        ]
    );
}

/// Why: a hook can block a message in the middle of a turn. It would wait
/// forever if only a read could settle it, and the user would never learn
/// what happened.
///
/// Specified, for a captured run whose hook blocks the first of two
/// messages: it gets its row with the hook's words under it, and the turn
/// goes on with the second.
#[farhelm_testtrace::test]
fn a_hook_blocks_one_message_of_a_turn() {
    let run = include_str!("../../../../tests/fixtures/claude-mid-turn/blocked.jsonl");
    let log = Live::replay(run);
    let row = log.iter().position(|entry| entry == "A").unwrap();
    assert!(
        log[row + 1].starts_with("Blocked by a Claude hook: ")
            && log[row + 1].ends_with("Not today."),
        "{log:?}"
    );
    assert_eq!(
        log[row + 2..row + 8],
        [
            "read A",
            "waiting []",
            "B",
            "read B",
            "reply ok",
            "end EndTurn"
        ]
    );
}

/// Why: R-S4ME6 and R-ACCKR. Ctrl+Enter asks for a new turn, and a message
/// from another agent can't share one with the user's. Neither may keep the
/// user's next ordinary message from reaching Claude.
///
/// Specified: both wait for the turn to end while a message sent after them
/// goes straight out. At the end Claude gets the user's first, then the
/// other agent's in a turn of its own.
#[farhelm_testtrace::test]
fn what_needs_its_own_turn_waits_without_blocking_the_rest() {
    let mut live = Live::working(STEERS);
    assert_eq!(live.queue_for_next_turn("later"), ["waiting [later]"]);
    let mut input = send("agent");
    let Input::SendPrompt { synthetic, .. } = &mut input else {
        unreachable!()
    };
    *synthetic = true;
    assert_eq!(live.input(input).unwrap(), ["waiting [later agent]"]);
    assert_eq!(
        live.prompt("now"),
        ["send now", "waiting [now* later agent]"]
    );
    for id in ["later", "agent"] {
        assert_eq!(live.q.prompt_wait(id), Some(WaitsOn::TurnEnd), "{id}");
    }
    assert_eq!(live.q.prompt_wait("now"), Some(WaitsOn::CurrentStep));
    assert_eq!(
        live.repeats("now"),
        ["waiting [later agent]", "now", "read now"]
    );
    assert_eq!(
        live.result(0, &["W", "now"]),
        [
            "send later",
            "end EndTurn",
            "waiting [agent]",
            "later",
            "turn 2",
            "read W",
        ]
    );
    assert_eq!(
        live.result(1, &["later"]),
        [
            "send agent",
            "end EndTurn",
            "waiting []",
            "agent",
            "turn 3",
            "read later"
        ]
    );
}

/// Why: while Claude asks for permission it reads nothing, so a message
/// handed over then would only lose its take-back.
///
/// Specified: a message sent during the request stays in the queue, where
/// it can be taken back, and doesn't read as waiting for the turn. The
/// answer releases the rest in one message.
#[farhelm_testtrace::test]
fn a_message_waits_here_while_claude_asks() {
    let mut live = Live::working(STEERS);
    // Until the host has written the turn's prompt, nothing can be asked.
    live.q.on_prompt_written("W", None);
    live.tool("Write", "same");
    live.frame(&root_write(1));
    let request = live.q.view().pending_permissions[0].request_id.clone();
    for (id, listed) in [
        ("gone", "waiting [gone]"),
        ("one", "waiting [gone one]"),
        ("two", "waiting [gone one two]"),
    ] {
        assert_eq!(live.prompt(id), [listed]);
        assert_eq!(live.q.prompt_wait(id), None);
    }
    let taken = live.input(Input::Stop {
        target: StopTarget::Queued {
            prompt_id: "gone".into(),
        },
    });
    assert_eq!(taken.unwrap(), ["waiting [one two]"]);
    live.input(approve(&request)).unwrap();
    // The runtime comes back for the queue as soon as the answer is out.
    assert!(live.q.releasable());
    assert_eq!(live.q.deadline(), Some(0));
    let mut out = Effects::observed(31);
    live.q.expire(31, &mut out);
    assert_eq!(live.told(out), ["send one+two", "waiting [one* two*]"]);
}

/// Why: Claude can finish just as a message goes out. It then starts on the
/// message by itself, and there has to be a turn for that, which the user
/// can see and stop.
///
/// Specified: when a turn ends without naming a message Claude has, the next
/// turn opens with it in the same step, and what waits in the queue stays
/// behind it. A stop that names the message interrupts that turn.
#[farhelm_testtrace::test]
fn a_message_claude_missed_opens_the_next_turn() {
    let mut live = Live::working(STEERS);
    live.prompt("A");
    live.queue_for_next_turn("later");
    assert_eq!(
        live.result(0, &["W"]),
        ["end EndTurn", "waiting [later]", "A", "turn 2", "read W"]
    );
    assert_eq!(
        live.q.unread_wait("A"),
        Some(UnreadWait::SinceTurn(Some(30)))
    );
    let stop = live.input(Input::Stop {
        target: StopTarget::Prompt {
            prompt_id: "A".into(),
            if_waiting: Some(IfWaiting::TakeBack),
        },
    });
    assert_eq!(stop.unwrap(), ["interrupt"]);
}

/// Why: a take-back that looks as if it worked would be worse than none.
/// Claude has the message and may act on it.
///
/// Specified: taking back a message that Claude has changes nothing. A stop
/// naming it interrupts the open turn, before and after Claude reads it.
#[farhelm_testtrace::test]
fn a_message_claude_has_cannot_be_taken_back() {
    for read in [false, true] {
        let mut live = Live::working(STEERS);
        live.prompt("A");
        if read {
            live.repeats("A");
        }
        let queued = StopTarget::Queued {
            prompt_id: "A".into(),
        };
        assert!(
            live.input(Input::Stop { target: queued })
                .unwrap()
                .is_empty()
        );
        let target = StopTarget::Prompt {
            prompt_id: "A".into(),
            if_waiting: Some(IfWaiting::TakeBack),
        };
        assert_eq!(live.input(Input::Stop { target }).unwrap(), ["interrupt"]);
    }
}

/// Why: once the user pressed Escape the turn takes nothing more, and a
/// message sent into it could end up in the interrupt's way.
///
/// Specified: a message sent between an interrupt and the end of the turn
/// stays in the queue and opens the next turn.
#[farhelm_testtrace::test]
fn a_message_after_escape_opens_the_next_turn() {
    let mut live = Live::working(STEERS);
    assert_eq!(live.escape(), ["interrupt"]);
    assert_eq!(live.prompt("A"), ["waiting [A]"]);
    assert_eq!(live.q.prompt_wait("A"), Some(WaitsOn::TurnEnd));
    live.frame(&json!({"type":"interrupt","queued":[],"failed":false}));
    let ended = live.result(0, &["W"]);
    assert!(
        ended.contains(&"send A".into()) && ended.contains(&"turn 2".into()),
        "{ended:?}"
    );
}

/// Why: R-S4ME6. An adapter that started before this one knows neither the
/// repeats nor how to move a command. Its session keeps running after an
/// update, and has to go on as it did.
///
/// Specified: on v4 a message sent during a turn waits for the turn to end,
/// and one addressed to the turn is refused.
#[farhelm_testtrace::test]
fn an_older_adapter_keeps_messages_until_the_turn_ends() {
    let mut live = Live::working(4);
    live.tool("Bash", "t");
    assert_eq!(live.prompt("A"), ["waiting [A]"]);
    assert_eq!(live.q.prompt_wait("A"), Some(WaitsOn::TurnEnd));
    let mut input = send("B");
    let Input::SendPrompt { steer_turn, .. } = &mut input else {
        unreachable!()
    };
    *steer_turn = Some(1);
    assert!(live.input(input).is_err());
    let ended = live.result(0, &["W"]);
    assert!(ended.contains(&"send A".into()), "{ended:?}");
}

/// Why: moving the wrong thing would be worse than waiting. A subagent's own
/// command is no reason for the turn to wait, and can carry the ID of one
/// that is. A file edit can't move at all.
///
/// Specified: with a command, a subagent, an edit and a question open, a
/// message asks for the first two, newest first. Later a task of a subagent
/// under the same ID asks for nothing, and neither does any task once Claude
/// has read the message.
#[farhelm_testtrace::test]
fn only_claudes_own_commands_and_subagents_move() {
    let mut live = Live::working(STEERS);
    for (name, id) in [("Bash", "sh"), ("Write", "edit"), ("Agent", "sub")] {
        assert_eq!(live.tool(name, id), ["tool"]);
    }
    assert_eq!(
        live.prompt("A"),
        ["send A", r#"move ["sub","sh"]"#, "waiting [A*]"]
    );
    let started = |parent: Value| {
        json!({"type":"system","subtype":"task_started","task_id":"t","run_id":"1",
            "task_type":"local_bash","tool_use_id":"sh","parent_task_id":parent,
            "is_backgrounded":false,"uuid":"s"})
    };
    assert!(live.event(started(json!("child"))).is_empty());
    assert_eq!(live.event(started(Value::Null)), [r#"move ["sh"]"#]);
    live.repeats("A");
    assert!(live.event(started(Value::Null)).is_empty());
}

/// Why: the queue's limit protects the saved state, which also has to hold
/// what Claude hasn't read. Sending at once must not open a way around it.
///
/// Specified: messages Claude hasn't read and those in the queue share the
/// limit of sixteen. The seventeenth is refused and leaves nothing behind.
#[farhelm_testtrace::test]
fn unread_messages_count_toward_the_queue() {
    let mut live = Live::working(STEERS);
    for n in 0..DIRECT_AGENT_MAX_QUEUED_PROMPTS / 2 {
        live.prompt(&format!("now{n}"));
        live.queue_for_next_turn(&format!("later{n}"));
    }
    assert_eq!(live.q.listing().len(), DIRECT_AGENT_MAX_QUEUED_PROMPTS);
    assert!(live.input(send("over")).is_err());
    assert_eq!(live.q.listing().len(), DIRECT_AGENT_MAX_QUEUED_PROMPTS);
    live.repeats("now0");
    assert_eq!(live.prompt("over")[0], "send over");
}

/// Why: a message the host couldn't pass on must not take the turn with it,
/// and the app must not show it as waiting for ever. When the session ends,
/// what Claude might still have read is a different loss from what never
/// left.
///
/// Specified: losing the write of an unread message leaves the turn open and
/// publishes the list without it. At the session's end an unread message is
/// in doubt and a queued one is dropped.
#[farhelm_testtrace::test]
fn a_lost_message_leaves_the_turn_alone() {
    let mut live = Live::working(STEERS);
    live.q.on_prompt_written("W", None);
    live.prompt("lost");
    live.prompt("A");
    live.queue_for_next_turn("later");
    let mut out = Effects::observed(31);
    live.q.on_prompt_lost("lost", 31, &mut out);
    assert_eq!(live.told(out), ["waiting [A* later]"]);
    assert_eq!(live.q.turns.active().map(|turn| turn.turn), Some(1));
    let mut out = Effects::observed(32);
    live.q.on_end(
        crate::direct_agent::driver::SessionEnd::AgentEnded,
        32,
        &mut out,
    );
    let told = live.told(out);
    for expected in ["waiting []", "dropped later", "in doubt A"] {
        assert!(told.contains(&expected.into()), "{expected}: {told:?}");
    }
}

/// Why: R-AE47K. The saved state is the only copy of an unread message. A
/// state that disagrees with itself could put it in the conversation twice
/// or lose it.
///
/// Specified: a state is refused when an unread message's ID differs from
/// its prompt's, when no turn is open for it, when it is one that needs a
/// turn of its own, and when an older adapter claims to have it.
#[farhelm_testtrace::test]
fn an_inconsistent_unread_message_is_refused() {
    let mut live = Live::working(STEERS);
    live.prompt("A");
    let good = live.q.save();
    let refused = |change: fn(&mut Value)| {
        let mut saved = good.clone();
        change(&mut saved);
        let Ok(q) = Query::restore(saved) else {
            return true;
        };
        q.turns.validate(q.adapter_version, &live.record).is_err()
    };
    assert!(!refused(|_| ()), "premise: {good}");
    assert!(refused(
        |q| q["turns"]["inputs"]["unread"][1]["handed"]["prompts"][0]["prompt_id"] = json!("B")
    ));
    assert!(refused(
        |q| q["turns"]["inputs"]["unread"][1]["handed"]["prompts"][0]["synthetic"] = json!(true)
    ));
    assert!(refused(
        |q| q["turns"]["inputs"]["unread"][1]["handed"]["prompts"][0]["intent"] = json!("queue")
    ));
    assert!(refused(|q| q["turns"]["open"] = Value::Null));
    assert!(refused(|q| q["adapter_version"] = json!(4)));
}
