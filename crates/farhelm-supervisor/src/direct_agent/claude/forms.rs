//! Claude keys answers by question text. The viewer uses only local
//! handles, so check that the mapping back to Claude is unambiguous.

use super::super::{acp::names_a_credential, json::Json};
use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, QuestionField, QuestionFieldKind, QuestionOption,
    QuestionRequest, question_bytes,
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
        if item.as_object()?.len() != 4
            || item["multiSelect"] != false
            || !(2..=4).contains(&choices.len())
            || credential_prompt(question)
            || credential_prompt(header)
            || fields
                .iter()
                .any(|f| f.description.as_deref().map(str::trim) == Some(question.trim()))
        {
            return None;
        }
        let mut options: Vec<QuestionOption> = Vec::new();
        for (j, choice) in choices.iter().enumerate() {
            let label = text(&choice["label"])?;
            if choice.as_object()?.len() != 2
                || options.iter().any(|o| o.label.trim() == label.trim())
            {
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
            kind: QuestionFieldKind::Choice {
                options,
                other: true,
                default: None,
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
    (question_bytes(&form) <= DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES).then_some(form)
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
