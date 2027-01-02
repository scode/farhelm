//! Codex opening, turn delivery, compaction and switches through the same host and journal as ACP.
//! The only files the peer uses are in the host fixture's private directory.
//! The peer never opens paths it receives in protocol messages.

use super::*;
use crate::direct_agent::checkpoint::tests::{
    codex_compact_tail, codex_open, codex_switch, codex_switch_start, codex_turn, codex_usage,
};
use serde_json::{Value, json};

/// The peer logs each whole request before replying. At either refusal it
/// stays alive and stops logging so the host's input position can detect
/// *any* extra writes, including a login attempt after the gateway refused.
///
/// For the adoption case, hold the reply inside the thread ID.
/// Opening the FIFO for reading and writing before printing the
/// prefix guarantees a reader is present when the test releases the reply.
/// Accept one turn and leave it running so any replay would duplicate
/// work that still belongs to the original host.
///
/// The compaction peer gates each reply with the same FIFO. It
/// must never receive a prompt to obtain the new usage reading.
///
/// For the switching case, use wire names different from the display
/// labels. Keep the peer silent about settings apart from the read
/// replies, even when it completes a turn.
const PEER: &str = r#"
receive() {
    IFS= read -r line || exit 1
    printf '%s\n' "$line" >> requests
    id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
}
reply() { printf '{"id":%s,"result":%s}\n' "$id" "$1"; }
receive
reply '{"userAgent":"farhelm/0.180.0 (fixture)","codexHome":"/home/user/.codex","platformFamily":"unix","platformOs":"linux"}'
receive
receive
if [ "$scenario" = gateway ]; then
    reply '{"providerId":"openai","providerName":"OpenAI","required":true,"status":"notReady","error":null}'
    exec cat >/dev/null
fi
reply '{"providerId":"openai","providerName":"OpenAI","required":false,"status":null,"error":null}'
receive
if [ "$scenario" = switches ] || [ "$scenario" = restart ]; then
    reply '{"data":[{"model":"alpha","displayName":"A","hidden":false,"supportedReasoningEfforts":[{"reasoningEffort":"medium"}]},{"model":"beta","displayName":"B","hidden":false,"supportedReasoningEfforts":[{"reasoningEffort":"low"}]}],"nextCursor":null}'
else
    reply '{"data":[],"nextCursor":null}'
fi
receive
reply '{"requirements":null}'
receive
reply '{"config":{"model_provider":"openai","sandbox_mode":"workspace-write","default_permissions":null,"developer_instructions":"Project instructions"},"layers":[{"name":{"type":"project","dotCodexFolder":"/home/user/project/.codex"},"version":"1","config":{"developer_instructions":"Project instructions"},"disabledReason":null}],"origins":{}}'
receive
network=true
if [ "$scenario" = switches ] || [ "$scenario" = restart ]; then network=false; fi
if [ "$scenario" = adopt ] || [ "$scenario" = compact ]; then
    mkfifo go || exit 1
    exec 3<>go
    network=false
fi
printf '{"id":%s,"result":{"thread":{"id":"019435b7' "$id"
if [ "$scenario" = adopt ]; then
    read -r _ <&3 || exit 1
    exec 3>&-
fi
printf '%s' '-ae5c-7be2-b081-dc2e37731aa7","parentThreadId":null,"ephemeral":false,"modelProvider":"openai","cwd":"/home/user/project","source":"appServer","turns":[]},'
model=gpt-5.4
effort=high
if [ "$scenario" = restart ]; then model=beta; effort=low; fi
printf '"model":"%s","modelProvider":"openai","reasoningEffort":"%s","cwd":"/home/user/project","approvalPolicy":"on-request","approvalsReviewer":"auto_review",' "$model" "$effort"
printf '"sandbox":{"type":"workspaceWrite","writableRoots":[],"networkAccess":%s,"excludeTmpdirEnvVar":false,"excludeSlashTmp":false}}}\n' "$network"
if [ "$scenario" = restart ]; then
    receive
    reply '{"goal":null}'
fi
if [ "$scenario" = compact ]; then
    root=019435b7-ae5c-7be2-b081-dc2e37731aa7
    gate() { read -r _ <&3 || exit 1; }
    receive
    reply '{"turn":{"id":"first","items":[],"status":"inProgress"}}'
    printf '{"method":"turn/completed","params":{"threadId":"%s","turn":{"id":"first","status":"completed"}}}\n' "$root"
    receive
    gate
    reply '{}'
    gate
    printf '{"method":"turn/started","params":{"threadId":"%s","turn":{"id":"compact","items":[],"status":"inProgress","error":null}}}\n' "$root"
    gate
    printf '{"method":"item/started","params":{"threadId":"%s","turnId":"compact","item":{"type":"contextCompaction","id":"replacement"}}}\n' "$root"
    gate
    printf '{"method":"thread/tokenUsage/updated","params":{"threadId":"%s","turnId":"compact","tokenUsage":{"total":{"totalTokens":300000,"inputTokens":290000,"outputTokens":10000,"cachedInputTokens":500,"reasoningOutputTokens":100},"last":{"totalTokens":34498,"inputTokens":0,"outputTokens":0,"cachedInputTokens":0,"reasoningOutputTokens":0},"modelContextWindow":258400}}}\n' "$root"
    gate
    printf '{"method":"item/completed","params":{"threadId":"%s","turnId":"compact","item":{"type":"contextCompaction","id":"replacement"}}}\n' "$root"
    gate
    printf '{"method":"turn/completed","params":{"threadId":"%s","turn":{"id":"compact","items":[],"status":"completed","error":null}}}\n' "$root"
    exec 3>&-
fi
if [ "$scenario" = adopt ]; then
    receive
    reply '{"turn":{"id":"first","items":[],"status":"inProgress"}}'
fi
if [ "$scenario" = switches ]; then
    root=019435b7-ae5c-7be2-b081-dc2e37731aa7
    for model in alpha beta; do
        if [ "$model" = alpha ]; then effort=medium; else effort=low; fi
        receive
        printf '{"id":%s,"result":{"turn":{"id":"%s","items":[],"status":"inProgress"}}}\n' "$id" "$model"
        receive
        printf '{"id":%s,"result":{"thread":{"id":"%s","parentThreadId":null,"ephemeral":false,"modelProvider":"openai","cwd":"/home/user/project","source":"appServer","model":"%s","reasoningEffort":"%s"}}}\n' "$id" "$root" "$model" "$effort"
        printf '{"method":"turn/completed","params":{"threadId":"%s","turn":{"id":"%s","status":"completed"}}}\n' "$root" "$model"
    done
fi
exec cat >/dev/null
"#;

/// Use the same stored launch for every outcome. Only the app server's
/// replies and notifications vary.
pub(crate) async fn peer(scenario: &str) -> Host {
    peer_from(11, scenario).await
}

/// Exercise each writer's launch blob against the same peer and checks.
async fn peer_from(format: u16, scenario: &str) -> Host {
    let mut host = host(
        &format!("scenario={scenario}\n{PEER}"),
        golden_blob(format, "codex-initial"),
    )
    .await;
    host.config.kind = AgentKind::CodexDirect;
    host
}

/// Verify the actual writes, including the opt-in and the effective
/// project instructions. A successful reply by itself proves neither.
fn check_exchange(host: &Host, info: &Info, gateway_refused: bool) {
    let raw = std::fs::read_to_string(host.dir.path().join("requests")).unwrap();
    assert_eq!(
        info.input_accepted,
        raw.len() as u64,
        "unexpected additional input after {raw}"
    );
    let messages: Vec<serde_json::Value> = raw
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let methods = [
        "initialize",
        "initialized",
        "account/gatewayOAuth/read",
        "model/list",
        "configRequirements/read",
        "config/read",
        "thread/start",
    ];
    let expected = if gateway_refused {
        &methods[..3]
    } else {
        &methods[..]
    };
    assert_eq!(
        messages
            .iter()
            .map(|m| m["method"].as_str().unwrap())
            .collect::<Vec<_>>(),
        expected
    );
    let capabilities = &messages[0]["params"]["capabilities"];
    assert_eq!(capabilities["explicitGatewayOauth"], true);
    assert_eq!(capabilities["experimentalApi"], false);
    assert!(messages[1].get("id").is_none());
    if gateway_refused {
        return;
    }
    let config = &messages[5]["params"];
    assert_eq!(config["cwd"], "/home/user/project");
    assert_eq!(config["includeLayers"], true);
    let start = &messages[6]["params"];
    assert_eq!(start["cwd"], config["cwd"]);
    assert_eq!(start["modelProvider"], "openai");
    assert_eq!(start["ephemeral"], false);
    assert_eq!(start["sandbox"], "workspace-write");
    assert_eq!(start["approvalPolicy"], "on-request");
    assert_eq!(start["approvalsReviewer"], "auto_review");
    assert!(start.get("baseInstructions").is_none());
    let instructions = start["developerInstructions"]
        .as_str()
        .expect("composed instructions");
    assert!(instructions.starts_with("Project instructions"));
    assert!(instructions.ends_with("Farhelm instructions pointer"));
}

/// Stable connections can complete every turn without a settings event.
/// Each accepted switch must make exactly one metadata read and offer its
/// own pair to plain Restart, with no warning at either completion.
#[tokio::test]
async fn two_switches_without_settings_notifications() {
    let host = peer("switches").await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until_core(&handle, "saved opening with both models", |core| {
        !core.opening_unsaved()
            && core
                .driver
                .view()
                .meta
                .config_options
                .first()
                .is_some_and(|option| option.choices.len() == 2)
    })
    .await;
    let requests = host.dir.path().join("requests");
    let opening = std::fs::read_to_string(&requests).unwrap();
    let (_, _, seen, _) = handle.attach().unwrap();
    let switches = [("alpha", "medium"), ("beta", "low")];
    let mut prior = 0;
    for (model, effort) in switches {
        for (key, choice) in [("model", model), ("effort", effort)] {
            handle
                .viewer_input(
                    seen,
                    DirectAgentInput::SetConfigOption {
                        option_id: key.into(),
                        value: choice.into(),
                    },
                )
                .unwrap();
        }
        handle.viewer_input(seen, identified(model)).unwrap();
        until_core(&handle, "completed turn and matching saved pair", |core| {
            core.driver.view().turn.is_none()
                && core
                    .settled_config_overrides()
                    .is_some_and(|pair| pair.model.as_deref() == Some(model))
        })
        .await;
        let pair = handle.settled_config_overrides().unwrap();
        assert_eq!(pair.effort.as_deref(), Some(effort));
        assert!(pair.accepted_at > prior);
        prior = pair.accepted_at;
        with_core(&handle, |core| {
            let options = core.driver.view().meta.config_options;
            assert_eq!(options[0].current, model);
            assert_eq!(options[1].current, effort);
            assert!(options.iter().all(|o| o.pending.is_none()));
            assert!(!core.transcript_events().iter().any(|event| matches!(
                event,
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Warning,
                    ..
                }
            )));
        });
    }
    let saved = handle.settled_config_overrides().unwrap();
    let root = handle.restart_decision().conversation.unwrap();
    // The peer discards any further writes. The host's input position
    // includes those bytes too, catching extra reads after the last turn.
    let info = close_runtime(&host, &handle).await;
    let raw = std::fs::read_to_string(requests).unwrap();
    assert_eq!(info.input_accepted, raw.len() as u64);
    let mut lines = raw
        .strip_prefix(&opening)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap());
    for (model, effort) in switches {
        let start = lines.next().unwrap();
        assert_eq!(start["method"], "turn/start");
        assert_eq!(start["params"]["model"], model);
        assert_eq!(start["params"]["effort"], effort);
        let read = lines.next().unwrap();
        assert_eq!(read["method"], "thread/read");
        assert_eq!(read["params"], json!({"threadId":OLD,"includeTurns":false}));
    }
    assert!(lines.next().is_none());

    // Cross the runtime boundary plain Restart uses. Supply the saved
    // overrides in a fresh launch, with no access to the old driver.
    let mut body = guarded_codex_core().checkpoint_body();
    body.plan.conversation = Some(root);
    body.plan.restart = true;
    body.plan.exact_config_overrides = true;
    body.plan.model = saved.model;
    body.plan.effort = saved.effort;
    let mut restarted = super::host(
        &format!("scenario=restart\n{PEER}"),
        checkpoint::encode(body),
    )
    .await;
    restarted.config.kind = AgentKind::CodexDirect;
    let handle = DirectAgentHandle::start(restarted.config.clone());
    until_core(&handle, "resumed thread", |core| {
        core.status().conversation.as_deref() == Some(OLD)
            && core.driver.view().meta.compact_supported
    })
    .await;
    let info = close_runtime(&restarted, &handle).await;
    let raw = std::fs::read_to_string(restarted.dir.path().join("requests")).unwrap();
    assert_eq!(info.input_accepted, raw.len() as u64);
    let mut lines = raw.lines().rev();
    let goal: Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(goal["method"], "thread/goal/get");
    assert_eq!(goal["params"], json!({"threadId":OLD}));
    let resume: Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(resume["method"], "thread/resume");
    assert_eq!(resume["params"]["threadId"], OLD);
    assert_eq!(resume["params"]["model"], "beta");
    assert_eq!(resume["params"]["config"]["model_reasoning_effort"], "low");
}

/// A replacement supervisor must continue the pending RPC against the
/// same app server. A second initialize or thread/start could lose the
/// thread, even if the replacement eventually displayed Ready. A later
/// adoption of that ready thread must still withhold Restart until
/// there's evidence that Codex has taken a user turn.
#[tokio::test]
async fn format_eleven_codex_adopts_an_unfinished_opening() {
    let host = peer("adopt").await;
    let first = DirectAgentHandle::start(host.config.clone());
    // The split is inside the thread ID. An earlier reply can end a
    // host record right after "result" too.
    let prefix = br#""thread":{"id":"019435b7"#;
    until_core(&first, "the opening reply prefix", |core| {
        core.stdout.partial.ends_with(prefix)
    })
    .await;
    let first_view = first.attach().unwrap().0;
    assert_eq!(phase_of(&first_view), DirectAgentPhase::Starting);
    let before = close_runtime(&host, &first).await;
    check_exchange(&host, &before, false);

    let second = DirectAgentHandle::start(RuntimeConfig {
        after_supervisor_start: true,
        ..host.config.clone()
    });
    until(&second, "adoption before the rest of the reply", |s| {
        s.link == Link::Connected
    })
    .await;
    let (snapshot, mut live, _, _) = second.attach().unwrap();
    assert_eq!(phase_of(&snapshot), DirectAgentPhase::Starting);
    with_core(&second, |core| {
        assert!(core.stdout.partial.ends_with(prefix))
    });
    finish_codex_opening(&host, &second).await;
    until(&second, "the guarded thread", |s| {
        session(s) == SessionStatus::Idle
    })
    .await;
    let changes = events_until(&mut live, |event| {
        matches!(
            event,
            DirectAgentOutput::PhaseChanged {
                phase: DirectAgentPhase::Ready
            }
        )
    })
    .await;
    assert_eq!(phase_changes(&changes), [DirectAgentPhase::Ready]);
    check_unconfirmed(&second);
    let after = close_runtime(&host, &second).await;
    assert_eq!(after.child_pid, before.child_pid);
    assert_eq!(after.input_accepted, before.input_accepted);
    assert_eq!(
        after.checkpoint_offset, after.end,
        "opening saved before Ready"
    );

    let third = DirectAgentHandle::start(RuntimeConfig {
        after_supervisor_start: true,
        ..host.config.clone()
    });
    until(&third, "adoption of the ready thread", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    check_unconfirmed(&third);
    let restored = close_runtime(&host, &third).await;
    assert_eq!(restored.input_accepted, before.input_accepted);
}

/// The driver knows where to send input before the supervisor has a
/// thread it can offer for Restart.
fn check_unconfirmed(handle: &DirectAgentHandle) {
    assert!(handle.status().core.unwrap().conversation.is_none());
    with_core(handle, |core| {
        assert_eq!(
            core.driver.unconfirmed_conversation(),
            Some("019435b7-ae5c-7be2-b081-dc2e37731aa7")
        );
    });
}

/// The first accepted turn makes the root resumable. A replacement
/// supervisor must restore both that decision and the viewer's receipt
/// without asking the host to write the prompt a second time.
#[tokio::test]
async fn codex_adopts_the_first_accepted_turn_without_resending_it() {
    let host = peer("adopt").await;
    let handle = DirectAgentHandle::start(host.config.clone());
    finish_codex_opening(&host, &handle).await;
    until(&handle, "the unconfirmed thread", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    // Idle describes the agent. A viewer can attach only after the
    // host saves the opening and the old capture has been withdrawn.
    until_core(&handle, "the saved opening", |core| !core.opening_unsaved()).await;
    check_unconfirmed(&handle);
    let requests = host.dir.path().join("requests");
    let opening = std::fs::read_to_string(&requests).unwrap();
    let (_, _, seen, _) = handle.attach().unwrap();
    assert_eq!(handle.status().agent_running(), Some(true));
    handle
        .viewer_input(seen, identified("viewer-first"))
        .unwrap();
    let root = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
    until(&handle, "the saved first turn", |s| {
        s.core.as_ref().and_then(|c| c.conversation.as_deref()) == Some(root)
    })
    .await;
    let saved = close_runtime(&host, &handle).await;
    assert_eq!(saved.checkpoint_offset, saved.end);

    // The peer logs just the first request after opening. The host's
    // position also counts any extra writes that the peer discarded.
    let raw = std::fs::read_to_string(requests).unwrap();
    assert_eq!(saved.input_accepted, raw.len() as u64);
    let start: serde_json::Value =
        serde_json::from_str(raw.strip_prefix(&opening).unwrap()).unwrap();
    assert_eq!(start["method"], "turn/start");
    assert_eq!(start["params"]["threadId"], root);
    assert_eq!(start["params"]["input"][0]["text"], "go");
    assert!(start["params"]["clientUserMessageId"].is_string());
    assert!(!raw.contains("viewer-first"));

    let adopted = DirectAgentHandle::start(RuntimeConfig {
        after_supervisor_start: true,
        ..host.config.clone()
    });
    until(&adopted, "adoption of the accepted turn", |s| {
        s.link == Link::Connected
    })
    .await;
    assert_eq!(
        adopted.status().core.unwrap().conversation.as_deref(),
        Some(root)
    );
    let (snapshot, _, seen, _) = adopted.attach().unwrap();
    let transcript = transcript_of(&snapshot);
    let ids = transcript
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::UserPrompt { prompt_id, .. } => prompt_id.as_deref(),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(ids, ["viewer-first"]);
    with_core(&adopted, |core| {
        let entry = core.record.get("viewer-first").unwrap();
        assert!(entry.saved && entry.read);
    });
    assert!(
        adopted
            .viewer_input(seen, identified("viewer-first"))
            .is_err()
    );
    let after = close_runtime(&host, &adopted).await;
    assert_eq!(after.child_pid, saved.child_pid);
    assert_eq!(after.input_accepted, saved.input_accepted);
}

/// The peer waits on a FIFO after each complete line. Replace only
/// the supervisor at every boundary, starting with an accepted host
/// write that Codex hasn't answered. A replay must neither add work
/// nor forget which turn and item own the unpublished reading.
#[tokio::test]
async fn codex_adopts_compaction_at_each_boundary() {
    use farhelm_proto::direct_agent::{CompactStatus, ContextSource};

    let host = peer("compact").await;
    let mut handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "idle Codex", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    until_core(&handle, "saved opening", |core| !core.opening_unsaved()).await;
    let requests = host.dir.path().join("requests");
    let opening = std::fs::read_to_string(&requests).unwrap();
    let (_, _, seen, _) = handle.attach().unwrap();
    assert_eq!(handle.status().agent_running(), Some(true));
    handle
        .viewer_input(seen, identified("viewer-first"))
        .unwrap();
    // The first accepted turn confirms the root. The runtime refuses
    // viewers and Compact until the host has saved that change too.
    until_core(&handle, "confirmed idle root", |core| {
        let view = core.driver.view();
        view.conversation.as_deref() == Some(OLD)
            && view.turn.is_none()
            && view.meta.compact_supported
            && !core.opening_unsaved()
    })
    .await;
    let (snapshot, _, seen, _) = handle.attach().unwrap();
    let before = transcript_of(&snapshot);
    let DirectAgentOutput::Snapshot(root) = snapshot else {
        panic!("expected snapshot")
    };
    handle
        .viewer_input(
            seen,
            DirectAgentInput::Compact {
                request_id: "manual".into(),
                run: root.run,
                conversation: root.conversation,
            },
        )
        .unwrap();

    let boundaries = [
        (
            "host delivery",
            "/settings/compact/pending/accepted",
            json!(false),
        ),
        (
            "RPC acceptance",
            "/settings/compact/pending/accepted",
            json!(true),
        ),
        ("dedicated turn", "/active_turn", json!("compact")),
        (
            "replacement item",
            "/settings/compact/pending/item",
            json!("replacement"),
        ),
        (
            "staged usage",
            "/settings/compact/pending/sample/used",
            json!(34_498),
        ),
        (
            "completed item",
            "/settings/compact/pending/completed",
            json!(true),
        ),
    ];
    for (name, path, expected) in boundaries {
        until_core(&handle, name, |core| {
            core.intents.is_empty() && core.driver.save().pointer(path) == Some(&expected)
        })
        .await;
        let saved = close_runtime(&host, &handle).await;
        // Closing waits for input delivery, not for a checkpoint of
        // every reply. The journal can hold the last line. Require
        // adoption to recover its evidence before releasing the next.
        handle = DirectAgentHandle::start(RuntimeConfig {
            after_supervisor_start: true,
            ..host.config.clone()
        });
        until(&handle, name, |s| {
            s.link == Link::Connected && session(s) == SessionStatus::Running
        })
        .await;
        with_core(&handle, |core| {
            assert_eq!(core.offset, saved.end, "{name}");
            assert_eq!(core.driver.save().pointer(path), Some(&expected), "{name}");
        });
        let (snapshot, _, _, _) = handle.attach().unwrap();
        assert_eq!(transcript_of(&snapshot), before);
        let DirectAgentOutput::Snapshot(state) = snapshot else {
            panic!("expected snapshot")
        };
        assert_eq!(state.run, root.run);
        assert_eq!(state.conversation, root.conversation);
        assert!(state.turn.is_none());
        assert!(state.meta.context.is_none());
        let op = state.meta.compact.unwrap();
        assert_eq!(op.request_id, "manual");
        assert_eq!(op.status, CompactStatus::Running);
        assert_eq!(handle.status().agent_running(), Some(true));
        let mut go = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(host.dir.path().join("go"))
            .unwrap();
        std::io::Write::write_all(&mut go, b"go\n").unwrap();
    }
    until(&handle, "idle after compact", |s| {
        session(s) == SessionStatus::Idle
    })
    .await;
    let saved = close_runtime(&host, &handle).await;
    let adopted = DirectAgentHandle::start(RuntimeConfig {
        after_supervisor_start: true,
        ..host.config.clone()
    });
    until(&adopted, "restored outcome", |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    let (snapshot, _, _, _) = adopted.attach().unwrap();
    assert_eq!(transcript_of(&snapshot), before);
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("expected snapshot")
    };
    assert_eq!(state.meta.compact.unwrap().status, CompactStatus::Succeeded);
    let pair = state.meta.context.unwrap();
    assert_eq!(
        (pair.used, pair.size, pair.source),
        (34_498, 258_400, ContextSource::CodexEstimate)
    );
    let after = close_runtime(&host, &adopted).await;
    assert_eq!(after.child_pid, saved.child_pid);
    let raw = std::fs::read_to_string(requests).unwrap();
    assert_eq!(after.input_accepted, raw.len() as u64);
    let writes: Vec<Value> = raw
        .strip_prefix(&opening)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(writes.len(), 2);
    assert_eq!(writes[0]["method"], "turn/start");
    assert_eq!(writes[1]["method"], "thread/compact/start");
    assert_eq!(writes[1]["params"], json!({"threadId":OLD}));
}

/// Admission checks the upload while it still exists. Hold the opening
/// reply so the file disappears before dispatch. The host must receive
/// no part of the prompt and the undelivered list must retain its path.
#[tokio::test]
async fn codex_rechecks_a_queued_upload_before_handoff() {
    let host = peer("adopt").await;
    let session = &host.config.tag.session_id;
    crate::attachments::ensure_session_dirs(host.dir.path(), session)
        .await
        .unwrap();
    let dir = crate::attachments::session_dir(host.dir.path(), session);
    let path = dir.canonicalize().unwrap().join("notes.txt");
    std::fs::write(&path, b"notes").unwrap();
    let files = vec![path.to_str().unwrap().to_owned()];
    let handle = DirectAgentHandle::start(host.config.clone());
    until_core(&handle, "the held opening", |core| {
        core.stdout
            .partial
            .ends_with(br#""thread":{"id":"019435b7"#)
    })
    .await;
    let (_, _, seen, _) = handle.attach().unwrap();
    assert_eq!(handle.status().agent_running(), Some(true));
    let mut prompt = identified("removed");
    let DirectAgentInput::SendPrompt { attachments, .. } = &mut prompt else {
        unreachable!()
    };
    attachments.clone_from(&files);
    handle.viewer_input(seen, prompt).unwrap();
    with_core(&handle, |core| assert!(core.driver.queued("removed")));
    std::fs::remove_file(path).unwrap();
    finish_codex_opening(&host, &handle).await;
    until_core(&handle, "the saved upload refusal", |core| {
        core.undelivered.contains("removed") && !core.list_unsaved()
    })
    .await;
    with_core(&handle, |core| {
        let [loss] = core.undelivered.0.as_slice() else {
            panic!("expected one undelivered prompt");
        };
        assert!(!loss.uncertain);
        assert_eq!(loss.text.as_deref(), Some("go"));
        assert_eq!(loss.attachments, files);
    });
    check_unconfirmed(&handle);
    let info = close_runtime(&host, &handle).await;
    check_exchange(&host, &info, false);
}

// ---- Candidate roots and the publication boundary ---------------------------------

const OLD: &str = "019435b7-ae5c-7be2-b081-dc2e37731aa7";
const NEW: &str = "019435b7-ae5c-7be2-b081-dc2e37731aa8";

/// Use the ordinary delivery path so a switch fences the old
/// attachment under the same lock as the agent's answer.
fn receive(handle: &DirectAgentHandle, data: &[u8]) {
    let mut feed = Feed::new(&handle.shared, 0);
    feed.take(AgentEvent::Output {
        offset: with_core(handle, |core| core.offset()),
        stream: Stream::Stdout,
        data: data.to_vec(),
    });
    assert!(feed.finish().is_ok());
}

/// No other RPC may get ahead of candidate validation. In particular
/// the old thread remains subscribed until a successful switch.
fn write_one(handle: &DirectAgentHandle, method: &str) -> Value {
    with_core(handle, |core| {
        assert_eq!(core.intents.len(), 1, "{method}");
        let request: Value = serde_json::from_slice(&core.intents[0].bytes).unwrap();
        assert_eq!(request["method"], method);
        core.assign(0);
        core.recorded_through(core.input_mark());
        all_written(core);
        request
    })
}

/// A confirmed root, a candidate in flight and an agent's message
/// waiting behind it. Neither viewer input nor a provisional root
/// may displace the old conversation in this interval.
fn clearing() -> (DirectAgentHandle, CoreInstall, Value) {
    let mut body = guarded_codex_core().checkpoint_body();
    body.driver["root"] = OLD.into();
    body.driver["confirmed"] = true.into();
    body.driver["next_id"] = 7.into();
    body.driver["provider"] = "openai".into();
    let mut core = restored_codex_core(body, 0);
    core.reconcile(&adoption_info(0, None));
    core.notice(NoticeKind::Info, "old history".into());
    let handle = serving(core);
    let (_, _, seen, _) = handle.attach().unwrap();
    assert_eq!(handle.restart_decision().conversation.as_deref(), Some(OLD));
    handle
        .viewer_input(seen, DirectAgentInput::NewConversation)
        .unwrap();
    let read = write_one(&handle, "config/read");
    let reply = json!({"id":read["id"],"result":{
        "config":{"model_provider":"openai","sandbox_mode":"workspace-write",
            "default_permissions":null,"developer_instructions":"Project instructions"},
        "layers":[{"name":{"type":"project","dotCodexFolder":"/home/user/project/.codex"},
            "version":"1","config":{"developer_instructions":"Project instructions"},"disabledReason":null}],
        "origins":{}
    }});
    receive(&handle, format!("{reply}\n").as_bytes());
    let start = write_one(&handle, "thread/start");
    assert_eq!(start["params"]["sessionStartSource"], "clear");
    handle.viewer_input(seen, identified("viewer")).unwrap_err();
    handle.input(identified("agent")).unwrap();
    with_core(&handle, |core| {
        assert!(core.driver.queued("agent"));
        assert!(core.record.get("viewer").is_none());
        assert!(core.intents.is_empty());
        assert_eq!(core.conversation, 0);
        assert_eq!(core.status().conversation.as_deref(), Some(OLD));
    });
    let reply = json!({"id":start["id"],"result":{
        "thread":{"id":NEW,"parentThreadId":null,"ephemeral":false,"modelProvider":"openai",
            "cwd":"/home/user/project","source":"appServer","turns":[]},
        "model":"gpt-5.4","modelProvider":"openai","reasoningEffort":"high",
        "cwd":"/home/user/project","approvalPolicy":"on-request","approvalsReviewer":"auto_review",
        "sandbox":{"type":"workspaceWrite","writableRoots":[],"networkAccess":false,
            "excludeTmpdirEnvVar":false,"excludeSlashTmp":false}
    }});
    (handle, seen, reply)
}

/// The two failure sets must survive the same checkpoint. Repeat only
/// the current root's failure after adoption. Otherwise a lost candidate
/// could be reconstructed from the tail and the test would still pass.
#[test]
fn mcp_failures_survive_adoption_during_clear() {
    let (handle, _, reply) = clearing();
    let report = |thread: &str, name: &str| {
        let update = json!({"method":"mcpServer/startupStatus/updated","params":{
            "threadId":thread,"name":name,"environmentId":null,"status":"failed",
            "error":"private error","failureReason":null
        }});
        format!("{update}\n")
    };
    let reports = report(OLD, "original") + &report(NEW, "candidate");
    receive(&handle, reports.as_bytes());
    let mut adopted = with_core(&handle, |core| {
        let body = core.checkpoint_body();
        assert!(!body.driver.to_string().contains("private error"));
        restored_codex_core(body, core.offset())
    });
    adopted.reconcile(&adoption_info(adopted.offset(), None));
    let check = |core: &Core, server: &str| {
        let warnings: Vec<_> = core
            .transcript_events()
            .into_iter()
            .filter_map(|event| match event {
                DirectAgentOutput::Notice {
                    kind: NoticeKind::Warning,
                    text,
                } => Some(text),
                _ => None,
            })
            .collect();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains(server));
    };
    check(&adopted, "original");
    adopted.on_output(
        adopted.offset(),
        Stream::Stdout,
        report(OLD, "original").as_bytes(),
        11,
    );
    check(&adopted, "original");
    adopted.on_output(
        adopted.offset(),
        Stream::Stdout,
        format!("{reply}\n").as_bytes(),
        12,
    );
    assert_eq!(adopted.driver.unconfirmed_conversation(), Some(NEW));
    check(&adopted, "candidate");
}

/// Restart can take the old conversation during a clear. It takes
/// the message for recall, never for automatic resend. A failed
/// restart must leave the original queue intact, so either a Stop
/// or a refused opening can still release it to the old root once.
#[test]
fn restart_during_a_candidate_keeps_a_copy_of_the_waiting_prompt() {
    for stop in [false, true] {
        let (handle, seen, reply) = clearing();
        let carried = handle.carried_run();
        assert_eq!(carried.conversation.as_deref(), Some(OLD));
        assert!(!carried.unconfirmed);
        let (record, list) = carried.prompts.unwrap();
        assert_eq!(record.get("agent").unwrap().state, PromptState::Undelivered);
        assert_eq!(list.0.len(), 1);
        assert_eq!(list.0[0].text.as_deref(), Some("go"));
        let mut next = guarded_codex_core();
        next.carry_prompts(record, list);
        assert!(next.undelivered.contains("agent"));
        assert!(!next.driver.queued("agent"));
        let pending = with_core(&handle, |core| {
            assert!(core.driver.queued("agent"));
            core.driver.pending_change(&core.plan).unwrap()
        });
        assert_eq!(
            pending.kind,
            PendingKind::Clear {
                named: false,
                can_give_up: true
            }
        );
        if stop {
            handle
                .viewer_input(
                    seen,
                    DirectAgentInput::Stop {
                        target: StopTarget::Pending { id: pending.id },
                    },
                )
                .unwrap();
        } else {
            let refusal = json!({"id":reply["id"],"error":{"code":-32600,"message":"refused"}});
            receive(&handle, format!("{refusal}\n").as_bytes());
        }
        receive(&handle, format!("{reply}\n").as_bytes());
        let request = write_one(&handle, "turn/start");
        assert_eq!(request["params"]["threadId"], OLD);
        assert_eq!(handle.attach().unwrap().2, seen);
        assert_eq!(
            handle.status().core.unwrap().conversation.as_deref(),
            Some(OLD)
        );
    }
}

/// Why: Codex opens the files a message names. They were checked when each
/// prompt arrived, but a prompt can wait for hours and a file can be
/// replaced meanwhile, so they are checked again right before the write.
/// Checking only the first prompt of a shared message would let the others'
/// files through.
///
/// Specified: of a message that carries three prompts, the first without
/// files and the others with one each, all files are asked about, and one
/// bad file of any prompt holds the message back.
#[test]
fn every_prompt_of_a_message_has_its_files_rechecked() {
    let core = crate::direct_agent::checkpoint::tests::codex_prompts_together();
    let intent = core
        .intents
        .iter()
        .find(|i| !i.joined.is_empty())
        .expect("premise: the prompts share a message");
    let check = |bad: &str| {
        files_stand(intent, core.driver.as_ref(), |files| {
            files.iter().all(|file| file != bad)
        })
    };
    assert!(check("/uploads/elsewhere"));
    assert!(!check("/uploads/one"));
    assert!(!check("/uploads/two"));
}

/// Reproduce the part of adoption between replay and publication.
/// A checkpoint cannot tell us whether withdrawal committed. Use
/// the runtime's real gate with no store, as in the peer fixture.
/// The service tests exercise the database claim independently.
async fn adopt_unconfirmed(core: Core) -> DirectAgentHandle {
    assert!(core.withdraw_capture);
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connecting,
        core: None,
        refused_before: false,
    });
    {
        let mut state = handle.shared.state.lock().unwrap();
        state.core = Some(core);
        state.followed = true;
    }
    assert!(handle.attach().is_err());
    assert!(matches!(take_input(&handle.shared, 0), Ok(None)));
    assert!(withdraw_capture(&handle.shared).await.is_ok());
    publish_status(&handle.shared, true);
    assert!(handle.attach().is_ok());
    handle
}

/// A split config reply can contain fields the driver would discard.
/// Adoption must rebuild it from the journal without duplicating stderr.
#[test]
fn partial_codex_replies_stay_in_the_journal() {
    let mut core = guarded_codex_core();
    let private = br#"{"result":{"private":"do not copy"}}"#;
    core.on_output(0, Stream::Stdout, private, 1);
    let at = core.offset();
    core.on_output(at, Stream::Stderr, b"warning", 2);
    let offset = core.checkpoint_offset();
    assert_eq!(offset, 0);
    let body = core.checkpoint_body();
    assert!(body.runtime.stdout_partial.is_empty());
    let mut adopted = restored_codex_core(body, offset);
    adopted.on_output(offset, Stream::Stdout, private, 3);
    adopted.on_output(at, Stream::Stderr, b"warning!", 4);
    assert_eq!(adopted.stdout.partial, private);
    assert_eq!(adopted.stderr.partial, b"warning!");
    let mut lost = restored_codex_core(core.checkpoint_body(), offset);
    lost.on_gap(offset, at, 5);
    assert!(lost.stdout.skipping);
}

/// Crash first inside the opening reply, then between the host's
/// commit and the capture withdrawal. The first adopter still owns
/// the old root. The second owes the withdrawal before it can send
/// the held message or unsubscribe. A written prompt alone must not
/// make the newly opened conversation resumable. Adopt again after
/// the host wrote the prompt to rule out a duplicate submission.
#[tokio::test]
async fn a_candidate_and_its_first_prompt_survive_both_commit_boundaries() {
    let (handle, _, reply) = clearing();
    let line = format!("{reply}\n");
    let split = line.find(NEW).unwrap() + 8;
    receive(&handle, &line.as_bytes()[..split]);
    let mut partial = with_core(&handle, |core| {
        assert!(core.stdout.partial.ends_with(&NEW.as_bytes()[..8]));
        let offset = core.checkpoint_offset();
        let mut restored = restored_codex_core(core.checkpoint_body(), offset);
        restored.on_output(offset, Stream::Stdout, &line.as_bytes()[..split], 0);
        restored
    });
    partial.reconcile(&adoption_info(partial.offset(), None));
    let handle = serving(partial);
    let (_, mut old, seen, _) = handle.attach().unwrap();
    assert_eq!(handle.restart_decision().conversation.as_deref(), Some(OLD));
    let before = with_core(&handle, |core| core.input_mark());
    receive(&handle, &line.as_bytes()[split..]);
    assert!(
        accept_checkpoint(&handle.shared, before, None)
            .await
            .is_ok()
    );
    assert!(handle.attach().is_err());
    assert!(matches!(
        old.try_recv(),
        Err(broadcast::error::TryRecvError::Empty)
    ));
    assert_eq!(
        handle.viewer_input(seen, identified("late")).unwrap_err(),
        SENT_BEFORE_READOPTION
    );
    assert!(handle.restart_decision().unconfirmed);
    let (mut adopted, mark) = with_core(&handle, |core| {
        assert!(core.opening_unsaved() && core.withdraw_capture);
        assert_eq!(core.conversation, 1);
        assert!(core.assign(0));
        (
            restored_codex_core(core.checkpoint_body(), core.offset()),
            core.input_mark(),
        )
    });
    assert!(matches!(take_input(&handle.shared, 0), Ok(None)));
    assert!(accept_checkpoint(&handle.shared, mark, None).await.is_ok());
    refresh(&handle.shared);
    assert!(old.is_closed());
    let (snapshot, _, current, _) = handle.attach().unwrap();
    assert_ne!(current, seen);
    assert!(matches!(snapshot, DirectAgentOutput::Snapshot(s) if s.conversation == 1));
    adopted.reconcile(&adoption_info(adopted.offset(), None));
    assert!(adopted.withdraw_capture);
    assert_eq!(adopted.driver.unconfirmed_conversation(), Some(NEW));
    assert!(!adopted.transcript_events().iter().any(|event| matches!(
        event, DirectAgentOutput::Notice { text, .. } if text == "old history"
    )));
    assert!(adopted.assign(0));
    let handle = adopt_unconfirmed(adopted).await;
    let (start, mut written, end) = with_core(&handle, |core| {
        let requests: Vec<Value> = core
            .intents
            .iter()
            .map(|i| serde_json::from_slice(&i.bytes).unwrap())
            .collect();
        assert_eq!(requests.len(), 2);
        let unsubscribe = requests
            .iter()
            .find(|r| r["method"] == "thread/unsubscribe")
            .unwrap();
        assert_eq!(unsubscribe["params"]["threadId"], OLD);
        let start = requests
            .iter()
            .find(|r| r["method"] == "turn/start")
            .unwrap();
        assert_eq!(start["params"]["threadId"], NEW);
        let end = core.intents.back().unwrap().end().unwrap();
        (
            start.clone(),
            restored_codex_core(core.checkpoint_body(), core.offset()),
            end,
        )
    });
    assert!(matches!(take_input(&handle.shared, 0), Ok(Some(_))));
    written.reconcile(&Info {
        input_accepted: end,
        input_written: end,
        ..adoption_info(written.offset(), None)
    });
    assert!(written.intents.is_empty());
    assert!(written.record.get("agent").unwrap().open());
    let handle = adopt_unconfirmed(written).await;
    assert!(handle.restart_decision().unconfirmed);
    let reply = json!({"id":start["id"],"result":{"turn":{"id":"first"}}});
    receive(&handle, format!("{reply}\n").as_bytes());
    assert!(handle.status().core.unwrap().conversation.is_none());
    let mark = with_core(&handle, |core| {
        assert!(core.record.get("agent").unwrap().read);
        let confirmed = restored_codex_core(core.checkpoint_body(), core.offset());
        assert_eq!(confirmed.status().conversation.as_deref(), Some(NEW));
        assert!(!confirmed.withdraw_capture);
        core.input_mark()
    });
    assert!(accept_checkpoint(&handle.shared, mark, None).await.is_ok());
    refresh(&handle.shared);
    assert_eq!(
        handle.status().core.unwrap().conversation.as_deref(),
        Some(NEW)
    );
}

/// A gateway that needs sign-in ends setup before any authenticated RPC.
/// Even after a good gateway check a returned workspace-write sandbox
/// with network access must fail Guarded before a prompt can reach it.
#[tokio::test]
async fn codex_refuses_a_failed_gateway_or_an_unguarded_opening() {
    for (format, scenario) in [
        (11, "gateway"),
        (11, "network"),
        (12, "gateway"),
        (13, "gateway"),
    ] {
        let host = peer_from(format, scenario).await;
        let handle = DirectAgentHandle::start(host.config.clone());
        until(&handle, scenario, |s| {
            matches!(session(s), SessionStatus::Error { .. })
        })
        .await;
        let (snapshot, _, seen, _) = handle.attach().unwrap();
        assert_eq!(phase_of(&snapshot), DirectAgentPhase::Failed);
        let error = handle.status().core.unwrap().error.unwrap();
        assert!(
            error.contains(if scenario == "gateway" {
                "gateway"
            } else {
                "Guarded"
            }),
            "{error}"
        );
        assert!(handle.viewer_input(seen, identified("refused")).is_err());
        let info = close_runtime(&host, &handle).await;
        check_exchange(&host, &info, scenario == "gateway");
    }
}

// ---- Model switches across adoption -------------------------------------

/// The saved read has already reached the app server. A silent peer
/// leaves just the overdue RPC timer to resolve the switch. The host's
/// input position catches a duplicate read or a replayed start.
/// An unrelated MCP failure must stay recorded across that timeout.
#[tokio::test]
async fn format_twelve_adopts_a_switch_read() {
    adopts_switch_read(12).await;
}

/// Format 13 keeps the previous switch states and can resume a
/// reading without a fresh report. A peer that neither answers nor
/// writes anything rules out reinitialization as its source.
#[tokio::test]
async fn format_thirteen_codex_golden_checkpoints_are_adopted() {
    adopts_context_and_switch(13).await;
}

/// Keep the same no-replay guarantee when the host understands
/// permission history but has received no permission command.
#[tokio::test]
async fn format_fourteen_codex_golden_checkpoints_are_adopted() {
    adopts_context_and_switch(14).await;
}

/// A Codex session written alongside Claude sessions still has its
/// own switch and usage state. Adoption must continue the same turn.
#[tokio::test]
async fn format_fifteen_codex_golden_checkpoints_are_adopted() {
    adopts_context_and_switch(15).await;
}

/// An ACP-only change advances the header for Codex too. Its switch
/// and context must survive without a fresh exchange with the agent.
#[tokio::test]
async fn format_sixteen_codex_golden_checkpoints_are_adopted() {
    adopts_context_and_switch(16).await;
}

/// Run identity comes from the host, outside the checkpoint. Give the
/// golden writer a matching viewer and host so it can exercise admission
/// without depending on a live process or a wall-clock deadline.
pub(crate) fn request_fixture_compact(core: &mut Core) {
    let run = farhelm_proto::FailedRun::Id([1; 16]);
    core.run_id = Some(run);
    core.on_viewer_input(
        DirectAgentInput::Compact {
            request_id: "manual".into(),
            run,
            conversation: core.conversation,
        },
        1000,
    )
    .unwrap();
}

/// Codex can begin a turn of its own while the compaction is on its way
/// to the host. A Stop naming that turn has to interrupt it, though the
/// desktop stops the compaction first while both run. A number nobody
/// can see still does nothing.
#[test]
fn a_turn_stop_reaches_only_work_beside_the_compaction() {
    let mut core = codex_open(None, true);
    request_fixture_compact(&mut core);
    assert!(core.assign(0));
    let start = core.intents[0].delivery.start().unwrap();
    core.intents[0].delivery = Delivery::Handing { start };
    let begun = json!({"method":"turn/started","params":{
        "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7",
        "turn":{"id":"own","items":[],"status":"inProgress","error":null}}});
    stdout(&mut core, format!("{begun}\n").as_bytes(), 1100);
    let view = core.driver.view();
    assert!(view.meta.compacting());
    let turn = view.turn.expect("the viewer sees Codex's own turn").turn;
    for (named, sent) in [(turn + 1, 0), (turn, 1)] {
        core.on_viewer_input(
            DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: named },
            },
            1200,
        )
        .unwrap();
        let interrupts = core
            .intents
            .iter()
            .filter(|intent| {
                serde_json::from_slice::<Value>(&intent.bytes).unwrap()["method"]
                    == "turn/interrupt"
            })
            .count();
        assert_eq!(interrupts, sent);
    }
    assert!(core.driver.view().meta.compacting());
}

/// Keep pending model changes and manual compaction evidence tied to
/// their original Codex host. Only the staged fixture needs more output.
#[tokio::test(flavor = "multi_thread")]
async fn format_seventeen_codex_golden_checkpoints_are_adopted() {
    adopts_context_and_switch(17).await;
    adopts_compact(17, "codex-compact-staged", &codex_compact_tail()).await;
    adopts_compact(17, "codex-compact-completed", "").await;
}

/// Why: a supervisor can restart while Codex holds a message it accepted
/// for the running turn. Sending it again would ask twice. Showing it as
/// read, or forgetting it, would tell the user something nobody knows.
///
/// Specified: every state of format 17 is adopted as before. Of the saved
/// messages Codex had accepted one and not yet answered another. Its answer
/// arrived while no supervisor watched. Both are then listed for the
/// current step, ahead of the two waiting for the turn. If Codex also added
/// the first one meanwhile, that one is in the conversation once, after the
/// one read earlier, and no longer listed. Nothing is written to the host
/// either way.
#[tokio::test(flavor = "multi_thread")]
async fn format_eighteen_codex_golden_checkpoints_are_adopted() {
    adopts_codex_goldens_with_steers(18).await;
}

/// The header advanced for Claude's effort alone. A Codex host must still
/// settle the messages it accepted, as in format 18.
#[tokio::test(flavor = "multi_thread")]
async fn format_nineteen_codex_golden_checkpoints_are_adopted() {
    adopts_codex_goldens_with_steers(19).await;
}

/// An ACP-only format change must leave Codex's checkpoints usable.
/// In particular, adoption must never repeat a steer.
#[tokio::test(flavor = "multi_thread")]
async fn format_twenty_codex_golden_checkpoints_are_adopted() {
    adopts_codex_goldens_with_steers(20).await;
}

/// The format 18 test specifies the states all later formats retain.
async fn adopts_codex_goldens_with_steers(format: u16) {
    adopts_context_and_switch(format).await;
    adopts_compact(format, "codex-compact-staged", &codex_compact_tail()).await;
    adopts_compact(format, "codex-compact-completed", "").await;

    let blob = golden_blob(format, "codex-steers");
    let saved = checkpoint::decode(&blob).unwrap();
    let client = &saved.driver["input"]["accepted"][0]["client_id"];
    assert!(client.is_string());
    let item = json!({"method":"item/started","params":{
        "threadId":"019435b7-ae5c-7be2-b081-dc2e37731aa7","turnId":"first",
        "item":{"type":"userMessage","id":"u2","content":[],"clientId":client}}});
    // The saved request's deadline is long past by the real clock. Without
    // its answer in the journal, adoption would fail the session as timed
    // out, and the test would pass only by attaching before that happens.
    let answer = json!({"id":10,"result":{"turnId":"first"}});
    use farhelm_proto::direct_agent::WaitsOn::{CurrentStep, TurnEnd};
    for (tail, read, listed) in [
        (
            format!("{answer}\n"),
            &["read"][..],
            &[
                ("accepted", Some(CurrentStep)),
                ("sent", Some(CurrentStep)),
                ("held", Some(TurnEnd)),
                ("queued", Some(TurnEnd)),
            ][..],
        ),
        (
            format!("{item}\n{answer}\n"),
            &["read", "accepted"],
            &[
                ("sent", Some(CurrentStep)),
                ("held", Some(TurnEnd)),
                ("queued", Some(TurnEnd)),
            ],
        ),
    ] {
        let script = format!("printf '%s' '{tail}'; exec cat >/dev/null");
        let mut host = host(&script, blob.clone()).await;
        host.config.kind = AgentKind::CodexDirect;
        until_host_info(&host.config.socket, "the journaled item", |info| {
            info.end == tail.len() as u64 && info.child_exit.is_none()
        })
        .await;
        let handle = DirectAgentHandle::start(host.config.clone());
        until(&handle, "the saved Codex turn", |s| {
            s.link == Link::Connected && session(s) == SessionStatus::Running
        })
        .await;
        let DirectAgentOutput::Snapshot(state) = handle.attach().unwrap().0 else {
            panic!("expected the attachment snapshot");
        };
        let rows: Vec<_> = state
            .transcript
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::UserPrompt { prompt_id, .. } => prompt_id.as_deref(),
                _ => None,
            })
            .filter(|id| *id != "switch")
            .collect();
        assert_eq!(rows, read);
        let waits: Vec<_> = state
            .queued_prompts
            .iter()
            .map(|p| (&*p.prompt_id, p.wait.map(|wait| wait.on)))
            .collect();
        assert_eq!(waits, listed);
        let info = close_runtime(&host, &handle).await;
        assert_eq!(info.input_accepted, 0, "a message was sent again");
    }
}

/// The compact turn has no transcript row. Its live item still
/// dates activity, and a supervisor returning to a completed turn
/// must mark the work unseen even if it missed the entire tail.
#[test]
fn codex_compact_dates_the_item_and_the_replayed_result() {
    let tail = codex_compact_tail();
    let (item, turn) = tail.split_at(tail.find('\n').unwrap() + 1);
    for replay in [false, true] {
        let mut core = restored_codex_blob(&golden_blob(17, "codex-compact-staged"), 0);
        let saved = core.last_activity_ms;
        let end = if replay { tail.len() as u64 } else { 0 };
        core.reconcile(&adoption_info(end, None));
        assert!(core.driver.view().meta.compacting());
        stdout(&mut core, item.as_bytes(), 2000);
        assert_eq!(core.last_activity_ms, if replay { saved } else { 2000 });
        stdout(&mut core, turn.as_bytes(), 3000);
        assert_eq!(core.driver.view().meta.context.unwrap().used, 34_498);
        assert_eq!(core.last_activity_ms, 3000);
        stdout(&mut core, &codex_usage(20_000), 4000);
        assert_eq!(core.last_activity_ms, 3000);
    }
}

/// The saved deadline has long expired. Journal both completions
/// before adoption so the staged sample can only survive if replay
/// precedes timeout. A completed operation needs no peer traffic.
async fn adopts_compact(format: u16, name: &str, tail: &str) {
    use farhelm_proto::direct_agent::{CompactStatus, ContextSource};

    let script = format!("printf '%s' '{tail}'; exec cat >/dev/null");
    let mut host = host(&script, golden_blob(format, name)).await;
    host.config.kind = AgentKind::CodexDirect;
    until_host_info(&host.config.socket, name, |info| {
        info.end == tail.len() as u64 && info.child_exit.is_none()
    })
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, name, |s| {
        s.link == Link::Connected && session(s) == SessionStatus::Idle
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().unwrap();
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("expected the attachment snapshot");
    };
    let op = state.meta.compact.unwrap();
    assert_eq!(op.request_id, "manual");
    assert_eq!(op.status, CompactStatus::Succeeded);
    let pair = state.meta.context.unwrap();
    assert_eq!(
        (pair.used, pair.size, pair.source),
        (34_498, 258_400, ContextSource::CodexEstimate)
    );
    let info = close_runtime(&host, &handle).await;
    assert_eq!(info.input_accepted, 0, "{name} repeated a write");
    assert_eq!(info.end, tail.len() as u64);
}

/// A silent host cannot supply fresh evidence. Everything visible here
/// must come from the saved turn and its original settings.
async fn adopts_context_and_switch(format: u16) {
    adopts_switch_read(format).await;
    let blob = golden_blob(format, "codex-context");
    let mut host = host("exec cat >/dev/null", blob).await;
    host.config.kind = AgentKind::CodexDirect;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the saved Codex turn", |s| {
        session(s) == SessionStatus::Running
    })
    .await;
    let (snapshot, _, _, _) = handle.attach().expect("attach to the adopted turn");
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("expected the attachment snapshot");
    };
    assert_eq!(state.meta.context, ContextUsage::new(42_000, 100_000));
    assert!(!state.meta.compact_supported);
    assert_eq!(state.queued_prompts[0].prompt_id, "held");
    let info = close_runtime(&host, &handle).await;
    assert_eq!(info.input_accepted, 0);
    assert_eq!(info.end, 0);
}

/// A saved switch must time out exactly as it would without the
/// supervisor restart, with or without an unrelated MCP warning.
async fn adopts_switch_read(format: u16) {
    for name in ["codex-switch", "codex-mcp"] {
        let blob = golden_blob(format, name);
        let saved = checkpoint::decode(&blob).unwrap();
        assert_eq!(saved.driver["mcp_failures"].is_array(), name == "codex-mcp");
        assert_eq!(saved.driver["pending"][0]["call"], "SwitchRead");
        assert_eq!(saved.driver["pending"][0]["deadline_ms"], 61100);
        let mut host = host("exec cat >/dev/null", blob).await;
        host.config.kind = AgentKind::CodexDirect;
        let handle = DirectAgentHandle::start(host.config.clone());
        until_core(&handle, "expiration of the adopted settings read", |core| {
            core.driver.save()["settings"]["unverified"]["model"] == "second"
        })
        .await;
        with_core(&handle, |core| {
            assert_eq!(
                core.driver.save()["mcp_failures"],
                saved.driver["mcp_failures"]
            );
            assert!(core.driver.queued("held"));
            assert!(core.driver.open_work().turn.is_some());
            assert!(core.driver.settled_config_overrides().is_none());
        });
        let info = close_runtime(&host, &handle).await;
        assert_eq!(info.input_accepted, 0);
    }
}

/// Format 12 lists steers and starting prompts together. On a named
/// resume this first turn could be an early goal with a missed reroute
/// even though a prompt is already recorded. A fresh launch with the
/// same turn is covered by codex_context_follows_the_retained_tail.
#[test]
fn a_prompt_does_not_prove_the_model_of_a_legacy_resumed_goal() {
    let mut source = codex_turn();
    let mut body = source.checkpoint_body();
    body.plan.conversation = Some(OLD.into());
    let blob = checkpoint::tests::encode_before_waits(checkpoint::FORMAT_V12, body);
    let mut replay = restored_codex_blob(&blob, source.offset());
    let sample = codex_usage(42_000);
    let info = adoption_info(source.offset() + sample.len() as u64, None);
    replay.reconcile(&info);
    stdout(&mut replay, &sample, 1200);
    assert!(replay.caught_up_with(&info));
    assert_eq!(replay.driver.view().meta.context, None);
}

/// A legacy writer could observe the next goal, lose its reroute and
/// then publish it with a fresh clock once the previous steer settled.
/// Reconstruct the saved counters before and after the gap. A clear
/// keeps the item counter but starts a new answer namespace.
#[test]
fn a_dated_legacy_successor_can_still_have_lost_its_reroute() {
    let skip = 1_u64 << 32;
    for (next, revision, visible) in [(0, 0, true), (skip, skip, false), (skip, 0, true)] {
        let mut source = codex_turn();
        let mut body = source.checkpoint_body();
        body.driver["input"]["last_turn"] = json!(2);
        body.driver["input"]["turn"]["number"] = json!(2);
        body.driver["projection"] = json!({
            "next":next,"items":[],"plan":[],"unknown_item":false,
            "answers":{"thread":1,"revision":revision,"withheld":[],"saturated":false}
        });
        let blob = checkpoint::tests::encode_before_waits(checkpoint::FORMAT_V12, body);
        let mut replay = restored_codex_blob(&blob, source.offset());
        let sample = codex_usage(42_000);
        let info = adoption_info(source.offset() + sample.len() as u64, None);
        replay.reconcile(&info);
        stdout(&mut replay, &sample, 1200);
        assert!(replay.caught_up_with(&info));
        assert_eq!(replay.driver.view().meta.context.is_some(), visible);
    }
}

/// The saved reading can be stale by the time a supervisor adopts the
/// host. Replay can supply a first reading, replace one or invalidate
/// it entirely. Restart carries the conversation into a different run.
#[test]
fn codex_context_follows_the_retained_tail() {
    let mut source = codex_turn();
    let offset = source.offset();
    // With no switch, MCP failure or reading this turn fits format 12.
    let old =
        checkpoint::tests::encode_before_waits(checkpoint::FORMAT_V12, source.checkpoint_body());
    let mut replay = restored_codex_blob(&old, offset);
    assert_eq!(replay.driver.view().meta.context, None);
    let first = codex_usage(42_000);
    let end = offset + first.len() as u64;
    let info = adoption_info(end, None);
    replay.reconcile(&info);
    assert!(!replay.caught_up_with(&info));
    stdout(&mut replay, &first, 1200);
    assert!(replay.caught_up_with(&info));
    assert_eq!(
        replay.driver.view().meta.context,
        ContextUsage::new(42_000, 100_000)
    );
    let blob = checkpoint::encode(replay.checkpoint_body());
    let mut adopted = restored_codex_blob(&blob, end);
    assert_eq!(
        adopted.driver.view().meta.context,
        ContextUsage::new(42_000, 100_000)
    );
    let tail = [codex_usage(51_000), codex_usage(20_000)].concat();
    let info = adoption_info(end + tail.len() as u64, None);
    adopted.reconcile(&info);
    assert!(!adopted.caught_up_with(&info));
    stdout(&mut adopted, &tail, 1300);
    assert!(adopted.caught_up_with(&info));
    assert_eq!(
        adopted.driver.view().meta.context,
        ContextUsage::new(20_000, 100_000)
    );
    assert_eq!(adopted.transcript_events(), source.transcript_events());
    assert!(adopted.driver.queued("held"));
    assert!(adopted.intents.is_empty());

    let mut lost = restored_codex_blob(&blob, end);
    lost.reconcile(&info);
    lost.on_gap(end, info.end, 1300);
    assert!(lost.caught_up_with(&info));
    assert_eq!(lost.driver.view().meta.context, None);

    // Restart passes the settled record and any new warnings along
    // with the visible history. None of them may re-create the meter.
    let carry = adopted.carried_run();
    assert_eq!(carry.conversation.as_deref(), Some(OLD));
    assert!(!carry.transcript.is_empty());
    let restart = initial_checkpoint(
        AgentKind::CodexDirect,
        None,
        LaunchPlan {
            restart: true,
            conversation: carry.conversation.clone(),
            ..adopted.plan.clone()
        },
        carry,
        crate::direct_agent::TEST_RUN_TAG + 1,
    )
    .unwrap();
    let restarted = restored_codex_blob(&restart, 0);
    assert_eq!(restarted.driver.view().meta.context, None);
    assert!(
        restarted
            .transcript_events()
            .starts_with(&adopted.transcript_events())
    );
}

/// End the original local turn without reporting its effective settings.
fn completion() -> Vec<u8> {
    let message = json!({"method":"turn/completed","params":{
        "threadId":OLD,"turn":{"id":"first","status":"completed"}
    }});
    format!("{message}\n").into_bytes()
}

/// An idle queue alone wouldn't distinguish release from a dropped entry.
/// Require exactly one start, for the waiting prompt.
fn check_release(core: &Core) {
    assert!(!core.driver.queued("held"));
    assert_eq!(core.intents.len(), 1);
    assert_eq!(core.intents[0].prompt_id.as_deref(), Some("held"));
    let request: Value = serde_json::from_slice(&core.intents[0].bytes).unwrap();
    assert_eq!(request["method"], "turn/start");
}

/// With a waiting prompt the absolute post-turn deadline is shorter
/// than the RPC timeout. It must survive adoption, but even an overdue
/// timer must let a journaled confirmation win. Re-adopt after the reply
/// to check the saved position and that neither action repeats.
#[test]
fn an_adopted_switch_waits_for_replay_before_expiring() {
    let mut source = codex_switch();
    assert_eq!(source.driver_deadline_ms(), Some(61100));
    stdout(&mut source, &completion(), 1500);
    assert_eq!(source.driver_deadline_ms(), Some(3500));
    assert!(source.driver.queued("held"));
    let offset = source.offset();
    let blob = checkpoint::encode(source.checkpoint_body());
    let mut silent = restored_codex_blob(&blob, offset);
    silent.reconcile(&adoption_info(offset, None));
    assert!(silent.begin(3400));
    assert_eq!(
        silent.wake_after(3400, true),
        Some(Duration::from_millis(100))
    );
    silent.settle_driver_deadline(3499);
    assert!(silent.intents.is_empty());
    silent.settle_driver_deadline(3500);
    check_release(&silent);
    assert!(silent.driver.settled_config_overrides().is_none());
    assert_eq!(
        silent.driver.save()["settings"]["unverified"]["model"],
        "second"
    );

    let reply = json!({"id":8,"result":{"thread":{
        "id":OLD,"parentThreadId":null,"ephemeral":false,"source":"appServer",
        "modelProvider":"openai","cwd":"/home/user/project",
        "model":"second","reasoningEffort":"high"
    }}});
    let bytes = format!("{reply}\n");
    let end = offset + bytes.len() as u64;
    let mut replay = restored_codex_blob(&blob, offset);
    replay.reconcile(&adoption_info(end, None));
    replay.settle_driver_deadline(70000);
    assert!(replay.intents.is_empty());
    stdout(&mut replay, bytes.as_bytes(), 70000);
    assert!(replay.begin(70000));
    check_release(&replay);
    let expected = DirectConfigOverrides {
        model: Some("second".into()),
        effort: Some("high".into()),
        accepted_at: end,
    };
    assert_eq!(
        replay.driver.settled_config_overrides(),
        Some(expected.clone())
    );
    all_written(&mut replay);
    let mut after = restored_codex_core(replay.checkpoint_body(), end);
    after.reconcile(&adoption_info(end, None));
    assert!(after.begin(70001));
    assert!(after.intents.is_empty());
    assert_eq!(after.driver.settled_config_overrides(), Some(expected));
}

/// Recreate the two states a format 11 writer could leave behind.
/// It never sent a read, even after acceptance, so there is no such
/// request in the pending list or in the ID sequence.
fn legacy_switch(accepted: bool) -> Core {
    let mut core = if accepted {
        codex_switch()
    } else {
        codex_switch_start()
    };
    let mut body = core.checkpoint_body();
    let sent = body.driver["settings"]["sent"].as_object_mut().unwrap();
    assert_eq!(sent["accepted"], accepted);
    sent.remove("before");
    sent.remove("check");
    if accepted {
        body.driver["pending"] = json!([]);
        body.driver["next_id"] = json!(8);
    }
    let blob = checkpoint::tests::encode_before_waits(checkpoint::FORMAT_V11, body);
    restored_codex_blob(&blob, core.offset())
}

/// Earlier format 11 supervisors kept picks when the agent exited. The
/// strip outlives the agent, and neither a live step nor a repeated exit
/// reaches the driver after the restore. Without a withdrawal there, a
/// returning viewer would see a model waiting to apply, or being checked,
/// for as long as the session is listed.
#[test]
fn an_ended_legacy_session_withdraws_its_pick() {
    for was_sent in [false, true] {
        let mut core = legacy_switch(true);
        let mut settings = core.checkpoint_body().driver["settings"].clone();
        let sent = settings["sent"].as_object_mut().unwrap();
        sent.remove("before");
        sent.remove("check");
        if !was_sent {
            settings["pending"] = sent["requested"].clone();
            settings["sent"] = Value::Null;
        }
        // Today's exit withdraws the pick, so put back what the older
        // supervisor would have saved with the same exit.
        core.on_exited(ChildExit::Code(0), 1500, false);
        let mut body = core.checkpoint_body();
        assert!(body.runtime.exit.is_some());
        body.driver["settings"] = settings;
        let blob = checkpoint::tests::encode_before_waits(checkpoint::FORMAT_V11, body);

        let mut adopted = restored_codex_blob(&blob, core.offset());
        adopted.reconcile(&adoption_info(core.offset(), Some(ChildExit::Code(0))));
        assert!(adopted.begin(2000));
        let meta = adopted.driver.view().meta;
        assert!(meta.selection_phase.is_none(), "sent: {was_sent}");
        assert!(meta.config_options.iter().all(|o| o.pending.is_none()));
        assert!(!adopted.driver.has_unsettled_restored());
    }
}

/// A completed legacy start has no read to wake the runtime. If replay
/// fills the write-ahead record, the adopter must still settle the switch
/// once space opens, before admitting viewer input. A second adoption
/// while blocked must preserve that obligation.
#[test]
fn a_legacy_switch_waits_for_replay_and_room() {
    let mut core = legacy_switch(true);
    let mut journal = completion();
    journal.extend(flood(
        "pending",
        MAX_INTENTS - core.driver.step_bound().messages + 1,
    ));
    let end = core.offset() + journal.len() as u64;
    core.reconcile(&adoption_info(end, None));
    assert!(core.driver.has_unsettled_restored());
    stdout(&mut core, &journal, 1500);
    assert_eq!(core.offset(), end);
    assert!(core.driver.queued("held"));
    assert!(!core.step_room());
    assert!(!core.begin(1501));
    let mut core = restored_codex_core(core.checkpoint_body(), end);
    core.reconcile(&adoption_info(end, None));
    assert!(core.driver.has_unsettled_restored());
    all_written(&mut core);
    assert!(core.step_room());
    assert_eq!(
        core.on_input(identified("early"), 1502).unwrap_err(),
        NOT_READING_INPUT
    );
    assert!(core.begin(1503));
    assert!(!core.driver.has_unsettled_restored());
    assert_eq!(
        core.driver.save()["settings"]["unverified"]["model"],
        "second"
    );
    assert!(core.driver.settled_config_overrides().is_none());
    check_release(&core);
}

/// An acceptance replayed from the journal gets the ordinary read,
/// whereas a report for an already accepted start can still confirm it
/// before the adopter declares the setting unknown.
#[test]
fn replay_can_accept_or_confirm_a_legacy_switch() {
    let mut starting = legacy_switch(false);
    let ack = b"{\"id\":7,\"result\":{\"turn\":{\"id\":\"first\"}}}\n";
    starting.reconcile(&adoption_info(starting.offset() + ack.len() as u64, None));
    assert!(!starting.driver.has_unsettled_restored());
    stdout(&mut starting, ack, 1100);
    assert!(starting.begin(1100));
    assert_eq!(starting.intents.len(), 1);
    let read: Value = serde_json::from_slice(&starting.intents[0].bytes).unwrap();
    assert_eq!(read["method"], "thread/read");
    assert_eq!(read["id"], 8);

    let mut accepted = legacy_switch(true);
    let report = json!({"method":"thread/settings/updated","params":{"threadId":OLD,"threadSettings":{
        "model":"second","effort":"high","modelProvider":"openai","cwd":"/home/user/project",
        "approvalPolicy":"on-request","approvalsReviewer":"auto_review","activePermissionProfile":null,
        "sandboxPolicy":{"type":"workspaceWrite","writableRoots":[],"networkAccess":false,
        "excludeTmpdirEnvVar":false,"excludeSlashTmp":false}
    }}});
    let bytes = format!("{report}\n");
    let end = accepted.offset() + bytes.len() as u64;
    accepted.reconcile(&adoption_info(end, None));
    assert!(accepted.driver.has_unsettled_restored());
    stdout(&mut accepted, bytes.as_bytes(), 1500);
    assert!(accepted.begin(1501));
    assert!(!accepted.driver.has_unsettled_restored());
    assert!(accepted.intents.is_empty());
    assert_eq!(
        accepted
            .driver
            .settled_config_overrides()
            .unwrap()
            .accepted_at,
        end
    );
}
