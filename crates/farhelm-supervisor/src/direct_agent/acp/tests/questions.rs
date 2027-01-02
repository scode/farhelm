//! The forms an ACP agent asks the user to fill in (`elicitation/create`),
//! from the agent's line to the one answer it gets.
//!
//! Every connection opened now is offered forms.
//! [`forms_are_refused_on_a_connection_not_offered_them`] is about one a
//! Farhelm from before that opened.

use farhelm_proto::direct_agent::{
    AnsweredField, DIRECT_AGENT_MAX_QUESTION_CHOICES, DIRECT_AGENT_MAX_QUESTION_FIELDS,
    QuestionAction, QuestionAnswer, QuestionField, QuestionFieldKind, QuestionOption,
    QuestionOutcome, QuestionRequest, QuestionTextFormat, QuestionValue,
};
use serde_json::Number;

use super::super::elicitation::mint_question_id;
use super::*;

// ---- The agent's and the user's side ----------------------------------------------

/// The stream ID of the `number`th form the driver under test shows.
fn question(number: u64) -> String {
    mint_question_id(TEST_RUN_TAG, number)
}

/// An agent with conversation `s1` open and turn 1 running.
fn mid_turn() -> Agent {
    let mut agent = Agent::new(plan());
    agent.open(json!({}), json!({}));
    agent.input(prompt("go")).expect("prompt");
    agent
}

/// A restored unusable request cannot be answered, even through the
/// driver's own input path. Cancelling it must leave the other question
/// in charge of the queue, whether a permission request or a form.
#[test]
fn settling_a_saved_request_respects_the_other_wait() {
    for form in [false, true] {
        let mut agent = mid_turn();
        agent.line(permission_request(70));
        agent.line(if form {
            note_form(json!(71))
        } else {
            permission_request(71)
        });
        agent.input(prompt("held")).unwrap();
        assert_eq!(agent.driver.open_work().waiting, 2);
        let hidden = agent.driver.view().pending_permissions[0]
            .request_id
            .clone();
        let mut saved = agent.driver.save();
        saved["permissions"][0]["options"][0]["label"] = json!(" ");
        agent.driver = AcpDriver::restore(&ADAPTER, saved).unwrap();
        assert_eq!(agent.driver.open_work().waiting, 1);
        assert_eq!(
            agent
                .input(DirectAgentInput::RespondPermission {
                    request_id: hidden,
                    option_id: "o0".into(),
                })
                .unwrap_err(),
            "that permission request is no longer waiting"
        );
        let mut out = Effects::default();
        agent.driver.settle_restored(10_000, &mut out);
        agent.take(out);
        assert_eq!(agent.sent.last().unwrap()["id"], 70);
        assert_eq!(
            agent.sent.last().unwrap()["result"]["outcome"]["outcome"],
            "cancelled"
        );
        assert_eq!(prompts_sent(&agent), ["go"]);
        assert_eq!(agent.driver.queued_prompts().len(), 1);
        let answer = if form {
            respond(&question(0), QuestionAction::Decline, Vec::new())
        } else {
            DirectAgentInput::RespondPermission {
                request_id: agent.driver.view().pending_permissions[0]
                    .request_id
                    .clone(),
                option_id: "o0".into(),
            }
        };
        agent.input(answer).unwrap();
        assert_eq!(prompts_sent(&agent), ["go", "held"]);
    }
}

/// A form of conversation `s1` with `properties`, asked under `id`.
fn form(id: Value, properties: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "elicitation/create", "params": {
        "sessionId": "s1", "mode": "form", "message": "What should I use?",
        "requestedSchema": { "type": "object", "properties": properties } } })
}

/// The smallest form: one optional free text field called `note`.
pub(super) fn note_form(id: Value) -> Value {
    form(id, json!({ "note": { "type": "string" } }))
}

/// The user's response to form `request_id`.
fn respond(
    request_id: &str,
    action: QuestionAction,
    answers: Vec<(&str, QuestionValue)>,
) -> DirectAgentInput {
    DirectAgentInput::RespondQuestion {
        request_id: request_id.to_string(),
        submission_id: "try-1".to_string(),
        action,
        content: answers
            .into_iter()
            .map(|(field, value)| QuestionAnswer {
                field: field.to_string(),
                value,
            })
            .collect(),
    }
}

/// A text answer.
fn text(text: &str) -> QuestionValue {
    QuestionValue::Text {
        text: text.to_string(),
    }
}

/// What the driver answers form `id` with when it carries no contents.
fn refused(id: Value, action: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": { "action": action } })
}

/// The request IDs of the forms a viewer attaching now would see waiting.
fn waiting(agent: &Agent) -> Vec<String> {
    agent
        .driver
        .view()
        .pending_questions
        .into_iter()
        .map(|request| request.request_id)
        .collect()
}

/// The form events among `events`: `asked`, or the outcome, with the ID.
fn form_events(events: &[DirectAgentOutput]) -> Vec<(&'static str, String)> {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::QuestionRequested(request) => {
                Some(("asked", request.request_id.clone()))
            }
            DirectAgentOutput::QuestionResolved {
                request_id,
                outcome,
                ..
            } => Some((
                match outcome {
                    QuestionOutcome::Answered { .. } => "answered",
                    QuestionOutcome::Declined => "declined",
                    QuestionOutcome::Cancelled => "cancelled",
                    QuestionOutcome::Withdrawn => "withdrawn",
                },
                request_id.clone(),
            )),
            _ => None,
        })
        .collect()
}

/// What one line of the agent's led to: the messages sent and the events.
fn step(agent: &mut Agent, line: Value) -> (Vec<Value>, Vec<DirectAgentOutput>) {
    step_raw(agent, &serde_json::to_vec(&line).expect("encodes"))
}

/// [`step`] for a line `serde_json` could not have produced, such as one
/// with a repeated member.
fn step_raw(agent: &mut Agent, line: &[u8]) -> (Vec<Value>, Vec<DirectAgentOutput>) {
    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent.now += 1;
    agent.raw(line);
    (agent.sent[sent..].to_vec(), events_since(agent, events))
}

/// The one warning among `events`, which must hold nothing else.
fn only_warning(events: &[DirectAgentOutput], case: &str) -> String {
    match events {
        [
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text,
            },
        ] => text.clone(),
        other => panic!("{case}: one warning and nothing else, not {other:?}"),
    }
}

// ---- Asking and answering -----------------------------------------------------------

/// Why: a form is only useful if the agent gets back exactly what it asked
/// for. ACP matches an answer by property name and JSON type, so a renamed
/// key, a number sent as text or a choice sent by its label is an answer to
/// nothing, and the user would see it as sent. The viewer in turn is held to
/// the handles this driver minted, so nothing the agent named can be mistaken
/// for one (R-77XBE, R-5B6V2).
///
/// Specified: a form with every supported kind of property, some titled,
/// some not, with constraints and defaults, `_meta` and explicit `null`s
/// where ACP allows them, reaches viewers once, with its fields and options
/// in the agent's order under the handles `f1`.. and `o1`.., each called by
/// its title or, without one, by its name. No default is an answer: nothing
/// is sent until the user submits. The submission sends one message, under
/// the request's own ID, with the agent's names and values in the agent's
/// types; a skipped field is absent, while an empty text, `false` and `0` are
/// answers. The transcript keeps the whole form with the answers, and the
/// turn goes on with nothing waiting and no prompt sent.
#[test]
fn a_form_is_shown_in_order_and_answered_in_the_agents_own_names_and_types() {
    let mut agent = mid_turn();
    // Written out, because `json!` sorts an object's members and the order
    // is part of what is tested: no name here is in alphabetical order.
    let line = br#"{"jsonrpc":"2.0","id":41,"method":"elicitation/create","params":{
        "_meta":{"trace":"x"},"sessionId":"s1","toolCallId":null,"mode":"form",
        "message":"How should the report look?",
        "requestedSchema":{"type":"object","title":"Report","description":"One pass only.",
          "required":["format","dry_run"],
          "properties":{
            "zeta":{"type":"string","title":"Report title","minLength":0,"maxLength":40,
                    "default":"Weekly","_meta":{"q":1}},
            "format":{"type":"string","description":"Pick one",
                    "oneOf":[{"const":"2","title":"CSV","description":"Plain rows"},
                             {"const":"1","title":"PDF"}],"default":"1"},
            "colors":{"type":"array","title":"Colors","minItems":1,"maxItems":2,
                    "items":{"type":"string","enum":["red","green","blue"]},"default":["blue"]},
            "dry_run":{"type":"boolean","title":null,"default":true},
            "copies":{"type":"integer","minimum":0,"maximum":9,"default":3},
            "scale":{"type":"number","minimum":0.5,"default":1.5},
            "mail":{"type":"string","format":"email"},
            "size":{"type":"string","enum":["A4","A3"]}}}}}"#;
    let line: Vec<u8> = line.iter().copied().filter(|byte| *byte != b'\n').collect();
    let prompts = prompts_sent(&agent);
    let (sent, events) = step_raw(&mut agent, &line);

    let field = |id: &str, title: &str, required, kind| QuestionField {
        id: id.to_string(),
        title: title.to_string(),
        description: None,
        required,
        kind,
    };
    let option = |id: &str, label: &str, description: Option<&str>| QuestionOption {
        id: id.to_string(),
        label: label.to_string(),
        description: description.map(str::to_string),
    };
    let float = |value| Number::from_f64(value).expect("finite");
    let fields = vec![
        field(
            "f1",
            "Report title",
            false,
            QuestionFieldKind::Text {
                min_length: Some(0),
                max_length: Some(40),
                format: None,
                default: Some("Weekly".to_string()),
            },
        ),
        QuestionField {
            description: Some("Pick one".to_string()),
            ..field(
                "f2",
                "format",
                true,
                QuestionFieldKind::Choice {
                    other: false,
                    options: vec![
                        option("o1", "CSV", Some("Plain rows")),
                        option("o2", "PDF", None),
                    ],
                    default: Some("o2".to_string()),
                },
            )
        },
        field(
            "f3",
            "Colors",
            false,
            QuestionFieldKind::MultiChoice {
                options: vec![
                    option("o1", "red", None),
                    option("o2", "green", None),
                    option("o3", "blue", None),
                ],
                min_items: Some(1),
                max_items: Some(2),
                default: Some(vec!["o3".to_string()]),
            },
        ),
        field(
            "f4",
            "dry_run",
            true,
            QuestionFieldKind::Boolean {
                default: Some(true),
            },
        ),
        field(
            "f5",
            "copies",
            false,
            QuestionFieldKind::Integer {
                minimum: Some(0),
                maximum: Some(9),
                default: Some(3),
            },
        ),
        field(
            "f6",
            "scale",
            false,
            QuestionFieldKind::Number {
                minimum: Some(float(0.5)),
                maximum: None,
                default: Some(float(1.5)),
            },
        ),
        field(
            "f7",
            "mail",
            false,
            QuestionFieldKind::Text {
                min_length: None,
                max_length: None,
                format: Some(QuestionTextFormat::Email),
                default: None,
            },
        ),
        field(
            "f8",
            "size",
            false,
            QuestionFieldKind::Choice {
                other: false,
                options: vec![option("o1", "A4", None), option("o2", "A3", None)],
                default: None,
            },
        ),
    ];
    let asked = QuestionRequest {
        blocking: true,
        submit_only: false,
        consequential: false,
        request_id: question(0),
        message: "How should the report look?".to_string(),
        title: Some("Report".to_string()),
        description: Some("One pass only.".to_string()),
        fields: fields.clone(),
        tool_call: None,
        requested_at_ms: Some(agent.now),
    };
    assert_eq!(
        events,
        [DirectAgentOutput::QuestionRequested(asked.clone())]
    );
    assert_eq!(agent.driver.view().pending_questions, [asked]);
    assert_eq!(sent, Vec::<Value>::new(), "a default is never an answer");

    let values = [
        ("f1", text("")),
        (
            "f2",
            QuestionValue::Choice {
                option: "o1".to_string(),
            },
        ),
        (
            "f3",
            QuestionValue::MultiChoice {
                options: vec!["o3".to_string(), "o1".to_string()],
            },
        ),
        ("f4", QuestionValue::Boolean { value: false }),
        ("f5", QuestionValue::Integer { value: 0 }),
        ("f6", QuestionValue::Number { value: float(2.5) }),
    ];
    let (before, shown) = (agent.sent.len(), agent.events.len());
    agent
        .input(respond(
            &question(0),
            QuestionAction::Submit,
            values.to_vec(),
        ))
        .expect("the form takes it");
    assert_eq!(
        agent.sent[before..],
        [
            json!({ "jsonrpc": "2.0", "id": 41, "result": { "action": "accept", "content": {
            "zeta": "", "format": "2", "colors": ["blue", "red"], "dry_run": false,
            "copies": 0, "scale": 2.5 } } })
        ]
    );
    let kept = fields
        .into_iter()
        .map(|field| AnsweredField {
            value: values
                .iter()
                .find(|(id, _)| *id == field.id)
                .map(|(_, value)| value.clone()),
            field,
        })
        .collect();
    assert_eq!(
        events_since(&agent, shown),
        [DirectAgentOutput::QuestionResolved {
            request_id: question(0),
            message: "How should the report look?".to_string(),
            outcome: QuestionOutcome::Answered {
                title: Some("Report".to_string()),
                description: Some("One pass only.".to_string()),
                fields: kept,
            },
            tool_call: None,
            resolved_at_ms: Some(agent.now),
        }]
    );
    let view = agent.driver.view();
    assert!(view.pending_questions.is_empty());
    assert_eq!(view.turn.map(|turn| turn.turn), Some(1), "the turn goes on");
    assert_eq!(prompts_sent(&agent), prompts, "an answer is no prompt");
}

/// Why: declining and dismissing are the user's own decisions, told apart
/// by ACP and by the transcript, and a second click or a second viewer must
/// not answer the agent twice: JSON-RPC gives a request one answer, and the
/// agent could take another for a different request's (R-HCKBW).
///
/// Specified: Decline and Cancel question each send one message with the
/// action and no content, marked as the user's so its loss would be warned
/// about, and leave a compact outcome. Any further response to the same
/// form, or to one that never was, is refused and sends nothing.
#[test]
fn declining_and_cancelling_answer_once_without_contents() {
    for (action, word, outcome) in [
        (QuestionAction::Decline, "decline", "declined"),
        (QuestionAction::Cancel, "cancel", "cancelled"),
    ] {
        let mut agent = mid_turn();
        agent.line(note_form(json!("n-1")));
        assert_eq!(waiting(&agent), [question(0)], "premise");
        let (sent, events) = (agent.sent.len(), agent.events.len());
        agent
            .input(respond(&question(0), action, Vec::new()))
            .expect("taken");
        assert_eq!(agent.sent[sent..], [refused(json!("n-1"), word)]);
        assert_eq!(agent.kinds[sent..], [OutboundKind::QuestionResponse]);
        assert_eq!(
            form_events(&events_since(&agent, events)),
            [(outcome, question(0))]
        );
        assert_eq!(waiting(&agent), Vec::<String>::new());

        let (sent, events) = (agent.sent.len(), agent.events.len());
        for request_id in [question(0), question(1)] {
            for action in [
                QuestionAction::Submit,
                QuestionAction::Decline,
                QuestionAction::Cancel,
            ] {
                let late = respond(&request_id, action, vec![("f1", text("late"))]);
                assert_eq!(
                    agent.input(late),
                    Err("This question is no longer waiting for an answer.".to_string())
                );
            }
        }
        assert_eq!((agent.sent.len(), agent.events.len()), (sent, events));
    }
}

/// Why: the app checks an answer before it sends it, but a viewer is not
/// trusted to (R-HADPJ's reasoning for the stream), and one attached to an
/// older form could answer in good faith. A bad answer must cost the user
/// nothing, so the form has to survive it, and the refusal must not repeat
/// what was typed (R-FW5K0).
///
/// Specified: an answer that leaves out a required field, breaks a
/// constraint, names a field or an option the form does not have, or answers
/// a field in another type is refused without the typed text in the reason,
/// sends nothing, shows nothing and leaves the form waiting; a good answer
/// is then taken.
#[test]
fn a_bad_answer_is_refused_and_the_form_still_waits() {
    let mut agent = mid_turn();
    let mut asked = form(
        json!(9),
        json!({ "a": { "type": "string", "maxLength": 12 },
                "b": { "type": "string", "enum": ["x", "y"] } }),
    );
    asked["params"]["requestedSchema"]["required"] = json!(["a"]);
    agent.line(asked);
    let choice = |option: &str| QuestionValue::Choice {
        option: option.to_string(),
    };
    let (sent, events) = (agent.sent.len(), agent.events.len());
    for (case, answers) in [
        ("nothing at all", vec![]),
        ("no required field", vec![("f2", choice("o1"))]),
        ("too long", vec![("f1", text("hunter2-hunter2"))]),
        (
            "no such field",
            vec![("f1", text("ok")), ("f3", text("hunter2"))],
        ),
        (
            "no such option",
            vec![("f1", text("ok")), ("f2", choice("y"))],
        ),
        (
            "the wrong type",
            vec![("f1", QuestionValue::Integer { value: 5 })],
        ),
        (
            "answered twice",
            vec![("f1", text("hunter2")), ("f1", text("ok"))],
        ),
    ] {
        let why = agent
            .input(respond(&question(0), QuestionAction::Submit, answers))
            .expect_err(case);
        assert!(!why.contains("hunter2"), "{case}: {why}");
        assert_eq!(
            (agent.sent.len(), agent.events.len()),
            (sent, events),
            "{case}"
        );
        assert_eq!(waiting(&agent), [question(0)], "{case}");
    }
    agent
        .input(respond(
            &question(0),
            QuestionAction::Submit,
            vec![("f2", choice("o2")), ("f1", text("ok"))],
        ))
        .expect("a good answer");
    assert_eq!(
        agent.sent[sent..],
        [json!({ "jsonrpc": "2.0", "id": 9,
                 "result": { "action": "accept", "content": { "a": "ok", "b": "y" } } })]
    );
}

/// Why: a form can wait for hours, and its supervisor may be updated or
/// restarted under it. The agent still waits on the same request, so the
/// answer has to reach it under the same ID, in the names only the agent's
/// own schema has (R-650Q4, R-AE47K).
///
/// Specified: a driver restored from what the one that took the form saved
/// lists the same form, including the blank line in its suggestion. Taking
/// that suggestion sends the displayed text under the original ID and names.
/// The next form gets an ID of its own.
#[test]
fn a_restored_driver_answers_the_form_the_saved_one_held() {
    let mut agent = mid_turn();
    agent.line(form(
        json!("call/7"),
        json!({ "q1_other": { "type": "string", "title": "Other",
            "default": "Subject\r\n\r\nBody", "maxLength": 13 } }),
    ));
    let before = agent.driver.view().pending_questions;
    assert_eq!(before.len(), 1, "premise");
    let QuestionFieldKind::Text {
        default: Some(suggestion),
        ..
    } = &before[0].fields[0].kind
    else {
        panic!("expected a suggested answer");
    };
    assert_eq!(suggestion, "Subject\n\nBody");
    agent.driver = AcpDriver::restore(&ADAPTER, agent.driver.save()).expect("restores");
    assert_eq!(agent.driver.view().pending_questions, before);
    let sent = agent.sent.len();
    agent
        .input(respond(
            &question(0),
            QuestionAction::Submit,
            vec![("f1", text(suggestion))],
        ))
        .expect("taken");
    assert_eq!(
        agent.sent[sent..],
        [json!({ "jsonrpc": "2.0", "id": "call/7",
                 "result": { "action": "accept", "content": { "q1_other": "Subject\n\nBody" } } })]
    );
    agent.line(note_form(json!(8)));
    assert_eq!(waiting(&agent), [question(1)]);
}

/// Why: the app may put a form's answer in place of the tool call that
/// asked, which is only right when the two are certainly the same work. The
/// agent's own name for the call must stay on the host: it identifies
/// nothing on the stream, and an agent may reuse it (R-5B6V2).
///
/// Specified: a form that names a call running now carries the ID the
/// stream gave that call, in the request and in the outcome. One that names
/// no call, a call never reported, a call already over, or one lost with
/// some output carries none. The agent's own ID is in no event.
#[test]
fn a_form_names_its_tool_call_only_by_the_streams_own_id() {
    const RAW: &str = "agent-side-name-of-the-call";
    let start = json!({ "sessionUpdate": "tool_call", "toolCallId": RAW, "title": "Ask",
                        "kind": "other", "status": "in_progress" });
    let naming_call = |agent: &mut Agent| {
        let mut asked = note_form(json!(3));
        asked["params"]["toolCallId"] = json!(RAW);
        let mut events = step(agent, asked).1;
        let from = agent.events.len();
        let shown = waiting(agent).pop().expect("the form waits");
        agent
            .input(respond(&shown, QuestionAction::Decline, Vec::new()))
            .unwrap_or_else(|_| panic!("the form waits: {events:?}"));
        events.extend(events_since(agent, from));
        let encoded = serde_json::to_string(&events).expect("encodes");
        assert!(!encoded.contains(RAW), "{encoded}");
        let ids: Vec<Option<String>> = events
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::QuestionRequested(request) => Some(request.tool_call.clone()),
                DirectAgentOutput::QuestionResolved { tool_call, .. } => Some(tool_call.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(ids.len(), 2, "asked and resolved");
        assert_eq!(ids[0], ids[1], "the outcome names what the request did");
        ids[0].clone()
    };

    let mut running = mid_turn();
    running.update(start.clone());
    assert_eq!(naming_call(&mut running), Some(call(0)));

    let mut unknown = mid_turn();
    assert_eq!(naming_call(&mut unknown), None, "never reported");

    let mut over = mid_turn();
    over.update(start.clone());
    over.update(
        json!({ "sessionUpdate": "tool_call_update", "toolCallId": RAW,
                        "status": "completed" }),
    );
    assert_eq!(naming_call(&mut over), None, "already over");

    let mut lost = mid_turn();
    lost.update(start);
    lost.gap();
    assert_eq!(naming_call(&mut lost), None, "lost with some output");
}

// ---- Refusing -------------------------------------------------------------------------

/// Why: a client answers "method not found" for what it never offered, and
/// every session started before Farhelm offers forms stays one of those for
/// its whole life, across updates (R-QMPWJ, R-GB1W8).
///
/// Specified: on a connection that was not offered forms, a form is
/// answered with -32601, shown as nothing and never waits; a
/// `$/cancel_request` is passed over without an answer or a notice; and an
/// answer from a viewer is refused.
#[test]
fn forms_are_refused_on_a_connection_not_offered_them() {
    let mut agent = mid_turn();
    // How the state of a connection opened before the offer existed is
    // restored: its checkpoint has no such field.
    agent.driver.state.forms_offered = false;
    let (sent, events) = step(&mut agent, note_form(json!(1)));
    assert_eq!(sent.len(), 1);
    assert_eq!(
        (&sent[0]["id"], &sent[0]["error"]["code"]),
        (&json!(1), &json!(-32601))
    );
    assert_eq!((form_events(&events), waiting(&agent)), (vec![], vec![]));
    let cancelled = step(
        &mut agent,
        json!({ "jsonrpc": "2.0", "method": "$/cancel_request", "params": { "requestId": 1 } }),
    );
    assert_eq!(cancelled, (vec![], vec![]));
    agent
        .input(respond(&question(0), QuestionAction::Cancel, Vec::new()))
        .expect_err("nothing waits");
}

/// Why: parameters that are not what ACP defines have no single meaning, and
/// `serde_json` hides the worst case: with a member given twice it keeps the
/// last, so the user could be shown one question and the agent told about
/// another. An unoffered mode (`url`) would have Farhelm send the user to an
/// address of the agent's choice. Neither is the user's to decide.
///
/// Specified: a request with a member repeated at any depth, a missing or
/// mistyped part, a mode other than `form`, or anything but exactly one
/// owner is answered with -32602 under its own ID, with a warning and no
/// form, whatever else is wrong with it. The warning and the error repeat
/// nothing of the request.
#[test]
fn a_malformed_form_is_an_error_to_the_agent() {
    let params = |params: &str| {
        format!(r#"{{"jsonrpc":"2.0","id":"bad","method":"elicitation/create","params":{params}}}"#)
    };
    let schema = |schema: &str| {
        params(&format!(
            r#"{{"sessionId":"s1","mode":"form","message":"SECRET-WORDS?","requestedSchema":{schema}}}"#
        ))
    };
    let property = |property: &str| {
        schema(&format!(
            r#"{{"type":"object","properties":{{"a":{property}}}}}"#
        ))
    };
    let good = r#"{"type":"object","properties":{"a":{"type":"string"}}}"#;
    let with = |extra: &str| {
        params(&format!(
            r#"{{{extra}"message":"SECRET-WORDS?","requestedSchema":{good}}}"#
        ))
    };
    for (case, line) in [
        (
            "no params",
            r#"{"jsonrpc":"2.0","id":"bad","method":"elicitation/create"}"#.to_string(),
        ),
        ("list params", params("[]")),
        (
            "url mode",
            params(
                r#"{"sessionId":"s1","mode":"url","message":"SECRET-WORDS?","elicitationId":"e","url":"https://example.com"}"#,
            ),
        ),
        ("no mode", with(r#""sessionId":"s1","#)),
        ("numeric mode", with(r#""sessionId":"s1","mode":1,"#)),
        ("no owner", with(r#""mode":"form","#)),
        (
            "two owners",
            with(r#""mode":"form","sessionId":"s1","requestId":3,"#),
        ),
        (
            "a request's tool call",
            with(r#""mode":"form","requestId":3,"toolCallId":"t","#),
        ),
        ("numeric session", with(r#""mode":"form","sessionId":1,"#)),
        (
            "numeric tool call",
            with(r#""mode":"form","sessionId":"s1","toolCallId":1,"#),
        ),
        (
            "boolean request",
            with(r#""mode":"form","requestId":true,"#),
        ),
        (
            "two sessions",
            with(r#""mode":"form","sessionId":"s2","sessionId":"s1","#),
        ),
        (
            "no message",
            params(&format!(
                r#"{{"sessionId":"s1","mode":"form","requestedSchema":{good}}}"#
            )),
        ),
        (
            "no schema",
            params(r#"{"sessionId":"s1","mode":"form","message":"SECRET-WORDS?"}"#),
        ),
        ("list schema", schema("[]")),
        (
            "string schema type",
            schema(r#"{"type":"string","properties":{}}"#),
        ),
        (
            "list properties",
            schema(r#"{"type":"object","properties":[]}"#),
        ),
        (
            "numeric required",
            schema(r#"{"type":"object","properties":{"a":{"type":"string"}},"required":[1]}"#),
        ),
        (
            "a repeated property",
            schema(
                r#"{"type":"object","properties":{"a":{"type":"string"},"a":{"type":"boolean"}}}"#,
            ),
        ),
        (
            "a repeated keyword",
            property(r#"{"type":"string","maxLength":5,"maxLength":500}"#),
        ),
        (
            "a repeated option member",
            property(r#"{"type":"string","oneOf":[{"const":"x","const":"y"}]}"#),
        ),
        (
            "a repeated _meta member",
            property(r#"{"type":"string","_meta":{"m":1,"m":2}}"#),
        ),
        ("a bare property", property("true")),
        ("no property type", property("{}")),
        ("numeric title", property(r#"{"type":"string","title":1}"#)),
        (
            "negative length",
            property(r#"{"type":"string","minLength":-1}"#),
        ),
        (
            "fractional length",
            property(r#"{"type":"string","maxLength":1.5}"#),
        ),
        (
            "text minimum",
            property(r#"{"type":"integer","minimum":"1"}"#),
        ),
        (
            "text boolean default",
            property(r#"{"type":"boolean","default":"true"}"#),
        ),
        (
            "numeric text default",
            property(r#"{"type":"string","default":5}"#),
        ),
        (
            "a list of numbers",
            property(r#"{"type":"string","enum":[1]}"#),
        ),
        (
            "an option without a value",
            property(r#"{"type":"string","oneOf":[{"title":"X"}]}"#),
        ),
        (
            "options that are no list",
            property(r#"{"type":"string","oneOf":{}}"#),
        ),
        ("list items", property(r#"{"type":"array","items":[]}"#)),
        (
            "negative length of a password",
            property(r#"{"type":"string","format":"password","minLength":-1}"#),
        ),
        // Unsupported in one property, malformed in a later one.
        (
            "malformed after unsupported",
            schema(
                r#"{"type":"object","properties":{"a":{"type":"string","pattern":"x"},"b":{"type":"string","title":1}}}"#,
            ),
        ),
    ] {
        let mut agent = mid_turn();
        let (sent, events) = step_raw(&mut agent, line.as_bytes());
        assert_eq!(sent.len(), 1, "{case}: {sent:?}");
        assert_eq!(sent[0]["id"], "bad", "{case}");
        assert_eq!(sent[0]["error"]["code"], -32602, "{case}: {}", sent[0]);
        assert_eq!(agent.kinds.last(), Some(&OutboundKind::Protocol), "{case}");
        let warned = only_warning(&events, case);
        assert!(
            warned.contains("in a way Farhelm doesn't support"),
            "{case}: {warned}"
        );
        let said = format!("{warned}{}", sent[0]);
        assert!(!said.contains("SECRET-WORDS"), "{case}: {said}");
        assert_eq!(waiting(&agent), Vec::<String>::new(), "{case}");
    }
}

/// Why: ACP gives a form's `type` and `properties` a default, so an agent
/// that leaves `type` out has asked a proper question. Refusing it as
/// malformed would keep it from the user.
///
/// Specified: a schema without its own `type`, or with it `null`, is shown
/// like one that says `object`.
#[test]
fn a_form_may_leave_out_what_acp_gives_a_default() {
    for schema_type in [None, Some(Value::Null)] {
        let mut asked = note_form(json!(5));
        let schema = asked["params"]["requestedSchema"]
            .as_object_mut()
            .expect("schema");
        schema.remove("type");
        schema.extend(schema_type.map(|kind| ("type".to_string(), kind)));
        let mut agent = mid_turn();
        let (sent, _) = step(&mut agent, asked);
        assert_eq!((sent, waiting(&agent)), (vec![], vec![question(0)]));
    }
}

/// Why: one bad character makes a whole line unreadable, half of an emoji's
/// escape for one. A form may ask for something secret, and its words stay
/// out of warnings, whether the line counts as a damaged message or, inside
/// a list, as stray output (R-FW5K0). A banner still has to be quoted, or
/// nobody could tell what the agent printed.
///
/// Specified: where forms were offered, no event repeats anything of such a
/// form. Nothing is answered, since the ID is as unreadable as the rest, and
/// nothing waits. Alone, or after a space, the line is a damaged message: a
/// warning says that one was ignored, and the turn is uncertain, so that an
/// Interrupt ends it (R-2G0T3). Inside a list it is stray output with one
/// warning. Other stray output is quoted there too.
#[test]
fn an_unreadable_form_is_not_quoted() {
    let broken = serde_json::to_string(&note_form(json!(5)))
        .expect("encodes")
        .replace("What should I use?", r"SECRET-WORDS \ud83d");
    assert!(broken.contains(r"SECRET-WORDS \ud83d"), "premise");
    for (line, message) in [
        (broken.clone(), true),
        (format!(" {broken}"), true),
        (format!("[{broken}]"), false),
    ] {
        let mut agent = mid_turn();
        let (sent, events) = step_raw(&mut agent, line.as_bytes());
        assert_eq!((sent, waiting(&agent)), (vec![], vec![]), "{line}");
        assert!(!format!("{events:?}").contains("SECRET"), "{events:?}");
        let uncertain = agent.driver.view().turn.map(|turn| turn.uncertain);
        assert_eq!(uncertain, Some(message), "{line}");
        if message {
            assert_eq!(
                warned_since(&agent, agent.events.len() - events.len()),
                [DAMAGED_MESSAGE, OUTPUT_LOST_TEXT],
                "{line}"
            );
        } else {
            let warned = only_warning(&events, &line);
            assert_eq!(
                warned,
                "Ignored an unreadable line of output from the agent."
            );
        }
    }
    let mut agent = mid_turn();
    let (_, events) = step_raw(&mut agent, b"Loading plugins");
    assert!(only_warning(&events, "a banner").contains("Loading plugins"));
}

/// A default can go straight back to the agent. Only ordinary line breaks
/// in a multi-line field are safe to leave in it, and a CRLF mustn't let
/// a short suggestion pass the minimum length (R-FW5K0).
#[test]
fn only_plain_text_defaults_take_line_breaks() {
    let mut agent = mid_turn();
    agent.line(form(
        json!(1),
        json!({"note": {"type": "string", "default": "Subject\n\nBody"}}),
    ));
    assert_eq!(waiting(&agent), [question(0)]);

    let decline = |property: Value, why: &str| {
        let mut agent = mid_turn();
        let (sent, events) = step(&mut agent, form(json!(2), json!({"note": property})));
        assert_eq!(sent, [refused(json!(2), "decline")], "{property}");
        let warning = only_warning(&events, "unsafe or short default");
        assert!(warning.contains(why), "{property}: {warning}");
        assert!(waiting(&agent).is_empty());
    };
    decline(
        json!({"type": "string", "default": "a\r\nb", "minLength": 4}),
        "breaks its own rules",
    );
    for ch in ["\t", "\r", "\r\r\n", "\u{2028}", "\u{2029}"] {
        decline(
            json!({"type": "string", "default": format!("a{ch}b")}),
            "hidden characters",
        );
    }
    for format in ["date", "date-time", "email", "uri"] {
        for ch in ["\n", "\r\n", "\r"] {
            decline(
                json!({"type": "string", "format": format, "default": format!("a{ch}b")}),
                "hidden characters",
            );
        }
    }
}

/// Why: a form Farhelm can only partly show would have the user answer
/// another question than the agent asked, and one with a rule it cannot
/// check would let them send what the agent then refuses. ACP's answer to a
/// valid form a client will not put to the user is `decline`. A suggested
/// answer with hidden characters is refused for the user's sake: accepted
/// untouched, it sends text they never saw (R-FW5K0).
///
/// Specified: a well-formed form with a keyword, format, type or shape
/// Farhelm does not support, no field, nothing that can satisfy it, more
/// fields or choices than the limits, a choice listed twice, a field or
/// choice with no name, a default its own rules refuse, or a default with a
/// direction-changing or invisible formatting character, is declined whole
/// with one warning that says why and repeats nothing of it. Nothing waits
/// and the turn goes on. A form exactly at a limit waits for its answer, and
/// so does one whose default holds a selector, inside an emoji or not.
#[test]
fn a_form_farhelm_cannot_show_as_meant_is_declined() {
    let one = |property: Value| json!({ "SECRET-NAME": property });
    let many = |count: usize| {
        let properties = (0..count).map(|n| (format!("p{n}"), json!({ "type": "boolean" })));
        Value::Object(properties.collect())
    };
    let choices = |count: usize| {
        let values: Vec<String> = (0..count).map(|n| format!("v{n}")).collect();
        one(json!({ "type": "string", "enum": values }))
    };
    for (case, properties, why) in [
        (
            "a pattern",
            one(json!({ "type": "string", "pattern": "^a" })),
            "can't check",
        ),
        (
            "another format",
            one(json!({ "type": "string", "format": "ipv4" })),
            "can't check",
        ),
        (
            "a step",
            one(json!({ "type": "integer", "multipleOf": 5 })),
            "can't check",
        ),
        (
            "an open bound",
            one(json!({ "type": "number", "exclusiveMinimum": 5 })),
            "can't check",
        ),
        (
            "a fractional integer bound",
            one(json!({ "type": "integer", "minimum": 0.5 })),
            "can't check",
        ),
        (
            "unique items",
            one(
                json!({ "type": "array", "uniqueItems": true, "items": { "type": "string", "enum": ["a"] } }),
            ),
            "can't check",
        ),
        (
            "a rule on the items",
            one(
                json!({ "type": "array", "items": { "type": "string", "enum": ["a"], "maxLength": 1 } }),
            ),
            "can't check",
        ),
        (
            "a list of types",
            one(json!({ "type": ["string", "null"] })),
            "can't check",
        ),
        (
            "an unknown option member",
            one(json!({ "type": "string", "oneOf": [{ "const": "a", "icon": "i" }] })),
            "can't check",
        ),
        (
            "an object",
            one(json!({ "type": "object", "properties": {} })),
            "a kind of answer",
        ),
        (
            "a list of free text",
            one(json!({ "type": "array", "items": { "type": "string" } })),
            "a kind of answer",
        ),
        (
            "a list of numbers",
            one(json!({ "type": "array", "items": { "type": "number" } })),
            "a kind of answer",
        ),
        (
            "a list of anything",
            one(json!({ "type": "array" })),
            "a kind of answer",
        ),
        (
            "choices given two ways",
            one(json!({ "type": "string", "enum": ["a"], "oneOf": [{ "const": "a" }] })),
            "a kind of answer",
        ),
        ("no field", json!({}), "nothing to fill in"),
        (
            "no choice",
            one(json!({ "type": "string", "enum": [] })),
            "no answer could satisfy",
        ),
        (
            "crossed lengths",
            one(json!({ "type": "string", "minLength": 3, "maxLength": 2 })),
            "no answer could satisfy",
        ),
        (
            "crossed integers",
            one(json!({ "type": "integer", "minimum": 3, "maximum": 2 })),
            "no answer could satisfy",
        ),
        (
            "crossed numbers",
            one(json!({ "type": "number", "minimum": 0.3, "maximum": 0.2 })),
            "no answer could satisfy",
        ),
        (
            "more items than there are",
            one(
                json!({ "type": "array", "minItems": 2, "items": { "type": "string", "enum": ["a"] } }),
            ),
            "no answer could satisfy",
        ),
        (
            "too many fields",
            many(DIRECT_AGENT_MAX_QUESTION_FIELDS + 1),
            "more fields or choices",
        ),
        (
            "too many choices",
            choices(DIRECT_AGENT_MAX_QUESTION_CHOICES + 1),
            "more fields or choices",
        ),
        (
            "a repeated choice",
            one(json!({ "type": "string", "enum": ["a", "b", "a"] })),
            "same choice twice",
        ),
        (
            "a nameless field",
            json!({ " ": { "type": "string" } }),
            "no name",
        ),
        (
            "a nameless choice",
            one(json!({ "type": "string", "enum": [""] })),
            "no name",
        ),
        (
            "a default over the length",
            one(json!({ "type": "string", "maxLength": 2, "default": "SECRET-DEFAULT" })),
            "breaks its own rules",
        ),
        (
            "a default that is no choice",
            one(json!({ "type": "string", "enum": ["a"], "default": "SECRET-DEFAULT" })),
            "breaks its own rules",
        ),
        (
            "a default outside the range",
            one(json!({ "type": "integer", "maximum": 2, "default": 3 })),
            "breaks its own rules",
        ),
        (
            "too many default items",
            one(
                json!({ "type": "array", "maxItems": 1, "default": ["a", "b"], "items": { "type": "string", "enum": ["a", "b"] } }),
            ),
            "breaks its own rules",
        ),
        (
            "a default that turns the text around",
            one(json!({ "type": "string", "default": "rm \u{202e}SECRET-DEFAULT" })),
            "hidden characters",
        ),
        (
            "a default with a zero-width space",
            one(json!({ "type": "string", "default": "a\u{200b}b" })),
            "hidden characters",
        ),
    ] {
        let mut agent = mid_turn();
        let (sent, events) = step(&mut agent, form(json!(5), properties));
        assert_eq!(sent, [refused(json!(5), "decline")], "{case}");
        assert_eq!(agent.kinds.last(), Some(&OutboundKind::Protocol), "{case}");
        let warned = only_warning(&events, case);
        assert!(warned.contains(why), "{case}: {warned}");
        assert!(!warned.contains("SECRET"), "{case}: {warned}");
        let view = agent.driver.view();
        assert!(
            view.pending_questions.is_empty() && view.turn.is_some(),
            "{case}"
        );
    }

    for (case, change) in [
        (
            "an unknown schema keyword",
            json!({ "additionalProperties": false }),
        ),
        (
            "a required field that is not there",
            json!({ "required": ["b"] }),
        ),
        ("no properties at all", json!({ "properties": null })),
    ] {
        let mut agent = mid_turn();
        let mut asked = note_form(json!(5));
        let schema = asked["params"]["requestedSchema"]
            .as_object_mut()
            .expect("schema");
        schema.extend(change.as_object().expect("members").clone());
        let (sent, events) = step(&mut agent, asked);
        assert_eq!(sent, [refused(json!(5), "decline")], "{case}");
        only_warning(&events, case);
    }

    // The limits themselves are not over them, and a selector is not among the characters a default is refused for.
    for (case, properties) in [
        ("the most fields", many(DIRECT_AGENT_MAX_QUESTION_FIELDS)),
        (
            "the most choices",
            choices(DIRECT_AGENT_MAX_QUESTION_CHOICES),
        ),
        (
            "a default with selectors",
            one(json!({ "type": "string", "default": "\u{2764}\u{fe0f} a\u{fe0f}b" })),
        ),
    ] {
        let mut agent = mid_turn();
        agent.line(form(json!(5), properties));
        assert_eq!(waiting(&agent).len(), 1, "{case}");
    }
}

/// Why: ACP forbids asking for credentials in a form, and what is typed into
/// one is kept in the transcript and sent to the agent as plain text. The
/// check reads names only. Read into the wording, it would refuse ordinary
/// work about passwords and still miss a request that is worded around it,
/// which the form's own warning is for.
///
/// Specified: a text field marked as a password (`format`, `writeOnly`), or
/// whose name or short title is what a credential is called, in any common
/// spelling, declines the form with a warning. A field that only mentions
/// one, counts tokens or names a keyboard key is asked, and so is a choice,
/// which cannot take a secret.
#[test]
fn a_form_that_plainly_asks_for_a_credential_is_declined() {
    let plain = json!({ "type": "string" });
    let titled = |title: &str| json!({ "type": "string", "title": title });
    for (name, property) in [
        ("a", json!({ "type": "string", "format": "password" })),
        ("a", json!({ "type": "string", "writeOnly": true })),
        ("password", plain.clone()),
        ("db_password", plain.clone()),
        ("dbPassword", plain.clone()),
        ("API_KEY", plain.clone()),
        ("apiKey", plain.clone()),
        ("githubAccessToken", plain.clone()),
        ("token", plain.clone()),
        ("client-secret", plain.clone()),
        ("GITHUB_TOKEN", plain.clone()),
        ("npm-token", plain.clone()),
        ("a", titled("Bot token")),
        ("a", titled("SSH passphrase")),
        ("a", titled("Your API key")),
    ] {
        let mut agent = mid_turn();
        let (sent, events) = step(&mut agent, form(json!(5), json!({ name: property })));
        assert_eq!(sent, [refused(json!(5), "decline")], "{name} {property}");
        let warned = only_warning(&events, name);
        assert!(warned.contains("credential"), "{name}: {warned}");
    }
    for (name, property) in [
        ("max_tokens", plain.clone()),
        ("tokenizer", plain.clone()),
        ("next_page_token", plain.clone()),
        ("stopToken", plain.clone()),
        ("sort_key", plain.clone()),
        ("password_policy", plain.clone()),
        ("a", titled("Which rules should a new password follow?")),
        ("a", titled("Where should I store the access token")),
        (
            "password",
            json!({ "type": "string", "enum": ["rotate", "keep"] }),
        ),
    ] {
        let mut agent = mid_turn();
        agent.line(form(json!(5), json!({ name: property })));
        assert_eq!(waiting(&agent), [question(0)], "{name} {property}");
    }
}

/// Why: the stream lists every waiting form whole in each snapshot, and the
/// checkpoint holds each until it is answered, so an agent that keeps asking
/// must run into a limit before either grows past what fits (R-7KWMV,
/// R-PS4ZX). The forms the user already sees must not pay for it.
///
/// Specified: with eight forms waiting, a ninth is declined with a warning;
/// a form that would take the waiting ones past their shared size is
/// declined while a small one is still taken; and one whose text a viewer
/// never sees (option values with titles of their own) is held to the
/// checkpoint's size the same way. The forms already waiting stay as they
/// were, and what is saved restores.
#[test]
fn forms_past_the_count_or_the_shared_size_are_declined() {
    let mut full = mid_turn();
    for id in 0..MAX_PENDING_QUESTIONS {
        full.line(note_form(json!(id)));
    }
    let before = full.driver.view().pending_questions;
    assert_eq!(before.len(), MAX_PENDING_QUESTIONS, "premise");
    let (sent, events) = step(&mut full, note_form(json!("ninth")));
    assert_eq!(sent, [refused(json!("ninth"), "decline")]);
    assert!(only_warning(&events, "ninth").contains("too many questions"));
    assert_eq!(full.driver.view().pending_questions, before);

    let long_text = json!({ "note": { "type": "string", "description": "d".repeat(30_000) } });
    let long_value = json!({ "note": { "type": "string", "oneOf": [{ "const": "v".repeat(50_000), "title": "V" }] } });
    for (case, properties) in [("shown text", long_text), ("a hidden value", long_value)] {
        let mut agent = mid_turn();
        for id in 0..2 {
            agent.line(form(json!(id), properties.clone()));
        }
        let before = agent.driver.view().pending_questions;
        assert_eq!(before.len(), 2, "{case}: premise: two fit");
        let (sent, events) = step(&mut agent, form(json!("over"), properties));
        assert_eq!(sent, [refused(json!("over"), "decline")], "{case}");
        let warned = only_warning(&events, case);
        assert!(
            warned.contains("size limit for waiting questions"),
            "{warned}"
        );
        assert_eq!(agent.driver.view().pending_questions, before, "{case}");
        agent.line(note_form(json!("small")));
        assert_eq!(
            waiting(&agent),
            [question(0), question(1), question(2)],
            "{case}: a small one fits, and the refused one used no ID"
        );
        AcpDriver::restore(&ADAPTER, agent.driver.save())
            .unwrap_or_else(|why| panic!("{case}: {why}"));
    }
}

/// Why: a form shown outside a turn the user can see would have them answer
/// for a conversation they are not in, or hold a session waiting for good
/// with no turn whose end could take the form back (R-HCKBW, R-A6JEC,
/// R-3CZP5).
///
/// Specified: a well-formed form that comes while the session starts, while
/// a conversation is loaded or cleared, after the start failed, for another
/// conversation, about one of Farhelm's own requests, or with no turn open is
/// answered `cancel` with a warning and never shown, even when it is also
/// one Farhelm could not show. A malformed one is still an error then.
#[test]
fn a_form_outside_the_conversations_open_turn_is_cancelled() {
    let mut starting = Agent::new(plan());
    starting.begin();

    let mut loading = Agent::new(LaunchPlan {
        conversation: Some("s1".to_string()),
        ..plan()
    });
    loading.begin();
    loading.answer(
        "initialize",
        json!({ "protocolVersion": 1, "agentCapabilities": { "loadSession": true } }),
    );
    loading.expect_request("session/load");

    let mut failed = Agent::new(plan());
    failed.begin();
    failed.fail("initialize", "no");
    assert!(
        matches!(failed.driver.view().phase, DriverPhase::Failed(_)),
        "premise"
    );

    let mut clearing = idle(plan());
    clearing
        .input(DirectAgentInput::NewConversation)
        .expect("an idle session clears");
    clearing.expect_request("session/new");

    let mut between = Agent::new(plan());
    between.open(json!({}), json!({}));

    let mut elsewhere = note_form(json!(5));
    elsewhere["params"]["sessionId"] = json!("s2");
    let mut about_a_request = note_form(json!(5));
    let params = about_a_request["params"].as_object_mut().expect("params");
    params.remove("sessionId");
    params.insert("requestId".to_string(), json!(2));
    let unshowable = form(
        json!(5),
        json!({ "a": { "type": "string", "pattern": "x" } }),
    );

    for (case, mut agent, asked) in [
        ("starting", starting, note_form(json!(5))),
        ("loading", loading, note_form(json!(5))),
        ("failed", failed, note_form(json!(5))),
        ("being cleared", clearing, note_form(json!(5))),
        ("outside a turn", between, note_form(json!(5))),
        ("not the session's", mid_turn(), elsewhere),
        ("about a request", mid_turn(), about_a_request),
    ] {
        let case = case.to_string();
        let (sent, events) = step(&mut agent, asked.clone());
        assert_eq!(sent, [refused(json!(5), "cancel")], "{case}");
        only_warning(&events, &case);
        assert_eq!(waiting(&agent), Vec::<String>::new(), "{case}");

        let mut unshown = asked.clone();
        unshown["params"]["requestedSchema"] = unshowable["params"]["requestedSchema"].clone();
        let (sent, _) = step(&mut agent, unshown);
        assert_eq!(
            sent,
            [refused(json!(5), "cancel")],
            "{case}: unsupported too"
        );

        let mut malformed = asked;
        malformed["params"]["mode"] = json!("url");
        let (sent, _) = step(&mut agent, malformed);
        assert_eq!(sent.len(), 1, "{case}");
        assert_eq!(sent[0]["error"]["code"], -32602, "{case}: malformed still");
    }
}

// ---- Taking a form back ---------------------------------------------------------------

/// Why: Stop has to reach the agent with a form unanswered (R-HCKBW), ACP
/// wants every open request answered after a `session/cancel`, and the agent
/// may write one more form before it reads the cancel. An answer the user
/// already gave is not theirs to lose to it.
///
/// Specified: a cancel sends `session/cancel`, then one `cancel` for each
/// waiting form beside the permission answers, none of them the user's
/// answer, and the forms leave as withdrawn. A form that comes after it on
/// the same turn is answered `cancel` at once, shown as nothing and without a
/// notice. A form answered before the cancel is not answered again.
#[test]
fn stopping_the_turn_cancels_waiting_and_later_forms() {
    let mut agent = mid_turn();
    for id in [1, 2, 3] {
        agent.line(note_form(json!(id)));
    }
    agent.line(permission_request(77));
    agent
        .input(respond(
            &question(1),
            QuestionAction::Submit,
            vec![("f1", text("kept"))],
        ))
        .expect("answered before the stop");
    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent.stop_turn().expect("cancel");
    assert_eq!(agent.sent[sent]["method"], "session/cancel");
    assert_eq!(
        agent.sent[sent + 1..],
        [
            cancelled_answer(77),
            refused(json!(1), "cancel"),
            refused(json!(3), "cancel"),
        ]
    );
    assert!(!agent.kinds[sent..].contains(&OutboundKind::QuestionResponse));
    assert_eq!(
        form_events(&events_since(&agent, events)),
        [("withdrawn", question(0)), ("withdrawn", question(2))]
    );
    assert_eq!(waiting(&agent), Vec::<String>::new());

    let late = step(&mut agent, note_form(json!(4)));
    assert_eq!(late, (vec![refused(json!(4), "cancel")], vec![]));
}

/// Why: a form its turn has left behind can never be acted on by the agent,
/// and one kept would hold the session waiting for good (R-HCKBW). When the
/// agent itself is gone there is nobody to answer.
///
/// Specified: when a turn ends with forms waiting, each is answered `cancel`
/// and shown as withdrawn before the turn is shown as finished; when the
/// agent exits, each is withdrawn and nothing is sent. A late answer is
/// refused either way.
#[test]
fn a_form_does_not_outlive_its_turn_or_its_agent() {
    let mut finished = mid_turn();
    let prompt_id = finished.expect_request("session/prompt");
    finished.line(note_form(json!(1)));
    let (sent, events) = step(
        &mut finished,
        json!({ "jsonrpc": "2.0", "id": prompt_id, "result": { "stopReason": "end_turn" } }),
    );
    assert_eq!(sent, [refused(json!(1), "cancel")]);
    let place = |wanted: fn(&DirectAgentOutput) -> bool| events.iter().position(wanted);
    let withdrawn = place(|event| matches!(event, DirectAgentOutput::QuestionResolved { .. }));
    let over = place(|event| matches!(event, DirectAgentOutput::TurnFinished { .. }));
    assert!(withdrawn.is_some() && withdrawn < over, "{events:?}");
    assert_eq!(form_events(&events), [("withdrawn", question(0))]);

    let mut exited = mid_turn();
    exited.line(note_form(json!(1)));
    let (sent, events) = (exited.sent.len(), exited.events.len());
    exited.end();
    assert_eq!(exited.sent.len(), sent, "nobody to answer");
    assert_eq!(
        form_events(&events_since(&exited, events)),
        [("withdrawn", question(0))]
    );

    for mut agent in [finished, exited] {
        let sent = agent.sent.len();
        agent
            .input(respond(
                &question(0),
                QuestionAction::Submit,
                vec![("f1", text("late"))],
            ))
            .expect_err("nothing waits");
        assert_eq!(agent.sent.len(), sent);
    }
}

/// Why: ACP's cancellation is a notification about another request: the
/// notification itself gets no answer, and the request it names still does.
/// It races the user's answer, and whichever this driver takes first must be
/// the only one the agent sees (R-GB1W8).
///
/// Specified: `$/cancel_request` for a waiting form answers that request
/// `cancel` and withdraws the form, and an answer after it is refused. One
/// for an answered form, an unknown ID, a permission request, an ID of the
/// other JSON type, or without an ID sends and shows nothing and leaves
/// everything else waiting.
#[test]
fn the_agent_can_take_back_a_form_but_not_an_answer() {
    let cancel =
        |params: Value| json!({ "jsonrpc": "2.0", "method": "$/cancel_request", "params": params });
    let mut agent = mid_turn();
    for id in [json!(1), json!("1"), json!(2)] {
        agent.line(note_form(id));
    }
    agent.line(permission_request(77));
    let (sent, events) = step(&mut agent, cancel(json!({ "requestId": "1" })));
    assert_eq!(sent, [refused(json!("1"), "cancel")]);
    assert_eq!(form_events(&events), [("withdrawn", question(1))]);
    assert_eq!(events.len(), 1, "{events:?}");
    let answer = |number, words: &str| {
        respond(
            &question(number),
            QuestionAction::Submit,
            vec![("f1", text(words))],
        )
    };
    agent.input(answer(1, "too late")).expect_err("taken back");
    agent.input(answer(2, "in time")).expect("still waiting");

    for params in [
        json!({ "requestId": 2 }),
        json!({ "requestId": 404 }),
        json!({ "requestId": 77 }),
        json!({}),
        json!([]),
    ] {
        let nothing = step(&mut agent, cancel(params.clone()));
        assert_eq!(nothing, (vec![], vec![]), "{params}");
    }
    assert_eq!(waiting(&agent), [question(0)]);
    assert_eq!(agent.driver.view().pending_permissions.len(), 1);
}

/// Why: after lost output the agent may have taken a form back, or moved
/// on, without Farhelm knowing, so an answer could mean something the user
/// did not (R-VVYHG). The user was looking at that form and has to be told
/// why it went.
///
/// Specified: output lost with forms waiting answers each `cancel`, shows
/// them withdrawn after one warning, and takes no answer to them any more;
/// with none waiting there is no such warning. A form asked afterwards in
/// the same turn is shown under an ID far from any the lost output could
/// have used.
#[test]
fn lost_output_withdraws_the_waiting_forms() {
    let withdrawn_warning = |events: &[DirectAgentOutput]| {
        events
            .iter()
            .filter(|event| {
                matches!(event, DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
                    if text.contains("so its waiting question"))
            })
            .count()
    };
    let mut agent = mid_turn();
    agent.line(note_form(json!(1)));
    agent.line(note_form(json!(2)));
    let (sent, events) = (agent.sent.len(), agent.events.len());
    agent.gap();
    assert_eq!(
        agent.sent[sent..],
        [refused(json!(1), "cancel"), refused(json!(2), "cancel")]
    );
    let shown = events_since(&agent, events);
    assert_eq!(
        form_events(&shown),
        [("withdrawn", question(0)), ("withdrawn", question(1))]
    );
    assert_eq!(withdrawn_warning(&shown), 1, "{shown:?}");
    agent
        .input(respond(&question(0), QuestionAction::Decline, Vec::new()))
        .expect_err("withdrawn");

    agent.line(note_form(json!(3)));
    assert_eq!(waiting(&agent), [question(2 + GAP_CALL_STRIDE)]);

    let mut quiet = mid_turn();
    let events = quiet.events.len();
    quiet.gap();
    assert_eq!(withdrawn_warning(&events_since(&quiet, events)), 0);
}

// ---- What a waiting form holds back ------------------------------------------------------

/// Why: a prompt sent mid-turn ends the turn, which would withdraw the form
/// the user has not answered and answer the agent for them. Once the form is
/// settled, whoever settled it, nothing else may keep the prompt, or it would
/// wait on a turn that can go on for as long as the agent likes (R-S4ME6,
/// R-7SXR6).
///
/// Specified: with a form waiting, a prompt is held and listed. When the user
/// submits, declines or cancels the form, or the agent takes it back, the
/// answer goes out and the prompt right behind it. Lost output, which
/// withdraws the form, lets it go too. Viewers hear of the form's end first,
/// so that it stays in the turn that asked.
#[test]
fn prompts_wait_behind_a_form_and_follow_its_answer() {
    /// What settles the form.
    enum By {
        User(QuestionAction, Vec<(&'static str, QuestionValue)>),
        AgentTakingItBack,
        LostOutput,
    }
    let cases = [
        (
            "submitted",
            By::User(QuestionAction::Submit, vec![("f1", text("yes"))]),
        ),
        ("declined", By::User(QuestionAction::Decline, Vec::new())),
        ("cancelled", By::User(QuestionAction::Cancel, Vec::new())),
        ("taken back by the agent", By::AgentTakingItBack),
        ("lost", By::LostOutput),
    ];
    for (case, by) in cases {
        let mut agent = mid_turn();
        agent.line(note_form(json!(1)));
        let sent = agent.sent.len();
        agent.input(prompt("held")).expect("accepted");
        assert_eq!(agent.sent.len(), sent, "{case}: nothing goes yet");
        assert_eq!(agent.driver.queued_prompts().len(), 1, "{case}");
        let events = agent.events.len();

        match by {
            By::User(action, answers) => agent
                .input(respond(&question(0), action, answers))
                .expect("taken"),
            By::AgentTakingItBack => agent.line(json!({
                "jsonrpc": "2.0",
                "method": "$/cancel_request",
                "params": { "requestId": 1 }
            })),
            By::LostOutput => agent.gap(),
        }
        assert_eq!(
            agent.methods()[sent..],
            ["<reply>", "session/prompt"],
            "{case}"
        );
        assert_eq!(agent.sent[sent]["id"], 1, "{case}");
        assert_eq!(prompts_sent(&agent), ["go", "held"], "{case}");
        assert!(agent.driver.queued_prompts().is_empty(), "{case}");
        let told: Vec<&str> = events_since(&agent, events)
            .iter()
            .filter_map(|event| match event {
                DirectAgentOutput::QuestionResolved { .. } => Some("resolved"),
                DirectAgentOutput::TurnFinished { .. } => Some("finished"),
                DirectAgentOutput::UserPrompt { .. } => Some("prompt"),
                DirectAgentOutput::TurnStarted { .. } => Some("started"),
                _ => None,
            })
            .collect();
        assert_eq!(
            told,
            ["resolved", "finished", "prompt", "started"],
            "{case}"
        );
    }
}

/// Why: the user can face several requests at once, and a prompt that went
/// after the first answer would end the turn under the others (R-S4ME6). A
/// stopped turn has its own reason to hold prompts: it must end as cancelled.
///
/// Specified: a prompt held behind two forms and a permission request goes
/// only when the last of the three is answered, in whatever order. Held when
/// the turn is stopped, it goes only once the agent has ended that turn, which
/// ends as cancelled. Taken back while a form waits, it never goes, and the
/// form is still there to answer. `/clear` then names the permission request,
/// the one of the three the user is shown first.
#[test]
fn a_held_prompt_waits_for_everything_asked_of_the_user() {
    let asking = || {
        let mut agent = mid_turn();
        agent.line(note_form(json!(1)));
        agent.line(permission_request(77));
        agent.line(note_form(json!(2)));
        agent.input(prompt("held")).expect("accepted");
        agent
    };
    let decline = |number| respond(&question(number), QuestionAction::Decline, Vec::new());
    let allow = |agent: &Agent| DirectAgentInput::RespondPermission {
        request_id: agent.driver.view().pending_permissions[0]
            .request_id
            .clone(),
        option_id: "o0".to_string(),
    };

    let mut permission_last = asking();
    permission_last.input(decline(1)).expect("declined");
    permission_last.input(decline(0)).expect("declined");
    assert_eq!(prompts_sent(&permission_last), ["go"]);
    permission_last
        .input(allow(&permission_last))
        .expect("allowed");
    assert_eq!(prompts_sent(&permission_last), ["go", "held"]);

    let mut form_last = asking();
    form_last.input(allow(&form_last)).expect("allowed");
    form_last.input(decline(0)).expect("declined");
    assert_eq!(prompts_sent(&form_last), ["go"]);
    form_last.input(decline(1)).expect("declined");
    assert_eq!(prompts_sent(&form_last), ["go", "held"]);

    let mut stopped = asking();
    let turn = stopped.expect_request("session/prompt");
    stopped.stop_turn().expect("stop");
    assert_eq!(waiting(&stopped), Vec::<String>::new());
    assert_eq!(prompts_sent(&stopped), ["go"], "the turn has to end first");
    let (_, events) = step(
        &mut stopped,
        json!({ "jsonrpc": "2.0", "id": turn, "result": { "stopReason": "cancelled" } }),
    );
    assert!(
        events.iter().any(|event| matches!(
            event,
            DirectAgentOutput::TurnFinished {
                turn: 1,
                stop_reason: StopReason::Cancelled,
                ..
            }
        )),
        "{events:?}"
    );
    assert_eq!(prompts_sent(&stopped), ["go", "held"]);

    let mut taken_back = asking();
    let id = taken_back.driver.queued_prompts()[0].prompt_id.clone();
    let sent = taken_back.sent.len();
    taken_back.input(take_back(&id)).expect("taken back");
    assert!(taken_back.driver.queued_prompts().is_empty());
    assert_eq!(taken_back.sent.len(), sent, "the agent is told nothing");
    assert_eq!(waiting(&taken_back), [question(0), question(1)]);
    let why = taken_back
        .input(DirectAgentInput::NewConversation)
        .expect_err("asked twice over");
    assert!(why.contains("waiting for permission"), "{why}");
    taken_back.input(allow(&taken_back)).expect("allowed");
    taken_back.input(decline(0)).expect("declined");
    taken_back.input(decline(1)).expect("declined");
    assert_eq!(prompts_sent(&taken_back), ["go"]);
}

/// Why: a new conversation or a setting change can make the agent drop the
/// question it asked, and the user would be left filling in a form nobody
/// reads (R-BWGME, R-HCKBW).
///
/// Specified: with a form waiting and a prompt held behind it, a model
/// change, a mode change and `/clear` are each refused with that reason.
/// None of them sends the agent anything, shows anything, or touches the
/// held prompt or the form, which then takes its answer, and the setting
/// change works again.
#[test]
fn a_waiting_form_keeps_its_conversation_and_settings() {
    let mut agent = idle(plan());
    agent.input(prompt("go")).expect("turn");
    agent.line(note_form(json!(1)));
    agent.input(prompt("held")).expect("accepted");
    let model = || DirectAgentInput::SetConfigOption {
        option_id: "model".to_string(),
        value: "pro".to_string(),
    };
    let mode = DirectAgentInput::SetMode {
        mode_id: "auto".to_string(),
    };
    let sent = agent.sent.len();
    for change in [model(), mode] {
        let why = agent.input(change).expect_err("refused");
        assert!(
            why.contains("waiting for an answer to its question"),
            "{why}"
        );
    }

    refuses_a_clear(
        &mut agent,
        "the agent is waiting for an answer to its question. Answer it or press Escape, then try \
         again.",
    );
    let held = agent.driver.queued_prompts();
    assert_eq!(held.len(), 1, "the refusal left it");
    agent
        .input(take_back(&held[0].prompt_id))
        .expect("taken back");
    assert_eq!(agent.sent.len(), sent, "the agent heard none of it");
    assert_eq!(waiting(&agent), [question(0)]);

    agent
        .input(respond(
            &question(0),
            QuestionAction::Submit,
            vec![("f1", text("yes"))],
        ))
        .expect("still waiting");
    agent.input(model()).expect("nothing waits any more");
    assert_eq!(
        agent.methods()[sent..],
        ["<reply>", "session/set_config_option"]
    );
}

// ---- One ID, two requests ---------------------------------------------------------------

/// Why: an answer is matched to a request by its JSON-RPC ID alone. With one
/// ID on two waiting requests, the user's answer to a form could settle a
/// permission request, or the refusal of the second could settle the first.
/// No answer is safe, not even "method not found", so the driver has to stop
/// talking rather than pick (R-ZE9PQ).
///
/// Specified: a second request under the ID of a waiting form or permission
/// request, whatever it asks, breaks the protocol: the step sends nothing,
/// shows nothing and says why. IDs of different JSON types are different, and
/// an ID whose request was answered is free again.
#[test]
fn a_request_id_used_twice_at_once_breaks_the_protocol() {
    let unknown = json!({ "jsonrpc": "2.0", "id": 7, "method": "fs/read_text_file", "params": {} });
    let unreadable = json!({ "jsonrpc": "2.0", "id": 7, "method": "elicitation/create" });
    for (case, first, second) in [
        ("two forms", note_form(json!(7)), note_form(json!(7))),
        (
            "a form, a permission",
            note_form(json!(7)),
            permission_request(7),
        ),
        (
            "a permission, a form",
            permission_request(7),
            note_form(json!(7)),
        ),
        (
            "two permissions",
            permission_request(7),
            permission_request(7),
        ),
        ("a method not served", note_form(json!(7)), unknown),
        ("a form that is malformed", note_form(json!(7)), unreadable),
    ] {
        let mut agent = mid_turn();
        agent.line(first);
        assert_eq!(agent.broken, None, "{case}: premise");
        let answered = step(&mut agent, second);
        assert_eq!(answered, (vec![], vec![]), "{case}");
        assert_eq!(agent.broken.as_deref(), Some(REQUEST_ID_REUSED), "{case}");
    }

    let mut agent = mid_turn();
    agent.line(note_form(json!(7)));
    agent.line(note_form(json!("7")));
    assert_eq!(waiting(&agent), [question(0), question(1)]);
    agent
        .input(respond(&question(0), QuestionAction::Decline, Vec::new()))
        .expect("answered");
    agent.line(note_form(json!(7)));
    assert_eq!(waiting(&agent), [question(1), question(2)]);
    assert_eq!(agent.broken, None);
}

// ---- What one step sends ------------------------------------------------------------------

/// Why: the runtime makes room for a step by its declared worst case
/// (R-PS4ZX), and an answer is the one message whose size the agent's own
/// names and values decide, none of which a viewer's 64 KiB limit sees.
///
/// Specified: the answer to a form that uses up what the checkpoint keeps
/// of the agent's option values, written so that escaping doubles them,
/// stays within what the driver declares for one message of a step.
#[test]
fn the_largest_answer_fits_the_steps_own_message() {
    let options: Vec<Value> = (0..DIRECT_AGENT_MAX_QUESTION_CHOICES)
        .map(|n| json!({ "const": format!("{}{n}", "\"".repeat(900)), "title": format!("c{n}") }))
        .collect();
    let mut agent = mid_turn();
    agent.line(form(
        json!(1),
        json!({ "all": { "type": "array", "items": { "anyOf": options } } }),
    ));
    assert_eq!(waiting(&agent).len(), 1, "premise: the form fits");
    let every = (1..=DIRECT_AGENT_MAX_QUESTION_CHOICES)
        .map(|n| format!("o{n}"))
        .collect();
    let mut out = Effects::default();
    agent
        .driver
        .on_input(
            respond(
                &question(0),
                QuestionAction::Submit,
                vec![("f1", QuestionValue::MultiChoice { options: every })],
            ),
            &agent.plan,
            10_000,
            &mut out,
        )
        .expect("answered");
    let (messages, bytes) = step_size(&out);
    assert_eq!(messages, 1);
    assert!(bytes > 100 * 1024, "premise: a large answer, {bytes} bytes");
    assert!(bytes <= STEP_OWN_MESSAGE_BYTES, "{bytes} bytes");
}
