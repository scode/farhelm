//! Structured questions: a form the agent asks the user to fill in and what became of it.
//!
//! The types are as protocol-neutral as the rest of the stream. A form is a message and an ordered list of fields, each
//! with a title, a kind and its constraints. The names and values of the agent's own protocol never identify anything
//! here: the supervisor mints a handle for each field and choice, so a viewer can only name what the supervisor offered
//! it. One of them can still be read, as the title or label of a field or choice the agent gave no other.
//!
//! ## One judge of an answer
//!
//! [`QuestionField::check`] and [`QuestionRequest::check_answers`] decide whether an answer meets the form. The desktop
//! app calls them while the user edits and the supervisor calls them again on what arrives, so a form the app lets the
//! user submit is not then refused for a rule the two read differently. Their errors are written for the user and hold
//! no text from the agent and no value the user typed. They can repeat a limit the form set, so they aren't for logs
//! (R-FW5K0).
//!
//! ## Sizes that have to add up
//!
//! An answered form stays in the transcript whole, questions and answers together, as one event the supervisor must be
//! able to keep (R-PS4ZX: 128 KiB). That is why the pending forms are bounded together
//! ([`DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES`], 64 KiB) and an encoded answer more tightly than other inputs
//! ([`DIRECT_AGENT_MAX_QUESTION_RESPONSE`], 60 KiB): the two sums leave 4 KiB for the envelope around them.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use serde_json::Number;

use super::{
    DIRECT_AGENT_MAX_INPUT_MESSAGE, DirectAgentError, DirectAgentInput, check_id, check_label,
};

/// The most forms one agent may have waiting for an answer.
pub const DIRECT_AGENT_MAX_PENDING_QUESTIONS: usize = 8;

/// The most fields one form asks for.
pub const DIRECT_AGENT_MAX_QUESTION_FIELDS: usize = 32;

/// The most choices one field offers.
pub const DIRECT_AGENT_MAX_QUESTION_CHOICES: usize = 64;

/// The most bytes the waiting forms take together, each measured by [`question_bytes`].
///
/// A snapshot carries every waiting form whole and never sheds one (R-6A50T), beside the pending permission requests
/// and the held prompts, so the sum of all three has to fit the half of a snapshot reserved for such state.
pub const DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES: usize = 64 * 1024;

/// The largest encoded [`DirectAgentInput::RespondQuestion`], strictly below [`DIRECT_AGENT_MAX_INPUT_MESSAGE`].
///
/// Measured on the encoded message for the reason [`super::DIRECT_AGENT_MAX_PROMPT_MESSAGE`] is: JSON escaping can
/// multiply a text's length. A viewer checks it as the user types, so an answer it accepts never meets the helm's
/// attachment-ending bound and always fits the transcript event that keeps it.
pub const DIRECT_AGENT_MAX_QUESTION_RESPONSE: usize = DIRECT_AGENT_MAX_INPUT_MESSAGE - 4 * 1024;

/// Shorthand for a [`DirectAgentError::Bound`] with a formatted message.
macro_rules! bound {
    ($($arg:tt)*) => {
        DirectAgentError::Bound(format!($($arg)*))
    };
}

// ---- The form ------------------------------------------------------------------------------------------------------

/// A pending form carries its own rules for taking input and submitting an answer.
///
/// Every text in it is the agent's, whole and as written; a viewer draws it escaped, apart from Farhelm's own controls
/// (R-TVR0D). Nothing in the form says how two fields relate, and a viewer must not guess: a field titled "Other" is a
/// field like any other.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionRequest {
    /// Supervisor-minted and not used again for another form, in this run or a later one, so an answer that arrives
    /// late meets the form it was written for or none. The one exception is the lost-output case R-5B6V2 accepts for a
    /// tool call: a viewer that keeps edits across a reconnect compares the form too before it restores them.
    pub request_id: String,
    /// Only a blocking form puts the session in Waiting and holds up prompts.
    #[serde(default = "blocking_by_default", skip_serializing_if = "is_true")]
    pub blocking: bool,
    /// The protocol has no Decline or Cancel action for this form. Minimizing it sends nothing.
    #[serde(default, skip_serializing_if = "super::is_false")]
    pub submit_only: bool,
    /// An answer may grant consent. The viewer uses this bit to apply R-YC4WY.
    #[serde(default, skip_serializing_if = "super::is_false")]
    pub consequential: bool,
    /// What the agent asks, in its own words.
    pub message: String,
    /// A heading for the form as a whole, when the agent gave one beside its message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// More about the form as a whole, when the agent gave it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What to fill in, in the agent's order. Never empty.
    pub fields: Vec<QuestionField>,
    /// The tool call that asked, by the ID the stream gives it, only when the supervisor could match it beyond doubt
    /// (R-5B6V2). It relates the form to the transcript and identifies nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call: Option<String>,
    /// Unix milliseconds when the supervisor saw the form arrive live. It never identifies the form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_at_ms: Option<u64>,
}

/// A form without an explicit blocking policy has the original semantics of an ACP form.
fn blocking_by_default() -> bool {
    true
}

/// Omit the default so an existing form at the byte limit still fits on reattachment.
fn is_true(value: &bool) -> bool {
    *value
}

/// One thing a form asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionField {
    /// Supervisor-minted, unique within its form; an answer names the field by it.
    pub id: String,
    /// What to call the field: the agent's title, or the name its protocol gives the field when it set no title. Never
    /// blank, so a viewer always has something to show.
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The form cannot be submitted without an answer here.
    pub required: bool,
    pub kind: QuestionFieldKind,
}

/// What a field accepts, with the agent's constraints and its declared default.
///
/// A default is what the viewer fills in to start with, visible and editable. It is never an answer until the user
/// submits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum QuestionFieldKind {
    Text {
        /// The fewest characters, counted as Unicode scalar values.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_length: Option<u64>,
        /// The most characters, counted the same way.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_length: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        format: Option<QuestionTextFormat>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<String>,
    },
    Boolean {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<bool>,
    },
    /// A whole number. Both bounds are inclusive.
    Integer {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        minimum: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        maximum: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<i64>,
    },
    /// Any number. Both bounds are inclusive.
    Number {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        minimum: Option<Number>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        maximum: Option<Number>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<Number>,
    },
    /// Exactly one answer, either a listed option or, where offered, the user's own text.
    Choice {
        options: Vec<QuestionOption>,
        /// Accept a nonblank `QuestionValue::Text` in place of a listed option. A separate text field stays
        /// independent even when the agent calls it "Other".
        #[serde(default, skip_serializing_if = "super::is_false")]
        other: bool,
        /// The default option's handle.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<String>,
    },
    /// Any number of the options, within the agent's limits.
    MultiChoice {
        options: Vec<QuestionOption>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_items: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_items: Option<u64>,
        /// The default options' handles. Absent means the agent declared no default, which is not the same as
        /// declaring an empty one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<Vec<String>>,
    },
}

/// One option of a choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionOption {
    /// Supervisor-minted, unique within its field. It is not the value the agent receives, which can be text the user
    /// never sees.
    pub id: String,
    /// The option as the agent words it, whole. A recommendation the agent wrote into it is part of the label; nothing
    /// else marks an option as recommended.
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// The notation a text field's answer has to be written in. An unknown one never reaches the stream: the supervisor
/// refuses a form whose constraints it cannot check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionTextFormat {
    /// `YYYY-MM-DD`, a day that exists.
    Date,
    /// RFC 3339: a date and a time of day with its offset from UTC.
    DateTime,
    Email,
    /// An absolute URI (RFC 3986).
    Uri,
}

// ---- The answer ----------------------------------------------------------------------------------------------------

/// What the user did with a form.
///
/// Where offered, declining and cancelling both leave the form without an answer. The agent hears which one it was.
/// Neither stops the turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionAction {
    /// Send the answers.
    Submit,
    /// Refuse to answer.
    Decline,
    /// Dismiss the form without a choice.
    Cancel,
}

/// The answer to one field. A field the user skipped has no answer at all, which is different from an empty text, an
/// empty selection, `false` and zero: each of those is an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionAnswer {
    /// The field's [`QuestionField::id`].
    pub field: String,
    pub value: QuestionValue,
}

/// An answer's value, in the type its field asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum QuestionValue {
    Text {
        text: String,
    },
    Boolean {
        value: bool,
    },
    Integer {
        value: i64,
    },
    Number {
        value: Number,
    },
    /// The chosen option's handle.
    Choice {
        option: String,
    },
    /// The chosen options' handles, in the order the agent is to receive them.
    MultiChoice {
        options: Vec<String>,
    },
}

/// How a form ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum QuestionOutcome {
    /// The user submitted answers and the supervisor took them. It does not claim that the agent acted on them.
    Answered {
        /// The form's own heading and explanation ([`QuestionRequest::title`], [`QuestionRequest::description`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<String>,
        /// Every field the form had, in its order, each with what was submitted for it.
        fields: Vec<AnsweredField>,
    },
    /// The user declined to answer.
    Declined,
    /// The user dismissed the form.
    Cancelled,
    /// Nobody answered: the agent took the form back, its turn ended or was stopped, or it was lost with other output.
    Withdrawn,
}

/// One field of an answered form, with everything it offered, so history needs nothing but this event to show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnsweredField {
    pub field: QuestionField,
    /// Absent for a field the user skipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<QuestionValue>,
}

// ---- Sizes ---------------------------------------------------------------------------------------------------------

/// A waiting form's size on the wire, as [`DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES`] counts it: its JSON, escapes
/// included. Separators between forms are not counted; there are at most seven.
pub fn question_bytes(request: &QuestionRequest) -> usize {
    serde_json::to_vec(request).map_or(usize::MAX, |bytes| bytes.len())
}

/// Whether a submission of `content` fits [`DIRECT_AGENT_MAX_QUESTION_RESPONSE`], measured on the message the viewer
/// would send, IDs included.
pub fn question_response_fits(
    request_id: &str,
    submission_id: &str,
    content: &[QuestionAnswer],
) -> bool {
    let message = DirectAgentInput::RespondQuestion {
        request_id: request_id.to_owned(),
        submission_id: submission_id.to_owned(),
        action: QuestionAction::Submit,
        content: content.to_vec(),
    };
    serde_json::to_vec(&message)
        .is_ok_and(|bytes| bytes.len() <= DIRECT_AGENT_MAX_QUESTION_RESPONSE)
}

// ---- Decode bounds -------------------------------------------------------------------------------------------------
//
// These hold a message to its shape: handles that are safe to echo, lists no longer than their limits, values that
// refer to something the form offered. Whether an answer meets the form's constraints is a separate question
// (below), because a wrong answer is the user's to correct while a malformed message is a broken peer.

impl QuestionRequest {
    /// Check one form, its own encoded size included: no text in it has another bound.
    pub(super) fn validate(&self) -> Result<(), DirectAgentError> {
        check_id("question request id", &self.request_id)?;
        if let Some(tool_call) = &self.tool_call {
            check_id("tool call id", tool_call)?;
        }
        if self.fields.is_empty() {
            return Err(bound!("a question asks for nothing"));
        }
        validate_fields(self.fields.iter())?;
        // A suggestion filled in by the viewer could grant consent without a choice by the user.
        if self.consequential
            && self.fields.iter().any(|field| {
                !field.required
                    || !matches!(
                        field.kind,
                        QuestionFieldKind::Text { default: None, .. }
                            | QuestionFieldKind::Choice { default: None, .. }
                    )
            })
        {
            return Err(bound!("a consequential question requires explicit answers"));
        }
        let bytes = question_bytes(self);
        if bytes > DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES {
            return Err(bound!(
                "a question of {bytes} bytes, over {DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES}"
            ));
        }
        Ok(())
    }
}

/// Check a snapshot's waiting forms: each on its own, then their number, their IDs and their size together.
pub(super) fn validate_pending(requests: &[QuestionRequest]) -> Result<(), DirectAgentError> {
    if requests.len() > DIRECT_AGENT_MAX_PENDING_QUESTIONS {
        return Err(bound!(
            "{} pending questions, over {DIRECT_AGENT_MAX_PENDING_QUESTIONS}",
            requests.len()
        ));
    }
    let mut total = 0usize;
    for (i, request) in requests.iter().enumerate() {
        request.validate()?;
        if requests[..i]
            .iter()
            .any(|earlier| earlier.request_id == request.request_id)
        {
            return Err(bound!("two pending questions share an id"));
        }
        total = total.saturating_add(question_bytes(request));
    }
    if total > DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES {
        return Err(bound!(
            "pending questions of {total} bytes, over {DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES}"
        ));
    }
    Ok(())
}

/// Check a form's fields: how many, unique handles, and each field's own shape.
fn validate_fields<'a>(
    fields: impl ExactSizeIterator<Item = &'a QuestionField>,
) -> Result<(), DirectAgentError> {
    if fields.len() > DIRECT_AGENT_MAX_QUESTION_FIELDS {
        return Err(bound!(
            "{} question fields, over {DIRECT_AGENT_MAX_QUESTION_FIELDS}",
            fields.len()
        ));
    }
    let mut seen: Vec<&str> = Vec::with_capacity(fields.len());
    for field in fields {
        field.validate()?;
        if seen.contains(&field.id.as_str()) {
            return Err(bound!("two question fields share an id"));
        }
        seen.push(&field.id);
    }
    Ok(())
}

impl QuestionField {
    fn validate(&self) -> Result<(), DirectAgentError> {
        check_id("question field id", &self.id)?;
        if self.title.trim().is_empty() {
            return Err(bound!("a question field has no title"));
        }
        match &self.kind {
            QuestionFieldKind::Text { .. }
            | QuestionFieldKind::Boolean { .. }
            | QuestionFieldKind::Integer { .. }
            | QuestionFieldKind::Number { .. } => Ok(()),
            QuestionFieldKind::Choice {
                options, default, ..
            } => {
                validate_options(options)?;
                match default {
                    Some(default) => check_offered(options, std::slice::from_ref(default)),
                    None => Ok(()),
                }
            }
            QuestionFieldKind::MultiChoice {
                options, default, ..
            } => {
                validate_options(options)?;
                match default {
                    Some(default) => check_offered(options, default),
                    None => Ok(()),
                }
            }
        }
    }

    /// Whether `value` is of this field's type and names only options the field offers. The field's constraints are
    /// [`QuestionField::check`]'s.
    fn validate_value(&self, value: &QuestionValue) -> Result<(), DirectAgentError> {
        match (&self.kind, value) {
            (QuestionFieldKind::Text { .. }, QuestionValue::Text { .. })
            | (QuestionFieldKind::Choice { other: true, .. }, QuestionValue::Text { .. })
            | (QuestionFieldKind::Boolean { .. }, QuestionValue::Boolean { .. })
            | (QuestionFieldKind::Integer { .. }, QuestionValue::Integer { .. })
            | (QuestionFieldKind::Number { .. }, QuestionValue::Number { .. }) => Ok(()),
            (QuestionFieldKind::Choice { options, .. }, QuestionValue::Choice { option }) => {
                check_offered(options, std::slice::from_ref(option))
            }
            (
                QuestionFieldKind::MultiChoice { options, .. },
                QuestionValue::MultiChoice { options: chosen },
            ) => check_offered(options, chosen),
            _ => Err(bound!("an answer's type is not its field's")),
        }
    }
}

/// Check a choice's options: at least one, no more than the limit, unique handles, and a label on each.
fn validate_options(options: &[QuestionOption]) -> Result<(), DirectAgentError> {
    if options.is_empty() || options.len() > DIRECT_AGENT_MAX_QUESTION_CHOICES {
        return Err(bound!(
            "{} question choices, outside 1 to {DIRECT_AGENT_MAX_QUESTION_CHOICES}",
            options.len()
        ));
    }
    for (i, option) in options.iter().enumerate() {
        check_id("question option id", &option.id)?;
        if option.label.trim().is_empty() {
            return Err(bound!("a question option has no label"));
        }
        if options[..i].iter().any(|earlier| earlier.id == option.id) {
            return Err(bound!("two question options share an id"));
        }
    }
    Ok(())
}

/// Check that `chosen` holds only handles among `options`, none of them twice.
fn check_offered(options: &[QuestionOption], chosen: &[String]) -> Result<(), DirectAgentError> {
    for (i, id) in chosen.iter().enumerate() {
        if !options.iter().any(|option| option.id == *id) {
            return Err(bound!("an answer names an option its field does not offer"));
        }
        if chosen[..i].contains(id) {
            return Err(bound!("an answer names an option twice"));
        }
    }
    Ok(())
}

impl QuestionOutcome {
    /// Check an answered form the way the waiting one was checked, and each value against its field. The event's size
    /// is the message's.
    pub(super) fn validate(&self) -> Result<(), DirectAgentError> {
        match self {
            QuestionOutcome::Answered { fields, .. } => {
                if fields.is_empty() {
                    return Err(bound!("an answered question has no field"));
                }
                validate_fields(fields.iter().map(|answered| &answered.field))?;
                for answered in fields {
                    if let Some(value) = &answered.value {
                        answered.field.validate_value(value)?;
                    }
                }
                Ok(())
            }
            QuestionOutcome::Declined | QuestionOutcome::Cancelled | QuestionOutcome::Withdrawn => {
                Ok(())
            }
        }
    }
}

/// Check a response's shape. Only a submission carries answers: an agent ignores content beside a refusal, so a peer
/// that sent some would have disclosed values the user chose not to send.
///
/// Whether the answers fit the form is the supervisor's to say, since only it still holds the form.
pub(super) fn validate_response(
    request_id: &str,
    submission_id: &str,
    action: QuestionAction,
    content: &[QuestionAnswer],
) -> Result<(), DirectAgentError> {
    check_id("question request id", request_id)?;
    check_id("question submission id", submission_id)?;
    match action {
        QuestionAction::Submit => {}
        QuestionAction::Decline | QuestionAction::Cancel => {
            if !content.is_empty() {
                return Err(bound!("a refused question carries answers"));
            }
        }
    }
    if content.len() > DIRECT_AGENT_MAX_QUESTION_FIELDS {
        return Err(bound!(
            "{} answers, over {DIRECT_AGENT_MAX_QUESTION_FIELDS}",
            content.len()
        ));
    }
    for (i, answer) in content.iter().enumerate() {
        check_id("question field id", &answer.field)?;
        if content[..i]
            .iter()
            .any(|earlier| earlier.field == answer.field)
        {
            return Err(bound!("two answers name one field"));
        }
        match &answer.value {
            QuestionValue::Text { .. }
            | QuestionValue::Boolean { .. }
            | QuestionValue::Integer { .. }
            | QuestionValue::Number { .. } => {}
            QuestionValue::Choice { option } => check_id("question option id", option)?,
            QuestionValue::MultiChoice { options } => {
                if options.len() > DIRECT_AGENT_MAX_QUESTION_CHOICES {
                    return Err(bound!(
                        "{} chosen options, over {DIRECT_AGENT_MAX_QUESTION_CHOICES}",
                        options.len()
                    ));
                }
                for option in options {
                    check_id("question option id", option)?;
                }
            }
        }
    }
    Ok(())
}

/// Check a refusal's IDs and its reason, which is a sentence of the supervisor's own.
pub(super) fn validate_refusal(
    request_id: &str,
    submission_id: &str,
    text: &str,
) -> Result<(), DirectAgentError> {
    check_id("question request id", request_id)?;
    check_id("question submission id", submission_id)?;
    check_label("question refusal", text)
}

// ---- Whether an answer meets the form ------------------------------------------------------------------------------

/// Why one field's answer cannot be submitted, worded for the user to read beside the field.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QuestionProblem {
    /// The field is required and has no answer.
    #[error("This answer is required")]
    Missing,
    /// The answer is of another type than the field, or names an option it does not offer. A viewer that draws the
    /// form it was given never produces one.
    #[error("This answer does not match the question")]
    Mismatch,
    #[error("Enter at least {}", counted(*.0, "character"))]
    TooShort(u64),
    #[error("Enter no more than {}", counted(*.0, "character"))]
    TooLong(u64),
    #[error("Enter a date as YYYY-MM-DD")]
    NotDate,
    #[error("Enter a date and time with a time zone, such as 2026-06-15T09:30:00Z")]
    NotDateTime,
    #[error("Enter an email address")]
    NotEmail,
    #[error("Enter a full address, such as https://example.com")]
    NotUri,
    #[error("Enter {0} or more")]
    TooLow(Number),
    #[error("Enter {0} or less")]
    TooHigh(Number),
    #[error("Choose at least {}", counted(*.0, "option"))]
    TooFewChoices(u64),
    #[error("Choose no more than {}", counted(*.0, "option"))]
    TooManyChoices(u64),
}

/// `count` with its noun, in the plural unless there is exactly one.
fn counted(count: u64, noun: &str) -> String {
    let s = if count == 1 { "" } else { "s" };
    format!("{count} {noun}{s}")
}

/// Why a whole submission cannot be sent. Names a field by its place in the form, never by its title, so the text is
/// safe to show outside the form's escaped content. It can repeat a limit the form set, so it isn't for logs (R-FW5K0).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QuestionContentProblem {
    /// A submission always sends at least one answer, even when every field is optional.
    #[error("Nothing is filled in")]
    Empty,
    /// An answer to a field this form does not have, or two answers to one field.
    #[error("The answers do not match the question")]
    Mismatch,
    /// `index` counts from zero; the text counts from one.
    #[error("Question {}: {problem}", index + 1)]
    Field {
        index: usize,
        problem: QuestionProblem,
    },
}

impl QuestionField {
    /// Check the answer to this field against its type and constraints; `None` is a skipped field.
    pub fn check(&self, value: Option<&QuestionValue>) -> Result<(), QuestionProblem> {
        let Some(value) = value else {
            return if self.required {
                Err(QuestionProblem::Missing)
            } else {
                Ok(())
            };
        };
        if self.validate_value(value).is_err() {
            return Err(QuestionProblem::Mismatch);
        }
        match (&self.kind, value) {
            (QuestionFieldKind::Choice { other: true, .. }, QuestionValue::Text { text })
                if text.trim().is_empty() =>
            {
                Err(QuestionProblem::Missing)
            }
            (
                QuestionFieldKind::Text {
                    min_length,
                    max_length,
                    format,
                    default: _,
                },
                QuestionValue::Text { text },
            ) => {
                let length = text.chars().count() as u64;
                at_least(length, *min_length, QuestionProblem::TooShort)?;
                at_most(length, *max_length, QuestionProblem::TooLong)?;
                match format {
                    Some(format) => format.check(text),
                    None => Ok(()),
                }
            }
            (
                QuestionFieldKind::Integer {
                    minimum, maximum, ..
                },
                QuestionValue::Integer { value },
            ) => {
                at_least(*value, *minimum, |least| {
                    QuestionProblem::TooLow(least.into())
                })?;
                at_most(*value, *maximum, |most| {
                    QuestionProblem::TooHigh(most.into())
                })
            }
            (
                QuestionFieldKind::Number {
                    minimum, maximum, ..
                },
                QuestionValue::Number { value },
            ) => {
                if let Some(minimum) = minimum
                    && compare_numbers(value, minimum) == Ordering::Less
                {
                    return Err(QuestionProblem::TooLow(minimum.clone()));
                }
                if let Some(maximum) = maximum
                    && compare_numbers(value, maximum) == Ordering::Greater
                {
                    return Err(QuestionProblem::TooHigh(maximum.clone()));
                }
                Ok(())
            }
            (
                QuestionFieldKind::MultiChoice {
                    min_items,
                    max_items,
                    ..
                },
                QuestionValue::MultiChoice { options },
            ) => {
                let count = options.len() as u64;
                at_least(count, *min_items, QuestionProblem::TooFewChoices)?;
                at_most(count, *max_items, QuestionProblem::TooManyChoices)
            }
            // A boolean and a listed option have no constraint beyond their type and handle, checked above.
            _ => Ok(()),
        }
    }
}

/// Refuse a value below an inclusive minimum, when there is one.
fn at_least<T: PartialOrd + Copy>(
    value: T,
    least: Option<T>,
    problem: impl FnOnce(T) -> QuestionProblem,
) -> Result<(), QuestionProblem> {
    match least {
        Some(least) if value < least => Err(problem(least)),
        _ => Ok(()),
    }
}

/// Refuse a value above an inclusive maximum, when there is one.
fn at_most<T: PartialOrd + Copy>(
    value: T,
    most: Option<T>,
    problem: impl FnOnce(T) -> QuestionProblem,
) -> Result<(), QuestionProblem> {
    match most {
        Some(most) if value > most => Err(problem(most)),
        _ => Ok(()),
    }
}

impl QuestionRequest {
    /// Check a whole submission: every answer belongs to this form, each meets its field, no required field is
    /// skipped and something was answered at all. The first problem in the form's order is the one reported.
    pub fn check_answers(&self, content: &[QuestionAnswer]) -> Result<(), QuestionContentProblem> {
        if content.is_empty() {
            return Err(QuestionContentProblem::Empty);
        }
        for (i, answer) in content.iter().enumerate() {
            let known = self.fields.iter().any(|field| field.id == answer.field);
            let repeated = content[..i]
                .iter()
                .any(|earlier| earlier.field == answer.field);
            if !known || repeated {
                return Err(QuestionContentProblem::Mismatch);
            }
        }
        for (index, field) in self.fields.iter().enumerate() {
            let value = content
                .iter()
                .find(|answer| answer.field == field.id)
                .map(|answer| &answer.value);
            field
                .check(value)
                .map_err(|problem| QuestionContentProblem::Field { index, problem })?;
        }
        Ok(())
    }
}

/// Order two JSON numbers by their exact values. Converting both to a double first would call a large integer equal to
/// its neighbor, and an answer just outside a bound would pass.
fn compare_numbers(a: &Number, b: &Number) -> Ordering {
    match (whole(a), whole(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(a), None) => compare_whole(a, double(b)),
        (None, Some(b)) => compare_whole(b, double(a)).reverse(),
        // Both finite, so they always compare; unlike `total_cmp` this calls the two zeros equal.
        (None, None) => double(a).partial_cmp(&double(b)).unwrap_or(Ordering::Equal),
    }
}

/// A JSON number written as an integer, exactly; `None` for one held as a double.
fn whole(number: &Number) -> Option<i128> {
    number
        .as_i64()
        .map(i128::from)
        .or_else(|| number.as_u64().map(i128::from))
}

/// A JSON number as a double. Always finite: JSON has no other kind.
fn double(number: &Number) -> f64 {
    number.as_f64().unwrap_or_default()
}

/// Order an integer against a finite double without rounding the integer. A double beyond the integers JSON numbers
/// hold is decided by its sign; any other is compared by its floor, then by whether it has a fraction.
fn compare_whole(a: i128, b: f64) -> Ordering {
    if b.abs() >= 1e30 {
        return if b > 0.0 {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    let floor = b.floor();
    a.cmp(&(floor as i128)).then(if b > floor {
        Ordering::Less
    } else {
        Ordering::Equal
    })
}

// ---- Text formats --------------------------------------------------------------------------------------------------
//
// Hand-written because each is a page of code and the crate has no date or URI dependency. They accept what the named
// standard's ordinary form allows. Where a standard has rarely used corners (a quoted local part in an email address),
// the check refuses them, and says so below: a user then sees the problem beside the field, while the agent, which
// asked for the format, never receives something it might not parse.

impl QuestionTextFormat {
    /// Check `text` against the notation.
    pub fn check(self, text: &str) -> Result<(), QuestionProblem> {
        let (valid, problem) = match self {
            QuestionTextFormat::Date => (is_date(text), QuestionProblem::NotDate),
            QuestionTextFormat::DateTime => (is_date_time(text), QuestionProblem::NotDateTime),
            QuestionTextFormat::Email => (is_email(text), QuestionProblem::NotEmail),
            QuestionTextFormat::Uri => (is_uri(text), QuestionProblem::NotUri),
        };
        if valid { Ok(()) } else { Err(problem) }
    }
}

/// `text` as a number when it is exactly `width` ASCII digits. `str::parse` alone would also take a sign.
fn digits(text: &str, width: usize) -> Option<u32> {
    (text.len() == width && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// An RFC 3339 `full-date`: a day of the proleptic Gregorian calendar.
fn is_date(text: &str) -> bool {
    let mut parts = text.splitn(3, '-');
    let (Some(year), Some(month), Some(day)) = (
        parts.next().and_then(|part| digits(part, 4)),
        parts.next().and_then(|part| digits(part, 2)),
        parts.next().and_then(|part| digits(part, 2)),
    ) else {
        return false;
    };
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// An RFC 3339 `date-time`. The offset is required: without one the text names no moment, and the agent would have to
/// guess the user's time zone. A leap second is accepted only where one can occur, in the last minute of a UTC day.
fn is_date_time(text: &str) -> bool {
    let Some((date, rest)) = text.split_once(['T', 't']) else {
        return false;
    };
    let (time, offset_minutes) = if let Some(time) = rest.strip_suffix(['Z', 'z']) {
        (time, 0)
    } else {
        let Some(at) = rest.rfind(['+', '-']) else {
            return false;
        };
        let (time, offset) = rest.split_at(at);
        let Some((hours, minutes)) = hours_and_minutes(&offset[1..]) else {
            return false;
        };
        let minutes = (hours * 60 + minutes) as i32;
        (
            time,
            if offset.starts_with('-') {
                -minutes
            } else {
                minutes
            },
        )
    };
    let (time, fraction) = match time.split_once('.') {
        Some((time, fraction)) => (time, Some(fraction)),
        None => (time, None),
    };
    if fraction.is_some_and(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit())) {
        return false;
    }
    let Some((clock, seconds)) = time.rsplit_once(':') else {
        return false;
    };
    let (Some((hours, minutes)), Some(seconds)) = (hours_and_minutes(clock), digits(seconds, 2))
    else {
        return false;
    };
    let last_utc_minute =
        ((hours * 60 + minutes) as i32 - offset_minutes).rem_euclid(24 * 60) == 24 * 60 - 1;
    is_date(date) && (seconds < 60 || (seconds == 60 && last_utc_minute))
}

/// `HH:MM` within one day.
fn hours_and_minutes(text: &str) -> Option<(u32, u32)> {
    let (hours, minutes) = text.split_once(':')?;
    let (hours, minutes) = (digits(hours, 2)?, digits(minutes, 2)?);
    (hours < 24 && minutes < 60).then_some((hours, minutes))
}

/// An RFC 5321 mailbox in its ordinary form: a dot-separated local part and a host name. Quoted local parts, address
/// literals (`user@[192.0.2.1]`) and non-ASCII addresses are refused.
fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.rsplit_once('@') else {
        return false;
    };
    let local_char = |b: u8| b.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~".contains(&b);
    let local_ok = local.len() <= 64
        && local
            .split('.')
            .all(|atom| !atom.is_empty() && atom.bytes().all(local_char));
    let domain_ok = domain.len() <= 253
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    local_ok && domain_ok
}

/// An RFC 3986 URI: a scheme, then only characters a URI may hold, with every percent sign starting an escape. The
/// parts after the scheme are not taken apart, so this says the text is written as a URI, not that it leads anywhere.
/// Farhelm never opens it.
fn is_uri(text: &str) -> bool {
    let Some((scheme, rest)) = text.split_once(':') else {
        return false;
    };
    let scheme_ok = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b));
    let rest = rest.as_bytes();
    let rest_ok = rest.iter().enumerate().all(|(i, &b)| match b {
        b'%' => rest
            .get(i + 1..i + 3)
            .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)),
        _ => b.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=".contains(&b),
    });
    let one_fragment = rest.iter().filter(|&&b| b == b'#').count() <= 1;
    scheme_ok && rest_ok && one_fragment
}

#[cfg(test)]
mod tests;
