//! Feed exactly the item notifications the parent would route for the
//! selected root. Deliberately use the same item ID across turns.

use super::*;
use farhelm_proto::direct_agent::ToolKind;
use serde_json::json;

/// A separate step per notification makes unexpected extra rows visible
/// and lets a test change the supervisor clock between deliveries.
fn send(state: &mut Projection, method: &str, params: Value, now: u64) -> Vec<Event> {
    let mut out = Effects::observed(now);
    assert!(state.notification(17, method, &params, &mut out));
    state.validate().unwrap();
    for event in &out.events {
        event
            .encode()
            .expect("the viewer must accept the projection");
    }
    out.events
}

/// A server can interleave answers, including an asynchronous reply in
/// another turn. Adoption must preserve both the keys and the preview
/// comparison, or a duplicate completion would reset the answer's age.
#[test]
fn interleaved_replies_keep_identity_and_only_new_text_changes_age() {
    let mut state = Projection::default();
    let m = |turn: &str, text: &str| json!({"turnId":turn,"item":{"id":"a","type":"agentMessage","text":text}});
    let a = send(&mut state, "item/started", m("1", "one"), 1);
    let b = send(&mut state, "item/started", m("2", "two"), 2);
    let [
        Event::AssistantTextDelta {
            item_id: first,
            revision,
            ..
        },
    ] = a.as_slice()
    else {
        panic!("{a:?}")
    };
    assert!(matches!(b.as_slice(),[Event::AssistantTextDelta {item_id, ..}] if item_id != first));
    let step = json!({"turnId":"1","itemId":"a","delta":" more"});
    let delta = send(&mut state, "item/agentMessage/delta", step.clone(), 3);
    assert!(
        matches!(delta.as_slice(),[Event::AssistantTextDelta {item_id,revision:r,replace:false, observed_at_ms: Some(3),text}] if item_id == first && r > revision && text == " more")
    );
    let mut restored: Projection =
        serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
    assert!(send(&mut restored, "item/completed", m("1", "one more"), 4).is_empty());
    assert!(send(&mut restored, "item/agentMessage/delta", step, 5).is_empty());
    let corrected = send(&mut restored, "item/completed", m("2", "corrected"), 0);
    assert!(
        matches!(corrected.as_slice(),[Event::AssistantTextDelta {item_id,replace:true,observed_at_ms:None,text,..}] if item_id != first && text == "corrected")
    );
}

/// A withheld completion has to erase every earlier fragment using the
/// original identity. No raw answer, question or late delta may travel
/// with the withdrawal, survive in saved state or reappear on recovery.
#[test]
fn display_restrictions_withdraw_previews_and_suppress_later_text() {
    for mode in ["block", "hide", "future"] {
        let mut state = Projection::default();
        let preview = send(
            &mut state,
            "item/started",
            json!({"turnId":"t","item":{"type":"agentMessage","id":"a","text":"private preview"}}),
            1,
        );
        let [
            Event::AssistantTextDelta {
                item_id, revision, ..
            },
        ] = preview.as_slice()
        else {
            panic!()
        };
        let item = json!({"type":"agentMessage","id":"a","text":"private answer",
            "questions":[{"title":"private question"}], "moderation":{"display":{"version":1,"mode":mode}}});
        let events = send(
            &mut state,
            "item/completed",
            json!({"turnId":"t","item":item}),
            2,
        );
        assert!(
            matches!(events.as_slice(),[Event::AssistantTextDelta {item_id:id,revision:r,replace:true,text,..}] if id == item_id && r > revision && text.is_empty())
        );
        assert!(
            send(
                &mut state,
                "item/agentMessage/delta",
                json!({"turnId":"t","itemId":"a","delta":"private tail"}),
                3
            )
            .is_empty()
        );
        assert!(!serde_json::to_string(&state).unwrap().contains("private"));
        let mut replay = Effects::default();
        Projection::default().snapshot(17, "t", &item, true, &mut replay);
        assert!(replay.events.is_empty());
    }
}

/// The retained transcript can outlive the projection's table. Even a
/// second restriction after adoption has to reach the same viewer row.
/// Stale history can contain an earlier, explicitly displayable version.
#[test]
fn withdrawals_survive_eviction_and_adoption() {
    let mut state = Projection::default();
    let id = "private-item".repeat(100);
    let visible = json!({"type":"agentMessage","id":id,"text":"preview",
        "moderation":{"display":{"version":1,"mode":"show"}}});
    let restricted = json!({"type":"agentMessage","id":id,"text":"private",
        "moderation":{"display":{"version":1,"mode":"hide"}}});
    let mut out = Effects::default();
    state.snapshot(17, "t", &visible, false, &mut out);
    let mut completed = visible.clone();
    completed["text"] = json!("final");
    state.snapshot(17, "t", &completed, true, &mut out);
    let [
        Event::AssistantTextDelta { item_id, .. },
        Event::AssistantTextDelta {
            item_id: last,
            revision,
            ..
        },
    ] = out.events.as_slice()
    else {
        panic!("{out:?}");
    };
    assert_eq!(item_id, last);
    assert!(!last.contains("private"));
    let mut previous = *revision;
    for round in 0..2 {
        // Empty user messages consume table entries without adding
        // visible rows that could evict the answer from the transcript.
        let mut history = Effects::default();
        for n in 0..MAX_ITEMS {
            state.snapshot(
                17,
                "t",
                &json!({"type":"userMessage","id":format!("{round}-{n}"),"content":[]}),
                true,
                &mut history,
            );
        }
        assert!(history.events.is_empty());
        assert_eq!(state.items.len(), MAX_ITEMS);
        let target = key("t", &id);
        assert!(!state.items.iter().any(|i| i.key == target));
        state = serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
        state.validate().unwrap();
        if round == 1 {
            state.snapshot(17, "t", &visible, false, &mut history);
            state.snapshot(17, "t", &completed, true, &mut history);
            assert!(history.events.is_empty());
        }
        state.snapshot(17, "t", &restricted, true, &mut history);
        let [
            Event::AssistantTextDelta {
                item_id: withdrawn,
                revision,
                replace: true,
                text,
                ..
            },
        ] = history.events.as_slice()
        else {
            panic!("{:?}", history.events);
        };
        assert_eq!(withdrawn, last);
        assert!(text.is_empty());
        assert!(*revision > previous);
        previous = *revision;
        history.events[0].encode().unwrap();
        assert!(!serde_json::to_string(&state).unwrap().contains("private"));
    }
}

/// Losing one restriction could expose that answer on replay. Once
/// full, keep taking withdrawals but suppress even open answers until a
/// thread switch gives the same vendor IDs independent identities.
#[test]
fn withholding_overflow_stays_closed_until_clear() {
    let mut state = Projection::default();
    let hidden = |n: usize| {
        json!({"turnId":"t","item":{"type":"agentMessage","id":n.to_string(),
        "moderation":{"display":{"mode":"block","version":1}}}})
    };
    for n in 0..MAX_ITEMS {
        assert!(send(&mut state, "item/completed", hidden(n), 1).is_empty());
    }
    let visible = json!({"turnId":"t","item":{"type":"agentMessage","id":"live","text":"preview"}});
    let first = send(&mut state, "item/started", visible.clone(), 2);
    let [Event::AssistantTextDelta { item_id, .. }] = first.as_slice() else {
        panic!("{first:?}")
    };
    let overflow = send(&mut state, "item/completed", hidden(MAX_ITEMS), 3);
    assert!(
        matches!(overflow.as_slice(), [Event::AssistantTextDelta {replace:true, text, ..}, Event::Notice {kind: NoticeKind::Warning, ..}] if text.is_empty())
    );
    assert_eq!(state.answers.withheld.len(), MAX_ITEMS);
    state = serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
    assert!(
        send(
            &mut state,
            "item/agentMessage/delta",
            json!({"turnId":"t","itemId":"live","delta":"tail"}),
            4
        )
        .is_empty()
    );
    assert!(send(&mut state, "item/completed", visible.clone(), 5).is_empty());
    let mut late = hidden(0);
    late["item"]["id"] = json!("live");
    let withdrawn = send(&mut state, "item/completed", late, 6);
    assert!(
        matches!(withdrawn.as_slice(), [Event::AssistantTextDelta {item_id:id, replace:true, text, ..}] if id == item_id && text.is_empty())
    );
    state.clear();
    let after = send(&mut state, "item/completed", visible, 7);
    assert!(
        matches!(after.as_slice(), [Event::AssistantTextDelta {item_id:id, text, ..}] if id != item_id && text == "preview")
    );
}

/// A raw reasoning delta and a raw content field must never be mistaken
/// for provider summaries. Replacing the summary can remove an index.
#[test]
fn only_summary_parts_become_thoughts() {
    let mut state = Projection::default();
    let item = |parts: Value| json!({"turnId":"t","item":{"id":"r","type":"reasoning","summary":parts,"content":["secret"]}});
    assert!(send(&mut state, "item/started", item(json!([])), 1).is_empty());
    let delta =
        |index: usize| json!({"turnId":"t","itemId":"r","summaryIndex":index,"delta":"thought"});
    assert!(send(&mut state, "item/reasoning/textDelta", delta(0), 1).is_empty());
    let one = send(&mut state, "item/reasoning/summaryTextDelta", delta(0), 1);
    let two = send(&mut state, "item/reasoning/summaryTextDelta", delta(1), 1);
    let [Event::ThoughtDelta { item_id: a, .. }] = one.as_slice() else {
        panic!()
    };
    let [Event::ThoughtDelta { item_id: b, .. }] = two.as_slice() else {
        panic!()
    };
    assert_ne!(a, b);
    let end = send(&mut state, "item/completed", item(json!(["summary"])), 2);
    assert!(
        matches!(end.as_slice(),[Event::ThoughtDelta {item_id:x,replace:true,text,..}, Event::ThoughtDelta {item_id:y,replace:true,text:removed,..}] if x == a && y == b && text == "summary" && removed.is_empty())
    );
    assert!(!serde_json::to_string(&state).unwrap().contains("secret"));
}

/// A viewer can have seen output missing from the adopted checkpoint.
/// Recovered prose and summary parts still address the same rows, so
/// their corrections must outrank even the revisions lost in the gap.
#[test]
fn surviving_rows_skip_revisions_after_a_gap() {
    let mut state = Projection::default();
    let plan = |text: &str| json!({"turnId":"t","item":{"type":"plan","id":"p","text":text}});
    let summary =
        |text: &str| json!({"turnId":"t","item":{"type":"reasoning","id":"s","summary":[text]}});
    for item in [plan("first"), summary("first")] {
        assert_eq!(send(&mut state, "item/started", item, 1).len(), 1);
    }
    let mut prior = state.clone();
    state.end(17, &mut Effects::default());
    for (live, recovered) in [
        (plan("live"), plan("recovered")),
        (summary("live"), summary("recovered")),
    ] {
        let row = |events: Vec<Event>| match events.as_slice() {
            [
                Event::ThoughtDelta {
                    item_id, revision, ..
                }
                | Event::AssistantTextDelta {
                    item_id, revision, ..
                },
            ] => (item_id.clone(), *revision),
            _ => panic!("{events:?}"),
        };
        let (id, revision) = row(send(&mut prior, "item/completed", live, 2));
        let (same, newer) = row(send(&mut state, "item/completed", recovered, 3));
        assert_eq!(same, id);
        assert!(newer > revision);
    }
}

/// The cumulative turn diff repeats edits. Only the file item's current
/// revision belongs in its drawer, with the actual move and outcome.
#[test]
fn a_proposal_can_change_and_fail() {
    let mut state = Projection::default();
    let change =
        |diff: &str| json!([{"path":"a","kind":{"type":"update","move_path":"b"},"diff":diff}]);
    let item = |diff: &str, status: &str| json!({"turnId":"t","item":{"id":"p","type":"fileChange","changes":change(diff),"status":status}});
    let start = send(&mut state, "item/started", item("before", "inProgress"), 1);
    let [Event::ToolCallStarted { id, body, .. }] = start.as_slice() else {
        panic!()
    };
    assert!(
        matches!(body.as_slice(),[ToolBody::Patch {status:PatchStatus::Proposed,kind:PatchKind::Update {move_path:Some(dest)},patch,..}] if dest=="b" && patch=="before")
    );
    let update = send(
        &mut state,
        "item/fileChange/patchUpdated",
        json!({"turnId":"t","itemId":"p","changes":change("after")}),
        2,
    );
    assert!(
        matches!(update.as_slice(),[Event::ToolCallUpdated {id:key,body:Some(body),..}] if key==id && matches!(body.as_slice(),[ToolBody::Patch{patch,..}] if patch=="after"))
    );
    assert!(
        send(
            &mut state,
            "turn/diff/updated",
            json!({"turnId":"t","diff":"after"}),
            3
        )
        .is_empty()
    );
    let end = send(&mut state, "item/completed", item("after", "failed"), 4);
    assert!(
        matches!(end.last(),Some(Event::ToolCallFinished {id:key,body:Some(body),outcome:ToolOutcome::Failed,..}) if key==id && matches!(body.as_slice(),[ToolBody::Patch{status:PatchStatus::Failed,..}]))
    );
    assert!(patches(&json!([{"path":"ok","kind":{"type":"add"},"diff":"x"},{"path":"","kind":{"type":"delete"},"diff":"y"}]),PatchStatus::Proposed).is_none());
}

/// A command can finish without a start after reconnect. Its exit code
/// is still useful, but the receipt time proves neither endpoint.
#[test]
fn orphan_commands_keep_exit_code_without_an_invented_span() {
    let mut state = Projection::default();
    let command = json!({"turnId":"t","item":{"id":"p","type":"commandExecution","command":"cat a && cat b","status":"completed","exitCode":7,"aggregatedOutput":"result","commandActions":[{"type":"read"},{"type":"read"}]}});
    let end = send(&mut state, "item/completed", command.clone(), 900);
    let [
        Event::ToolCallStarted {
            id,
            kind: ToolKind::Execute,
            started_at_ms: None,
            ..
        },
        Event::ToolCallFinished {
            id: finished,
            exit_code: Some(7),
            finished_at_ms: None,
            body: Some(body),
            ..
        },
    ] = end.as_slice()
    else {
        panic!("{end:?}")
    };
    assert_eq!(id, finished);
    assert_eq!(
        body,
        &[ToolBody::Text {
            text: "result".into()
        }]
    );
    assert!(send(&mut state, "item/completed", command.clone(), 901).is_empty());
    state.clear();
    let new = send(&mut state, "item/completed", command, 902);
    assert!(matches!(new.first(),Some(Event::ToolCallStarted {id:key,..}) if key != id));
}

/// The tool display can be behind the agent by a whole journal. Keep
/// only a bounded output suffix and cancel without dating the gap.
/// A relative read needs both the file and the command directory.
#[test]
fn command_output_keeps_the_tail_until_a_gap() {
    let mut state = Projection::default();
    let start = send(
        &mut state,
        "item/started",
        json!({"turnId":"t","item":{"id":"c","type":"commandExecution","command":"read","cwd":"/project","commandActions":[{"type":"read","path":"a"}]}}),
        10,
    );
    assert!(matches!(
        start.as_slice(),
        [Event::ToolCallStarted {
            kind: ToolKind::Read,
            started_at_ms: Some(10),
            locations,
            ..
        }] if locations.len() == 2 && locations[0].path == "a" && locations[1].path == "/project"
    ));
    let update = send(
        &mut state,
        "item/commandExecution/outputDelta",
        json!({"turnId":"t","itemId":"c","delta":format!("{}last","▲".repeat(5000))}),
        15,
    );
    assert!(
        matches!(update.as_slice(),[Event::ToolCallUpdated {body:Some(body),..}] if matches!(body.as_slice(),[ToolBody::Text{text}] if text.starts_with("[earlier output omitted]") && text.ends_with("last")))
    );
    let mut out = Effects::observed(20);
    state.end(17, &mut out);
    assert!(matches!(
        out.events.as_slice(),
        [Event::ToolCallFinished {
            outcome: ToolOutcome::Cancelled,
            finished_at_ms: None,
            ..
        }]
    ));
}

/// The short title alone can't tell the user which arguments are
/// running. Both kinds of body update must retain the command, even
/// if the supervisor adopted the call after it started.
#[test]
fn a_running_command_survives_each_output_update() {
    let mut state = Projection::default();
    let command = format!("echo {} last", "a".repeat(MAX_KEPT_LABEL));
    let start = send(
        &mut state,
        "item/started",
        json!({"turnId":"t","item":{"id":"c","type":"commandExecution","command":command,"cwd":"/project"}}),
        10,
    );
    let [
        Event::ToolCallStarted {
            title,
            body,
            locations,
            ..
        },
    ] = start.as_slice()
    else {
        panic!("{start:?}")
    };
    assert_ne!(title, &command);
    assert!(matches!(body.as_slice(), [ToolBody::Text {text}] if text == &command));
    assert_eq!(locations[0].path, "/project");
    state = serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
    state.validate().unwrap();
    for (method, expected) in [
        ("item/commandExecution/outputDelta", "result"),
        (
            "item/commandExecution/terminalInteraction",
            "result\n[terminal interaction]\n",
        ),
    ] {
        let update = send(
            &mut state,
            method,
            json!({"turnId":"t","itemId":"c","delta":"result","stdin":"private"}),
            11,
        );
        let [
            Event::ToolCallUpdated {
                body: Some(body), ..
            },
        ] = update.as_slice()
        else {
            panic!("{update:?}")
        };
        assert!(
            matches!(body.as_slice(), [ToolBody::Text {text:line},ToolBody::Text {text}] if line == &command && text == expected)
        );
    }
}

/// Other commands can consume the whole shared budget. Even with no
/// room for the marker, the drawer must say output is missing. The
/// next delta after adoption must still carry that warning.
#[test]
fn a_full_output_budget_still_marks_missing_output() {
    let mut state = Projection::default();
    let item = |id: usize| json!({"turnId":"t","item":{"id":id.to_string(),"type":"commandExecution","command":"run"}});
    let output =
        |id: usize, delta: &str| json!({"turnId":"t","itemId":id.to_string(),"delta":delta});
    let method = "item/commandExecution/outputDelta";
    let full = MAX_OUTPUT / (8 * 1024);
    for id in 0..full {
        send(&mut state, "item/started", item(id), 1);
        send(&mut state, method, output(id, &"x".repeat(8 * 1024)), 2);
    }
    send(&mut state, "item/started", item(full), 3);
    assert_eq!(state.room_for(&key("t", &full.to_string())), 0);
    let update = send(&mut state, method, output(full, "first"), 4);
    assert!(
        matches!(update.as_slice(), [Event::ToolCallUpdated {body:Some(body), ..}]
        if matches!(body.as_slice(), [ToolBody::Text {text}] if text == "[earlier output omitted]\n"))
    );
    state = serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
    send(&mut state, "item/completed", item(0), 5);
    let update = send(&mut state, method, output(full, "next"), 6);
    assert!(
        matches!(update.as_slice(), [Event::ToolCallUpdated {body:Some(body), ..}]
        if matches!(body.as_slice(), [ToolBody::Text {text}] if text == "[earlier output omitted]\nnext"))
    );
}

/// An item can report its own prose plan while the checklist is live.
/// Replacing either must leave the other alone across a reattach.
#[test]
fn structured_steps_and_plan_text_are_independent() {
    let mut state = Projection::default();
    let plan = |status: &str| json!({"turnId":"t","plan":[{"step":"check","status":status}]});
    let update = send(&mut state, "turn/plan/updated", plan("inProgress"), 1);
    assert!(matches!(update.as_slice(), [Event::PlanUpdated {entries}] if entries == &state.plan));
    let text = send(
        &mut state,
        "item/completed",
        json!({"turnId":"t","item":{"id":"p","type":"plan","text":"First\nSecond"}}),
        2,
    );
    assert!(
        matches!(text.as_slice(), [Event::AssistantTextDelta {text, ..}] if text == "First\nSecond")
    );
    assert_eq!(state.plan.len(), 1);
    assert_eq!(state.plan[0].status, PlanStatus::InProgress);
    send(&mut state, "turn/plan/updated", plan("completed"), 3);
    assert_eq!(
        state.plan,
        [PlanEntry {
            content: "check".into(),
            status: PlanStatus::Completed
        }]
    );
}

/// An initial report can lack the search query or either part of a
/// subagent label. Show what Codex supplied without an empty suffix.
#[test]
fn tool_titles_only_join_available_details() {
    for (mut item, expected) in [
        (json!({"type":"webSearch"}), "Search the web"),
        (json!({"type":"webSearch","query":"  "}), "Search the web"),
        (
            json!({"type":"webSearch","query":"rust"}),
            "Search the web for rust",
        ),
        (json!({"type":"subAgentActivity"}), "Subagent"),
        (
            json!({"type":"subAgentActivity","kind":"started","agentPath":" "}),
            "Subagent started",
        ),
        (
            json!({"type":"subAgentActivity","kind":" ","agentPath":"worker"}),
            "Subagent · worker",
        ),
        (
            json!({"type":"subAgentActivity","kind":"started","agentPath":"worker"}),
            "Subagent started · worker",
        ),
    ] {
        item["id"] = json!("i");
        let events = send(
            &mut Projection::default(),
            "item/started",
            json!({"turnId":"t","item":item}),
            1,
        );
        let Some(Event::ToolCallStarted { title, .. }) = events.first() else {
            panic!("missing tool row for {item}");
        };
        assert_eq!(title, expected);
    }
}

/// Keep tool details useful without treating arbitrary MCP data or a
/// generated picture's encoded bytes as part of the conversation.
#[test]
fn tool_details_do_not_dump_opaque_results() {
    let mut state = Projection::default();
    let events = send(
        &mut state,
        "item/completed",
        json!({"turnId":"t","item":{
            "type":"mcpToolCall","id":"m","tool":"list","server":"catalog","status":"completed",
            "arguments":{"token":"private"},
            "result":{"content":[{"type":"text","text":"available"},{"type":"image","data":"private"}],
                      "_meta":{"token":"private"}}
        }}),
        1,
    );
    assert!(
        matches!(events.last(), Some(Event::ToolCallFinished {body:Some(body),..})
        if body == &[ToolBody::Text { text: "available".into() }])
    );
    assert!(!serde_json::to_string(&events).unwrap().contains("private"));
    let picture = send(
        &mut state,
        "item/completed",
        json!({"turnId":"t","item":{
            "type":"imageGeneration","id":"i","savedPath":"/project/picture","result":"private","status":"completed"
        }}),
        2,
    );
    assert!(
        matches!(picture.first(), Some(Event::ToolCallStarted {locations,..})
        if locations[0].path == "/project/picture")
    );
    assert!(!serde_json::to_string(&picture).unwrap().contains("private"));
}
