//! Exercise the two sides of a callback separately. An event reaches
//! viewers. Only an outbound message settles anything with Codex.

use super::*;
use farhelm_proto::direct_agent::{QuestionAnswer, QuestionValue};

/// The exact callback reply, including the type of its JSON-RPC ID.
fn reply(out: &Effects) -> Value {
    assert_eq!(out.outbound.len(), 1);
    serde_json::from_slice(&out.outbound[0].bytes).unwrap()
}

/// Supply a live root turn and a fixed observation clock so a restored
/// request can be compared with the exact ask the user saw.
fn ask(requests: &mut Requests, id: ServerId, method: &str, p: &Value) -> Effects {
    let mut out = Effects::observed(10);
    requests.receive(12, id, method, p, Some(Origin::Root), &mut out);
    out
}

/// A mixed grant with a restriction the file option must keep.
fn access() -> Value {
    json!({"threadId":"root","turnId":"one","itemId":"tool","startedAtMs":3,
        "environmentId":"env","cwd":"/project","reason":"Read the build",
        "permissions":{"network":{"enabled":true},"fileSystem":{
            "read":["/build"],"write":null,"entries":[{"access":"deny",
                "path":{"type":"path","path":"/build/private"}}]}}})
}

fn choose(id: &str, choice: &str) -> Input {
    Input::RespondPermission {
        request_id: id.into(),
        option_id: choice.into(),
    }
}

/// Multiple callbacks can share a tool. Only the selected RPC ID gets
/// the grant and only for the whole part the viewer explicitly chose.
#[test]
fn a_restricted_grant_survives_adoption() {
    let mut requests = Requests::default();
    let scope = access();
    for id in [ServerId::Number(1), ServerId::Text("1".into())] {
        assert!(ask(&mut requests, id, ACCESS, &scope).outbound.is_empty());
    }
    let before = requests.permissions();
    assert_eq!(before.len(), 2);
    assert_eq!(before[0].requested_at_ms, Some(10));
    assert_ne!(before[0].request_id, before[1].request_id);
    let ToolBody::Text { text } = &before[1].body[0] else {
        panic!("missing grant scope")
    };
    assert!(
        text.contains("Deny") && text.contains("/build/private") && text.contains("Network access")
    );
    let mut restored: Requests = serde_json::from_value(json!(requests)).unwrap();
    assert!(restored.validate(13, |_, _, _| true).is_err());
    restored
        .validate(12, |thread, turn, child| {
            thread == "root" && turn == "one" && !child
        })
        .unwrap();
    assert_eq!(restored.permissions(), before);
    let mut out = Effects::default();
    let id = &before[1].request_id;
    assert!(restored.answer(&choose(id, "session"), &mut out).is_err());
    assert!(out.is_empty());
    restored.answer(&choose(id, "files"), &mut out).unwrap();
    assert_eq!(
        reply(&out),
        json!({"id":"1","result":{"scope":"turn",
        "permissions":{"fileSystem":scope["permissions"]["fileSystem"]}}})
    );
    assert_eq!(out.outbound[0].kind, OutboundKind::PermissionAnswer);
    assert!(restored.answer(&choose(id, "all"), &mut out).is_err());
    assert_eq!(restored.permissions(), before[..1]);
    restored.cancel_turn("root", "one", &mut out);
    assert_eq!(out.outbound.len(), 2);
    assert_eq!(
        serde_json::from_slice::<Value>(&out.outbound[1].bytes).unwrap(),
        json!({"id":1,"result":{"scope":"turn","permissions":{}}})
    );
    assert_eq!(restored.waiting(), 0);
}

/// An unsupported condition must never disappear from a returned grant,
/// even when another part of the same request is easy to represent.
#[test]
fn unsupported_restrictions_deny_the_entire_request() {
    let mut requests = Requests::default();
    let mut scope = access();
    scope["permissions"]["fileSystem"]["entries"][0]["path"] =
        json!({"type":"glob_pattern","pattern":"**/private"});
    let out = ask(&mut requests, ServerId::Number(1), ACCESS, &scope);
    assert_eq!(
        reply(&out),
        json!({"id":1,"result":{"scope":"turn","permissions":{}}})
    );
    assert_eq!(requests.waiting(), 0);
}

/// A second request under an outstanding ID cannot even be denied
/// without risking a reply to the wrong callback.
#[test]
fn an_unknown_method_can_collide_with_a_pending_callback() {
    let mut requests = Requests::default();
    ask(&mut requests, ServerId::Number(7), ACCESS, &access());
    assert_eq!(requests.waiting(), 1);
    let out = ask(&mut requests, ServerId::Number(7), "unknown", &Value::Null);
    assert!(out.protocol_broken.is_some());
    assert!(out.outbound.is_empty());
    assert!(matches!(
        out.events.as_slice(),
        [Output::PermissionResolved {
            outcome: PermissionOutcome::Cancelled,
            ..
        }]
    ));
    assert_eq!(requests.waiting(), 0);
}

/// Only a matched live proposal is eligible. Repeating a patch does
/// nothing. Changing one line must invalidate the existing Allow button
/// and refuse the old patch without interrupting the turn.
#[test]
fn an_edit_is_bound_to_the_exact_patch() {
    let mut requests = Requests::default();
    let mut p = json!({"threadId":"root","turnId":"one","itemId":"tool","startedAtMs":4});
    let ask_edit = |r: &mut Requests, p: &Value| ask(r, ServerId::Number(4), FILE, p);
    assert_eq!(
        reply(&ask_edit(&mut requests, &p))["result"]["decision"],
        "decline"
    );
    let edits =
        json!([{"kind":{"type":"update","move_path":null},"path":"file","diff":"-a\n+b\n"}]);
    let mut out = Effects::default();
    requests.observe(
        "item/started",
        &json!({"threadId":"root","turnId":"one",
        "item":{"id":"tool","type":"fileChange","status":"inProgress","changes":edits}}),
        &mut out,
    );
    p["grantRoot"] = json!("/project");
    assert_eq!(
        reply(&ask_edit(&mut requests, &p))["result"]["decision"],
        "decline"
    );
    p["grantRoot"] = Value::Null;
    assert!(ask_edit(&mut requests, &p).outbound.is_empty());
    let before = requests.permissions();
    assert_eq!(before.len(), 1);
    let mut update = json!({"threadId":"root","turnId":"one","itemId":"tool","changes":edits});
    requests.observe("item/fileChange/patchUpdated", &update, &mut out);
    assert!(out.is_empty());
    update["changes"][0]["diff"] = json!("-a\n+c\n");
    requests.observe("item/fileChange/patchUpdated", &update, &mut out);
    assert!(
        requests
            .answer(&choose(&before[0].request_id, "accept"), &mut out)
            .is_err()
    );
    assert!(requests.permissions().is_empty());
    assert_eq!(reply(&out), json!({"id":4,"result":{"decision":"decline"}}));
    assert!(ask_edit(&mut requests, &p).outbound.is_empty());
    let current = &requests.permissions()[0];
    assert_ne!(current.request_id, before[0].request_id);
    assert!(matches!(&current.body[0],ToolBody::Patch{patch,..} if patch=="-a\n+c\n"));
    let mut out = Effects::default();
    requests
        .answer(&choose(&current.request_id, "accept"), &mut out)
        .unwrap();
    assert_eq!(reply(&out), json!({"id":4,"result":{"decision":"accept"}}));
}

/// Escape can refuse a single edit between root turns. Sending Codex's
/// `cancel` there would also interrupt the child's unrelated work.
/// A stop of the whole turn still calls for `cancel`.
#[test]
fn refusing_one_edit_leaves_the_turn_running() {
    let mut requests = Requests::default();
    let mut out = Effects::default();
    requests.observe(
        "item/started",
        &json!({"threadId":"child","turnId":"one",
        "item":{"id":"tool","type":"fileChange","status":"inProgress",
        "changes":[{"kind":{"type":"add"},"path":"file","diff":"+line\n"}]}}),
        &mut out,
    );
    for id in [1, 2] {
        requests.receive(
            12,
            ServerId::Number(id),
            FILE,
            &json!({"threadId":"child","turnId":"one","itemId":"tool","startedAtMs":4}),
            Some(Origin::Child("worker")),
            &mut out,
        );
    }
    let before = requests.permissions();
    assert_eq!(before.len(), 2);
    assert!(out.outbound.is_empty());
    let mut out = Effects::default();
    requests
        .answer(
            &Input::Stop {
                target: StopTarget::Request {
                    request_id: before[0].request_id.clone(),
                },
            },
            &mut out,
        )
        .unwrap();
    assert_eq!(reply(&out), json!({"id":1,"result":{"decision":"decline"}}));
    assert_eq!(requests.permissions(), before[1..]);
    let mut out = Effects::default();
    requests.cancel_turn("child", "one", &mut out);
    assert_eq!(reply(&out), json!({"id":2,"result":{"decision":"cancel"}}));
    assert!(requests.permissions().is_empty());
}

/// A request by a verified child needs attention, but does not prevent
/// sending to the root. Losing the child disarms the displayed grant.
#[test]
fn a_child_does_not_hold_the_root() {
    let mut requests = Requests::default();
    let mut p = access();
    p["threadId"] = json!("child");
    let mut out = Effects::default();
    requests.receive(
        12,
        ServerId::Number(1),
        ACCESS,
        &p,
        Some(Origin::Child("worker")),
        &mut out,
    );
    assert_eq!(requests.waiting(), 1);
    assert!(requests.child_waiting("child"));
    assert!(!requests.holds_input());
    let request = &requests.permissions()[0];
    assert!(request.child && request.title.contains("worker"));
    requests.retain_active(|thread, _| thread == "root", &mut out);
    assert!(
        requests
            .answer(&choose(&request.request_id, "all"), &mut out)
            .is_err()
    );
    assert!(out.outbound.is_empty());
}

/// The default connection cannot establish a command's full scope.
/// A supplied decision list can further restrict even our refusal.
#[test]
fn no_command_callback_can_expand_access() {
    for (params, expected) in [
        (
            json!({"kind":"command","command":"echo x"}),
            json!({"decision":"decline"}),
        ),
        (
            json!({"kind":"writeStdin","availableDecisions":["accept","cancel"]}),
            json!({"decision":"cancel"}),
        ),
        (
            json!({"networkApprovalContext":{"host":"example.org","protocol":"https"}}),
            json!({"decision":"decline"}),
        ),
    ] {
        let out = ask(
            &mut Requests::default(),
            ServerId::Number(8),
            COMMAND,
            &params,
        );
        assert_eq!(reply(&out), json!({"id":8,"result":expected}));
    }
    let out = ask(
        &mut Requests::default(),
        ServerId::Number(8),
        COMMAND,
        &json!({"availableDecisions":["accept"]}),
    );
    assert_eq!(reply(&out)["error"]["code"], -32601);
}

/// One choice with an exclusive custom option and one independent
/// free-text question. The deprecated timer must not act for either.
fn form(blocking: bool) -> Value {
    json!({"threadId":"root","turnId":"one","itemId":"tool","isBlocking":blocking,"autoResolutionMs":1,
        "questions":[{"id":"color","header":"Color","question":"Choose a color","isSecret":false,"isOther":true,
            "options":[{"label":"Red","description":"Paint it red"}]},
            {"id":"name","header":"Name","question":"Which name?","isSecret":false,"isOther":false,"options":null}]})
}

/// The provider receives original field names and labels. A custom
/// answer replaces the option, and no generic Decline exists.
#[test]
fn explicit_submit_maps_choices_and_custom_answers() {
    for (value, expected) in [
        (
            QuestionValue::Choice {
                option: "option-0".into(),
            },
            "Red",
        ),
        (
            QuestionValue::Text {
                text: "Blue".into(),
            },
            "Blue",
        ),
    ] {
        let mut requests = Requests::default();
        let ask = ask(&mut requests, ServerId::Number(2), QUESTION, &form(false));
        assert!(ask.outbound.is_empty());
        let request = &requests.questions()[0];
        assert!(request.consequential && request.submit_only && !request.blocking);
        assert!(!requests.holds_input());
        assert_eq!(requests.waiting(), 0);
        let answer = |action, content| Input::RespondQuestion {
            request_id: request.request_id.clone(),
            submission_id: "attempt".into(),
            action,
            content,
        };
        let mut out = Effects::default();
        assert!(
            requests
                .answer(&answer(QuestionAction::Decline, vec![]), &mut out)
                .is_err()
        );
        assert!(out.is_empty());
        let content = vec![
            QuestionAnswer {
                field: request.fields[1].id.clone(),
                value: QuestionValue::Text {
                    text: "Sample".into(),
                },
            },
            QuestionAnswer {
                field: request.fields[0].id.clone(),
                value,
            },
        ];
        let submit = answer(QuestionAction::Submit, content);
        requests.answer(&submit, &mut out).unwrap();
        assert_eq!(
            reply(&out),
            json!({"id":2,"result":{"answers":{
            "color":{"answers":[expected]},"name":{"answers":["Sample"]}}}})
        );
        assert_eq!(out.outbound[0].kind, OutboundKind::QuestionResponse);
        assert!(requests.answer(&submit, &mut out).is_err());
        assert_eq!(out.events.len(), 1);
        out.events[0].validate().unwrap();
    }
}

/// Codex may omit both flags and the free-text question's option list.
/// The listed choice stays exclusive to the supplied options, including
/// after adoption. Omitting a flag never enables a write-in.
#[test]
fn omitted_question_flags_default_to_false() {
    use farhelm_proto::direct_agent::QuestionFieldKind;

    let mut requests = Requests::default();
    let params = json!({"threadId":"root","turnId":"one","itemId":"tool","isBlocking":true,
        "questions":[{"id":"color","header":"Color","question":"Choose a color",
            "options":[{"label":"Red","description":"Paint it red"}]},
            {"id":"name","header":"Name","question":"Which name?"}]});
    let out = ask(&mut requests, ServerId::Number(1), QUESTION, &params);
    assert!(out.outbound.is_empty());
    assert_eq!(requests.waiting(), 1);
    let restored: Requests = serde_json::from_value(json!(requests)).unwrap();
    let request = &restored.questions()[0];
    assert!(request.blocking && request.consequential && request.submit_only);
    assert!(matches!(
        request.fields[0].kind,
        QuestionFieldKind::Choice { other: false, .. }
    ));
    assert!(matches!(
        request.fields[1].kind,
        QuestionFieldKind::Text { .. }
    ));
}

/// A server resolution withdraws a wait without sending another reply.
/// The same numeric ID on a different thread settles nothing.
#[test]
fn resolution_and_gap_retire_only_outstanding_requests() {
    let mut requests = Requests::default();
    ask(&mut requests, ServerId::Number(1), QUESTION, &form(false));
    ask(&mut requests, ServerId::Number(2), QUESTION, &form(true));
    assert!(requests.questions()[0].blocking);
    let mut out = Effects::default();
    requests.observe(
        "serverRequest/resolved",
        &json!({"threadId":"elsewhere","requestId":2}),
        &mut out,
    );
    assert!(requests.holds_input());
    requests.observe(
        "serverRequest/resolved",
        &json!({"threadId":"root","requestId":2}),
        &mut out,
    );
    assert!(!requests.holds_input());
    assert_eq!(requests.questions().len(), 1);
    requests.gap(&mut out);
    assert!(requests.questions().is_empty());
    assert!(out.outbound.is_empty());
    assert_eq!(
        out.events
            .iter()
            .filter(|e| matches!(
                e,
                Output::QuestionResolved {
                    outcome: QuestionOutcome::Withdrawn,
                    ..
                }
            ))
            .count(),
        2
    );
}

/// A partial form can change the meaning of Submit. Reject the whole
/// request and never quote the suspect field in a warning or error.
#[test]
fn secret_ambiguous_and_oversized_forms_are_refused_whole() {
    for (path, value) in [
        ("/questions/1/isSecret", json!(true)),
        ("/questions/1/isSecret", Value::Null),
        ("/questions/0/isOther", json!("false")),
        ("/questions/0/options", json!(false)),
        (
            "/questions/0",
            json!(["color", "Color", "Choose a color", false, false, null]),
        ),
        ("/questions/1/id", json!("color")),
        (
            "/questions/0/options",
            json!([{"label":"Red","description":"x"},{"label":"Red","description":"y"}]),
        ),
        ("/questions/1/header", json!("Password")),
        (
            "/questions/1/header",
            json!("x".repeat(DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES)),
        ),
    ] {
        let mut requests = Requests::default();
        let mut params = form(true);
        *params.pointer_mut(path).unwrap() = value;
        params["questions"][1]["question"] = json!("private detail");
        let out = ask(&mut requests, ServerId::Number(1), QUESTION, &params);
        assert!(requests.questions().is_empty());
        assert_eq!(reply(&out)["error"]["code"], -32601);
        assert!(!reply(&out).to_string().contains("private detail"));
        assert!(!format!("{out:?}").contains("private detail"));
    }
}

/// A large number of short permission entries can encode to more bytes
/// in Codex's response than in the ask bar. Refuse before offering an
/// answer the driver hasn't reserved room to write.
#[test]
fn the_grant_has_its_own_byte_bound() {
    let mut requests = Requests::default();
    let mut scope = access();
    let entry = json!({"access":"read","path":{"type":"path","path":"/a"}});
    scope["permissions"]["fileSystem"]["entries"] = json!(vec![entry; 5000]);
    assert!(bytes(&scope) > MAX_PENDING_PERMISSION_BYTES);
    let out = ask(&mut requests, ServerId::Number(0), ACCESS, &scope);
    assert_eq!(
        reply(&out)["result"],
        json!({"permissions":{},"scope":"turn"})
    );
    assert!(requests.permissions().is_empty());
}

/// Refuse overflow without evicting a request the user may be reviewing.
/// One stop then answers only those callbacks still waiting.
#[test]
fn overflow_preserves_every_earlier_wait() {
    let mut requests = Requests::default();
    for id in 0..MAX_PENDING_PERMISSIONS {
        let out = ask(
            &mut requests,
            ServerId::Number(id as i64),
            ACCESS,
            &access(),
        );
        assert!(out.outbound.is_empty());
    }
    let before = requests.permissions();
    assert_eq!(before.len(), MAX_PENDING_PERMISSIONS);
    let overflow = ask(
        &mut requests,
        ServerId::Text("last".into()),
        ACCESS,
        &access(),
    );
    assert_eq!(
        reply(&overflow),
        json!({"id":"last","result":{"scope":"turn","permissions":{}}})
    );
    assert_eq!(requests.permissions(), before);
    let mut out = Effects::default();
    requests.cancel_turn("root", "one", &mut out);
    assert_eq!(out.outbound.len(), MAX_PENDING_PERMISSIONS);
    assert_eq!(requests.waiting(), 0);
}

/// These methods need different refusals. None can start a browser, run
/// a local command or supply credentials to the peer.
#[test]
fn unsupported_callbacks_get_their_own_negative_results() {
    for (method, result) in [
        (
            "mcpServer/elicitation/request",
            json!({"action":"decline","content":null,"_meta":null}),
        ),
        ("item/tool/call", json!({"success":false,"contentItems":[]})),
    ] {
        let out = ask(
            &mut Requests::default(),
            ServerId::Number(1),
            method,
            &Value::Null,
        );
        assert_eq!(reply(&out), json!({"id":1,"result":result}));
    }
    for method in [
        "attestation/generate",
        "account/chatgptAuthTokens/refresh",
        "applyPatchApproval",
        "execCommandApproval",
    ] {
        let out = ask(
            &mut Requests::default(),
            ServerId::Number(1),
            method,
            &Value::Null,
        );
        assert_eq!(reply(&out)["error"]["code"], -32601);
    }
}
