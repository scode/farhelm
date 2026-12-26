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
    AnsweredField, DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, DIRECT_AGENT_MAX_PENDING_QUESTIONS,
    DIRECT_AGENT_MAX_QUESTION_CHOICES, DIRECT_AGENT_MAX_QUESTION_FIELDS, DirectAgentOutput,
    QuestionAnswer, QuestionField, QuestionFieldKind, QuestionOption, QuestionOutcome,
    QuestionRequest, QuestionTextFormat, QuestionValue, question_bytes,
};
use farhelm_proto::text::is_presentation_unsafe;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

use super::super::transcript::clamp_label;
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

// ---- Reading the agent's request --------------------------------------------
//
// The driver reads every other message as a `serde_json::Value`, which
// forgets the order of an object's members and lets a repeated one replace
// the first. Neither is acceptable here: the order is the order the user is
// asked in, and a form that says two things about one field has no single
// meaning to show. So this one method's line is read a second time, into
// [`Json`].

/// JSON as the agent wrote it: members in their order, and none repeated.
#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(Number),
    Text(String),
    List(Vec<Json>),
    Object(Members),
}

/// An object's members in the order they were written.
#[derive(Debug, Clone, PartialEq, Default)]
struct Members(Vec<(String, Json)>);

impl Members {
    /// A member's value. An explicit `null` reads as absent, which is what
    /// ACP's schema makes of it for every optional member; a required one
    /// is then missing, as it should be.
    fn get(&self, name: &str) -> Option<&Json> {
        self.0
            .iter()
            .find(|(key, value)| key == name && *value != Json::Null)
            .map(|(_, value)| value)
    }

    /// Whether every member is one of `known`, or ACP's `_meta`, which may
    /// appear anywhere and constrains nothing.
    fn only(&self, known: &[&str]) -> bool {
        self.0.iter().all(|(key, value)| {
            key == "_meta" || *value == Json::Null || known.contains(&key.as_str())
        })
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Json, D::Error> {
        struct Reader;
        impl<'de> serde::de::Visitor<'de> for Reader {
            type Value = Json;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("JSON without a repeated member")
            }
            fn visit_unit<E>(self) -> Result<Json, E> {
                Ok(Json::Null)
            }
            fn visit_bool<E>(self, value: bool) -> Result<Json, E> {
                Ok(Json::Bool(value))
            }
            fn visit_i64<E>(self, value: i64) -> Result<Json, E> {
                Ok(Json::Number(value.into()))
            }
            fn visit_u64<E>(self, value: u64) -> Result<Json, E> {
                Ok(Json::Number(value.into()))
            }
            fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Json, E> {
                Number::from_f64(value)
                    .map(Json::Number)
                    .ok_or_else(|| E::custom("a number that is not finite"))
            }
            fn visit_str<E>(self, value: &str) -> Result<Json, E> {
                Ok(Json::Text(value.to_owned()))
            }
            fn visit_string<E>(self, value: String) -> Result<Json, E> {
                Ok(Json::Text(value))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut items: A,
            ) -> Result<Json, A::Error> {
                let mut list = Vec::new();
                while let Some(item) = items.next_element()? {
                    list.push(item);
                }
                Ok(Json::List(list))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut entries: A,
            ) -> Result<Json, A::Error> {
                let mut members = Vec::new();
                let mut seen = HashSet::new();
                while let Some((key, value)) = entries.next_entry::<String, Json>()? {
                    if !seen.insert(key.clone()) {
                        // Without the name: the error could reach a log.
                        return Err(serde::de::Error::custom("a repeated member"));
                    }
                    members.push((key, value));
                }
                Ok(Json::Object(Members(members)))
            }
        }
        deserializer.deserialize_any(Reader)
    }
}

/// An `elicitation/create` request whose parameters are well formed,
/// whether or not Farhelm can ask it.
#[derive(Debug)]
pub(super) struct Asked {
    /// The conversation it belongs to; `None` when it belongs to one of
    /// Farhelm's own requests instead (`requestId`).
    pub(super) session_id: Option<String>,
    /// The agent's ID for the tool call that asks, exactly as sent.
    pub(super) tool_call_id: Option<String>,
    pub(super) message: String,
    pub(super) title: Option<String>,
    pub(super) description: Option<String>,
    /// The form, or why Farhelm cannot ask it as the agent means it.
    /// Worded to follow "The agent asked a question".
    pub(super) fields: Result<Vec<WaitField>, &'static str>,
}

/// Why a schema gives no field.
enum Unusable {
    /// It is not what ACP defines: the request's parameters are invalid.
    Malformed,
    /// It is, but Farhelm cannot ask it as meant ([`Asked::fields`]).
    Unsupported(&'static str),
}

use Unusable::{Malformed, Unsupported};

const UNKNOWN_CONSTRAINT: &str = "with a rule for its answers that Farhelm can't check";
const UNKNOWN_KIND: &str = "with a kind of answer Farhelm doesn't support";
const UNANSWERABLE: &str = "that no answer could satisfy";
const NAMELESS: &str = "with a field or a choice that has no name";
const TOO_MANY: &str = "with more fields or choices than Farhelm shows";
const REPEATED: &str = "that offers the same choice twice";
const BAD_DEFAULT: &str = "whose suggested answer breaks its own rules";
const UNSAFE_DEFAULT: &str = "whose suggested answer contains hidden characters";
const SENSITIVE: &str =
    "that asks for a password or another credential, which Farhelm doesn't collect";

/// Read a request's whole line. `Err` is what is wrong with its parameters,
/// in the words the agent is answered with; it never repeats any of them.
///
/// Every property is read before anything is said about the form, so one
/// that is malformed makes it invalid even when an earlier one is merely
/// unsupported. Within one property the first thing wrong decides.
pub(super) fn read(line: &[u8]) -> Result<Asked, &'static str> {
    // The driver has already read the line as JSON, so all this can find
    // new is a repeated member.
    let Ok(Json::Object(request)) = serde_json::from_slice::<Json>(line) else {
        return Err("a member is given twice");
    };
    let Some(Json::Object(params)) = request.get("params") else {
        return Err("no parameters");
    };
    match params.get("mode") {
        Some(Json::Text(mode)) if mode == "form" => {}
        Some(Json::Text(_)) => return Err("only the form mode is offered"),
        _ => return Err("no mode"),
    }
    let Some(Json::Text(message)) = params.get("message") else {
        return Err("no message");
    };
    let session_id = text(params, "sessionId").map_err(|_| "a bad sessionId")?;
    let tool_call_id = text(params, "toolCallId").map_err(|_| "a bad toolCallId")?;
    // Exactly one of the two says what the form belongs to, and a tool call
    // only ever belongs to a conversation.
    match (&session_id, params.get("requestId")) {
        (Some(_), None) => {}
        (None, Some(Json::Text(_) | Json::Number(_))) if tool_call_id.is_none() => {}
        _ => return Err("not one conversation or request that it belongs to"),
    }
    let Some(Json::Object(schema)) = params.get("requestedSchema") else {
        return Err("no requestedSchema");
    };
    let malformed = |_| "a bad requestedSchema";
    let title = text(schema, "title").map_err(malformed)?;
    let description = text(schema, "description").map_err(malformed)?;
    let fields = match read_fields(schema) {
        Ok(fields) => Ok(fields),
        Err(Unsupported(why)) => Err(why),
        Err(Malformed) => return Err("a bad requestedSchema"),
    };
    Ok(Asked {
        session_id,
        tool_call_id,
        message: message.clone(),
        title,
        description,
        fields,
    })
}

/// The schema's properties, in order, as fields with handles.
fn read_fields(schema: &Members) -> Result<Vec<WaitField>, Unusable> {
    // ACP's schema gives both members a default, so a form may leave them
    // out: an object, with no properties.
    if text(schema, "type")?.is_some_and(|kind| kind != "object") {
        return Err(Malformed);
    }
    let none = Members::default();
    let properties = match schema.get("properties") {
        None => &none,
        Some(Json::Object(properties)) => properties,
        Some(_) => return Err(Malformed),
    };
    // A set, because both lists are the agent's and as long as a line
    // allows: looking each property up in a list would take minutes.
    let required: HashSet<String> = texts(schema, "required")?
        .unwrap_or_default()
        .into_iter()
        .collect();
    let mut unsupported = None;
    let mut fields = Vec::new();
    for (index, (key, property)) in properties.0.iter().enumerate() {
        let Json::Object(property) = property else {
            return Err(Malformed);
        };
        let read = read_field(
            format!("f{}", index + 1),
            key,
            property,
            required.contains(key),
        );
        match read {
            Ok(field) => fields.push(field),
            Err(Malformed) => return Err(Malformed),
            Err(Unsupported(why)) => unsupported = unsupported.or(Some(why)),
        }
    }
    let known = ["type", "title", "description", "properties", "required"];
    if let Some(why) = unsupported {
        Err(Unsupported(why))
    } else if !schema.only(&known) {
        Err(Unsupported(UNKNOWN_CONSTRAINT))
    } else if fields.is_empty() {
        Err(Unsupported("with nothing to fill in"))
    } else if fields.len() > DIRECT_AGENT_MAX_QUESTION_FIELDS {
        Err(Unsupported(TOO_MANY))
    } else if required
        .iter()
        .any(|key| !fields.iter().any(|field| field.key == *key))
    {
        Err(Unsupported("that requires a field it doesn't have"))
    } else {
        Ok(fields)
    }
}

/// One property of the schema.
fn read_field(
    id: String,
    key: &str,
    property: &Members,
    required: bool,
) -> Result<WaitField, Unusable> {
    let title = text(property, "title")?;
    let description = text(property, "description")?;
    let kind = match property.get("type") {
        Some(Json::Text(kind)) => kind.as_str(),
        // A list of types is JSON Schema, though not ACP's subset of it.
        Some(Json::List(_)) => return Err(Unsupported(UNKNOWN_CONSTRAINT)),
        _ => return Err(Malformed),
    };
    let kind = match kind {
        "string" if property.get("enum").is_some() || property.get("oneOf").is_some() => {
            read_choice(property)?
        }
        "string" => read_text(key, title.as_deref(), property)?,
        "boolean" => read_boolean(property)?,
        "integer" => read_integer(property)?,
        "number" => read_number(property)?,
        "array" => read_multi_choice(property)?,
        _ => return Err(Unsupported(UNKNOWN_KIND)),
    };
    // The property's name is what ACP leaves to show for one without a
    // title. A blank title shows as little as none.
    let title = named(title, key)?;
    let field = WaitField {
        id,
        key: key.to_owned(),
        title,
        description,
        required,
        kind,
    };
    if !field.satisfiable() {
        return Err(Unsupported(UNANSWERABLE));
    }
    // A default is what the user starts from, so one the form itself would
    // refuse leaves them with an error they did not make.
    if let Some(default) = field.default_answer()
        && field.field().check(Some(&default)).is_err()
    {
        return Err(Unsupported(BAD_DEFAULT));
    }
    Ok(field)
}

/// Members every property may have, whatever its type.
macro_rules! known {
    ($($name:literal),*) => { &["type", "title", "description", "default", $($name),*] };
}

/// Only a multi-line editor can show a line break in a suggested answer.
/// Keep that exception local to forms (R-FW5K0, R-YC4WY).
fn has_unsafe_default_char(text: &str, multiline: bool) -> bool {
    text.chars()
        .any(|ch| is_presentation_unsafe(ch) && !(multiline && ch == '\n'))
}

/// Read a free-text property with the same line endings the user will submit.
fn read_text(
    key: &str,
    title: Option<&str>,
    property: &Members,
) -> Result<WaitFieldKind, Unusable> {
    let format = text(property, "format")?;
    let min_length = size(property, "minLength")?;
    let max_length = size(property, "maxLength")?;
    let default = text(property, "default")?;
    if property.get("writeOnly") == Some(&Json::Bool(true))
        || format.as_deref() == Some("password")
        || names_a_credential(key)
        || title.is_some_and(names_a_credential)
    {
        return Err(Unsupported(SENSITIVE));
    }
    if !property.only(known!["format", "minLength", "maxLength"]) {
        return Err(Unsupported(UNKNOWN_CONSTRAINT));
    }
    let format = match format.as_deref() {
        None => None,
        Some("date") => Some(WaitTextFormat::Date),
        Some("date-time") => Some(WaitTextFormat::DateTime),
        Some("email") => Some(WaitTextFormat::Email),
        Some("uri") => Some(WaitTextFormat::Uri),
        Some(_) => return Err(Unsupported(UNKNOWN_CONSTRAINT)),
    };
    // Count each CRLF once when checking length. Replace pairs in one pass
    // so a stray CR before a pair still fails the check (R-FW5K0, R-YC4WY).
    let default = match default {
        Some(text) if format.is_none() && text.contains('\r') => Some(text.replace("\r\n", "\n")),
        other => other,
    };
    if default
        .as_deref()
        .is_some_and(|text| has_unsafe_default_char(text, format.is_none()))
    {
        return Err(Unsupported(UNSAFE_DEFAULT));
    }
    Ok(WaitFieldKind::Text {
        min_length,
        max_length,
        format,
        default,
    })
}

fn read_boolean(property: &Members) -> Result<WaitFieldKind, Unusable> {
    let default = match property.get("default") {
        None => None,
        Some(Json::Bool(default)) => Some(*default),
        Some(_) => return Err(Malformed),
    };
    if !property.only(known![]) {
        return Err(Unsupported(UNKNOWN_CONSTRAINT));
    }
    Ok(WaitFieldKind::Boolean { default })
}

fn read_integer(property: &Members) -> Result<WaitFieldKind, Unusable> {
    // A bound such as 2.5, or one past 64 bits, is JSON Schema but nothing
    // an integer field here can hold.
    let whole = |name| match number(property, name)? {
        None => Ok(None),
        Some(value) => value
            .as_i64()
            .map(Some)
            .ok_or(Unsupported(UNKNOWN_CONSTRAINT)),
    };
    let (minimum, maximum) = (whole("minimum")?, whole("maximum")?);
    let default = whole("default")?;
    if !property.only(known!["minimum", "maximum"]) {
        return Err(Unsupported(UNKNOWN_CONSTRAINT));
    }
    Ok(WaitFieldKind::Integer {
        minimum,
        maximum,
        default,
    })
}

fn read_number(property: &Members) -> Result<WaitFieldKind, Unusable> {
    let (minimum, maximum) = (number(property, "minimum")?, number(property, "maximum")?);
    let default = number(property, "default")?;
    if !property.only(known!["minimum", "maximum"]) {
        return Err(Unsupported(UNKNOWN_CONSTRAINT));
    }
    Ok(WaitFieldKind::Number {
        minimum,
        maximum,
        default,
    })
}

/// A string property with listed values, titled (`oneOf`) or not (`enum`).
fn read_choice(property: &Members) -> Result<WaitFieldKind, Unusable> {
    let default = text(property, "default")?;
    let options = read_options(property, "oneOf")?;
    if !property.only(known!["enum", "oneOf"]) {
        return Err(Unsupported(UNKNOWN_CONSTRAINT));
    }
    let default = default
        .map(|value| option_with(&options, &value))
        .transpose()?;
    Ok(WaitFieldKind::Choice { options, default })
}

/// An array property whose items are listed values, titled (`items.anyOf`)
/// or not (`items.enum`).
fn read_multi_choice(property: &Members) -> Result<WaitFieldKind, Unusable> {
    let min_items = size(property, "minItems")?;
    let max_items = size(property, "maxItems")?;
    let default = texts(property, "default")?;
    let items = match property.get("items") {
        Some(Json::Object(items)) => items,
        None => return Err(Unsupported(UNKNOWN_KIND)),
        Some(_) => return Err(Malformed),
    };
    if text(items, "type")?.is_some_and(|kind| kind != "string") {
        return Err(Unsupported(UNKNOWN_KIND));
    }
    let options = read_options(items, "anyOf")?;
    if !property.only(known!["items", "minItems", "maxItems"])
        || !items.only(&["type", "enum", "anyOf"])
    {
        return Err(Unsupported(UNKNOWN_CONSTRAINT));
    }
    let default = default
        .map(|values| {
            values
                .iter()
                .map(|value| option_with(&options, value))
                .collect()
        })
        .transpose()?;
    Ok(WaitFieldKind::MultiChoice {
        options,
        min_items,
        max_items,
        default,
    })
}

/// The values `from` lists, untitled under `enum` or titled under `titled`.
/// A schema with both, or neither, is one Farhelm cannot give one meaning.
fn read_options(from: &Members, titled: &str) -> Result<Vec<WaitChoice>, Unusable> {
    let listed: Vec<(String, Option<String>, Option<String>)> =
        match (texts(from, "enum")?, from.get(titled)) {
            (Some(values), None) => values
                .into_iter()
                .map(|value| (value, None, None))
                .collect(),
            (None, Some(Json::List(options))) => options
                .iter()
                .map(|option| {
                    let Json::Object(option) = option else {
                        return Err(Malformed);
                    };
                    let value = text(option, "const")?.ok_or(Malformed)?;
                    let label = text(option, "title")?;
                    let description = text(option, "description")?;
                    if !option.only(&["const", "title", "description"]) {
                        return Err(Unsupported(UNKNOWN_CONSTRAINT));
                    }
                    Ok((value, label, description))
                })
                .collect::<Result<_, _>>()?,
            (None, Some(_)) => return Err(Malformed),
            _ => return Err(Unsupported(UNKNOWN_KIND)),
        };
    if listed.is_empty() {
        return Err(Unsupported(UNANSWERABLE));
    }
    if listed.len() > DIRECT_AGENT_MAX_QUESTION_CHOICES {
        return Err(Unsupported(TOO_MANY));
    }
    let mut seen = HashSet::new();
    listed
        .into_iter()
        .enumerate()
        .map(|(index, (value, label, description))| {
            if !seen.insert(value.clone()) {
                return Err(Unsupported(REPEATED));
            }
            Ok(WaitChoice {
                id: format!("o{}", index + 1),
                label: named(label, &value)?,
                value,
                description,
            })
        })
        .collect()
}

/// The handle of the option whose value is `value`.
fn option_with(options: &[WaitChoice], value: &str) -> Result<String, Unusable> {
    options
        .iter()
        .find(|option| option.value == value)
        .map(|option| option.id.clone())
        .ok_or(Unsupported(BAD_DEFAULT))
}

/// What to call a field or an option: its title, or else its own name. One
/// with neither would be a control with nothing on it.
fn named(title: Option<String>, name: &str) -> Result<String, Unusable> {
    title
        .filter(|title| !title.trim().is_empty())
        .or_else(|| (!name.trim().is_empty()).then(|| name.to_owned()))
        .ok_or(Unsupported(NAMELESS))
}

fn text(from: &Members, name: &str) -> Result<Option<String>, Unusable> {
    match from.get(name) {
        None => Ok(None),
        Some(Json::Text(text)) => Ok(Some(text.clone())),
        Some(_) => Err(Malformed),
    }
}

fn texts(from: &Members, name: &str) -> Result<Option<Vec<String>>, Unusable> {
    match from.get(name) {
        None => Ok(None),
        Some(Json::List(items)) => items
            .iter()
            .map(|item| match item {
                Json::Text(text) => Ok(text.clone()),
                _ => Err(Malformed),
            })
            .collect::<Result<_, _>>()
            .map(Some),
        Some(_) => Err(Malformed),
    }
}

fn number(from: &Members, name: &str) -> Result<Option<Number>, Unusable> {
    match from.get(name) {
        None => Ok(None),
        Some(Json::Number(number)) => Ok(Some(number.clone())),
        Some(_) => Err(Malformed),
    }
}

/// A length or a count.
fn size(from: &Members, name: &str) -> Result<Option<u64>, Unusable> {
    match number(from, name)? {
        None => Ok(None),
        Some(number) => number.as_u64().map(Some).ok_or(Malformed),
    }
}

/// Whether `name` is plainly what a credential is called: `api_key`,
/// `githubAccessToken`, "Database password".
///
/// A single token is a credential whatever service it is named after
/// (`HF_TOKEN`), so the few ordinary kinds are listed instead: those that
/// mark a place in a list or a text, and a design system's.
///
/// Only names are judged, never sentences: more than four words are a
/// question ("Which password rules should the form apply?"), and a question
/// about passwords is ordinary work. So this misses a request for a secret
/// that is worded as one, which is why the form also warns the user.
fn names_a_credential(name: &str) -> bool {
    let mut words: Vec<String> = Vec::new();
    let mut previous = ' ';
    for ch in name.chars() {
        if ch.is_alphanumeric() {
            let starts =
                !previous.is_alphanumeric() || (ch.is_uppercase() && previous.is_lowercase());
            if starts {
                words.push(String::new());
            }
            if let Some(word) = words.last_mut() {
                word.extend(ch.to_lowercase());
            }
        }
        previous = ch;
    }
    let Some(last) = words.last() else {
        return false;
    };
    if words.len() > 4 || name.contains('?') {
        return false;
    }
    let before = words
        .len()
        .checked_sub(2)
        .map(|index| words[index].as_str());
    match last.as_str() {
        "password" | "passwd" | "passphrase" | "passcode" | "credential" | "credentials"
        | "apikey" | "secret" => true,
        "key" => matches!(
            before,
            Some("api" | "secret" | "private" | "ssh" | "access")
        ),
        "token" => !matches!(
            before,
            Some(
                "next"
                    | "page"
                    | "continuation"
                    | "sync"
                    | "start"
                    | "stop"
                    | "end"
                    | "design"
                    | "color"
            )
        ),
        _ => false,
    }
}

impl WaitField {
    /// The declared default as an answer, when there is one.
    fn default_answer(&self) -> Option<QuestionValue> {
        Some(match self.kind.clone() {
            WaitFieldKind::Text { default, .. } => QuestionValue::Text { text: default? },
            WaitFieldKind::Boolean { default } => QuestionValue::Boolean { value: default? },
            WaitFieldKind::Integer { default, .. } => QuestionValue::Integer { value: default? },
            WaitFieldKind::Number { default, .. } => QuestionValue::Number { value: default? },
            WaitFieldKind::Choice { default, .. } => QuestionValue::Choice { option: default? },
            WaitFieldKind::MultiChoice { default, .. } => {
                QuestionValue::MultiChoice { options: default? }
            }
        })
    }

    /// Whether the constraints leave room for any answer. A format that
    /// contradicts a length is not looked for: the user can still decline.
    fn satisfiable(&self) -> bool {
        match &self.kind {
            WaitFieldKind::Text {
                min_length: Some(least),
                max_length: Some(most),
                ..
            } => least <= most,
            WaitFieldKind::Integer {
                minimum: Some(least),
                maximum: Some(most),
                ..
            } => least <= most,
            // The shared judge compares the two exactly.
            WaitFieldKind::Number {
                minimum: Some(least),
                ..
            } => self
                .field()
                .check(Some(&QuestionValue::Number {
                    value: least.clone(),
                }))
                .is_ok(),
            WaitFieldKind::MultiChoice {
                options,
                min_items: Some(least),
                max_items,
                ..
            } => *least <= max_items.unwrap_or(u64::MAX).min(options.len() as u64),
            _ => true,
        }
    }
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

// ---- The answer --------------------------------------------------------------

impl QuestionWait {
    /// The `content` that carries `answers` to the agent: its own property
    /// names and option values, in its own JSON types. `None` when an answer
    /// names a field or an option this form does not have, which
    /// [`QuestionRequest::check_answers`] has already refused.
    pub(super) fn content(&self, answers: &[QuestionAnswer]) -> Option<Value> {
        let mut content = serde_json::Map::new();
        for answer in answers {
            let field = self.fields.iter().find(|field| field.id == answer.field)?;
            let value_of = |id: &String| {
                let chosen = field.choices().iter().find(|choice| choice.id == *id);
                chosen.map(|choice| Value::String(choice.value.clone()))
            };
            let value = match &answer.value {
                QuestionValue::Text { text } => Value::String(text.clone()),
                QuestionValue::Boolean { value } => Value::Bool(*value),
                QuestionValue::Integer { value } => Value::Number((*value).into()),
                QuestionValue::Number { value } => Value::Number(value.clone()),
                QuestionValue::Choice { option } => value_of(option)?,
                QuestionValue::MultiChoice { options } => {
                    Value::Array(options.iter().map(value_of).collect::<Option<_>>()?)
                }
            };
            content.insert(field.key.clone(), value);
        }
        Some(Value::Object(content))
    }

    /// The outcome that keeps `answers` in the transcript beside everything
    /// the form asked.
    pub(super) fn answered(&self, answers: Vec<QuestionAnswer>) -> QuestionOutcome {
        let mut answers = answers;
        let request = self.request();
        QuestionOutcome::Answered {
            title: request.title,
            description: request.description,
            fields: request
                .fields
                .into_iter()
                .map(|field| AnsweredField {
                    value: answers
                        .iter()
                        .position(|answer| answer.field == field.id)
                        .map(|index| answers.swap_remove(index).value),
                    field,
                })
                .collect(),
        }
    }

    /// The event that says the form ended as `outcome`. Only an answered
    /// one keeps the agent's message whole: it shows what the answers were
    /// to, while any other needs no more than enough to recognize it by.
    pub(super) fn resolved(
        self,
        outcome: QuestionOutcome,
        resolved_at_ms: Option<u64>,
    ) -> DirectAgentOutput {
        let message = match outcome {
            QuestionOutcome::Answered { .. } => self.message,
            QuestionOutcome::Declined | QuestionOutcome::Cancelled | QuestionOutcome::Withdrawn => {
                clamp_label(&self.message)
            }
        };
        DirectAgentOutput::QuestionResolved {
            request_id: self.request_id,
            message,
            outcome,
            tool_call: self.tool_call,
            resolved_at_ms,
        }
    }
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
/// Defaults must already have passed through read_text. A CR here, even
/// in a CRLF pair, means the saved answer couldn't have come from it (R-FW5K0).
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
            if let WaitFieldKind::Text {
                format,
                default: Some(default),
                ..
            } = &field.kind
                && has_unsafe_default_char(default, format.is_none())
            {
                return Err("a pending question whose default holds hidden characters".to_string());
            }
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
