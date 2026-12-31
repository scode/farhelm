//! The adapter's callback UUID is enough to deny a call. Interpreting
//! the action takes more evidence, especially about who is asking.

use super::super::json::Json;
use super::valid;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The SDK names a configured server separately from the tool. Its name
/// is user-controlled and says nothing about where it was configured.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Server {
    name: String,
    source: String,
}

/// The live callback supplies its own input. Never complete a missing
/// field from a transcript preview, even for the same tool use ID.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "only fixtures consume the action and choice details until pending requests are enabled"
    )
)]
struct Request {
    request_id: String,
    #[serde(rename = "toolUseID")]
    tool: String,
    #[serde(rename = "agentID")]
    agent: Option<String>,
    name: String,
    input: BTreeMap<String, Json>,
    mcp_server: Option<Server>,
    blocked_path: Option<String>,
    decision_reason: Option<String>,
    #[serde(default)]
    default_to_no: bool,
    #[serde(default)]
    auto_mode_unchecked: bool,
}

impl Request {
    /// Validate the envelope only. Tool-specific checks still have to
    /// decide whether the input describes a supported action or form.
    fn parse(fields: BTreeMap<String, Json>) -> Option<Self> {
        use serde_json::Value;
        // The adapter omits absent options. In particular, accepting
        // agentID: null as None would promote a malformed child to root.
        // Serde can also read a struct from a positional array. Only
        // named fields establish which value is the server's source.
        if fields.values().any(|v| matches!(v, Json::Null))
            || fields
                .get("mcpServer")
                .is_some_and(|v| !matches!(v, Json::Object(_)))
        {
            return None;
        }
        let object = fields
            .into_iter()
            .map(|(k, v)| (k, Value::from(v)))
            .collect();
        let request: Self = serde_json::from_value(Value::Object(object)).ok()?;
        if !valid(&request.request_id)
            || !valid(&request.tool)
            || !valid(&request.name)
            || request.agent.as_deref().is_some_and(|id| !valid(id))
            || request.blocked_path.as_deref() == Some("")
        {
            return None;
        }
        match &request.mcp_server {
            Some(server) if !valid(&server.name) || !valid(&server.source) => None,
            None if request.name.starts_with("mcp__") => None,
            _ => Some(request),
        }
    }
}

/// Until the driver can keep decisions across adoption, decline even
/// well-formed calls. Keep SDK text and tool inputs out of diagnostics.
pub(super) fn refusal(fields: BTreeMap<String, Json>) -> &'static str {
    let Some(request) = Request::parse(fields) else {
        return "Farhelm declined an incomplete or unsupported Claude request.";
    };
    if request.auto_mode_unchecked {
        "Farhelm declined a request that Claude's auto mode couldn't check."
    } else if request.name == "AskUserQuestion" && request.mcp_server.is_none() {
        "Farhelm couldn't show Claude's question and declined it."
    } else {
        "Farhelm declined a request it couldn't show."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_agent::claude::wire::{Frame, decode};
    use serde_json::{Value, json};

    /// A bad field must leave a usable callback address for the denial.
    /// Exercise both decoding steps, including serde's flattened map.
    fn fields(extra: Value) -> BTreeMap<String, Json> {
        let mut frame = json!({
            "v":1, "type":"request", "id":"callback", "requestId":"sdk",
            "toolUseID":"call", "name":"Write", "input":{"value":null}
        });
        frame
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let Some(Frame::Request { id, fields }) = decode(&serde_json::to_vec(&frame).unwrap())
        else {
            panic!("lost the callback")
        };
        assert_eq!(id, "callback");
        fields
    }

    fn parse(extra: Value) -> Option<Request> {
        Request::parse(fields(extra))
    }

    /// Only omission means root. Keep nulls inside tool input literal
    /// and retain the source even when the tool name looks built in.
    #[farhelm_testtrace::test]
    fn origin_and_action_survive_decoding() {
        let root = parse(json!({})).unwrap();
        assert!(root.agent.is_none());
        assert_eq!(root.input["value"], Json::Null);
        let child = parse(json!({
            "agentID":"kid", "blockedPath":"/elsewhere", "decisionReason":"ask",
            "autoModeUnchecked":true, "defaultToNo":true,
            "mcpServer":{"source":"project","name":"user"},
            "input":{"$serde_json::private::RawValue":"false"}
        }))
        .unwrap();
        assert_eq!(child.agent.as_deref(), Some("kid"));
        assert_eq!(child.mcp_server.unwrap().source, "project");
        assert_eq!(child.blocked_path.as_deref(), Some("/elsewhere"));
        assert_eq!(child.decision_reason.as_deref(), Some("ask"));
        assert!(child.default_to_no && child.auto_mode_unchecked);
        assert_eq!(
            child.input["$serde_json::private::RawValue"],
            Json::Text("false".into())
        );
    }

    /// A server can use a built-in name. Its provenance must survive
    /// even when the name alone would suggest a question form.
    #[farhelm_testtrace::test]
    fn server_names_do_not_identify_questions() {
        let server = json!({"name":"x","source":"user"});
        assert!(parse(json!({"name":"mcp__x__y","mcpServer":server})).is_some());
        let question = refusal(fields(json!({"name":"AskUserQuestion"})));
        let tool = refusal(fields(json!({"name":"AskUserQuestion","mcpServer":server})));
        assert!(question.contains("question"));
        assert_eq!(tool, refusal(fields(json!({}))));
        assert_ne!(question, tool);
    }

    /// Reject fields this driver doesn't understand. This only checks
    /// the fields the adapter forwards, not every option the SDK offers.
    #[farhelm_testtrace::test]
    fn malformed_requests_remain_addressable() {
        for extra in [
            json!({"agentID":null}),
            json!({"agentID":""}),
            json!({"toolUseID":0}),
            json!({"requestId":""}),
            json!({"name":"mcp__x__y"}),
            json!({"mcpServer":{"name":"x"}}),
            json!({"mcpServer":null}),
            json!({"mcpServer":["x","user"]}),
            json!({"input":[]}),
            json!({"input":null}),
            json!({"defaultToNo":"true"}),
            json!({"blockedPath":""}),
            json!({"newRestriction":true}),
        ] {
            assert!(parse(extra.clone()).is_none(), "{extra}");
        }
    }
}
