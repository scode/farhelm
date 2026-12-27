//! Script the server one line at a time. Round-trip the driver between
//! lines so that a lost correlation field shows up at its first use.

use super::*;
use crate::direct_agent::checkpoint::tests::fixture_plan;

/// Start a new thread with instructions but no launch prompt. Nothing
/// beyond the opening handshake should be needed to reach Ready.
fn plan() -> LaunchPlan {
    LaunchPlan {
        initial_prompt: None,
        conversation: None,
        model: None,
        effort: None,
        ..fixture_plan()
    }
}

/// Drive one real decoding step and verify the write-ahead reservation
/// against the actual serialized messages, including their newlines.
fn step(driver: &mut CodexDriver, message: Value) -> Effects {
    *driver = CodexDriver::restore(driver.save()).unwrap();
    let mut out = Effects::observed(100);
    driver.on_line(
        &serde_json::to_vec(&message).unwrap(),
        Some(&[]),
        &plan(),
        100,
        &mut out,
        200,
    );
    let bound = driver.step_bound();
    assert!(out.outbound.len() <= bound.messages);
    assert!(out.outbound.iter().map(|m| m.bytes.len()).sum::<usize>() <= bound.bytes);
    out
}

/// Decode only a whole Codex line. A stray ACP version tag would
/// indicate the wrong protocol's encoding got onto this stream.
fn sent(out: &Effects, index: usize) -> Value {
    let bytes = &out.outbound[index].bytes;
    assert_eq!(bytes.last(), Some(&b'\n'));
    let message = rpc::decode(bytes).unwrap();
    assert!(message.get("jsonrpc").is_none());
    message
}

/// Stop immediately before gateway authorization, the last point
/// before provider-dependent work may start.
fn waiting_for_gateway() -> CodexDriver {
    let mut driver = CodexDriver::new(17);
    let mut out = Effects::observed(100);
    driver.begin(&plan(), &mut out);
    assert_eq!(out.outbound.len(), 1);
    let init = sent(&out, 0);
    assert_eq!(init["method"], "initialize");
    assert_eq!(init["params"]["capabilities"]["explicitGatewayOauth"], true);
    assert_eq!(init["params"]["capabilities"]["experimentalApi"], false);
    let out = step(
        &mut driver,
        json!({"id":init["id"],"result":{"codexHome":"/codex"}}),
    );
    assert_eq!(out.outbound.len(), 2);
    assert_eq!(sent(&out, 0), json!({"method":"initialized"}));
    assert_eq!(sent(&out, 1)["method"], "account/gatewayOAuth/read");
    driver
}

/// Check the RPC order and instruction boundary before making the
/// root authoritative. Never adopt identity from thread/started.
fn opening() -> CodexDriver {
    let mut driver = waiting_for_gateway();
    let gateway = json!({"providerId":"openai","required":false,"status":null,"error":null});
    let out = step(&mut driver, json!({"id":2,"result":gateway}));
    assert_eq!(sent(&out, 0)["method"], "configRequirements/read");
    let out = step(&mut driver, json!({"id":3,"result":{"requirements":null}}));
    let read = sent(&out, 0);
    assert_eq!(read["method"], "config/read");
    assert_eq!(
        read["params"],
        json!({"cwd":plan().cwd,"includeLayers":true})
    );
    let settings = json!({"config":{"model_provider":"openai","developer_instructions":"existing","private":"do not copy"},"layers":[]});
    let out = step(&mut driver, json!({"id":4,"result":settings}));
    let start = sent(&out, 0);
    assert_eq!(start["method"], "thread/start");
    assert_eq!(
        start["params"]["developerInstructions"],
        "existing\n\nFarhelm instructions pointer"
    );
    assert_eq!(start["params"]["ephemeral"], false);
    assert_eq!(start["params"]["approvalsReviewer"], "auto_review");
    assert!(start["params"].get("baseInstructions").is_none());
    assert!(!start.to_string().contains("do not copy"));
    assert!(!driver.save().to_string().contains("existing"));
    step(
        &mut driver,
        json!({"method":"thread/started","params":{"thread":{"id":"child"}}}),
    );
    assert_eq!(driver.phase(), DriverPhase::Starting);
    assert_eq!(driver.unconfirmed_conversation(), None);
    driver
}

/// Both copies of the folder and provider need to agree with the
/// earlier read for this to be a usable Guarded opening.
fn opened() -> Value {
    json!({
        "thread":{"id":"root","cwd":plan().cwd,"modelProvider":"openai","parentThreadId":null,"ephemeral":false,"source":"appServer"},
        "model":"example","reasoningEffort":null,"modelProvider":"openai","cwd":plan().cwd,
        "approvalPolicy":"on-request","approvalsReviewer":"auto_review",
        "sandbox":{"type":"workspaceWrite","networkAccess":false,"excludeTmpdirEnvVar":false,"excludeSlashTmp":false,"writableRoots":[]}
    })
}

/// A server request sharing our numeric ID, its text spelling and a
/// repeated reply cannot consume the pending gateway read. Timeout must
/// survive adoption and permanently bar a late successful answer. Name
/// the sign-in check in the notice so the user knows what failed.
#[test]
fn only_the_outstanding_gateway_reply_can_unlock_setup() {
    let mut driver = waiting_for_gateway();
    let deadline = driver.next_deadline_ms().unwrap();
    for id in [json!(2), json!("2")] {
        let out = step(&mut driver, json!({"method":"unknown","id":id,"params":{}}));
        assert_eq!(sent(&out, 0)["id"], id);
        assert_eq!(sent(&out, 0)["error"]["code"], -32601);
    }
    let out = step(&mut driver, json!({"id":1,"result":{"codexHome":"/codex"}}));
    assert!(out.outbound.is_empty());
    assert!(step(&mut driver, json!({"id":"2","result":{}})).is_empty());
    assert_eq!(driver.next_deadline_ms(), Some(deadline));
    let mut out = Effects::default();
    driver.on_deadline(deadline - 1, &mut out);
    assert!(out.is_empty());
    driver.on_deadline(deadline, &mut out);
    assert!(out.withdraw_unsent);
    assert!(matches!(driver.phase(), DriverPhase::Failed(reason)
            if reason.contains("timed out") && reason.contains("check gateway sign-in")
                && reason.contains("may have taken effect")
                && !reason.contains("gatewayOAuth")));
    assert_eq!(driver.next_deadline_ms(), None);
    assert!(step(&mut driver,json!({"id":2,"result":{"providerId":"openai","required":false,"status":null,"error":null}})).outbound.is_empty());
}

/// A late settings event for a child cannot end the root. An actual
/// root widening must fence further writes and interrupt exactly the
/// root's turn, even after the supervisor restarts. The warning must
/// survive too. No user turn was accepted, so Restart isn't available.
#[test]
fn widening_interrupts_only_the_running_root_and_latches_the_warning() {
    let mut driver = opening();
    step(&mut driver, json!({"id":5,"result":opened()}));
    assert_eq!(driver.phase(), DriverPhase::Ready);
    assert_eq!(driver.unconfirmed_conversation(), Some("root"));
    assert_eq!(driver.view().conversation, None);
    for thread in ["root", "child"] {
        step(
            &mut driver,
            json!({"method":"turn/started","params":{"threadId":thread,"turn":{"id":format!("{thread}-turn")}}}),
        );
    }
    let widening = |thread: &str| json!({"method":"thread/settings/updated","params":{"threadId":thread,"threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}}});
    assert!(step(&mut driver, widening("child")).is_empty());
    assert!(!driver.view().yolo_latched);
    let out = step(&mut driver, widening("root"));
    assert!(out.withdraw_unsent);
    assert_eq!(out.outbound.len(), 1);
    assert_eq!(out.outbound[0].kind, OutboundKind::Cancel);
    let interrupt = sent(&out, 0);
    assert_eq!(interrupt["method"], "turn/interrupt");
    assert_eq!(
        interrupt["params"],
        json!({"threadId":"root","turnId":"root-turn"})
    );
    assert!(step(&mut driver, widening("root")).outbound.is_empty());
    driver.after_supervisor_restart();
    assert!(driver.lost_session());
    assert!(driver.view().yolo_latched);
    assert!(matches!(driver.phase(), DriverPhase::Failed(reason)
        if reason.contains("may keep running even if the turn is interrupted")
            && reason.contains("Stop or Replace")));
}

/// A plausible thread ID alone proves neither root identity nor the
/// promised permissions. A bad result must leave no capture to publish.
#[test]
fn unsafe_opening_never_publishes_a_root() {
    let waiting = opening();
    for (pointer, value) in [
        ("/thread/parentThreadId", json!("parent")),
        ("/thread/ephemeral", json!(true)),
        ("/thread/id", json!("a".repeat(129))),
        ("/thread/modelProvider", json!("other")),
        ("/sandbox/networkAccess", json!(true)),
        ("/approvalsReviewer", json!("user")),
    ] {
        let mut bad = opened();
        *bad.pointer_mut(pointer).unwrap() = value;
        let mut driver = CodexDriver::restore(waiting.save()).unwrap();
        let out = step(&mut driver, json!({"id":5,"result":bad}));
        assert!(
            matches!(driver.phase(), DriverPhase::Failed(_)),
            "{pointer}"
        );
        assert!(out.outbound.is_empty());
        assert!(driver.root.is_none());
    }
}

/// Mixed envelopes and repeated fields must not reduce to whichever
/// interpretation happens to permit work.
#[test]
fn ambiguous_gateway_responses_fail_without_echoing_private_data() {
    for line in [
        r#"{"id":2,"result":{"required":true,"required":false,"providerId":"openai","error":null,"status":null}}"#,
        r#"{"id":2,"method":"example","result":{}}"#,
        r#"{"id":2,"result":{},"error":{"code":-32600,"message":"secret"}}"#,
        r#"{"id":2,"error":{"code":-32600,"message":"secret"}}"#,
    ] {
        let mut driver = waiting_for_gateway();
        let mut out = Effects::default();
        driver.on_line(line.as_bytes(), Some(&[]), &plan(), 100, &mut out, 200);
        assert!(out.outbound.is_empty());
        assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
        assert!(!driver.save().to_string().contains("secret"));
    }
}

/// Bare invalid-request codes are ambiguous. Only the documented
/// discriminator warrants a provider-specific explanation. Identify the
/// failed action without requiring the user to know the protocol.
#[test]
fn provider_failures_depend_on_structured_data() {
    let mut error = json!({"code":-32600,"message":"modelProviderMismatch"});
    assert!(!rpc::failure("thread/start", &error).contains("different model provider"));
    error["data"] = json!({"type":"modelProviderMismatch"});
    let failure = rpc::failure("thread/start", &error);
    assert!(failure.contains("start a conversation"));
    assert!(failure.contains("different model provider"));
    assert!(!failure.contains("thread/start"));
}

/// A message can fit as text and overflow only after escaping. Refusal
/// leaves neither an oversized write-ahead entry nor a pending RPC.
#[test]
fn escaping_cannot_overflow_the_host_input_budget() {
    let mut driver = CodexDriver::new(17);
    let mut out = Effects::default();
    let params = json!({"developerInstructions":"\0".repeat(agent_host::protocol::MAX_INPUT/6)});
    assert!(driver.request(Call::Start, params, 100, &mut out).is_err());
    assert!(out.outbound.is_empty());
    assert!(driver.pending.is_empty());
}

/// A safer opening reply cannot undo an earlier loss of authority.
/// Adoption between the two must preserve the failure, without letting
/// a child's update contaminate the root's permissions.
#[test]
fn settings_before_the_opening_reply_are_checked_against_the_eventual_root() {
    for thread in [Some("root"), Some("child"), None] {
        let mut driver = opening();
        let start = driver.pending[0].id;
        step(
            &mut driver,
            json!({"method":"thread/settings/updated","params":{
                "threadId":thread,"threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
            }}),
        );
        step(&mut driver, json!({"id":start,"result":opened()}));
        assert_eq!(
            driver.phase() == DriverPhase::Ready,
            thread == Some("child")
        );
        assert_eq!(driver.view().yolo_latched, thread == Some("root"));
    }
}

/// A refused launch can leave its process alive. Its row must not
/// continue to claim Guarded access after an unrestricted report.
#[test]
fn unrestricted_opening_latches_even_when_refused() {
    let mut driver = opening();
    let start = driver.pending[0].id;
    let mut result = opened();
    result["sandbox"] = json!({"type":"dangerFullAccess"});
    step(&mut driver, json!({"id":start,"result":result}));
    assert!(matches!(driver.phase(), DriverPhase::Failed(_)));
    assert!(driver.view().yolo_latched);
    assert!(driver.view().conversation.is_none());
}

/// An opening can fail before we know which thread is ours. Dropping
/// the oldest report to make room could hide a widening on the root.
/// A checkpoint cannot bypass the bound or invent an opening.
#[test]
fn early_permission_reports_require_a_pending_opening_and_bounded_space() {
    let mut unrelated = waiting_for_gateway();
    unrelated.early_failures.insert("root".into(), true);
    assert!(CodexDriver::restore(unrelated.save()).is_err());

    let mut driver = opening();
    for id in 0..MAX_PENDING {
        driver.early_failures.insert(format!("thread-{id}"), true);
    }
    let mut excessive = CodexDriver::restore(driver.save()).unwrap();
    excessive.early_failures.insert("extra".into(), true);
    assert!(CodexDriver::restore(excessive.save()).is_err());

    let report = json!({"method":"thread/settings/updated","params":{
        "threadId":"extra","threadSettings":{"sandboxPolicy":{"type":"dangerFullAccess"}}
    }});
    step(&mut driver, report);
    assert!(
        matches!(driver.phase(), DriverPhase::Failed(reason) if reason.contains("too many permission changes"))
    );
}
