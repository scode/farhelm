//! Codex uses JSON-RPC over stdio without a version member. Classify
//! by shape before consulting either side's request table.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::json::Json;

/// Preserve the server's ID type when answering. In particular 1 and
/// "1" can both be pending alongside our own request number 1.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum ServerId {
    Number(i64),
    Text(String),
}

impl ServerId {
    /// A response must be able to repeat the ID verbatim within one
    /// bounded host write, including any escaping.
    pub(super) fn parse(value: &Value) -> Option<Self> {
        match value {
            Value::String(text) if text.len() <= 128 => Some(Self::Text(text.clone())),
            _ => value.as_i64().map(Self::Number),
        }
    }
}

/// Don't let a later occurrence hide a policy field or a proposed grant.
pub(super) fn decode(line: &[u8]) -> Result<Value, serde_json::Error> {
    serde_json::from_slice::<Json>(line).map(Value::from)
}

/// A method and a result together could be a response or a request.
/// Treat ambiguous input as lost output before either side acts on it.
pub(super) enum Message<'a> {
    Request(ServerId, &'a str, &'a Value),
    Notification(&'a str, &'a Value),
    Reply(u64, Result<&'a Value, &'a Value>),
    /// Syntactically valid ID, but outside the namespace we issue.
    UnmatchedReply,
}

/// Unknown methods are still requests and must receive a refusal.
/// A missing result and an explicit null result have different meanings.
pub(super) fn classify(message: &Value) -> Option<Message<'_>> {
    match (
        message.get("method"),
        message.get("id"),
        message.get("result"),
        message.get("error"),
    ) {
        (Some(Value::String(method)), id, None, None) if !method.is_empty() => {
            let params = &message["params"];
            Some(match id {
                None => Message::Notification(method, params),
                Some(value) => Message::Request(ServerId::parse(value)?, method, params),
            })
        }
        (None, Some(id), result, error) if message.get("params").is_none() => {
            let reply = match (result, error) {
                (Some(result), None) => Ok(result),
                (None, Some(error)) if error["code"].is_i64() && error["message"].is_string() => {
                    Err(error)
                }
                _ => return None,
            };
            match id.as_u64() {
                Some(n) => Some(Message::Reply(n, reply)),
                None => ServerId::parse(id).map(|_| Message::UnmatchedReply),
            }
        }
        _ => None,
    }
}

/// Name the operation in both refusals and timeouts. Even for a new
/// method, keep protocol names and request contents out of the notice.
pub(super) fn request_name(method: &str) -> &'static str {
    match method {
        "initialize" => "the request to connect",
        "account/gatewayOAuth/read" => "the request to check gateway sign-in",
        "model/list" => "the request to list models",
        "configRequirements/read" => "the request to check this host's Codex policy",
        "config/read" => "the request to read Codex settings",
        "thread/start" => "the request to start a conversation",
        "thread/resume" => "the request to resume the conversation",
        "thread/unsubscribe" => "the request to stop receiving conversation updates",
        "thread/compact/start" => "the request to compact the conversation",
        "thread/goal/get" => "the request to check the current goal",
        "turn/start" => "the request to send your message",
        "turn/steer" => "the request to steer the current turn",
        "turn/interrupt" => "the request to stop the current turn",
        "thread/read" => "the request to check conversation activity",
        "thread/turns/list" | "thread/items/list" => "the request to read conversation history",
        _ => "the request",
    }
}

/// Only ModelProviderError's structured discriminator identifies a
/// provider problem. A bare invalid-request code could mean many things.
/// Keep the free-text message and data out of diagnostics.
pub(super) fn failure(method: &str, error: &Value) -> String {
    let reason = match error["data"]["type"].as_str() {
        Some("modelProviderMismatch") => "The conversation uses a different model provider.",
        Some("modelProviderNotConfigured") => "The model provider isn't configured on this host.",
        Some("modelProviderPolicyConflict") => {
            "The model provider conflicts with the host's policy."
        }
        _ if error["code"] == -32601 => {
            "This version of Codex doesn't support the request. Update Codex on this host."
        }
        _ if method == "account/gatewayOAuth/read" => "Check your Codex sign-in on this host.",
        _ => "Check the Codex settings on this host.",
    };
    format!("Codex rejected {}. {reason}", request_name(method))
}
