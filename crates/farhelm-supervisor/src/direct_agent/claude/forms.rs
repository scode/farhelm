//! Claude keys answers by question text. The viewer uses only local
//! handles, so check that the mapping back to Claude is unambiguous.

use super::super::{acp::names_a_credential, json::Json};
use farhelm_proto::direct_agent::{
    AnsweredField, DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, QuestionAnswer, QuestionField,
    QuestionFieldKind, QuestionOption, QuestionOutcome, QuestionRequest, QuestionValue,
    question_bytes,
};
use serde_json::Value;
use std::collections::BTreeMap;

/// Build the whole form or none. A prefilled answer or an unfamiliar
/// option (including a preview we can't show) mustn't disappear on
/// the way to the user. Only the adapter retains the original input.
/// The caller must first establish a root call to the built-in tool.
pub(super) fn question(input: &BTreeMap<String, Json>, id: &str) -> Option<QuestionRequest> {
    let Json::List(questions) = input.get("questions")? else {
        return None;
    };
    if input.len() != 1 || !(1..=4).contains(&questions.len()) {
        return None;
    }
    let mut fields: Vec<QuestionField> = Vec::new();
    for (i, item) in questions.iter().enumerate() {
        let item = Value::from(item.clone());
        let question = text(&item["question"])?;
        let header = text(&item["header"])?;
        let choices = item["options"].as_array()?;
        let multiple = item["multiSelect"].as_bool()?;
        if item.as_object()?.len() != 4
            || !(2..=4).contains(&choices.len())
            || credential_prompt(question)
            || credential_prompt(header)
        {
            return None;
        }
        let mut options: Vec<QuestionOption> = Vec::new();
        for (j, choice) in choices.iter().enumerate() {
            let label = text(&choice["label"])?;
            if choice.as_object()?.len() != 2 {
                return None;
            }
            options.push(QuestionOption {
                id: format!("option-{j}"),
                label: label.into(),
                description: Some(text(&choice["description"])?.into()),
            });
        }
        fields.push(QuestionField {
            id: format!("field-{i}"),
            // The title labels a step. Its description holds the
            // full question, which is also the SDK's answer key.
            title: header.into(),
            description: Some(question.into()),
            required: true,
            kind: if multiple {
                QuestionFieldKind::MultiChoice {
                    options,
                    min_items: Some(1),
                    max_items: None,
                    default: None,
                }
            } else {
                QuestionFieldKind::Choice {
                    options,
                    other: true,
                    default: None,
                }
            },
        });
    }
    let form = QuestionRequest {
        request_id: id.into(),
        blocking: true,
        // This built-in collects answers. Connector consent and tool
        // approvals can't come through this path.
        consequential: false,
        submit_only: true,
        message: "Claude is asking for input.".into(),
        title: None,
        description: None,
        fields,
        tool_call: None,
        requested_at_ms: None,
    };
    (question_bytes(&form) <= DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES && supported(&form))
        .then_some(form)
}

/// Claude takes one string per question. "A, B" can be one option
/// or two. Check all fifteen possible nonempty subsets at most so
/// labels containing commas still work when the answer is unambiguous.
fn distinct_answers(options: &[QuestionOption]) -> bool {
    let mut seen = std::collections::HashSet::new();
    (1..1usize << options.len()).all(|mask| {
        let answer = options
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, o)| o.label.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        seen.insert(answer.trim().to_owned())
    })
}

/// Check the shape needed to map an answer back to Claude. Adoption
/// must keep working if a later build rewords the message or changes
/// which questions it considers likely to ask for credentials.
pub(super) fn supported(form: &QuestionRequest) -> bool {
    let mut keys = std::collections::HashSet::new();
    form.blocking
        && form.submit_only
        && !form.consequential
        && form.title.is_none()
        && form.description.is_none()
        && (1..=4).contains(&form.fields.len())
        && form.fields.iter().enumerate().all(|(i, field)| {
            let Some(key) = &field.description else {
                return false;
            };
            let options = match &field.kind {
                QuestionFieldKind::Choice {
                    options,
                    other: true,
                    default: None,
                } => options,
                QuestionFieldKind::MultiChoice {
                    options,
                    min_items: Some(1),
                    max_items: None,
                    default: None,
                } if (2..=4).contains(&options.len()) && distinct_answers(options) => options,
                _ => return false,
            };
            let mut labels = std::collections::HashSet::new();
            field.required
                && field.id == format!("field-{i}")
                && !key.trim().is_empty()
                && keys.insert(key.trim())
                && (2..=4).contains(&options.len())
                && options.iter().enumerate().all(|(j, o)| {
                    o.id == format!("option-{j}")
                        && labels.insert(o.label.trim())
                        && o.description.as_ref().is_some_and(|s| !s.trim().is_empty())
                })
        })
}

/// Translate answers to a form built by `question`. Claude needs exact
/// strings. The transcript needs the same answers in display order,
/// including whether the user chose a label or typed it themselves.
pub(super) fn answer(
    form: &QuestionRequest,
    content: &[QuestionAnswer],
) -> Result<(BTreeMap<String, String>, QuestionOutcome), String> {
    const INVALID: &str = "This answer does not match the question.";
    form.check_answers(content)
        .map_err(|problem| problem.to_string())?;
    let mut answers = BTreeMap::new();
    let mut fields = Vec::new();
    for field in &form.fields {
        let key = field.description.as_ref().ok_or(INVALID)?;
        let value = &content
            .iter()
            .find(|a| a.field == field.id)
            .ok_or(INVALID)?
            .value;
        let text = match (&field.kind, value) {
            (QuestionFieldKind::Choice { options, .. }, QuestionValue::Choice { option }) => {
                options
                    .iter()
                    .find(|o| o.id == *option)
                    .ok_or(INVALID)?
                    .label
                    .clone()
            }
            (QuestionFieldKind::Choice { other: true, .. }, QuestionValue::Text { text }) => {
                text.clone()
            }
            // Selection order can change as the user toggles boxes.
            // Use the same order as the ambiguity check on admission.
            (
                QuestionFieldKind::MultiChoice { options, .. },
                QuestionValue::MultiChoice { options: chosen },
            ) => options
                .iter()
                .filter(|o| chosen.contains(&o.id))
                .map(|o| o.label.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            _ => return Err(INVALID.into()),
        };
        if answers.insert(key.clone(), text).is_some() {
            return Err(INVALID.into());
        }
        fields.push(AnsweredField {
            field: field.clone(),
            value: Some(value.clone()),
        });
    }
    Ok((
        answers,
        QuestionOutcome::Answered {
            title: form.title.clone(),
            description: form.description.clone(),
            fields,
        },
    ))
}

/// The form leaves the pending list on submission. We can still
/// check the map's shape and the combined bound on question text,
/// labels and typed answers. Only the live submission can check an
/// option against the exact list that the viewer saw.
pub(super) fn saved_answers(value: &Value) -> Option<BTreeMap<String, String>> {
    use farhelm_proto::direct_agent::{
        DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, DIRECT_AGENT_MAX_QUESTION_RESPONSE,
    };
    let map = value.as_object()?;
    if !(1..=4).contains(&map.len())
        || serde_json::to_vec(value).ok()?.len()
            > DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES + DIRECT_AGENT_MAX_QUESTION_RESPONSE
    {
        return None;
    }
    let mut keys = std::collections::HashSet::new();
    let mut answers = BTreeMap::new();
    for (question, answer) in map {
        let answer = text(answer)?;
        if question.trim().is_empty() || !keys.insert(question.trim()) {
            return None;
        }
        answers.insert(question.clone(), answer.to_owned());
    }
    Some(answers)
}

/// Catch bare labels like "Password?" and "API key?" without
/// reclassifying "Rotate the API key?" as a request for the key.
fn credential_prompt(value: &str) -> bool {
    let name = value.trim_end().trim_end_matches('?');
    let mut words = name.split_whitespace();
    let bare = match (words.next(), words.next(), words.next()) {
        (Some(_), None, None) => true,
        (Some(_), Some(noun), None) => noun.eq_ignore_ascii_case("key"),
        _ => false,
    };
    names_a_credential(value) || (bare && names_a_credential(name))
}

/// Use trimming only to reject empty values. Whitespace is part of
/// the key Claude expects and of the label the user chose.
fn text(value: &Value) -> Option<&str> {
    value.as_str().filter(|s| !s.trim().is_empty())
}
