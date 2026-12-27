//! Codex's opening and first turn through the same agent host and journal as ACP.
//! The only files the peer uses are in the host fixture's private directory.
//! The peer never opens paths it receives in protocol messages.

use super::*;

/// The peer logs each whole request before replying. At either refusal it
/// stays alive and stops logging so the host's input position can detect
/// *any* extra writes, including a login attempt after the gateway refused.
///
/// For the successful opening, hold the reply inside the thread ID.
/// Opening the FIFO for reading and writing before printing the
/// prefix guarantees a reader is present when the test releases the reply.
/// Accept one turn and leave it running so any replay would duplicate
/// work that still belongs to the original host.
const PEER: &str = r#"
receive() {
    IFS= read -r line || exit 1
    printf '%s\n' "$line" >> requests
    id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
}
reply() { printf '{"id":%s,"result":%s}\n' "$id" "$1"; }
receive
reply '{"userAgent":"test","codexHome":"/home/user/.codex","platformFamily":"unix","platformOs":"linux"}'
receive
receive
if [ "$scenario" = gateway ]; then
    reply '{"providerId":"openai","providerName":"OpenAI","required":true,"status":"notReady","error":null}'
    exec cat >/dev/null
fi
reply '{"providerId":"openai","providerName":"OpenAI","required":false,"status":null,"error":null}'
receive
reply '{"data":[],"nextCursor":null}'
receive
reply '{"requirements":null}'
receive
reply '{"config":{"model_provider":"openai","sandbox_mode":"workspace-write","default_permissions":null,"developer_instructions":"Project instructions"},"layers":[{"name":{"type":"project","dotCodexFolder":"/home/user/project/.codex"},"version":"1","config":{"developer_instructions":"Project instructions"},"disabledReason":null}],"origins":{}}'
receive
network=true
if [ "$scenario" = adopt ]; then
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
printf '%s' '"model":"gpt-5.4","modelProvider":"openai","reasoningEffort":"high","cwd":"/home/user/project","approvalPolicy":"on-request","approvalsReviewer":"auto_review",'
printf '"sandbox":{"type":"workspaceWrite","writableRoots":[],"networkAccess":%s,"excludeTmpdirEnvVar":false,"excludeSlashTmp":false}}}\n' "$network"
if [ "$scenario" = adopt ]; then
    receive
    reply '{"turn":{"id":"first","items":[],"status":"inProgress"}}'
fi
exec cat >/dev/null
"#;

/// Use the same stored launch for every outcome. The two failures differ
/// from the successful exchange only in what the app server reports.
pub(crate) async fn peer(scenario: &str) -> Host {
    let mut host = host(
        &format!("scenario={scenario}\n{PEER}"),
        golden_blob(11, "codex-initial"),
    )
    .await;
    host.config.kind = AgentKind::CodexDirect;
    host
}

/// Close only the supervisor side. Reading Info takes over the socket,
/// so wait for the runtime to relinquish it before inspecting the host.
async fn close_runtime(host: &Host, handle: &DirectAgentHandle) -> Info {
    assert!(handle.delivered(WAIT).await);
    handle.close();
    until(handle, "runtime close", |s| {
        matches!(s.link, Link::Closed { .. })
    })
    .await;
    let info = agent_host_info(&host.config.socket).await;
    assert_eq!(info.child_exit, None, "the scripted peer exited");
    info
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

/// A gateway that needs sign-in ends setup before any authenticated RPC.
/// Even after a good gateway check a returned workspace-write sandbox
/// with network access must fail Guarded before a prompt can reach it.
#[tokio::test]
async fn codex_refuses_a_failed_gateway_or_an_unguarded_opening() {
    for scenario in ["gateway", "network"] {
        let host = peer(scenario).await;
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
