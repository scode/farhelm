//! A replacement chat starts its own conversation and prompt record.
//! The one thing the user can still recall from the old chat is a
//! message whose delivery Farhelm couldn't establish.

#![cfg(target_os = "linux")]

use super::direct_agents::{
    direct_row, executable, plant_row, published_runtime, waiting_starter,
    write_agent_launch_record, write_waiting_launch_record,
};
use super::replace::{
    Surface::{Chat, Terminal},
    listed, ready, reload, request, supervisor,
};
use super::replace_failures::Fault;
use super::*;
use crate::direct_agent::DirectAgentHandle;
use crate::direct_agent::runtime::Link;
use crate::direct_agent::runtime::tests::{
    SH_AGENT, agent_host_ended, agent_host_in, agent_host_info, opened_checkpoint, run_checkpoint,
    said, transcript_of, turn_checkpoint, until,
};
use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput, NoticeKind, PromptState};
use std::sync::OnceLock;

/// Start with a real chat host whose checkpoint the test controls.
/// With no runtime, only the earlier launch's record can lead Replace
/// to the messages. The newer launch ended without leaving a host.
async fn old_chat(
    state: &StateDir,
    seams: SupervisorSeams,
    script: &str,
    checkpoint: Vec<u8>,
    detached: bool,
) -> (Arc<Supervisor>, String, PathBuf) {
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 1, script, checkpoint).await;
    let record = write_agent_launch_record(state, &id, 1, &socket);
    let mut row = direct_row(&id, if detached { 2 } else { 1 });
    row.launch_scoped = false;
    row.captured_conversation = Some("s1".into());
    if detached {
        row.outcome = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        };
    } else {
        row.terminal_address = socket.file_name().unwrap().to_str().unwrap().into();
        row.outcome = LastOutcome::Running;
    }
    plant_row(state, row, None).await;
    let sup = supervisor(state, seams).await;
    if detached {
        let entry = sup.sessions.lock().await[&id].clone();
        assert!(entry.direct.is_none() && entry.previous_prompts().is_none());
        assert!(record.exists());
        assert!(agent_host_info(&socket).await.child_exit.is_none());
    } else {
        let runtime = published_runtime(&sup, &id).await;
        until(&runtime, "the original chat", |s| {
            s.link == Link::Connected
                && s.core
                    .as_ref()
                    .is_some_and(|c| c.conversation.as_deref() == Some("s1"))
        })
        .await;
        assert_eq!(runtime.socket(), socket);
        assert_eq!(runtime.status().agent_running(), Some(true));
    }
    (sup, id, socket)
}

/// One unanswered write is uncertain. When a permission request
/// proves pickup, only the second prompt waiting behind it is lost.
async fn with_loss(
    state: &StateDir,
    seams: SupervisorSeams,
    detached: bool,
    uncertain: bool,
) -> (Arc<Supervisor>, String, PathBuf) {
    let checkpoint = if uncertain {
        turn_checkpoint("check delivery", None)
    } else {
        run_checkpoint("already delivered", "check delivery")
    };
    let fixture = old_chat(state, seams, "exec cat >/dev/null", checkpoint, detached).await;
    if !detached {
        let runtime = published_runtime(&fixture.0, &fixture.1).await;
        let (_, list) = runtime.carried_run().prompts.unwrap();
        assert_eq!(list.0.len(), 1, "{list:?}");
        assert_eq!(list.0[0].text.as_deref(), Some("check delivery"));
        assert_eq!(list.0[0].uncertain, uncertain);
    }
    fixture
}

/// Check the viewer's recall data and echoes together. An empty
/// queue alone can't distinguish a dropped message from a resend.
async fn assert_recall(sup: &Supervisor, id: &str, uncertain: bool) {
    let entry = ready(sup, id, Chat).await;
    let runtime = entry.direct.as_ref().unwrap();
    let (snapshot, _, _, messages) = runtime.attach().unwrap();
    let [
        DirectAgentOutput::Prompts {
            ledger,
            accepted: 1,
            record,
            undelivered,
            last: true,
        },
    ] = messages.as_slice()
    else {
        panic!("expected one new prompt record: {messages:?}")
    };
    assert_eq!(undelivered.len(), 1, "{messages:?}");
    let loss = &undelivered[0];
    assert_eq!(
        loss.prompt_id,
        if uncertain { "prompt-1" } else { "prompt-2" }
    );
    assert_eq!(loss.text.as_deref(), Some("check delivery"));
    assert_eq!(loss.uncertain, uncertain);
    let first = format!("initial-{ledger}");
    assert_ne!(first, loss.prompt_id);
    assert_eq!(record.len(), 1);
    assert_eq!(record[0].prompt_id, first);
    assert!(record[0].read && record[0].state == PromptState::Sent);
    let transcript = transcript_of(&snapshot);
    let mut warnings = Vec::new();
    let mut echoes = Vec::new();
    for event in &transcript {
        match event {
            DirectAgentOutput::UserPrompt {
                text, prompt_id, ..
            } => echoes.push((text.as_str(), prompt_id.as_deref())),
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text,
            } => warnings.push(text),
            _ => {}
        }
    }
    assert_eq!(echoes, [("new question", Some(first.as_str()))]);
    assert_eq!(said(&transcript).matches("echo").count(), 1);
    assert_eq!(warnings.len(), 1, "{transcript:?}");
    let wording = if uncertain {
        "may not have been delivered"
    } else {
        "was not delivered"
    };
    assert!(
        warnings[0].contains(wording) && warnings[0].contains("check delivery"),
        "{warnings:?}"
    );
}

/// Even with no open viewer or runtime, a replacement must recover
/// the host's undelivered messages. Only the newly supplied first
/// prompt may reach the new agent.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_replacement_chat_keeps_only_undelivered_prompts() {
    for (detached, uncertain) in [(false, false), (false, true), (true, false)] {
        let state = StateDir::new();
        let (sup, id, socket) = with_loss(&state, scopeless_seams(), detached, uncertain).await;
        let mut next = request(&sup, &id, Chat).await;
        next.prompt = Some("new question".into());
        sup.replace_agent(next).await.unwrap();
        assert!(agent_host_ended(&socket).await);
        assert_recall(&sup, &id, uncertain).await;
    }
}

/// A terminal has no recall list. Replacing it with a chat again
/// must not resurrect the messages of the first chat.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_terminal_replacing_a_chat_drops_undelivered_prompts() {
    let state = StateDir::new();
    let (sup, id, socket) = with_loss(&state, scopeless_seams(), false, false).await;
    sup.replace_agent(request(&sup, &id, Terminal).await)
        .await
        .unwrap();
    assert!(agent_host_ended(&socket).await);
    assert!(
        ready(&sup, &id, Terminal)
            .await
            .previous_prompts()
            .is_none()
    );
    sup.replace_agent(request(&sup, &id, Chat).await)
        .await
        .unwrap();
    let entry = ready(&sup, &id, Chat).await;
    let (_, list) = entry
        .direct
        .as_ref()
        .unwrap()
        .carried_run()
        .prompts
        .unwrap();
    assert!(list.0.is_empty(), "{list:?}");
}

/// With neither a successful undo nor a replacement host, only
/// the supervisor can keep the list. An old host may still answer
/// but belongs to another agent and cannot supply it again.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_replacement_without_a_host_keeps_undelivered_prompts() {
    for fault in [Fault::Unclear, Fault::NotRestored] {
        let state = StateDir::new();
        let (sup, id, _) = with_loss(&state, fault.seams(&state), false, false).await;
        fault.fail(&sup, request(&sup, &id, Chat).await).await;
        let entry = sup.sessions.lock().await[&id].clone();
        assert!(entry.direct.is_none());
        let fallback = entry.previous_prompts().expect("replacement has the list");
        let run = &fallback.run;
        assert!(
            run.transcript.is_empty()
                && run.conversation.is_none()
                && run.interrupted_load.is_none()
        );
        let (record, list) = run.prompts.as_ref().unwrap();
        assert!(record.entries.is_empty() && record.accepted == 0);
        assert_eq!(list.0.len(), 1);
        assert_eq!(list.0[0].prompt_id, "prompt-2");
        assert_eq!(list.0[0].text.as_deref(), Some("check delivery"));
        assert!(!list.0[0].uncertain);
        assert!(
            matches!(run.warnings.as_slice(), [DirectAgentOutput::Notice{kind: NoticeKind::Warning, text}] if text.contains("check delivery"))
        );
    }
}

/// The new agent can fail to open the very conversation Replace
/// just gave up. Keep the replacement and the notification naming
/// the old conversation. Never silently start a fresh conversation.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_named_open_keeps_the_replacement_and_the_old_conversation_notice() {
    // Record every opening request before replying. An error in the
    // session list alone wouldn't tell us what the agent tried to open.
    const REFUSE_LOAD: &str = r#"
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}}\n' "$id" ;;
    *'"method":"session/load"'*|*'"method":"session/new"'*|*'"method":"session/resume"'*)
      printf '%s\n' "$line" >> "$0.opens" || exit 1
      printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-32000,"message":"load refused"}}\n' "$id" ;;
  esac
done
"#;
    // A different target also catches a launch that always uses the
    // saved capture in place of the requested ID.
    for target in ["s1", "other"] {
        let state = StateDir::new();
        executable(&state, "replacement-agent", REFUSE_LOAD);
        let (sup, id, socket) = old_chat(
            &state,
            scopeless_seams(),
            SH_AGENT,
            opened_checkpoint("s1"),
            false,
        )
        .await;
        let mut next = request(&sup, &id, Chat).await;
        next.named_start = Some(farhelm_proto::NamedConversationStart {
            conversation: target.into(),
            argv: next.launch.as_ref().unwrap().start_argv().unwrap(),
        });
        let reply = sup.replace_agent(next).await.unwrap();
        assert_eq!(reply.id, id);
        assert!(agent_host_ended(&socket).await);
        let entry = sup.sessions.lock().await[&id].clone();
        let runtime = entry.direct.as_ref().unwrap();
        until(runtime, "the named load to fail", |s| {
            matches!(s.session_status(), SessionStatus::Error { .. })
        })
        .await;
        assert!(runtime.reading().conversation.is_none());
        sup.commit_direct_conversation(&entry).await;
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(row.generation, 2);
        assert!(row.agent_instance.is_some());
        assert_eq!(entry.agent_instance, row.agent_instance);
        assert!(row.captured_conversation.is_none());
        let shown = listed(&sup, &id).await;
        assert!(
            matches!(&shown.status, SessionStatus::Error { detail, .. } if detail.contains(target)),
            "{:?}",
            shown.status
        );
        assert!(
            shown
                .notifications
                .iter()
                .any(|notice| notice.dropped_conversation_id.as_deref() == Some("s1"))
        );

        drop(entry);
        let sup = reload(&state, sup).await;
        assert_eq!(
            sup.sessions.lock().await[&id].agent_instance,
            row.agent_instance
        );
        assert_eq!(listed(&sup, &id).await.notifications, shown.notifications);
        // Each attempt appends a JSON value. Parsing the whole file
        // as one value rules out a second attempt, including session/new.
        let opens = std::fs::read_to_string(state.path().join("replacement-agent.opens")).unwrap();
        let request: serde_json::Value = serde_json::from_str(&opens).unwrap();
        assert_eq!(request["method"], "session/load");
        assert_eq!(request["params"]["sessionId"], target);
    }
}

/// Wait for the runtime to publish the clear. That means the host
/// has it in a checkpoint, but no ticker saves it to SQLite here.
async fn clear(runtime: &DirectAgentHandle) {
    runtime.input(DirectAgentInput::NewConversation).unwrap();
    until(runtime, "the cleared conversation", |s| {
        s.link == Link::Connected
            && s.core
                .as_ref()
                .is_some_and(|c| c.conversation.as_deref() == Some("cleared"))
    })
    .await;
    assert_eq!(runtime.reading().conversation.as_deref(), Some("cleared"));
}

/// A clear can finish after Replace has committed the chat's capture.
/// The notification should name the last conversation the user saw,
/// but undo must never promote that observation to a saved capture.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_clear_names_the_last_conversation_but_undo_restores_the_saved_one() {
    for saved in [true, false] {
        let state = StateDir::new();
        let fault = Fault::Restored;
        let mut seams = fault.seams(&state);
        let (starter, first_stage, _guard) = waiting_starter();
        let slot: Arc<OnceLock<DirectAgentHandle>> = Arc::default();
        if !saved {
            // This hook runs after the capture check, before input closes.
            // Wait off the worker so the runtime can process the reply.
            seams.faults.launch_starter_waiting = Some(Arc::new({
                let slot = slot.clone();
                move || {
                    super::host_terminals::end_child(&first_stage);
                    tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(clear(slot.get().unwrap()))
                    });
                }
            }));
        }
        // Undo removes the notification. Observe it in the committed
        // claim before the host refusal gives the old chat back.
        let notice = Arc::new(OnceLock::<String>::new());
        seams.faults.restart_window_gate = Some(Arc::new({
            let db = state.path().join("supervisor.db");
            let notice = notice.clone();
            move || {
                let conversation = rusqlite::Connection::open(&db)
                    .unwrap()
                    .query_row(
                        "SELECT dropped_conversation_id FROM session_notifications",
                        [],
                        |row| row.get(0),
                    )
                    .unwrap();
                notice.set(conversation).unwrap();
                Box::pin(async {})
            }
        }));
        let agent = SH_AGENT.replace("session=s1", "session=cleared");
        let (sup, id, _) = old_chat(&state, seams, &agent, opened_checkpoint("s1"), false).await;
        let entry = ready(&sup, &id, Chat).await;
        let runtime = entry.direct.as_ref().unwrap();
        if saved {
            clear(runtime).await;
            sup.commit_direct_conversation(&entry).await;
        } else {
            assert!(slot.set(runtime.clone()).is_ok());
            write_waiting_launch_record(&state, &id, 0, starter);
        }
        let before = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(
            before.captured_conversation.as_deref(),
            Some(if saved { "cleared" } else { "s1" })
        );
        fault.fail(&sup, request(&sup, &id, Chat).await).await;
        assert_eq!(notice.get().unwrap(), "cleared");
        assert!(
            sup.store
                .session_notifications(&id)
                .await
                .unwrap()
                .is_empty()
        );
        let after = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(after.captured_conversation, before.captured_conversation);
    }
}
