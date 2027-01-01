//! Tests of question forms: what a message may hold, what an answer has to satisfy, and the sizes the rest of the
//! system counts on. The fixtures ([`question`], [`answers`]) are the stream tests'.

use super::super::tests::{answered, answers, question};
use super::super::{DirectAgentOutput, DirectAgentSnapshot};
use super::*;

// ---- Fixtures --------------------------------------------------------------------------------------------------------

/// A text field with no constraints.
fn text_field(id: &str, required: bool) -> QuestionField {
    QuestionField {
        id: id.into(),
        title: "Text".into(),
        description: None,
        required,
        kind: QuestionFieldKind::Text {
            min_length: None,
            max_length: None,
            format: None,
            default: None,
        },
    }
}

/// A form that asks for `fields` and nothing else.
fn form(request_id: &str, fields: Vec<QuestionField>) -> QuestionRequest {
    QuestionRequest {
        blocking: true,
        submit_only: false,
        consequential: false,
        request_id: request_id.into(),
        message: "?".into(),
        title: None,
        description: None,
        fields,
        tool_call: None,
        requested_at_ms: None,
    }
}

fn text(value: &str) -> QuestionValue {
    QuestionValue::Text { text: value.into() }
}

fn number(text: &str) -> Number {
    serde_json::from_str(text).expect("a JSON number")
}

/// [`question`]'s field with this ID.
fn field(id: &str) -> QuestionField {
    question()
        .fields
        .into_iter()
        .find(|field| field.id == id)
        .expect("a field of the fixture")
}

/// Whether a live request for this form encodes; every refusal must hold for a peer's bytes too, so this also checks
/// that decoding agrees.
fn accepted(request: QuestionRequest) -> bool {
    let event = DirectAgentOutput::QuestionRequested(request);
    let encoded = event.encode().is_ok();
    let bytes = serde_json::to_vec(&event).unwrap();
    assert_eq!(DirectAgentOutput::decode(&bytes).is_ok(), encoded);
    encoded
}

// ---- Wire shape ------------------------------------------------------------------------------------------------------

/// The field names and tags of a form, its answer and its outcome are pinned, with absent parts left out.
///
/// Why: a rename would change the wire, and the transcript events a supervisor checkpoints, without any other test
/// noticing, since every other one encodes and decodes with the same build.
#[test]
fn the_json_shape_of_a_question_is_pinned() {
    let choice = QuestionField {
        id: "f1".into(),
        title: "Drink".into(),
        description: None,
        required: true,
        kind: QuestionFieldKind::Choice {
            other: false,
            options: vec![QuestionOption {
                id: "o1".into(),
                label: "Tea".into(),
                description: None,
            }],
            default: None,
        },
    };
    let encoded = |event: DirectAgentOutput| String::from_utf8(event.encode().unwrap()).unwrap();
    assert_eq!(
        encoded(DirectAgentOutput::QuestionRequested(form(
            "q1",
            vec![choice.clone()]
        ))),
        concat!(
            r#"{"t":"question_requested","request_id":"q1","message":"?","fields":[{"id":"f1","title":"Drink","#,
            r#""required":true,"kind":{"t":"choice","options":[{"id":"o1","label":"Tea"}]}}]}"#
        )
    );
    let response = DirectAgentInput::RespondQuestion {
        request_id: "q1".into(),
        submission_id: "s1".into(),
        action: QuestionAction::Submit,
        content: vec![QuestionAnswer {
            field: "f1".into(),
            value: QuestionValue::Choice {
                option: "o1".into(),
            },
        }],
    };
    assert_eq!(
        String::from_utf8(response.encode().unwrap()).unwrap(),
        concat!(
            r#"{"t":"respond_question","request_id":"q1","submission_id":"s1","action":"submit","#,
            r#""content":[{"field":"f1","value":{"t":"choice","option":"o1"}}]}"#
        )
    );
    let decline = DirectAgentInput::RespondQuestion {
        request_id: "q1".into(),
        submission_id: "s1".into(),
        action: QuestionAction::Decline,
        content: vec![],
    };
    assert_eq!(
        String::from_utf8(decline.encode().unwrap()).unwrap(),
        r#"{"t":"respond_question","request_id":"q1","submission_id":"s1","action":"decline"}"#
    );
    let resolved = |outcome| DirectAgentOutput::QuestionResolved {
        request_id: "q1".into(),
        message: "?".into(),
        outcome,
        tool_call: None,
        resolved_at_ms: None,
    };
    assert_eq!(
        encoded(resolved(answered(
            &form("q1", vec![choice, text_field("f2", false)]),
            &[QuestionAnswer {
                field: "f1".into(),
                value: QuestionValue::Choice {
                    option: "o1".into()
                },
            }]
        ))),
        concat!(
            r#"{"t":"question_resolved","request_id":"q1","message":"?","outcome":{"t":"answered","fields":["#,
            r#"{"field":{"id":"f1","title":"Drink","required":true,"kind":{"t":"choice","options":[{"id":"o1","#,
            r#""label":"Tea"}]}},"value":{"t":"choice","option":"o1"}},"#,
            r#"{"field":{"id":"f2","title":"Text","required":false,"kind":{"t":"text"}}}]}}"#
        )
    );
    assert_eq!(
        encoded(resolved(QuestionOutcome::Withdrawn)),
        r#"{"t":"question_resolved","request_id":"q1","message":"?","outcome":{"t":"withdrawn"}}"#
    );
}

/// A viewer that reconnects must offer the same actions and require the same consent as a live viewer.
/// In particular, no consequential answer can come from a default or be skipped.
#[test]
fn consequential_forms_require_an_explicit_answer_even_after_reattach() {
    let mut request = form("q1", vec![field("f1")]);
    request.blocking = false;
    request.submit_only = true;
    request.consequential = true;
    assert!(!accepted(request.clone()), "preselected choice");
    let QuestionFieldKind::Choice { default, other, .. } = &mut request.fields[0].kind else {
        unreachable!()
    };
    *default = None;
    *other = true;
    request.fields.push(text_field("reason", false));
    assert!(!accepted(request.clone()), "skippable answer");
    request.fields[1].required = true;
    let DirectAgentOutput::Snapshot(mut snapshot) = super::super::tests::snapshot() else {
        unreachable!()
    };
    snapshot.pending_questions = vec![request.clone()];
    for event in [
        DirectAgentOutput::QuestionRequested(request),
        DirectAgentOutput::Snapshot(snapshot),
    ] {
        assert_eq!(
            DirectAgentOutput::decode(&event.encode().unwrap()).unwrap(),
            event
        );
    }
}

/// An explicit Other option adds one alternative to a choice. Sending both would change the answer, and
/// accepting text on an ordinary choice would let a viewer invent an option the agent never offered.
#[test]
fn custom_text_replaces_one_listed_option() {
    let mut request = form("q1", vec![field("f1")]);
    let answer = |value| QuestionAnswer {
        field: "f1".into(),
        value,
    };
    let custom = answer(text("  TSV "));
    let listed = answer(QuestionValue::Choice {
        option: "o1".into(),
    });
    let content = std::slice::from_ref(&custom);
    assert!(request.check_answers(content).is_err());
    assert!(answered(&request, content).validate().is_err());
    let QuestionFieldKind::Choice { other, .. } = &mut request.fields[0].kind else {
        unreachable!()
    };
    *other = true;
    assert_eq!(request.check_answers(content), Ok(()));
    assert_eq!(request.check_answers(std::slice::from_ref(&listed)), Ok(()));
    assert!(request.check_answers(&[answer(text(" \t"))]).is_err());
    let resolved = DirectAgentOutput::QuestionResolved {
        request_id: request.request_id.clone(),
        message: request.message.clone(),
        tool_call: None,
        resolved_at_ms: None,
        outcome: answered(&request, content),
    };
    assert_eq!(
        DirectAgentOutput::decode(&resolved.encode().unwrap()).unwrap(),
        resolved
    );
    assert_eq!(
        request.check_answers(&[custom, listed]),
        Err(QuestionContentProblem::Mismatch)
    );
}

/// An omitted answer, an empty text, an empty selection, `false`, zero and a fraction-free decimal all come back from
/// the wire as what they were.
///
/// Why: each of them means something different to the agent, and an encoding that skipped "empty" values would turn an
/// answer into a skipped field.
#[test]
fn values_that_look_empty_survive_the_wire() {
    let values = [
        text(""),
        QuestionValue::Boolean { value: false },
        QuestionValue::Integer { value: 0 },
        QuestionValue::Number {
            value: number("0.0"),
        },
        QuestionValue::Number { value: number("0") },
        QuestionValue::MultiChoice { options: vec![] },
    ];
    for value in values {
        let input = DirectAgentInput::RespondQuestion {
            request_id: "q1".into(),
            submission_id: "s1".into(),
            action: QuestionAction::Submit,
            content: vec![QuestionAnswer {
                field: "f1".into(),
                value,
            }],
        };
        let bytes = input.encode().unwrap();
        assert_eq!(DirectAgentInput::decode(&bytes).unwrap(), input);
    }
}

// ---- Decode bounds -----------------------------------------------------------------------------------------------------

/// A form is refused when it asks for nothing, asks for too much, reuses a handle, leaves a field or option without a
/// name, or declares a default it does not offer.
///
/// Why: the viewer builds controls straight from the form. A reused handle would send an answer to the wrong field,
/// and a blank name would leave the user answering a question they cannot see.
#[test]
fn a_malformed_form_is_refused() {
    assert!(accepted(question()));
    assert!(!accepted(form("q1", vec![])));
    assert!(!accepted(form("", vec![text_field("f1", true)])));
    assert!(!accepted(form("q\n", vec![text_field("f1", true)])));

    let many = |count: usize| {
        (0..count)
            .map(|i| text_field(&format!("f{i}"), false))
            .collect::<Vec<_>>()
    };
    assert!(accepted(form("q1", many(DIRECT_AGENT_MAX_QUESTION_FIELDS))));
    assert!(!accepted(form(
        "q1",
        many(DIRECT_AGENT_MAX_QUESTION_FIELDS + 1)
    )));
    assert!(!accepted(form(
        "q1",
        vec![text_field("f1", true), text_field("f1", false)]
    )));
    let mut unnamed = text_field("f1", true);
    unnamed.title = " \t".into();
    assert!(!accepted(form("q1", vec![unnamed])));

    let options = |count: usize| {
        (0..count)
            .map(|i| QuestionOption {
                id: format!("o{i}"),
                label: format!("Option {i}"),
                description: None,
            })
            .collect::<Vec<_>>()
    };
    let choosing = |options: Vec<QuestionOption>, default: Option<&str>| {
        let mut one = text_field("f1", true);
        let mut several = text_field("f2", true);
        one.kind = QuestionFieldKind::Choice {
            other: false,
            options: options.clone(),
            default: default.map(Into::into),
        };
        several.kind = QuestionFieldKind::MultiChoice {
            options,
            min_items: None,
            max_items: None,
            default: default.map(|default| vec![default.to_owned()]),
        };
        [
            accepted(form("q1", vec![one])),
            accepted(form("q1", vec![several])),
        ]
    };
    assert_eq!(
        choosing(options(DIRECT_AGENT_MAX_QUESTION_CHOICES), Some("o1")),
        [true; 2]
    );
    assert_eq!(
        choosing(options(DIRECT_AGENT_MAX_QUESTION_CHOICES + 1), None),
        [false; 2]
    );
    assert_eq!(choosing(options(0), None), [false; 2]);
    assert_eq!(choosing(options(2), Some("o2")), [false; 2]);
    let mut repeated = options(2);
    repeated[1].id = "o0".into();
    assert_eq!(choosing(repeated, None), [false; 2]);
    let mut unlabeled = options(2);
    unlabeled[1].label = String::new();
    assert_eq!(choosing(unlabeled, None), [false; 2]);
}

/// Pending forms are bounded in number and in size together, whichever way the size is spread, and their IDs differ.
///
/// Why: the supervisor promises never to drop a waiting form from a snapshot, which only holds if what may wait is
/// bounded where both sides can check it. A text that grows when escaped must count at its escaped size.
#[test]
fn pending_questions_are_bounded_together() {
    let DirectAgentOutput::Snapshot(base) = super::super::tests::snapshot() else {
        unreachable!()
    };
    let fits = |pending_questions: Vec<QuestionRequest>| {
        DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            pending_questions,
            ..*base.clone()
        }))
        .encode()
        .is_ok()
    };
    let padded = |id: String, bytes: usize, pad: &str| {
        let mut request = form(&id, vec![text_field("f1", true)]);
        let free = bytes - question_bytes(&request);
        let each = serde_json::to_string(pad).unwrap().len() - 2;
        request.message.push_str(&pad.repeat(free / each));
        request.message.push_str(&"x".repeat(free % each));
        assert_eq!(question_bytes(&request), bytes);
        request
    };
    let ids = |count: usize| (0..count).map(|i| format!("q{i}"));

    let share = DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES / DIRECT_AGENT_MAX_PENDING_QUESTIONS;
    for pad in ["x", "\u{1}", "\"", "é"] {
        let full: Vec<_> = ids(DIRECT_AGENT_MAX_PENDING_QUESTIONS)
            .map(|id| padded(id, share, pad))
            .collect();
        assert!(fits(full.clone()), "{pad:?}");
        let mut over = full;
        over[0] = padded("q0".into(), share + 1, pad);
        assert!(!fits(over), "{pad:?}");
    }
    let whole = DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES;
    assert!(accepted(padded("q1".into(), whole, "x")));
    assert!(!accepted(padded("q1".into(), whole + 1, "x")));

    let small = |id: String| form(&id, vec![text_field("f1", true)]);
    assert!(!fits(
        ids(DIRECT_AGENT_MAX_PENDING_QUESTIONS + 1)
            .map(small)
            .collect()
    ));
    assert!(!fits(vec![small("q1".into()), small("q1".into())]));
}

/// A response is refused on the wire when a refusal carries answers, one field is answered twice, or an ID is unsafe;
/// one that merely does not fit its form is not, since only the supervisor can tell and it has to say so.
///
/// Why: refusing the second kind here would end the viewer's attachment instead of unlocking the form with a reason.
#[test]
fn a_malformed_response_is_refused() {
    let respond = |action, content| DirectAgentInput::RespondQuestion {
        request_id: "q1".into(),
        submission_id: "s1".into(),
        action,
        content,
    };
    let decodes = |input: &DirectAgentInput| {
        DirectAgentInput::decode(&serde_json::to_vec(input).unwrap()).is_ok()
    };
    let answer = |field: &str| QuestionAnswer {
        field: field.into(),
        value: text("x"),
    };
    for action in [QuestionAction::Decline, QuestionAction::Cancel] {
        assert!(decodes(&respond(action, vec![])));
        assert!(!decodes(&respond(action, vec![answer("f1")])));
    }
    let submit = |content| respond(QuestionAction::Submit, content);
    assert!(decodes(&submit(vec![])));
    assert!(decodes(&submit(vec![answer("f1"), answer("f2")])));
    assert!(!decodes(&submit(vec![answer("f1"), answer("f1")])));
    assert!(!decodes(&submit(vec![answer("f\u{7}")])));
    let many = (0..=DIRECT_AGENT_MAX_QUESTION_FIELDS)
        .map(|i| answer(&format!("f{i}")))
        .collect();
    assert!(!decodes(&submit(many)));
    let chosen = |count: usize| {
        submit(vec![QuestionAnswer {
            field: "f1".into(),
            value: QuestionValue::MultiChoice {
                options: (0..count).map(|i| format!("o{i}")).collect(),
            },
        }])
    };
    assert!(decodes(&chosen(DIRECT_AGENT_MAX_QUESTION_CHOICES)));
    assert!(!decodes(&chosen(DIRECT_AGENT_MAX_QUESTION_CHOICES + 1)));
    for (request_id, submission_id) in [("", "s1"), ("q1", ""), ("q1", "s\n")] {
        assert!(!decodes(&DirectAgentInput::RespondQuestion {
            request_id: request_id.into(),
            submission_id: submission_id.into(),
            action: QuestionAction::Cancel,
            content: vec![],
        }));
    }
}

/// An encoded response may reach its bound and no further, the bound stops short of the frame ceiling, and
/// [`question_response_fits`] draws the line in the same place whatever the text escapes to.
///
/// Why: the app asks that function while the user types. One byte of disagreement would let the user write an answer
/// that costs them the attachment when they submit it (R-4DZA6).
#[test]
fn a_response_is_held_below_the_frame_ceiling() {
    const { assert!(DIRECT_AGENT_MAX_QUESTION_RESPONSE < DIRECT_AGENT_MAX_INPUT_MESSAGE) };
    let content = |value: String| {
        vec![QuestionAnswer {
            field: "f1".into(),
            value: QuestionValue::Text { text: value },
        }]
    };
    let message = |content| DirectAgentInput::RespondQuestion {
        request_id: "q1".into(),
        submission_id: "s1".into(),
        action: QuestionAction::Submit,
        content,
    };
    let free = DIRECT_AGENT_MAX_QUESTION_RESPONSE
        - message(content(String::new())).encode().unwrap().len();
    for (pad, each) in [("x", 1), ("\u{1}", 6), ("\n", 2)] {
        let full = pad.repeat(free / each) + &"x".repeat(free % each);
        let bytes = message(content(full.clone())).encode().unwrap();
        assert_eq!(bytes.len(), DIRECT_AGENT_MAX_QUESTION_RESPONSE);
        assert!(question_response_fits("q1", "s1", &content(full.clone())));
        assert!(DirectAgentInput::decode(&bytes).is_ok());

        let over = content(full + "x");
        assert!(!question_response_fits("q1", "s1", &over));
        let bytes = serde_json::to_vec(&message(over.clone())).unwrap();
        assert!(matches!(
            message(over).encode(),
            Err(DirectAgentError::TooLarge { .. })
        ));
        assert!(matches!(
            DirectAgentInput::decode(&bytes),
            Err(DirectAgentError::TooLarge { .. })
        ));
    }
}

/// A resolved question whose recorded value is of the wrong type, or names an option its field lacks, is refused; one
/// that merely misses a constraint is not.
///
/// Why: history is drawn by looking each value up in the field beside it. Constraints are judged when the answer is
/// submitted, and a later build that reads one differently must still be able to show what was sent.
#[test]
fn a_resolved_question_is_self_consistent() {
    let resolved = |content: &[QuestionAnswer]| {
        DirectAgentOutput::QuestionResolved {
            request_id: "q1".into(),
            message: "?".into(),
            outcome: answered(&question(), content),
            tool_call: None,
            resolved_at_ms: None,
        }
        .encode()
        .is_ok()
    };
    let one = |field: &str, value| {
        vec![QuestionAnswer {
            field: field.into(),
            value,
        }]
    };
    let chosen = |option: &str| QuestionValue::Choice {
        option: option.into(),
    };
    assert!(resolved(&answers()));
    assert!(resolved(&one("f5", QuestionValue::Integer { value: -1 })));
    assert!(!resolved(&one("f5", text("5"))));
    assert!(resolved(&one("f1", chosen("o1"))));
    assert!(!resolved(&one("f1", chosen("o3"))));
    assert!(!resolved(&one(
        "f2",
        QuestionValue::MultiChoice {
            options: vec!["o1".into(), "o1".into()]
        }
    )));
}

// ---- Whether an answer meets the form --------------------------------------------------------------------------------------

/// Each kind of field accepts what satisfies its constraints, both ends of a range included, and names the constraint
/// a wrong answer breaks.
///
/// Why: this is the only judge of an answer. The app shows its verdict beside the field and the supervisor refuses on
/// it, so an error here either blocks a good answer or sends the agent one it did not ask for.
#[test]
fn a_field_judges_its_answer() {
    use QuestionProblem::*;
    let limited = |min_length, max_length| {
        let mut field = text_field("f", false);
        field.kind = QuestionFieldKind::Text {
            min_length,
            max_length,
            format: None,
            default: None,
        };
        field
    };
    let chosen = |options: &[&str]| QuestionValue::MultiChoice {
        options: options.iter().map(|&option| option.into()).collect(),
    };
    let integer = |value| QuestionValue::Integer { value };
    let decimal = |text| QuestionValue::Number {
        value: number(text),
    };
    let cases: Vec<(
        QuestionField,
        Option<QuestionValue>,
        Result<(), QuestionProblem>,
    )> = vec![
        // Only a skipped required field is missing: an empty text and `false` are answers.
        (text_field("f", true), None, Err(Missing)),
        (text_field("f", false), None, Ok(())),
        (text_field("f", true), Some(text("")), Ok(())),
        (
            field("f4"),
            Some(QuestionValue::Boolean { value: false }),
            Ok(()),
        ),
        // Lengths count characters: "é" is two bytes, and the family emoji is five scalar values.
        (limited(Some(2), Some(3)), Some(text("é")), Err(TooShort(2))),
        (limited(Some(2), Some(3)), Some(text("éé")), Ok(())),
        (limited(Some(2), Some(3)), Some(text("ééé")), Ok(())),
        (
            limited(Some(2), Some(3)),
            Some(text("éééé")),
            Err(TooLong(3)),
        ),
        (limited(None, Some(5)), Some(text("👨‍👩‍👧")), Ok(())),
        (limited(None, Some(4)), Some(text("👨‍👩‍👧")), Err(TooLong(4))),
        (field("f5"), Some(integer(0)), Ok(())),
        (field("f5"), Some(integer(1_000)), Ok(())),
        (field("f5"), Some(integer(-1)), Err(TooLow(0.into()))),
        (
            field("f5"),
            Some(integer(1_001)),
            Err(TooHigh(1_000.into())),
        ),
        (field("f6"), Some(decimal("0.5")), Ok(())),
        (field("f6"), Some(decimal("10.0")), Ok(())),
        (
            field("f6"),
            Some(decimal("0.49")),
            Err(TooLow(number("0.5"))),
        ),
        (field("f6"), Some(decimal("10.01")), Err(TooHigh(10.into()))),
        (field("f2"), Some(chosen(&[])), Err(TooFewChoices(1))),
        (field("f2"), Some(chosen(&["o2"])), Ok(())),
        (field("f2"), Some(chosen(&["o2", "o1"])), Ok(())),
        // A type or an option the field does not have.
        (field("f2"), Some(chosen(&["o9"])), Err(Mismatch)),
        (field("f2"), Some(chosen(&["o1", "o1"])), Err(Mismatch)),
        (field("f5"), Some(decimal("1.0")), Err(Mismatch)),
        (field("f1"), Some(text("CSV")), Err(Mismatch)),
        (field("f1"), Some(chosen(&["o1"])), Err(Mismatch)),
    ];
    for (field, value, verdict) in cases {
        assert_eq!(field.check(value.as_ref()), verdict, "{field:?} {value:?}");
    }
    let mut capped = field("f2");
    let QuestionFieldKind::MultiChoice { max_items, .. } = &mut capped.kind else {
        unreachable!()
    };
    *max_items = Some(1);
    assert_eq!(
        capped.check(Some(&chosen(&["o1", "o2"]))),
        Err(TooManyChoices(1))
    );
}

/// A submission is refused when it holds nothing, answers a field the form does not have or one field twice, or leaves
/// out a required one; otherwise the first field with a problem is named by its place.
///
/// Why: an empty submission would tell the agent the user agreed to nothing in particular, and an answer the form does
/// not know has to stop the whole submission rather than be dropped from it.
#[test]
fn a_submission_is_judged_as_a_whole() {
    let request = question();
    assert_eq!(request.check_answers(&answers()), Ok(()));
    assert_eq!(
        request.check_answers(&[]),
        Err(QuestionContentProblem::Empty)
    );
    let mut stranger = answers();
    stranger[0].field = "f9".into();
    assert_eq!(
        request.check_answers(&stranger),
        Err(QuestionContentProblem::Mismatch)
    );
    let mut twice = answers();
    twice.push(twice[1].clone());
    assert_eq!(
        request.check_answers(&twice),
        Err(QuestionContentProblem::Mismatch)
    );
    assert_eq!(
        request.check_answers(&answers()[1..]),
        Err(QuestionContentProblem::Field {
            index: 0,
            problem: QuestionProblem::Missing,
        })
    );
    // Two problems: the earlier field's is reported, whatever order the answers came in.
    let mut wrong = answers();
    wrong[4].value = QuestionValue::Integer { value: -1 };
    wrong[2].value = text("");
    wrong.reverse();
    let problem = request.check_answers(&wrong).unwrap_err();
    assert_eq!(
        problem,
        QuestionContentProblem::Field {
            index: 2,
            problem: QuestionProblem::TooShort(1),
        }
    );
    assert_eq!(
        problem.to_string(),
        "Question 3: Enter at least 1 character"
    );
}

/// Numbers are ordered by their exact values across every way JSON can carry one.
///
/// Why: above 2^53 neighboring integers share a double. Comparing doubles would call 9007199254740993 equal to a
/// maximum of 9007199254740992 and let it through.
#[test]
fn numbers_compare_exactly() {
    // Ascending; entries in one inner list are equal.
    let order = [
        vec!["-1e300"],
        vec!["-9223372036854775809"],
        vec!["-9223372036854775808"],
        vec!["-1.5"],
        vec!["-1", "-1.0"],
        vec!["-0.5"],
        vec!["0", "0.0", "-0.0"],
        vec!["0.5"],
        vec!["1", "1.0", "1e0"],
        vec!["9007199254740992", "9007199254740992.0"],
        vec!["9007199254740993"],
        vec!["18446744073709551614"],
        vec!["18446744073709551615"],
        vec!["18446744073709551616"],
        vec!["1e300"],
    ];
    for (i, lower) in order.iter().enumerate() {
        for (j, higher) in order.iter().enumerate() {
            for (a, b) in lower
                .iter()
                .flat_map(|a| higher.iter().map(move |b| (*a, *b)))
            {
                // -9223372036854775809 has no exact JSON number here: it is read as the double of its neighbor.
                if a == "-9223372036854775809" || b == "-9223372036854775809" {
                    continue;
                }
                assert_eq!(
                    compare_numbers(&number(a), &number(b)),
                    i.cmp(&j),
                    "{a} against {b}"
                );
            }
        }
    }
}

/// Each text format accepts its standard's ordinary notation and refuses near misses.
///
/// Why: the parsers are written here by hand. A check too strict stops the user from answering at all, and one too
/// loose sends the agent a value it asked not to get.
#[test]
fn text_formats_accept_their_notation() {
    use QuestionTextFormat::*;
    let cases: [(QuestionTextFormat, &[&str], &[&str]); 4] = [
        (
            Date,
            &["2026-12-23", "2024-02-29", "2000-02-29", "0001-01-01"],
            &[
                "",
                "2026-2-3",
                "2026-02-29",
                "1900-02-29",
                "2026-13-01",
                "2026-00-10",
                "2026-04-31",
                "2026-01-00",
                "26-01-01",
                "+026-01-01",
                "2026-01-01 ",
                "2026-01-01-01",
                "２026-01-01",
            ],
        ),
        (
            DateTime,
            &[
                "2026-06-15T09:30:00Z",
                "2026-06-15t09:30:00.123456z",
                "2026-06-15T09:30:00+05:30",
                "2026-06-15T09:30:00-00:00",
                "2016-12-31T23:59:60Z",
                "2016-12-31T15:59:60-08:00",
                "2017-01-01T05:29:60+05:30",
            ],
            &[
                "2026-06-15",
                "2026-06-15 09:30:00Z",
                "2026-06-15T09:30:00",
                "2026-06-15T09:30Z",
                "2026-06-15T24:00:00Z",
                "2026-06-15T09:60:00Z",
                "2026-06-15T09:30:61Z",
                "2026-06-15T09:30:60Z",
                "2026-06-15T09:30:00.Z",
                "2026-06-15T09:30:00+0530",
                "2026-06-15T09:30:00+24:00",
                "2026-02-30T09:30:00Z",
                "2026-06-15T-9:30:00Z",
            ],
        ),
        (
            Email,
            &[
                "ada@example.com",
                "a.b+tag@sub.example.co",
                "o'brien@localhost",
            ],
            &[
                "",
                "ada",
                "@example.com",
                "ada@",
                "ada@@example.com",
                ".ada@example.com",
                "a..b@example.com",
                "ada @example.com",
                "ada@exa mple.com",
                "ada@-example.com",
                "ada@example..com",
                "ada@example.com\n",
            ],
        ),
        (
            Uri,
            &[
                "https://example.com/a?b=c#d",
                "mailto:ada@example.com",
                "urn:isbn:0451450523",
                "file:///tmp/a%20b",
                "http://[2001:db8::1]:80/",
            ],
            &[
                "",
                "example.com",
                "//example.com",
                "://example.com",
                "1http://example.com",
                "https://example.com/a b",
                "https://example.com/%2",
                "https://example.com/%zz",
                "https://example.com/é",
                "https://example.com/#a#b",
                "https://example.com/<a>",
            ],
        ),
    ];
    for (format, good, bad) in cases {
        for text in good {
            assert_eq!(format.check(text), Ok(()), "{format:?} {text:?}");
        }
        for text in bad {
            assert!(format.check(text).is_err(), "{format:?} {text:?}");
        }
    }
}
