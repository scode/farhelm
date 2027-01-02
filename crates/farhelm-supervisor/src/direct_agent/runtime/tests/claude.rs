//! Exercise the running adapter's journal across supervisor replacements.
//! A new process or a second command would make a successful result suspect.

use super::*;
use crate::direct_agent::claude::tests::installation;
use farhelm_proto::direct_agent::{CompactStatus, ContextSource};
use serde_json::{Value, json};

/// Until the host accepts the write, adoption must preserve its exact
/// UUID and bytes. After acceptance it must never repeat the command.
#[test]
fn adoption_preserves_the_assigned_compact() {
    let (core, start, bytes) = assigned_compact();
    crate::direct_agent::claude::tests::check_assigned(core, start, bytes, DriverPhase::Ready);
}

/// Stop just before handoff so tests can choose whether the host
/// has written the request and which replies were already journaled.
fn assigned_compact() -> (Core, u64, Vec<u8>) {
    let mut core = crate::direct_agent::claude::tests::ready_for_compact();
    let run = farhelm_proto::FailedRun::Id([1; 16]);
    core.run_id = Some(run);
    core.on_viewer_input(
        DirectAgentInput::Compact {
            request_id: "choice".into(),
            run,
            conversation: 0,
        },
        30,
    )
    .unwrap();
    assert!(core.assign(1024));
    let (start, bytes) = core.next_unsent().unwrap();
    let line: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(line["op"], "compact");
    (core, start, bytes)
}

/// A real autonomous reply can arrive before the adapter sees Compact.
/// Retire local bytes, keep any host-owned bytes adoptable, and never
/// let the adapter's subsequent refusal close the new turn.
#[test]
fn autonomous_reply_overtakes_compact_handoff() {
    for stage in ["unassigned", "assigned", "sent"] {
        let (mut core, start, bytes) = assigned_compact();
        let command: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(command["reply_sequence"], 0);
        let sent = stage == "sent";
        if sent {
            core.mark_sent(start);
        } else if stage == "unassigned" {
            core.intents
                .front_mut()
                .unwrap()
                .unassign(core.driver.as_mut());
        }
        let reply = agent_line(json!({"v":5,"type":"event","event":{
            "type":"assistant","session_id":command["session"],"uuid":"first","message_id":"reply",
            "blocks":[{"type":"text","text":"autonomous work"}]}}));
        stdout(&mut core, &reply, 40);
        assert!(core.driver.view().turn.is_some());
        let saved = checkpoint::decode(&checkpoint::encode(core.checkpoint_body())).unwrap();
        assert_eq!(saved.intents.len(), usize::from(sent));
        let (driver, protocol) = crate::direct_agent::restore_driver(
            AgentKind::ClaudeDirect,
            &saved.protocol,
            saved.driver.clone(),
        )
        .unwrap();
        let mut core = Core::restore(saved, core.offset(), driver, protocol).unwrap();
        let written = if sent {
            start + bytes.len() as u64
        } else {
            start
        };
        let mut info = checkpoint::tests::info(written, written, StdinState::Open);
        info.end = core.offset();
        info.checkpoint_offset = info.end;
        core.reconcile(&info);
        if sent {
            let refusal = agent_line(json!({"v":5,"type":"compact_refused","id":command["id"]}));
            stdout(&mut core, &refusal, 41);
        }
        assert!(!core.waits_to_send());
        let view = core.driver.view();
        assert_eq!(view.meta.compact.unwrap().status, CompactStatus::Failed);
        assert!(view.turn.is_some());
        assert!(core.transcript.events().any(|event| matches!(event,
            DirectAgentOutput::AssistantTextDelta {text, ..} if text == "autonomous work")));
        let result = agent_line(json!({"v":5,"type":"event","event":{
            "type":"result","session_id":command["session"],"subtype":"success","is_error":false,
            "origin":"task-notification","result_index":0,"queued_turn_count":0}}));
        stdout(&mut core, &result, 42);
        assert!(core.driver.view().turn.is_none());
        assert!(core.assign(written));
        let (_, read) = core.next_unsent().unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&read).unwrap()["op"],
            "summary"
        );
    }
}

/// Losing command support between selection and dispatch can change
/// both the outcome and the menu without Claude ever starting work.
#[test]
fn a_compact_refusal_does_not_date_activity() {
    let (mut core, start, bytes) = assigned_compact();
    let command: Value = serde_json::from_slice(&bytes).unwrap();
    core.acknowledged(start + bytes.len() as u64, InputOutcome::Written);
    let refusal = agent_line(json!({"v":5,"type":"compact_refused","id":command["id"]}));
    stdout(&mut core, &refusal, 40);
    assert_eq!(
        core.driver.view().meta.compact.unwrap().status,
        CompactStatus::Failed
    );
    assert_eq!(core.last_activity_ms, 0);
}

/// The editor stays busy through the passive read. Last active must
/// still reflect the command result, including one read on replay.
#[test]
fn claude_compact_dates_the_result_before_the_passive_summary() {
    for replay in [false, true] {
        let (mut core, start, bytes) = assigned_compact();
        let command: Value = serde_json::from_slice(&bytes).unwrap();
        let written = start + bytes.len() as u64;
        core.acknowledged(written, InputOutcome::Written);
        let started = agent_line(json!({"v":5,"type":"compact_started","id":command["id"]}));
        let boundary = agent_line(json!({"v":5,"type":"event","event":{
            "type":"system","session_id":command["session"],"subtype":"compact_boundary",
            "trigger":"manual","uuid":"127a7038-8738-46c5-87fc-a4df0e4795c2"}}));
        let result = agent_line(json!({"v":5,"type":"event","event":{
            "type":"result","session_id":command["session"],"subtype":"success",
            "local_command":"compact","result_index":0,"queued_turn_count":0,
            "user_message_uuid":command["id"],"is_error":false}}));
        let mut info = checkpoint::tests::info(written, written, StdinState::Open);
        if replay {
            info.end = (started.len() + boundary.len() + result.len()) as u64;
        }
        core.reconcile(&info);
        stdout(&mut core, &started, 35);
        assert_eq!(core.last_activity_ms, 0);
        stdout(&mut core, &boundary, 40);
        assert_eq!(core.last_activity_ms, if replay { 0 } else { 40 });
        stdout(&mut core, &result, 50);
        assert_eq!(core.last_activity_ms, 50);
        assert!(core.driver.view().meta.compacting());
        assert!(core.assign(written));
        let (_, bytes) = core.next_unsent().unwrap();
        let read: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(read["op"], "summary");
        core.acknowledged(written + bytes.len() as u64, InputOutcome::Written);
        let summary = agent_line(json!({"v":5,"type":"summary","id":read["id"],
            "model":"m","totalTokens":8743,"rawMaxTokens":400000}));
        stdout(&mut core, &summary, 60);
        assert_eq!(core.driver.view().meta.context.unwrap().used, 8743);
        assert_eq!(core.last_activity_ms, 50);
    }
}

/// Pause inside a different line at each boundary. Observing its prefix
/// in the core proves the peer reached that phase and the runtime has
/// consumed all preceding evidence. Leave any extra input off the log
/// so even an extra write after the last summary fails the offset check.
const PEER: &str = r#"
mkfifo go || exit 1
exec 3<>go
receive() {
    IFS= read -r line || exit 1
    printf '%s\n' "$line" >>commands
    case "$line" in *'"op":"'"$1"'"'*) ;; *) exit 1 ;; esac
    id=$(printf '%s' "$line" | sed -n 's/.*"id":"\([^"]*\)".*/\1/p')
}
pause_reply() {
    printf '%s' "$1"
    IFS= read -r signal <&3 || exit 1
}
receive load
echo '{"v":5,"type":"loaded","version":"0.3.354","session":"019435b7-ae5c-7be2-b081-dc2e37731aa7","cwd":"/home/user/project"}'
receive open
session=$(printf '%s' "$line" | sed -n 's/.*"resume":"\([^"]*\)".*/\1/p')
echo '{"v":5,"type":"catalog","version":"2.1.354","hooks":true,"clear":true,"compact":true,"summary":true,"totalTokens":40877,"rawMaxTokens":400000,"active":"m","models":[{"value":"pro","resolvedModel":"m","supportsAutoMode":true,"supportedEffortLevels":["high"]}]}'
receive auto
echo '{"v":5,"type":"mode","mode":"auto","refused":false}'
receive compact
printf '{"v":5,"type":"compact_started","id":"%s"}\n' "$id"
pause_reply '{"v":5,"type":"event","event":{"type":"system"'
printf ',"session_id":"%s","subtype":"compact_boundary","trigger":"manual","uuid":"f511e128-2428-4b38-bb6e-e49c6807a856"}}\n' "$session"
pause_reply '{"v":5,"type":"event","event":{"type":"result"'
printf ',"session_id":"%s","subtype":"success","local_command":"compact","result_index":0,"user_message_uuid":"%s","queued_turn_count":0,"is_error":false}}\n' "$session" "$id"
receive summary
pause_reply '{"v":5,"type":"summary"'
printf ',"id":"%s","model":"m","totalTokens":8743,"rawMaxTokens":400000}\n' "$id"
while IFS= read -r line; do :; done
"#;

/// A replacement can attach before the boundary, between the boundary
/// and the result, during the read, or after it. Reattach a viewer on
/// each replacement too. No phase should manufacture a prompt turn.
#[tokio::test(flavor = "multi_thread")]
async fn claude_adopts_compact_without_repeating_the_command_or_summary() {
    let initial = initial_checkpoint(
        AgentKind::ClaudeDirect,
        Some(installation()),
        LaunchPlan {
            initial_prompt: None,
            // An empty new Query has no stable root to compact.
            restart: true,
            conversation: Some("019435b7-ae5c-7be2-b081-dc2e37731aa7".into()),
            ..fixture_plan()
        },
        vec![],
        1,
    )
    .unwrap();
    let mut host = host(PEER, initial).await;
    host.config.kind = AgentKind::ClaudeDirect;
    let mut handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the guarded Claude query", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    let (DirectAgentOutput::Snapshot(view), _, seen, _) = handle.attach().unwrap() else {
        unreachable!()
    };
    assert!(view.meta.compact_supported && view.turn.is_none());
    assert_eq!(view.meta.context.unwrap().used, 40877);
    let run = view.run;
    let conversation = view.conversation;
    handle
        .viewer_input(
            seen,
            DirectAgentInput::Compact {
                request_id: "manual".into(),
                run,
                conversation,
            },
        )
        .unwrap();
    host.config.after_supervisor_start = true;
    for phase in ["system", "result", "summary"] {
        let end = format!(r#""type":"{phase}""#);
        until_core(&handle, phase, |core| {
            core.stdout.partial.ends_with(end.as_bytes())
        })
        .await;
        close_runtime(&host, &handle).await;
        handle = DirectAgentHandle::start(host.config.clone());
        until(&handle, "the pending command after adoption", |s| {
            s.link == Link::Connected && session(s) == SessionStatus::Running
        })
        .await;
        let DirectAgentOutput::Snapshot(view) = handle.attach().unwrap().0 else {
            unreachable!()
        };
        assert_eq!((view.run, view.conversation), (run, conversation));
        assert!(view.meta.compacting() && view.meta.context.is_none());
        assert_eq!(view.meta.compact.unwrap().request_id, "manual");
        assert!(view.turn.is_none() && view.queued_prompts.is_empty());
        assert_eq!(handle.status().agent_running(), Some(true));
        let mut go = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(host.dir.path().join("go"))
            .unwrap();
        std::io::Write::write_all(&mut go, b"go\n").unwrap();
    }
    until_core(&handle, "the fresh Claude reading", |core| {
        core.driver
            .view()
            .meta
            .context
            .is_some_and(|u| u.used == 8743)
    })
    .await;
    let before = close_runtime(&host, &handle).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the settled query", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    let DirectAgentOutput::Snapshot(view) = handle.attach().unwrap().0 else {
        unreachable!()
    };
    assert_eq!((view.run, view.conversation), (run, conversation));
    assert_eq!(view.meta.compact.unwrap().status, CompactStatus::Succeeded);
    let reading = view.meta.context.unwrap();
    assert_eq!(
        (reading.used, reading.size, reading.source),
        (8743, 400000, ContextSource::ClaudeEstimate)
    );
    assert!(!view.transcript.iter().any(|e| matches!(
        e,
        DirectAgentOutput::TurnStarted { .. }
            | DirectAgentOutput::TurnFinished { .. }
            | DirectAgentOutput::SessionMetaUpdated(_)
    )));
    let after = close_runtime(&host, &handle).await;
    assert_eq!(before.child_pid, after.child_pid);
    let raw = std::fs::read_to_string(host.dir.path().join("commands")).unwrap();
    assert_eq!(after.input_accepted, raw.len() as u64);
    let commands: Vec<Value> = raw
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(commands.iter().all(|c| c["v"] == 5));
    let ops: Vec<_> = commands.iter().map(|c| c["op"].as_str().unwrap()).collect();
    assert_eq!(ops, ["load", "open", "auto", "compact", "summary"]);
    assert_eq!(commands[1]["resume"], commands[3]["session"]);
    assert_ne!(commands[3]["id"], commands[4]["id"]);
}

/// Read each adapter's frozen states from real hosts. A silent peer shows that the
/// ready session needs nothing more. The other peer finished the command
/// while nobody watched and answers just one passive read. Its saved
/// deadline passed long ago, so replay must come before any timeout.
/// Each adapter version keeps its own frames across the adoption.
pub(super) async fn adopts_compact_goldens(format: u16, version: u8) {
    let name = |state| format!("claude-v{version}-{state}");
    let mut ready = host(READ_WITH_STDOUT_OPEN, golden_blob(format, &name("ready"))).await;
    ready.config.kind = AgentKind::ClaudeDirect;
    let handle = DirectAgentHandle::start(ready.config.clone());
    until(&handle, "the saved ready query", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    let DirectAgentOutput::Snapshot(view) = handle.attach().unwrap().0 else {
        unreachable!()
    };
    assert!(view.meta.compact_supported && view.meta.compact.is_none());
    let reading = view.meta.context.unwrap();
    assert_eq!(
        (reading.used, reading.size, reading.source),
        (40877, 400000, ContextSource::ClaudeEstimate)
    );
    assert_eq!(close_runtime(&ready, &handle).await.input_accepted, 0);

    let blob = golden_blob(format, &name("compact"));
    let saved = checkpoint::decode(&blob).unwrap();
    let sdk = &saved.driver["context"]["pending"]["sdk"];
    let result = json!({"v":version,"type":"event","event":{
        "type":"result","session_id":saved.driver["session"],"subtype":"success",
        "local_command":"compact","result_index":0,"queued_turn_count":0,
        "user_message_uuid":sdk,"is_error":false}});
    let script = format!(
        r#"
printf '%s\n' '{result}'
IFS= read -r line || exit 1
printf '%s\n' "$line" >commands
id=$(printf '%s' "$line" | sed -n 's/.*"id":"\([^"]*\)".*/\1/p')
printf '{{"v":{version},"type":"summary","id":"%s","model":"m","totalTokens":8743,"rawMaxTokens":400000}}\n' "$id"
while IFS= read -r line; do printf '%s\n' "$line" >>commands; done
"#
    );
    let mut host = host(&script, blob).await;
    host.config.kind = AgentKind::ClaudeDirect;
    until_host_info(&host.config.socket, "the journaled result", |info| {
        info.end == result.to_string().len() as u64 + 1 && info.child_exit.is_none()
    })
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until_core(&handle, "the reading after the missed result", |core| {
        !core.driver.view().meta.compacting()
    })
    .await;
    let DirectAgentOutput::Snapshot(view) = handle.attach().unwrap().0 else {
        unreachable!()
    };
    assert!(view.turn.is_none());
    let compact = view.meta.compact.unwrap();
    assert_eq!(compact.request_id, "manual");
    assert_eq!(compact.status, CompactStatus::Succeeded);
    assert_eq!(view.meta.context.unwrap().used, 8743);
    let info = close_runtime(&host, &handle).await;
    let raw = std::fs::read_to_string(host.dir.path().join("commands")).unwrap();
    assert_eq!(info.input_accepted, raw.len() as u64);
    let read: Value = serde_json::from_str(&raw).expect("only the passive read");
    assert_eq!(read["op"], "summary");
    assert_ne!(&read["id"], sdk);
}

/// The saved turn read "one" and "two". Claude reads "three" and ends it
/// only after the old supervisor is gone. The new one must add that prompt
/// to the same turn, count its read, and then start the next turn with
/// "four", which was queued for it. It repeats nothing Claude already has.
pub(super) async fn adopts_steered_golden(format: u16) {
    let blob = golden_blob(format, "claude-steered");
    let saved = checkpoint::decode(&blob).unwrap();
    let inputs = &saved.driver["turns"]["inputs"];
    let three = inputs["unread"][0]["sdk"].as_str().unwrap();
    let one = saved.driver["turns"]["open"]["submission"]["sdk"]
        .as_str()
        .unwrap();
    let session = &saved.driver["session"];
    let read = json!({"v":5,"type":"event","event":{"type":"user","session_id":session,
        "uuid":three,"isReplay":true,"blocks":[]}});
    let result = json!({"v":5,"type":"event","event":{"type":"result","session_id":session,
        "uuid":"r","subtype":"success","is_error":false,
        "result_index":inputs["next_result"],"queued_turn_count":0,
        "user_message_uuid":three,"user_message_uuids":[one, three]}});
    let script = format!(
        "printf '%s\\n' '{read}' '{result}'\nIFS= read -r line || exit 1\nprintf '%s\\n' \"$line\" >commands\n{READ_WITH_STDOUT_OPEN}"
    );
    let mut host = host(&script, blob).await;
    host.config.kind = AgentKind::ClaudeDirect;
    let handle = DirectAgentHandle::start(host.config.clone());
    until_core(&handle, "the next turn's prompt to go out", |core| {
        core.record
            .get("four")
            .is_some_and(|entry| entry.state == PromptState::Sent)
            && core.intents.is_empty()
    })
    .await;
    with_core(&handle, |core| {
        assert!(core.record.get("three").unwrap().read);
        assert!(!core.record.get("four").unwrap().read);
    });
    let DirectAgentOutput::Snapshot(view) = handle.attach().unwrap().0 else {
        unreachable!()
    };
    let told: Vec<_> = view
        .transcript
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::UserPrompt { prompt_id, .. } => prompt_id.as_deref(),
            DirectAgentOutput::TurnStarted { .. } => Some("start"),
            DirectAgentOutput::TurnFinished { .. } => Some("end"),
            _ => None,
        })
        .collect();
    assert_eq!(
        told,
        ["one", "start", "two", "three", "end", "four", "start"]
    );
    let info = close_runtime(&host, &handle).await;
    let raw = std::fs::read_to_string(host.dir.path().join("commands")).unwrap();
    assert_eq!(info.input_accepted, raw.len() as u64);
    let sent: Value = serde_json::from_str(&raw).expect("one message");
    assert_eq!(sent["op"], "send");
}
