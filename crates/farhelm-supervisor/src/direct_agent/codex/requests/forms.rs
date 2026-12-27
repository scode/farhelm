//! Codex asks for one answer per question, even when it offers a custom
//! answer alongside listed choices. The strings in the answer are the
//! listed labels or the user's text. No answer ever contains both.

use super::{Wait, valid_id};
use crate::direct_agent::acp::names_a_credential;
use farhelm_proto::direct_agent::{
    AnsweredField, DIRECT_AGENT_MAX_QUESTION_CHOICES, DIRECT_AGENT_MAX_QUESTION_FIELDS,
    DirectAgentOutput as Output, QuestionAnswer, QuestionField, QuestionFieldKind, QuestionOption,
    QuestionOutcome, QuestionRequest, QuestionValue,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Preserve Codex's IDs and option labels across adoption. Nothing
/// pending here came from a historical assistant message.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Form {
    pub(super) blocking: bool,
    questions: Vec<Question>,
}

/// Unknown fields can change what the choices mean. Reject the form
/// whole rather than silently stripping one on the way to the viewer.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Question {
    id: String,
    header: String,
    question: String,
    // Codex defaults both omitted flags to false. Explicit null or
    // malformed flags still invalidate the entire request.
    #[serde(default)]
    is_other: bool,
    #[serde(default)]
    is_secret: bool,
    options: Option<Vec<Choice>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Choice {
    label: String,
    description: String,
}

impl Form {
    /// No timeout ever acts for the viewer. Codex's deprecated timer
    /// carries no evidence of whether a question actually blocks.
    pub(super) fn read(p: &Value) -> Option<Self> {
        let questions = p["questions"].as_array()?;
        if p.as_object()?.keys().any(|k| {
            !matches!(
                k.as_str(),
                "threadId" | "turnId" | "itemId" | "questions" | "isBlocking" | "autoResolutionMs"
            )
        }) || questions.len() > DIRECT_AGENT_MAX_QUESTION_FIELDS
            || questions.iter().any(|q| match q.get("options") {
                Some(Value::Array(options)) => options.len() > DIRECT_AGENT_MAX_QUESTION_CHOICES,
                // Serde also accepts positional arrays for structs. Only
                // a question object may omit its list of options.
                None | Some(Value::Null) => !q.is_object(),
                _ => true,
            })
        {
            return None;
        }
        Some(Self {
            blocking: p["isBlocking"].as_bool()?,
            questions: serde_json::from_value(p["questions"].clone()).ok()?,
        })
    }

    /// The method doesn't distinguish a connector's consent prompt from
    /// an ordinary question. Require explicit review for every form and
    /// keep all the descriptions, including those on unselected options.
    pub(super) fn request(&self, wait: &Wait) -> Option<QuestionRequest> {
        if self.questions.is_empty() || self.questions.len() > DIRECT_AGENT_MAX_QUESTION_FIELDS {
            return None;
        }
        let mut fields = vec![];
        for (i, q) in self.questions.iter().enumerate() {
            if !valid_id(&q.id)
                || self.questions[..i].iter().any(|other| other.id == q.id)
                || q.is_secret
                || q.question.trim().is_empty()
                || q.header.trim().is_empty()
                || [&q.id, &q.header, &q.question]
                    .iter()
                    .any(|s| names_a_credential(s))
            {
                return None;
            }
            let kind = if let Some(choices) = &q.options {
                if choices.is_empty() || choices.len() > DIRECT_AGENT_MAX_QUESTION_CHOICES {
                    return None;
                }
                let mut options = vec![];
                for (j, choice) in choices.iter().enumerate() {
                    let label = choice.label.trim();
                    if label.is_empty()
                        || choice.description.trim().is_empty()
                        || choices[..j].iter().any(|c| c.label.trim() == label)
                    {
                        return None;
                    }
                    options.push(QuestionOption {
                        id: format!("option-{j}"),
                        label: choice.label.clone(),
                        description: Some(choice.description.clone()),
                    });
                }
                QuestionFieldKind::Choice {
                    options,
                    default: None,
                    other: q.is_other,
                }
            } else {
                QuestionFieldKind::Text {
                    min_length: Some(1),
                    max_length: None,
                    format: None,
                    default: None,
                }
            };
            fields.push(QuestionField {
                id: format!("field-{i}"),
                title: q.header.clone(),
                description: Some(q.question.clone()),
                required: true,
                kind,
            });
        }
        Some(QuestionRequest {
            request_id: wait.handle.clone(),
            message:
                "Codex is asking for input. Your answer may grant access to a connected service."
                    .into(),
            title: None,
            description: None,
            fields,
            tool_call: None,
            requested_at_ms: wait.observed,
            blocking: self.blocking,
            submit_only: true,
            consequential: true,
        })
    }

    /// Recheck the answer against the same form the viewer got. Order
    /// comes from the question, never from the viewer's answer vector.
    pub(super) fn answer(
        &self,
        wait: &Wait,
        content: &[QuestionAnswer],
        time: Option<u64>,
    ) -> Result<(Value, Output), String> {
        const INVALID: &str = "This answer does not match the question.";
        let request = self.request(wait).ok_or(INVALID)?;
        request
            .check_answers(content)
            .map_err(|problem| problem.to_string())?;
        let mut answers = json!({});
        let mut fields = vec![];
        for (q, field) in self.questions.iter().zip(request.fields) {
            let value = &content
                .iter()
                .find(|a| a.field == field.id)
                .ok_or(INVALID)?
                .value;
            let answer = match (&field.kind, value) {
                (QuestionFieldKind::Choice { options, .. }, QuestionValue::Choice { option }) => {
                    &options
                        .iter()
                        .find(|o| o.id == *option)
                        .ok_or(INVALID)?
                        .label
                }
                (
                    QuestionFieldKind::Text { .. } | QuestionFieldKind::Choice { other: true, .. },
                    QuestionValue::Text { text },
                ) => text,
                _ => return Err(INVALID.into()),
            };
            answers[&q.id] = json!({"answers":[answer]});
            fields.push(AnsweredField {
                field,
                value: Some(value.clone()),
            });
        }
        let outcome = QuestionOutcome::Answered {
            title: request.title,
            description: request.description,
            fields,
        };
        let event = Output::QuestionResolved {
            request_id: request.request_id,
            message: request.message,
            outcome,
            tool_call: None,
            resolved_at_ms: time,
        };
        Ok((json!({"answers":answers}), event))
    }
}
