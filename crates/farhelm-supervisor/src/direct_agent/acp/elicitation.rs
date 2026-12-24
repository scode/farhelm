//! ACP form elicitation: the agent's `elicitation/create` requests that wait
//! for the user, as the driver keeps and checkpoints them.
//!
//! A waiting form holds two views of one request. The stream's view is what
//! a viewer draws ([`QuestionWait::request`]): texts, constraints and the
//! handles minted here. The agent's view is what an answer has to be written
//! in: its JSON-RPC ID, its property names and its option values, exactly as
//! it sent them. A viewer is sent only the first (R-5B6V2), so it can answer
//! a form but never address the agent directly. A property or value without
//! a title of its own is shown by its name, which is then only a label.
//!
//! The kept shape is the driver's own, not the stream's: it is part of
//! checkpoint format 8 and frozen with it (R-AE47K), while the stream's types
//! follow the protocol version (R-FTVTY).

use std::collections::HashSet;

use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, DIRECT_AGENT_MAX_PENDING_QUESTIONS, DirectAgentOutput,
    QuestionField, QuestionFieldKind, QuestionOption, QuestionRequest, QuestionTextFormat,
    question_bytes,
};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

use super::fits_rpc_id;

/// The most forms waiting at once. The limit is the stream's, since every
/// snapshot lists the waiting forms.
pub(crate) const MAX_PENDING_QUESTIONS: usize = DIRECT_AGENT_MAX_PENDING_QUESTIONS;

/// The most bytes the waiting forms take together as the checkpoint encodes
/// them, beside the stream's own bound on what a viewer sees of them. The
/// difference is the agent's property names and option values as an answer
/// repeats them to the agent, so this is also what keeps an answer within
/// [`super::STEP_OWN_MESSAGE_BYTES`].
const MAX_QUESTION_STATE_BYTES: usize = 2 * DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES;

// ---- The kept form ---------------------------------------------------------

/// A form waiting for the user, with what is needed to answer the agent's
/// own request. Fixed when the request arrives: an answer is judged against
/// exactly what a viewer was shown under this request's ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct QuestionWait {
    /// The agent's JSON-RPC ID, a number or a string, echoed in the answer
    /// in the type it came in.
    pub(super) rpc_id: Value,
    /// The stream's ID for it ([`mint_question_id`]).
    pub(super) request_id: String,
    /// The turn it was asked in. A form lives no longer than its turn, and
    /// a conversation switch is refused while a turn is open, so this also
    /// ties it to its conversation.
    pub(super) turn: u64,
    /// The stream's ID of the tool call it was matched to, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) tool_call: Option<String>,
    pub(super) message: String,
    /// The schema's own title and description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) description: Option<String>,
    /// In the order the agent's schema listed them.
    pub(super) fields: Vec<WaitField>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) requested_at_ms: Option<u64>,
}

/// One property of the agent's schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WaitField {
    /// The stream's handle.
    pub(super) id: String,
    /// The property's name, which the answer's `content` repeats.
    pub(super) key: String,
    /// What a viewer calls it: the property's title, or its name.
    pub(super) title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) description: Option<String>,
    pub(super) required: bool,
    pub(super) kind: WaitFieldKind,
}

/// What a property accepts, with its constraints and default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum WaitFieldKind {
    Text {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_length: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_length: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        format: Option<WaitTextFormat>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<String>,
    },
    Boolean {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<bool>,
    },
    Integer {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        minimum: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        maximum: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<i64>,
    },
    Number {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        minimum: Option<Number>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        maximum: Option<Number>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<Number>,
    },
    /// A string property with listed values.
    Choice {
        options: Vec<WaitChoice>,
        /// The default option's handle.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<String>,
    },
    /// An array property with listed item values.
    MultiChoice {
        options: Vec<WaitChoice>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_items: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_items: Option<u64>,
        /// The default options' handles.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<Vec<String>>,
    },
}

/// One listed value of a choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WaitChoice {
    /// The stream's handle.
    pub(super) id: String,
    /// The exact string the agent is sent for it.
    pub(super) value: String,
    pub(super) label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) description: Option<String>,
}

/// JSON Schema's name for each supported string format, under the driver's
/// own frozen spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum WaitTextFormat {
    Date,
    DateTime,
    Email,
    Uri,
}

/// The stream ID of the `number`th form a run tagged `run_tag` shows: `q`,
/// the tag in 16 hex digits, `-` and the number. Like a tool call's
/// (`mint_call_id`), it does not repeat within a session, except as R-5B6V2
/// accepts after lost output, so a late answer does not reach a form other
/// than the one it was written for.
pub(super) fn mint_question_id(run_tag: u64, number: u64) -> String {
    format!("q{run_tag:016x}-{number}")
}

// ---- What a viewer sees ----------------------------------------------------

impl QuestionWait {
    /// The form as the stream carries it: everything but the names and
    /// values only the agent needs. One that doubles as a title or label is
    /// in it as that.
    pub(super) fn request(&self) -> QuestionRequest {
        QuestionRequest {
            request_id: self.request_id.clone(),
            message: self.message.clone(),
            title: self.title.clone(),
            description: self.description.clone(),
            fields: self.fields.iter().map(WaitField::field).collect(),
            tool_call: self.tool_call.clone(),
            requested_at_ms: self.requested_at_ms,
        }
    }
}

impl WaitField {
    fn field(&self) -> QuestionField {
        let kind = match self.kind.clone() {
            WaitFieldKind::Text {
                min_length,
                max_length,
                format,
                default,
            } => QuestionFieldKind::Text {
                min_length,
                max_length,
                format: format.map(|format| match format {
                    WaitTextFormat::Date => QuestionTextFormat::Date,
                    WaitTextFormat::DateTime => QuestionTextFormat::DateTime,
                    WaitTextFormat::Email => QuestionTextFormat::Email,
                    WaitTextFormat::Uri => QuestionTextFormat::Uri,
                }),
                default,
            },
            WaitFieldKind::Boolean { default } => QuestionFieldKind::Boolean { default },
            WaitFieldKind::Integer {
                minimum,
                maximum,
                default,
            } => QuestionFieldKind::Integer {
                minimum,
                maximum,
                default,
            },
            WaitFieldKind::Number {
                minimum,
                maximum,
                default,
            } => QuestionFieldKind::Number {
                minimum,
                maximum,
                default,
            },
            WaitFieldKind::Choice { options, default } => QuestionFieldKind::Choice {
                options: stream_options(options),
                default,
            },
            WaitFieldKind::MultiChoice {
                options,
                min_items,
                max_items,
                default,
            } => QuestionFieldKind::MultiChoice {
                options: stream_options(options),
                min_items,
                max_items,
                default,
            },
        };
        QuestionField {
            id: self.id.clone(),
            title: self.title.clone(),
            description: self.description.clone(),
            required: self.required,
            kind,
        }
    }

    /// The values this property lists, when it is a choice.
    fn choices(&self) -> &[WaitChoice] {
        match &self.kind {
            WaitFieldKind::Choice { options, .. } | WaitFieldKind::MultiChoice { options, .. } => {
                options
            }
            WaitFieldKind::Text { .. }
            | WaitFieldKind::Boolean { .. }
            | WaitFieldKind::Integer { .. }
            | WaitFieldKind::Number { .. } => &[],
        }
    }
}

fn stream_options(options: Vec<WaitChoice>) -> Vec<QuestionOption> {
    options
        .into_iter()
        .map(|option| QuestionOption {
            id: option.id,
            label: option.label,
            description: option.description,
        })
        .collect()
}

// ---- Bounds ----------------------------------------------------------------

/// Whether the driver may hold `waits`, all of them together: the stream can
/// carry each and the whole list, every identifier an answer echoes is
/// bounded, no two fields or values of one form are the same to the agent,
/// and both encodings stay within their budgets. The error says which part
/// failed, never what the form holds.
///
/// A restore holds the list to this because a checkpoint is untrusted input
/// (R-HADPJ), and every form in it is listed whole in each snapshot.
pub(super) fn questions_fit(waits: &[QuestionWait]) -> Result<(), String> {
    if waits.len() > MAX_PENDING_QUESTIONS {
        return Err(format!(
            "{} pending questions, over {MAX_PENDING_QUESTIONS}",
            waits.len()
        ));
    }
    let mut stream_bytes = 0usize;
    for wait in waits {
        let request = wait.request();
        stream_bytes = stream_bytes.saturating_add(question_bytes(&request));
        DirectAgentOutput::QuestionRequested(request)
            .validate()
            .map_err(|error| format!("a pending question: {error}"))?;
        if !fits_rpc_id(&wait.rpc_id) {
            return Err("a pending question with an unbounded id".to_string());
        }
        let mut keys = HashSet::new();
        for field in &wait.fields {
            let mut values = HashSet::new();
            if !keys.insert(&field.key)
                || !field
                    .choices()
                    .iter()
                    .all(|choice| values.insert(&choice.value))
            {
                return Err("a pending question that names one answer twice".to_string());
            }
        }
    }
    if stream_bytes > DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES {
        return Err(format!(
            "{stream_bytes} bytes of pending questions, over \
             {DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES}"
        ));
    }
    let state_bytes = serde_json::to_vec(waits).map_or(usize::MAX, |bytes| bytes.len());
    if state_bytes > MAX_QUESTION_STATE_BYTES {
        return Err(format!(
            "{state_bytes} bytes of saved questions, over {MAX_QUESTION_STATE_BYTES}"
        ));
    }
    Ok(())
}

/// Why the waiting forms contradict the rest of a saved state, if they do.
/// Each check is a property the driver keeps, so a state that breaks one was
/// never written by it:
///
/// - The agent only asks when its connection was offered forms, and a form
///   waits only in the open turn it was asked in, before that turn's cancel.
/// - Every ID was minted by this run and lies below its counter. One at or
///   above it would be given to a second form.
/// - No live JSON-RPC ID is shared, with another form or a permission
///   request: an answer could otherwise settle the wrong one.
pub(super) fn questions_inconsistent(
    waits: &[QuestionWait],
    forms_offered: bool,
    open_turn: Option<u64>,
    run_tag: u64,
    next_question: u64,
    permission_ids: impl Iterator<Item = Value>,
) -> Option<String> {
    if waits.is_empty() {
        return None;
    }
    if !forms_offered {
        return Some("a pending question on a connection that was not offered forms".into());
    }
    let mut rpc_ids: Vec<Value> = permission_ids.collect();
    let mut request_ids = HashSet::new();
    for wait in waits {
        if open_turn != Some(wait.turn) {
            return Some("a pending question outside its turn".into());
        }
        let minted = wait
            .request_id
            .rsplit_once('-')
            .and_then(|(_, number)| number.parse::<u64>().ok())
            .is_some_and(|number| {
                number < next_question && wait.request_id == mint_question_id(run_tag, number)
            });
        if !minted || !request_ids.insert(&wait.request_id) {
            return Some("a pending question whose id this run did not give it".into());
        }
        if rpc_ids.contains(&wait.rpc_id) {
            return Some("two pending requests of the agent share an id".into());
        }
        rpc_ids.push(wait.rpc_id.clone());
    }
    None
}
