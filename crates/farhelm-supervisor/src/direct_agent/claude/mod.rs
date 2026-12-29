//! The supervisor end of the host's Claude SDK adapter.
mod input;
mod setup;
mod turns;
mod wire;

/// Only the bound session's top-level replies can speak for a prompt.
/// Claude can attribute child output by tool call, agent, or both.
fn root(event: &serde_json::Value, session: &str) -> bool {
    event["session_id"] == session
        && event["parent_tool_use_id"].is_null()
        && event["agent_id"].is_null()
}
