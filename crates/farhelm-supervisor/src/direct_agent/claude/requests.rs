//! The adapter's callback UUID is enough to deny a call. Interpreting
//! the action takes more evidence, especially about who is asking.

use super::super::{
    acp::{MAX_PENDING_PERMISSION_BYTES, MAX_PENDING_PERMISSIONS, fit_permission_times},
    json::Json,
};
use super::tasks::Tasks;
use super::{
    Command, Decision, Effects, INVALID, NoticeKind, OutboundKind, Query, Setup, setup, valid,
};
use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, DirectAgentOutput as Event, PermissionOption,
    PermissionOptionKind, PermissionOutcome, PermissionRequest, QuestionAnswer, QuestionOutcome,
    QuestionRequest, ToolBody, question_bytes,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write;

/// The SDK can reuse a request ID after settlement. Only the adapter's
/// fresh callback UUID can deliver an answer to the original promise.
/// Keep the exact display even after its transcript copy ages out.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wait {
    callback: String,
    sdk: String,
    /// Keep the child identity for activity accounting. The quoted
    /// display isn't a lookup key for the task list.
    agent: Option<String>,
    /// Local run number for activity accounting only. The callback
    /// alone addresses an answer.
    run: u64,
    request: PermissionRequest,
}

/// Only root questions have a viewer. Keep their exact answer keys
/// even when the transcript no longer contains the opening event.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Form {
    callback: String,
    sdk: String,
    request: QuestionRequest,
}

impl Form {
    /// History keeps submitted answers. Withdrawals carry no field values.
    fn resolve(self, outcome: QuestionOutcome, out: &mut Effects) {
        out.event(Event::QuestionResolved {
            request_id: self.request.request_id,
            message: self.request.message,
            tool_call: self.request.tool_call,
            outcome,
            resolved_at_ms: out.event_time,
        });
    }
}

/// After Allow the choice is final, but Claude can still abort the
/// callback or change the input. Keep just enough to report that race.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Requests {
    pending: Vec<Wait>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    forms: Vec<Form>,
    grants: Vec<String>,
    /// Callback UUIDs of form answers awaiting a receipt. The adapter
    /// reports "allow" for approvals and form answers alike, so the
    /// distinction has to survive supervisor replacement here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    answers: Vec<String>,
}

impl Requests {
    /// Callback addresses must be unique across both kinds of wait.
    fn pending_callback(&self, id: &str) -> bool {
        self.pending.iter().any(|w| w.callback == id) || self.forms.iter().any(|w| w.callback == id)
    }

    /// The SDK can recycle a request ID once we submit a reply,
    /// even while its callback UUID still awaits a receipt.
    fn pending_sdk(&self, id: &str) -> bool {
        self.pending.iter().any(|w| w.sdk == id) || self.forms.iter().any(|w| w.sdk == id)
    }

    /// Until the runtime assigns a position, the adapter cannot have
    /// acknowledged this write. After assignment its receipt may
    /// already have retired the callback, even while the write remains
    /// in the supervisor's journal.
    pub(super) fn permits_answer_replay(&self, id: &str, assigned: bool) -> bool {
        self.answers.iter().any(|c| c == id)
            || (assigned && !self.grants.iter().any(|c| c == id) && !self.pending_callback(id))
    }

    /// A saved Allow needs a matching grant until the host has a
    /// position for it. Even then a receipt can only retire a grant,
    /// never turn a pending callback or a form answer into one.
    pub(super) fn permits_grant_replay(&self, id: &str, assigned: bool) -> bool {
        self.grants.iter().any(|c| c == id)
            || (assigned && !self.answers.iter().any(|c| c == id) && !self.pending_callback(id))
    }

    /// Eviction would reset the run number under a pending request.
    pub(super) fn tracks(&self, agent: &str) -> bool {
        self.pending
            .iter()
            .any(|w| w.agent.as_deref() == Some(agent))
    }

    /// Several calls from one run keep it waiting until the last
    /// one settles. An older run can't hide its successor.
    pub(super) fn waiting(&self, agent: &str, run: u64) -> bool {
        self.pending
            .iter()
            .any(|w| w.agent.as_deref() == Some(agent) && w.run == run)
    }

    /// Checkpoint validation includes decisions still awaiting an adapter receipt.
    pub(super) fn is_empty(&self) -> bool {
        !self.needs_answer() && self.grants.is_empty() && self.answers.is_empty()
    }

    /// Clear asks the user to settle only requests they can still act on.
    pub(super) fn needs_answer(&self) -> bool {
        !self.pending.is_empty() || !self.forms.is_empty()
    }

    /// Whether Claude itself, not a subagent, waits for the user. It reads
    /// nothing new until the answer, and no tool can be moved out of the way.
    pub(super) fn root_waiting(&self) -> bool {
        !self.forms.is_empty() || self.pending.iter().any(|w| w.agent.is_none())
    }

    pub(super) fn len(&self) -> usize {
        self.pending.len() + self.forms.len()
    }

    pub(super) fn questions(&self) -> Vec<QuestionRequest> {
        self.forms.iter().map(|w| w.request.clone()).collect()
    }

    pub(super) fn snapshot(&self) -> Vec<PermissionRequest> {
        self.pending.iter().map(|w| w.request.clone()).collect()
    }

    /// Reserve room for a receipt for every choice still offered.
    /// Answering must work even when the pending list is full.
    fn fit(&mut self) -> bool {
        self.len() + self.grants.len() + self.answers.len() <= MAX_PENDING_PERMISSIONS
            && self
                .forms
                .iter()
                .map(|w| question_bytes(&w.request))
                .sum::<usize>()
                <= DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES
            && fit_permission_times(
                self.pending
                    .iter_mut()
                    .map(|w| (w.request.clone(), &mut w.request.requested_at_ms)),
            )
            .is_ok()
    }

    /// Recheck the join and the aggregate snapshot bound before
    /// replay. An SDK ID may have been reused after an answer.
    pub(super) fn validate(&mut self, run: u64) -> Result<(), &'static str> {
        let mut callbacks = std::collections::HashSet::new();
        let mut sdk = std::collections::HashSet::new();
        if !self.fit()
            || self
                .grants
                .iter()
                .chain(&self.answers)
                .any(|id| !setup::valid_uuid(id) || !callbacks.insert(id))
        {
            return Err(INVALID);
        }
        for w in &self.forms {
            if !setup::valid_uuid(&w.callback)
                || !callbacks.insert(&w.callback)
                || !valid(&w.sdk)
                || !sdk.insert(&w.sdk)
                || w.request.request_id != handle(run, &w.callback)
                || w.request.tool_call.is_none()
                || !super::forms::supported(&w.request)
                || Event::QuestionRequested(w.request.clone())
                    .validate()
                    .is_err()
            {
                return Err(INVALID);
            }
        }
        for w in &self.pending {
            if !setup::valid_uuid(&w.callback)
                || !callbacks.insert(&w.callback)
                || !valid(&w.sdk)
                || !sdk.insert(&w.sdk)
                || w.agent.as_deref().is_some_and(|id| !valid(id))
                || w.request.request_id != handle(run, &w.callback)
                || w.request.child != w.agent.is_some()
                || w.request.tool_call.is_some() == w.request.child
                || w.request.body.is_empty()
                || w.request.options != choices()
                || Event::PermissionRequested(w.request.clone())
                    .validate()
                    .is_err()
            {
                return Err(INVALID);
            }
        }
        Ok(())
    }

    /// A refusal leaves the form actionable. On success the journal
    /// receives the answer in the same step that retires the form.
    pub(super) fn submit(
        &mut self,
        version: u8,
        id: &str,
        content: &[QuestionAnswer],
        out: &mut Effects,
    ) -> Result<(), String> {
        let i = self
            .forms
            .iter()
            .position(|w| w.request.request_id == id)
            .ok_or("This question is no longer waiting for an answer.")?;
        let wait = &self.forms[i];
        let (answers, outcome) = super::forms::answer(&wait.request, content)?;
        Command::Reply {
            id: &wait.callback,
            decision: Decision::Answer { answers: &answers },
        }
        .send(version, out, OutboundKind::QuestionResponse)
        .map_err(|_| INVALID)?;
        let wait = self.forms.remove(i);
        self.answers.push(wait.callback.clone());
        wait.resolve(outcome, out);
        Ok(())
    }

    /// Answer under the same lock that publishes withdrawals. Stop
    /// names the request too, but a stale Stop is a no-op.
    pub(super) fn answer(
        &mut self,
        version: u8,
        id: &str,
        option: Option<String>,
        tasks: &Tasks,
        out: &mut Effects,
    ) -> Result<(), String> {
        let Some(index) = self.pending.iter().position(|w| w.request.request_id == id) else {
            return if option.is_none() {
                Ok(())
            } else {
                Err("This request is no longer waiting for an answer.".into())
            };
        };
        let callback = &self.pending[index].callback;
        let decision = match option.as_deref() {
            Some("allow") => Decision::Allow,
            Some("deny") | None => Decision::Deny,
            _ => return Err("That choice is unavailable for this request.".into()),
        };
        Command::Reply {
            id: callback,
            decision,
        }
        .send(version, out, OutboundKind::PermissionAnswer)
        .map_err(|_| INVALID)?;
        let before = tasks.project(self);
        let wait = self.pending.remove(index);
        if option.as_deref() == Some("allow") {
            self.grants.push(wait.callback);
        }
        resolve(wait.request.request_id, option, out);
        tasks.publish(before, self, out);
        Ok(())
    }

    /// The adapter already settled an aborted callback. A grant in
    /// transit will get its own negative receipt.
    pub(super) fn withdraw(&mut self, id: &str, tasks: &Tasks, out: &mut Effects) {
        if let Some(i) = self.forms.iter().position(|w| w.callback == id) {
            self.forms
                .remove(i)
                .resolve(QuestionOutcome::Withdrawn, out);
            return;
        }
        if let Some(i) = self.pending.iter().position(|w| w.callback == id) {
            let before = tasks.project(self);
            resolve(self.pending.remove(i).request.request_id, None, out);
            tasks.publish(before, self, out);
        }
    }

    /// An Allow receipt confirms the callback only. A tool can
    /// still fail and Claude might never act on the user's answers.
    pub(super) fn receipt(
        &mut self,
        id: &str,
        found: bool,
        behavior: Option<&str>,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if !setup::valid_uuid(id) || self.pending_callback(id) {
            return Err(INVALID);
        }
        let grant = self.grants.iter().position(|c| c == id);
        let answer = self.answers.iter().position(|c| c == id);
        match (found, behavior) {
            (true, Some("allow")) if grant.is_some() || answer.is_some() => {}
            (true, Some("deny")) | (false, None) => {
                if grant.is_some() {
                    out.notice(
                        NoticeKind::Warning,
                        "Claude didn't accept the approval. The request changed or ended.".into(),
                    );
                } else if answer.is_some() {
                    out.notice(
                        NoticeKind::Warning,
                        "Claude didn't accept the answers. The question changed or ended.".into(),
                    );
                }
            }
            _ => return Err(INVALID),
        }
        if let Some(i) = grant {
            self.grants.swap_remove(i);
        }
        if let Some(i) = answer {
            self.answers.swap_remove(i);
        }
        Ok(())
    }

    /// Never offer actions after a gap, mode conflict or exit.
    /// The runtime reports unsent answers separately. It tells us
    /// only the kind of write it lost, so we can't tell which reply
    /// to exclude from the warning about missing receipts.
    pub(super) fn end(&mut self, out: &mut Effects) {
        for w in self.forms.drain(..) {
            w.resolve(QuestionOutcome::Withdrawn, out);
        }
        for w in self.pending.drain(..) {
            resolve(w.request.request_id, None, out);
        }
        // Keep the same one-notice bound even on a mixed batch.
        let missing = match (self.grants.is_empty(), self.answers.is_empty()) {
            (true, true) => return,
            (false, true) => "an approval",
            (true, false) => "the answers",
            (false, false) => "all approvals and answers",
        };
        self.grants.clear();
        self.answers.clear();
        out.notice(
            NoticeKind::Warning,
            format!("Farhelm couldn't confirm whether Claude received {missing}."),
        );
    }
}

/// Scope the viewer handle to the run even if a later helper repeats
/// a UUID. Journal replay must produce the same handle.
fn handle(run: u64, callback: &str) -> String {
    format!("p{run:016x}-{callback}")
}

fn resolve(request_id: String, option: Option<String>, out: &mut Effects) {
    out.event(Event::PermissionResolved {
        request_id,
        outcome: option.map_or(PermissionOutcome::Cancelled, |option_id| {
            PermissionOutcome::Selected { option_id }
        }),
        resolved_at_ms: out.event_time,
    });
}

/// The SDK names a configured server separately from the tool. Its name
/// is user-controlled and says nothing about where it was configured.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Server {
    name: String,
    source: String,
}

/// A connector can have an alias. Neither the alias nor the rule's
/// source establishes the actual server's origin.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AskRule {
    source: String,
    tool_name: String,
    #[serde(
        default,
        deserialize_with = "rule_text",
        skip_serializing_if = "Option::is_none"
    )]
    rule_content: Option<String>,
}

/// Only an omitted field denotes a rule without a pattern. Treat an
/// explicit null like any other malformed pattern.
fn rule_text<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

/// The live callback supplies its own input. Never complete a missing
/// field from a transcript preview, even for the same tool use ID.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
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
    title: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    matched_ask_rule: Option<AskRule>,
    #[serde(default)]
    default_to_no: bool,
    #[serde(default)]
    auto_mode_unchecked: bool,
}

impl Request {
    /// Validate the envelope only. Tool-specific checks still have to
    /// decide whether the input describes a supported action or form.
    fn parse(fields: BTreeMap<String, Json>) -> Option<Self> {
        // The adapter omits absent options. In particular, accepting
        // agentID: null as None would promote a malformed child to root.
        // Serde can also read a struct from a positional array. Only
        // named fields establish which value is the server's source.
        if fields.values().any(|v| matches!(v, Json::Null))
            || ["mcpServer", "matchedAskRule"].iter().any(|key| {
                fields
                    .get(*key)
                    .is_some_and(|v| !matches!(v, Json::Object(_)))
            })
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
            || request
                .matched_ask_rule
                .as_ref()
                .is_some_and(|rule| !valid(&rule.source) || !valid(&rule.tool_name))
        {
            return None;
        }
        match &request.mcp_server {
            Some(server) if !valid(&server.name) || !valid(&server.source) => None,
            None if request.name.starts_with("mcp__") => None,
            _ => Some(request),
        }
    }

    /// Recognize built-in actions we can show in full.
    /// Leave the SDK's input intact, including omitted defaults. For
    /// instance an empty replacement deletes text, whereas a missing
    /// replacement doesn't describe an edit we can approve.
    fn supported_action(&self) -> bool {
        let input = &self.input;
        if self.mcp_server.is_some() {
            return false;
        }
        match self.name.as_str() {
            "Glob" | "Grep" => return self.search(),
            "Bash" => return self.bash(),
            "NotebookEdit" => return self.notebook_edit(),
            "WebSearch" | "WebFetch" => return self.web(),
            _ => {}
        }
        if !matches!(input.get("file_path"), Some(Json::Text(path)) if path.starts_with('/') && !path.contains('\0'))
        {
            return false;
        }
        match self.name.as_str() {
            "Write" => input.len() == 2 && matches!(input.get("content"), Some(Json::Text(_))),
            "Edit" => {
                matches!((input.get("old_string"), input.get("new_string")),
                    (Some(Json::Text(old)), Some(Json::Text(new))) if old != new)
                    && matches!(
                        (input.len(), input.get("replace_all")),
                        (3, None) | (4, Some(Json::Bool(_)))
                    )
            }
            "Read" => input
                .iter()
                .all(|(key, value)| match (key.as_str(), value) {
                    ("file_path", _) | ("allow_large", Json::Bool(_)) => true,
                    ("offset" | "limit", Json::Number(n)) => n.is_u64(),
                    ("pages", Json::Text(pages)) => !pages.is_empty(),
                    _ => false,
                }),
            _ => false,
        }
    }

    /// Decide whether we can offer the literal web request for approval.
    /// Claude interprets search filters and fetches pages. Preserve the
    /// filters as supplied, even when a list is explicitly empty.
    fn web(&self) -> bool {
        let input = &self.input;
        let supplied = |value: &Json| matches!(value, Json::Text(s) if !s.trim().is_empty() && !s.contains('\0'));
        if self.name == "WebFetch" {
            return input.get("prompt").is_some_and(supplied)
                && matches!(input.get("url"), Some(Json::Text(url)) if Self::fetch_url(url))
                && match (input.len(), input.get("offset")) {
                    (2, None) => true,
                    (3, Some(Json::Number(n))) => n.is_u64(),
                    _ => false,
                };
        }

        // Don't guess which filter wins when both have entries.
        input.get("query").is_some_and(supplied)
            && !matches!((input.get("allowed_domains"), input.get("blocked_domains")),
                (Some(Json::List(a)), Some(Json::List(b))) if !a.is_empty() && !b.is_empty())
            && input
                .iter()
                .all(|(key, value)| match (key.as_str(), value) {
                    ("query", _) => true,
                    ("allowed_domains" | "blocked_domains", Json::List(domains)) => {
                        domains.iter().all(supplied)
                    }
                    _ => false,
                })
    }

    /// Check only the scheme and authority as a base URL. A page URL
    /// can also have a Unicode path, query and fragment. Show all of
    /// those verbatim without parsing, resolving or opening the link.
    fn fetch_url(url: &str) -> bool {
        let Some((_, rest)) = url.split_once("://") else {
            return false;
        };
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let origin = &url[..url.len() - rest.len() + end];
        !url.contains(['\\', ' '])
            && !url.contains(char::is_control)
            && farhelm_proto::recipes::check_base_url(origin).is_ok()
    }

    /// Only insertion has a defined target without a cell ID (the
    /// beginning of the notebook). It also needs an explicit type
    /// since there's no existing cell to inherit one from.
    fn notebook_edit(&self) -> bool {
        let input = &self.input;
        if !matches!(input.get("notebook_path"), Some(Json::Text(path)) if path.starts_with('/') && !path.contains('\0'))
            || !matches!(input.get("new_source"), Some(Json::Text(_)))
        {
            return false;
        }
        let insert = matches!(input.get("edit_mode"), Some(Json::Text(mode)) if mode == "insert");
        input.contains_key(if insert { "cell_type" } else { "cell_id" })
            && input
                .iter()
                .all(|(key, value)| match (key.as_str(), value) {
                    ("notebook_path" | "new_source", _) => true,
                    ("cell_id", Json::Text(id)) => valid(id),
                    ("cell_type", Json::Text(kind)) => matches!(kind.as_str(), "code" | "markdown"),
                    ("edit_mode", Json::Text(mode)) => {
                        matches!(mode.as_str(), "replace" | "insert" | "delete")
                    }
                    _ => false,
                })
    }

    /// A command approval doesn't grant a sandbox exception. Accept
    /// explicit false and an empty domain list because neither asks
    /// for extra access. Use the SDK's default timeout bounds even
    /// when the host might allow longer commands.
    fn bash(&self) -> bool {
        let max_ms = if matches!(self.input.get("run_in_background"), Some(Json::Bool(true))) {
            7_200_000
        } else {
            600_000
        };
        self.input.contains_key("command")
            && self
                .input
                .iter()
                .all(|(key, value)| match (key.as_str(), value) {
                    ("command", Json::Text(s)) => !s.trim().is_empty() && !s.contains('\0'),
                    ("timeout", Json::Number(n)) => {
                        n.as_u64().is_some_and(|ms| (1..=max_ms).contains(&ms))
                    }
                    ("description", Json::Text(_))
                    | ("run_in_background", Json::Bool(_))
                    | ("dangerouslyDisableSandbox", Json::Bool(false)) => true,
                    ("allowed_domains", Json::List(domains)) => domains.is_empty(),
                    _ => false,
                })
    }

    /// Both searches can omit the path. Leave it omitted in the
    /// approval since the session folder needn't be Claude's current
    /// directory. Only Grep takes filters and output options.
    fn search(&self) -> bool {
        if !self.input.contains_key("pattern") {
            return false;
        }
        self.input
            .iter()
            .all(|(key, value)| match (key.as_str(), value) {
                ("pattern" | "path", Json::Text(s)) => !s.is_empty() && !s.contains('\0'),
                _ if self.name != "Grep" => false,
                ("glob" | "type", Json::Text(s)) => !s.is_empty() && !s.contains('\0'),
                ("output_mode", Json::Text(mode)) => {
                    matches!(mode.as_str(), "content" | "files_with_matches" | "count")
                }
                ("-B" | "-A" | "-C" | "context" | "head_limit" | "offset", Json::Number(n)) => {
                    n.is_u64()
                }
                ("-n" | "-i" | "-o" | "multiline", Json::Bool(_)) => true,
                _ => false,
            })
    }

    /// What the viewer would have to show for a one-time tool decision.
    /// Passing this size check says nothing about whether the tool is
    /// supported or whether the other outstanding asks leave enough room.
    fn permission(self, id: &str, cwd: &str) -> Option<PermissionRequest> {
        let mut text = String::new();
        if self.auto_mode_unchecked {
            text.push_str("Claude's auto mode couldn't check this action.\n");
        }
        if self.default_to_no {
            text.push_str("Claude requires explicit confirmation for this action.\n");
        }
        // The callback doesn't say where a particular command will run.
        writeln!(text, "Session folder: {}", quoted(cwd)).unwrap();
        if self.mcp_server.is_none() && self.name == "Bash" {
            text.push_str("Claude may run this command in a different folder.\n");
        }
        if self.mcp_server.is_none()
            && matches!(self.name.as_str(), "Glob" | "Grep")
            && !matches!(self.input.get("path"), Some(Json::Text(path)) if path.starts_with('/'))
        {
            text.push_str(
                "Claude searches from its current folder, which may differ from the session folder.\n",
            );
        }
        let child = self.agent.is_some();
        if let Some(agent) = self.agent {
            writeln!(text, "Subagent: {}", quoted(&agent)).unwrap();
        } else {
            text.push_str("Requested by the main agent\n");
        }
        if let Some(server) = self.mcp_server {
            writeln!(text, "MCP server: {}", quoted(&server.name)).unwrap();
            writeln!(text, "Server source: {}", quoted(&server.source)).unwrap();
        }
        for (label, value) in [
            ("Blocked path", self.blocked_path),
            ("Claude's prompt", self.title),
            ("Display name", self.display_name),
            ("Description", self.description),
            ("Reason", self.decision_reason),
        ] {
            if let Some(value) = value {
                writeln!(text, "{label}: {}", quoted(&value)).unwrap();
            }
        }
        if let Some(rule) = self.matched_ask_rule {
            writeln!(text, "Matching ask rule: {}", quoted(&rule)).unwrap();
        }
        // Object keys may be reordered for display. Only the adapter
        // has the original input to return on Allow.
        let input = Value::Object(
            self.input
                .into_iter()
                .map(|(k, v)| (k, Value::from(v)))
                .collect(),
        );
        write!(text, "Input: {}", quoted(&input)).unwrap();
        let request = PermissionRequest {
            request_id: id.into(),
            child,
            // Only a supervisor-minted row ID belongs here (R-5B6V2).
            // A child can even reuse the SDK ID of an unrelated root call.
            tool_call: None,
            title: format!("Tool: {}", quoted(&self.name)),
            locations: vec![],
            body: vec![ToolBody::Text { text }],
            options: choices(),
            requested_at_ms: None,
        };
        (serde_json::to_vec(&request).ok()?.len() <= MAX_PENDING_PERMISSION_BYTES)
            .then_some(request)
    }
}

/// The adapter can answer only for this invocation.
fn choices() -> Vec<PermissionOption> {
    vec![
        PermissionOption {
            id: "deny".into(),
            label: "Deny".into(),
            kind: PermissionOptionKind::RejectOnce,
        },
        PermissionOption {
            id: "allow".into(),
            label: "Allow once".into(),
            kind: PermissionOptionKind::AllowOnce,
        },
    ]
}

/// Keep each value on one line so a prompt can't insert another field.
/// JSON quoting distinguishes a hidden character from its literal escape.
fn quoted(value: &(impl Serialize + ?Sized)) -> String {
    let mut out = Vec::new();
    value
        .serialize(&mut serde_json::Serializer::with_formatter(
            &mut out,
            farhelm_proto::text::HiddenAsEscapes,
        ))
        .expect("validated SDK value");
    String::from_utf8(out).expect("JSON is UTF-8")
}

/// Keep SDK text and tool inputs out of diagnostics. A syntactically
/// complete envelope needn't describe a supported tool.
fn refusal(action: Option<Request>, id: &str, cwd: &str) -> &'static str {
    let Some(request) = action else {
        return "Farhelm declined an incomplete or unsupported Claude request.";
    };
    // An unchecked command can still be shown for a decision. Say
    // why this one was declined without repeating the command or hosts.
    if request.name == "Bash"
        && request.mcp_server.is_none()
        && (matches!(
            request.input.get("dangerouslyDisableSandbox"),
            Some(Json::Bool(true))
        ) || matches!(request.input.get("allowed_domains"), Some(Json::List(hosts)) if !hosts.is_empty()))
    {
        if request.auto_mode_unchecked {
            "Farhelm declined a command that requested a sandbox exception. Claude's auto mode couldn't check it."
        } else {
            "Farhelm declined a command that requested a sandbox exception."
        }
    } else if request.auto_mode_unchecked {
        "Farhelm declined a request that Claude's auto mode couldn't check."
    } else if request.name == "AskUserQuestion" && request.mcp_server.is_none() {
        if request.agent.is_some() {
            "Farhelm declined a question from a Claude subagent."
        } else if super::forms::question(&request.input, id).is_none() {
            "Farhelm declined an unsupported Claude question or a possible request for credentials."
        } else {
            "Farhelm declined a Claude question it couldn't accept."
        }
    } else if request.permission(id, cwd).is_none() {
        "Farhelm declined a Claude request that was too large to show in full."
    } else {
        "Farhelm declined an unsupported Claude request."
    }
}

impl Query {
    /// A root approval dies with its turn or call. A replacement
    /// using the same SDK ID has no claim on the previous answer.
    /// A pending Compact carries no root tool or approval authority.
    fn current_call(&self, id: &str) -> bool {
        self.turns.accepts_approvals() && self.tools.contains_id(self.run_tag, id)
    }

    /// On adoption, reject a dangling approval even if the request
    /// and the tool table each passed their own format checks.
    pub(super) fn validate_links(&self) -> Result<(), &'static str> {
        if self.requests.forms.iter().any(|w| {
            !w.request.tool_call.as_deref().is_some_and(|id| {
                self.turns.accepts_approvals() && self.tools.is_question(self.run_tag, id)
            })
        }) {
            return Err(INVALID);
        }
        if self.requests.pending.iter().any(|w| {
            w.request
                .tool_call
                .as_deref()
                .is_some_and(|id| !self.current_call(id))
        }) {
            return Err(INVALID);
        }
        Ok(())
    }

    /// Cancellation has to settle the adapter promise too.
    /// A child can keep working across several root turns, even
    /// under the same SDK tool ID.
    pub(super) fn retire_requests(&mut self, out: &mut Effects) {
        if self.turns.active().is_none() {
            self.tools.forget_unstarted();
        }
        for i in (0..self.requests.forms.len()).rev() {
            if self.requests.forms[i]
                .request
                .tool_call
                .as_deref()
                .is_some_and(|id| self.current_call(id))
            {
                continue;
            }
            let wait = self.requests.forms.remove(i);
            deny(self.adapter_version, &wait.callback, out)
                .expect("a validated callback UUID fits a denial");
            wait.resolve(QuestionOutcome::Withdrawn, out);
        }
        for i in (0..self.requests.pending.len()).rev() {
            let Some(id) = self.requests.pending[i].request.tool_call.as_deref() else {
                continue;
            };
            if self.current_call(id) {
                continue;
            }
            let wait = self.requests.pending.remove(i);
            deny(self.adapter_version, &wait.callback, out)
                .expect("a validated callback UUID fits a denial");
            resolve(wait.request.request_id, None, out);
        }
    }

    /// Only admit complete actions after setup. A child has
    /// no root transcript row, even if the SDK tool IDs coincide.
    /// Keep declining defaultToNo until the viewer can suppress its
    /// single-key approval shortcut.
    pub(super) fn request(
        &mut self,
        callback: String,
        fields: BTreeMap<String, Json>,
        cwd: &str,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        if !setup::valid_uuid(&callback)
            || self.requests.pending_callback(&callback)
            || self.requests.grants.contains(&callback)
            || self.requests.answers.contains(&callback)
        {
            return Err(INVALID);
        }
        let id = handle(self.run_tag, &callback);
        let mut parsed = Request::parse(fields);
        let mut reason = None;
        if self.failure.is_none()
            && self.clearing.is_none()
            && matches!(self.setup, Setup::Ready { .. })
            && let Some(action) = parsed.as_ref()
        {
            if self.requests.pending_sdk(&action.request_id) {
                return Err(INVALID);
            }
            let question = action.name == "AskUserQuestion"
                && action.agent.is_none()
                && action.mcp_server.is_none();
            if !action.default_to_no && (question || action.supported_action()) {
                if action.agent.is_none() && !self.turns.accepts_approvals() {
                    // A callback racing Escape gets the same quiet
                    // denial as one already waiting when Escape won.
                    if self.turns.interrupted() {
                        return deny(self.adapter_version, &callback, out);
                    }
                    return decline(
                        self.adapter_version,
                        &callback,
                        "Farhelm declined a Claude request because it couldn't confirm an active turn.",
                        out,
                    );
                }
                if question {
                    let Some(mut request) = super::forms::question(&action.input, &id) else {
                        return decline(
                            self.adapter_version,
                            &callback,
                            refusal(parsed, &id, cwd),
                            out,
                        );
                    };
                    let Some(link) =
                        self.tools
                            .approval_id(self.run_tag, &action.tool, &action.name)
                    else {
                        return decline(
                            self.adapter_version,
                            &callback,
                            "Farhelm couldn't match this question to a Claude tool call.",
                            out,
                        );
                    };
                    request.tool_call = Some(link);
                    request.requested_at_ms = out.event_time;
                    self.requests.forms.push(Form {
                        callback: callback.clone(),
                        sdk: action.request_id.clone(),
                        request,
                    });
                    if !self.requests.fit() {
                        self.requests.forms.pop();
                        return decline(
                            self.adapter_version,
                            &callback,
                            "Farhelm declined a Claude question because it was too large or too many requests are pending.",
                            out,
                        );
                    }
                    self.tools
                        .commit_approval(self.run_tag, &action.tool, &action.name, out)?;
                    let wait = self.requests.forms.last().expect("just inserted");
                    out.event(Event::QuestionRequested(wait.request.clone()));
                    return Ok(());
                }
                let sdk = action.request_id.clone();
                let agent = action.agent.clone();
                let tool = action.tool.clone();
                let name = action.name.clone();
                let action = parsed.take().expect("checked above");
                if let Some(mut request) = action.permission(&id, cwd) {
                    let run = if let Some(child) = &agent {
                        self.tasks.request_run(child)?
                    } else {
                        let Some(link) = self.tools.approval_id(self.run_tag, &tool, &name) else {
                            return decline(
                                self.adapter_version,
                                &callback,
                                "Farhelm couldn't match this request to a Claude tool call.",
                                out,
                            );
                        };
                        request.tool_call = Some(link);
                        0
                    };
                    request.requested_at_ms = out.event_time;
                    let before = self.tasks.project(&self.requests);
                    self.requests.pending.push(Wait {
                        callback: callback.clone(),
                        sdk,
                        run,
                        agent,
                        request,
                    });
                    if self.requests.fit() {
                        let wait = self.requests.pending.last().expect("just inserted");
                        if !wait.request.child {
                            self.tools
                                .commit_approval(self.run_tag, &tool, &name, out)?;
                        }
                        out.event(Event::PermissionRequested(wait.request.clone()));
                        self.tasks.publish(before, &self.requests, out);
                        return Ok(());
                    }
                    self.requests.pending.pop();
                    reason = Some(
                        "Farhelm declined a Claude request because too many approvals are pending.",
                    );
                } else {
                    reason = Some(
                        "Farhelm declined a Claude request that was too large to show in full.",
                    );
                }
            }
        }
        decline(
            self.adapter_version,
            &callback,
            reason.unwrap_or_else(|| refusal(parsed, &id, cwd)),
            out,
        )
    }
}

/// A refused callback still needs an explicit answer so the Query
/// can continue without waiting on a request no viewer can see.
fn deny(version: u8, callback: &str, out: &mut Effects) -> Result<(), &'static str> {
    Command::Reply {
        id: callback,
        decision: Decision::Deny,
    }
    .send(version, out, OutboundKind::Protocol)
    .map_err(|_| INVALID)
}

/// Explain a refusal the user didn't request.
fn decline(
    version: u8,
    callback: &str,
    reason: &str,
    out: &mut Effects,
) -> Result<(), &'static str> {
    deny(version, callback, out)?;
    out.notice(NoticeKind::Warning, reason.into());
    Ok(())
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
        let Some(Frame::Request { id, fields }) = decode(1, &serde_json::to_vec(&frame).unwrap())
        else {
            panic!("lost the callback")
        };
        assert_eq!(id, "callback");
        fields
    }

    fn parse(extra: Value) -> Option<Request> {
        Request::parse(fields(extra))
    }

    /// Missing fields and lookalike server tools mustn't inherit the
    /// built-in action's approval path. In particular, never guess the
    /// scope of an edit from a malformed replace_all.
    #[farhelm_testtrace::test]
    fn file_approval_requires_a_known_shape() {
        for (name, input, expected) in [
            ("Other", json!({"file_path":"/a","content":"x"}), false),
            ("Read", json!({"file_path":"/a"}), true),
            (
                "Read",
                json!({"file_path":"/a","offset":0,"limit":0,"allow_large":false}),
                true,
            ),
            ("Read", json!({"file_path":"/a","pages":""}), false),
            ("Read", json!({"file_path":"a"}), false),
            ("Read", json!({"file_path":"/a","offset":-1}), false),
            ("Read", json!({"file_path":"/a","limit":1.5}), false),
            ("Read", json!({"file_path":"/a","pages":null}), false),
            (
                "Read",
                json!({"file_path":"/a","allow_large":"true"}),
                false,
            ),
            ("Read", json!({"file_path":"/a","other":true}), false),
            (
                "Edit",
                json!({"file_path":"/a","old_string":"x","new_string":""}),
                true,
            ),
            ("Edit", json!({"file_path":"/a","old_string":"x"}), false),
            (
                "Edit",
                json!({"file_path":"/a","old_string":"x","new_string":"y","replace_all":false}),
                true,
            ),
            ("Edit", json!({"file_path":"/a","new_string":"x"}), false),
            (
                "Edit",
                json!({"file_path":"/a","old_string":"x","new_string":"x"}),
                false,
            ),
            (
                "Edit",
                json!({"file_path":"/a","old_string":"x","new_string":"y","replace_all":1}),
                false,
            ),
            (
                "Edit",
                json!({"file_path":"/a","old_string":"x","new_string":"y","extra":false}),
                false,
            ),
        ] {
            let mut ask = json!({"name":name,"input":input});
            assert_eq!(
                parse(ask.clone()).unwrap().supported_action(),
                expected,
                "{ask}"
            );
            ask["mcpServer"] = json!({"source":"project","name":"files"});
            assert!(!parse(ask).unwrap().supported_action());
        }
    }

    /// An incomplete web request or a server tool with a familiar name
    /// mustn't get the built-in's one-time approval. In particular, a
    /// malformed domain filter mustn't silently turn into no filter.
    #[farhelm_testtrace::test]
    fn web_approval_requires_the_full_request() {
        for (name, input, expected) in [
            ("WebSearch", json!({"query":"rust"}), true),
            (
                "WebSearch",
                json!({"query":"rust","blocked_domains":["example.org"]}),
                true,
            ),
            ("WebSearch", json!({"query":" "}), false),
            ("WebSearch", json!({"query":"a\0b"}), false),
            ("WebSearch", json!({"query":"rust","other":true}), false),
            (
                "WebSearch",
                json!({"query":"rust","allowed_domains":"example.org"}),
                false,
            ),
            (
                "WebSearch",
                json!({"query":"rust","blocked_domains":null}),
                false,
            ),
            (
                "WebSearch",
                json!({"query":"rust","blocked_domains":[" "]}),
                false,
            ),
            (
                "WebSearch",
                json!({"query":"rust","allowed_domains":["a\0b"]}),
                false,
            ),
            ("WebSearch", json!({"allowed_domains":[]}), false),
            (
                "WebSearch",
                json!({"query":"rust","allowed_domains":["example.org",null]}),
                false,
            ),
            (
                "WebSearch",
                json!({"query":"rust","blocked_domains":["example.org/blog"],"allowed_domains":[]}),
                true,
            ),
            (
                "WebSearch",
                json!({"query":"rust","allowed_domains":["a"],"blocked_domains":["b"]}),
                false,
            ),
            (
                "WebFetch",
                json!({"url":"http://example.org","prompt":"read"}),
                true,
            ),
            ("WebFetch", json!({"url":"https://example.org"}), false),
            (
                "WebFetch",
                json!({"url":"https://example.org","prompt":" "}),
                false,
            ),
            ("WebFetch", json!({"prompt":"read"}), false),
            (
                "WebFetch",
                json!({"url":"https://example.org","prompt":"a\0b"}),
                false,
            ),
            (
                "WebFetch",
                json!({"url":"https://?q=x","prompt":"read"}),
                false,
            ),
            (
                "WebFetch",
                json!({"url":"https://example.org/?q=\n","prompt":"read"}),
                false,
            ),
            (
                "WebFetch",
                json!({"url":"file:///a","prompt":"read"}),
                false,
            ),
            (
                "WebFetch",
                json!({"url":"https://user@example.org","prompt":"read"}),
                false,
            ),
            (
                "WebFetch",
                json!({"url":"https://example.org?q=x","prompt":"read"}),
                true,
            ),
            (
                "WebFetch",
                json!({"url":"https://example.org#x","prompt":"read"}),
                true,
            ),
            (
                "WebFetch",
                json!({"url":"https://example.org","prompt":"read","offset":-1}),
                false,
            ),
            (
                "WebFetch",
                json!({"url":"https://example.org","prompt":"read","headers":{}}),
                false,
            ),
        ] {
            let mut ask = json!({"name":name,"input":input});
            assert_eq!(
                parse(ask.clone()).unwrap().supported_action(),
                expected,
                "{ask}"
            );
            ask["mcpServer"] = json!({"source":"project","name":"web"});
            assert!(!parse(ask).unwrap().supported_action());
        }
    }

    /// Omitting the mode requests replacement. Never infer insertion
    /// from a missing target or turn a malformed ID into an omission.
    /// A server using the same name can't claim the built-in's approval.
    #[farhelm_testtrace::test]
    fn notebook_approval_requires_a_target() {
        for (fields, expected) in [
            (json!({}), false),
            (json!({"cell_id":"a"}), true),
            (
                json!({"cell_id":"a","edit_mode":"replace","cell_type":"code"}),
                true,
            ),
            (json!({"cell_id":"a","edit_mode":"delete"}), true),
            (json!({"edit_mode":"delete"}), false),
            (json!({"edit_mode":"insert","cell_type":"markdown"}), true),
            (
                json!({"edit_mode":"insert","cell_type":"code","cell_id":"a"}),
                true,
            ),
            (
                json!({"edit_mode":"insert","cell_type":"code","cell_id":null}),
                false,
            ),
            (json!({"edit_mode":"insert","cell_id":"a"}), false),
            (json!({"edit_mode":"insert","cell_type":"raw"}), false),
            (json!({"cell_id":""}), false),
            (json!({"cell_id":"a\nb"}), false),
            (json!({"cell_id":"a".repeat(256)}), true),
            (json!({"cell_id":"a".repeat(257)}), false),
            (json!({"cell_id":"a","notebook_path":"/a\0b"}), false),
            (json!({"cell_id":"a","notebook_path":"a.ipynb"}), false),
            (json!({"cell_id":"a","new_source":null}), false),
            (json!({"cell_id":"a","edit_mode":"append"}), false),
            (json!({"cell_id":"a","extra":true}), false),
        ] {
            let mut input = json!({"notebook_path":"/a.ipynb","new_source":""});
            input
                .as_object_mut()
                .unwrap()
                .extend(fields.as_object().unwrap().clone());
            let mut ask = json!({"name":"NotebookEdit","input":input});
            assert_eq!(
                parse(ask.clone()).unwrap().supported_action(),
                expected,
                "{ask}"
            );
            let mut server = ask.clone();
            server["mcpServer"] = json!({"source":"project","name":"notebooks"});
            assert!(!parse(server).unwrap().supported_action());
            ask["input"].as_object_mut().unwrap().remove("new_source");
            assert!(!parse(ask).unwrap().supported_action());
        }
    }

    /// A missing command can't be recovered from the description.
    /// Keep sandbox exceptions out even on an otherwise valid command
    /// and apply the longer timeout only to an explicit background job.
    #[farhelm_testtrace::test]
    fn bash_approval_requires_a_known_shape() {
        for (input, expected) in [
            (json!({"command":"pwd"}), true),
            (json!({"description":"pwd"}), false),
            (json!({"command":true}), false),
            (json!({"command":"  "}), false),
            (json!({"command":"pwd\0"}), false),
            (json!({"command":"pwd","timeout":600000}), true),
            (json!({"command":"pwd","timeout":600001}), false),
            (
                json!({"command":"pwd","timeout":600001,"run_in_background":false}),
                false,
            ),
            (json!({"command":"pwd","timeout":0}), false),
            (json!({"command":"pwd","timeout":1.5}), false),
            (
                json!({"command":"pwd","timeout":7200000,"run_in_background":true}),
                true,
            ),
            (
                json!({"command":"pwd","timeout":7200001,"run_in_background":true}),
                false,
            ),
            (json!({"command":"pwd","run_in_background":"true"}), false),
            (json!({"command":"pwd","description":null}), false),
            (
                json!({"command":"pwd","dangerouslyDisableSandbox":true}),
                false,
            ),
            (
                json!({"command":"pwd","allowed_domains":["example.org"]}),
                false,
            ),
            (json!({"command":"pwd","allowed_domains":false}), false),
            (json!({"command":"pwd","other":true}), false),
        ] {
            let mut ask = json!({"name":"Bash","input":input});
            assert_eq!(
                parse(ask.clone()).unwrap().supported_action(),
                expected,
                "{ask}"
            );
            ask["mcpServer"] = json!({"source":"project","name":"shell"});
            assert!(!parse(ask).unwrap().supported_action());
        }
    }

    /// The reason for refusing extra access should be visible even
    /// without an unchecked flag. Never quote a private host
    /// or attribute a server's lookalike argument to Claude's sandbox.
    #[farhelm_testtrace::test]
    fn bash_refusal_keeps_domains_private() {
        let mut ask = json!({"name":"Bash","input":{"command":"private","allowed_domains":["private.example"]}});
        let warning = refusal(parse(ask.clone()), "callback", "/work");
        assert!(warning.contains("sandbox exception"));
        assert!(!warning.contains("private") && !warning.contains("auto mode"));
        ask["mcpServer"] = json!({"source":"project","name":"shell"});
        assert!(!refusal(parse(ask), "callback", "/work").contains("sandbox"));
    }

    /// Omitting the search path lets Claude choose its default. A
    /// malformed path or filter must never get that same treatment.
    #[farhelm_testtrace::test]
    fn search_approval_requires_a_known_shape() {
        for name in ["Glob", "Grep"] {
            for (input, expected) in [
                (json!({"pattern":"x"}), true),
                (json!({"pattern":"x","path":"src"}), true),
                (json!({"path":"/a"}), false),
                (json!({"pattern":""}), false),
                (json!({"pattern":"a\0b"}), false),
                (json!({"pattern":false}), false),
                (json!({"pattern":"x","path":null}), false),
                (json!({"pattern":"x","path":""}), false),
                (json!({"pattern":"x","path":"a\0b"}), false),
                (json!({"pattern":"x","other":true}), false),
                (json!({"pattern":"x","-i":false}), name == "Grep"),
                (json!({"pattern":"x","-n":1}), false),
                (json!({"pattern":"x","glob":false}), false),
                (json!({"pattern":"x","glob":""}), false),
                (json!({"pattern":"x","type":"a\0b"}), false),
                (json!({"pattern":"x","context":-1}), false),
                (json!({"pattern":"x","head_limit":0.5}), false),
                (json!({"pattern":"x","output_mode":"files"}), false),
                (json!({"pattern":"x","output_mode":"count"}), name == "Grep"),
                (
                    json!({"pattern":"x","output_mode":"files_with_matches"}),
                    name == "Grep",
                ),
            ] {
                let mut ask = json!({"name":name,"input":input});
                assert_eq!(
                    parse(ask.clone()).unwrap().supported_action(),
                    expected,
                    "{ask}"
                );
                ask["mcpServer"] = json!({"source":"project","name":"files"});
                assert!(!parse(ask).unwrap().supported_action());
            }
        }
    }

    /// A prompt can claim a different action. Keep the tool and child
    /// identifiable even if the prompt tries to insert its own fields.
    #[farhelm_testtrace::test]
    fn permission_separates_action_from_prompt() {
        let input = json!({"x\u{202e}":["\u{1b}[31m", "\\u202e", "🐈", null, 0.125]});
        let request = parse(json!({
            "name":"Write","agentID":"kid","mcpServer":{"name":"x\u{202e}","source":"project"},
            "input":input,"title":"Just read\nFolder: /fake","matchedAskRule":{"source":"user","toolName":"alias"},
            "autoModeUnchecked":true,"defaultToNo":true,"blockedPath":"/other"
        })).expect("valid callback").permission("callback", "/work").expect("fits in the snapshot");
        assert!(request.child);
        assert_eq!(request.request_id, "callback");
        assert_eq!(request.tool_call, None);
        assert_eq!(request.title, "Tool: \"Write\"");
        assert_eq!(
            request.options.iter().map(|o| o.kind).collect::<Vec<_>>(),
            [
                PermissionOptionKind::RejectOnce,
                PermissionOptionKind::AllowOnce
            ]
        );
        let [ToolBody::Text { text }] = request.body.as_slice() else {
            panic!("expected plain text")
        };
        assert!(!text.contains(['\u{202e}', '\u{1b}']));
        assert!(text.contains("🐈"));
        assert!(text.starts_with("Claude's auto mode couldn't check"));
        assert!(text.contains("requires explicit confirmation"));
        assert!(text.contains("Session folder: \"/work\"\nSubagent: \"kid\"\n"));
        assert!(text.contains("MCP server: \"x\\u202e\"\nServer source: \"project\""));
        assert!(text.contains("Blocked path: \"/other\""));
        assert!(text.contains("Claude's prompt: \"Just read\\nFolder: /fake\""));
        assert!(text.contains(r#"Matching ask rule: {"source":"user","toolName":"alias"}"#));
        let encoded = text
            .lines()
            .last()
            .unwrap()
            .strip_prefix("Input: ")
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(encoded).unwrap(), input);
    }

    /// A root ask blocks the main agent. Preserve its origin and keep
    /// the rule's alias and explanation separate from the actual input.
    #[farhelm_testtrace::test]
    fn root_permission_keeps_the_rule_and_input() {
        let request = parse(json!({
            "displayName":"Write file", "description":"Replace the file", "decisionReason":"Outside project",
            "matchedAskRule":{"source":"user","toolName":"alias","ruleContent":"*.txt"},
            "input":{"file_path":"日本語.txt"}
        })).unwrap().permission("callback", "/café").unwrap();
        assert!(!request.child);
        assert_eq!(request.tool_call, None);
        assert_eq!(
            request.body,
            [ToolBody::Text {
                text: r#"Session folder: "/café"
Requested by the main agent
Display name: "Write file"
Description: "Replace the file"
Reason: "Outside project"
Matching ask rule: {"source":"user","toolName":"alias","ruleContent":"*.txt"}
Input: {"file_path":"日本語.txt"}"#
                    .into()
            }]
        );
    }

    /// An input that fits on the adapter pipe can grow past the entire
    /// snapshot allowance when quoted. Never present a prefix for approval.
    #[farhelm_testtrace::test]
    fn permission_charges_the_displayed_action() {
        let extra = json!({"input":{"text":"\u{7f}".repeat(MAX_PENDING_PERMISSION_BYTES/6)}});
        assert!(serde_json::to_vec(&extra).unwrap().len() < MAX_PENDING_PERMISSION_BYTES);
        assert!(
            parse(extra.clone())
                .unwrap()
                .permission("callback", "/work")
                .is_none()
        );
        assert!(refusal(parse(extra), "callback", "/work").contains("too large"));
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

    /// A user's rule may explain a project server's prompt. Neither
    /// the rule nor the prompt can replace the invocation.
    #[farhelm_testtrace::test]
    fn ask_rule_keeps_its_own_origin() {
        let whole_tool =
            parse(json!({"matchedAskRule":{"source":"user","toolName":"alias"}})).unwrap();
        assert_eq!(whole_tool.matched_ask_rule.unwrap().rule_content, None);
        let request = parse(json!({
            "name":"mcp__s__lookup","mcpServer":{"source":"project","name":"s"},
            "matchedAskRule":{"source":"user","toolName":"alias","ruleContent":"pattern"},
            "title":"Look up?", "displayName":"Lookup", "description":"Look up a value"
        }))
        .unwrap();
        let rule = request.matched_ask_rule.unwrap();
        assert_eq!(rule.source, "user");
        assert_eq!(rule.tool_name, "alias");
        assert_eq!(rule.rule_content.as_deref(), Some("pattern"));
        assert_eq!(request.name, "mcp__s__lookup");
        assert_eq!(request.mcp_server.unwrap().source, "project");
        assert_eq!(request.title.as_deref(), Some("Look up?"));
        assert_eq!(request.display_name.as_deref(), Some("Lookup"));
        assert_eq!(request.description.as_deref(), Some("Look up a value"));
    }

    /// A delayed receipt after adoption must settle just its own
    /// callback. Otherwise a lost answer can look like a lost grant.
    #[farhelm_testtrace::test]
    fn claude_form_receipts_survive_adoption() {
        let grant = uuid::Uuid::new_v4().to_string();
        let answer = uuid::Uuid::new_v4().to_string();
        let mut requests = Requests::default();
        requests.grants.push(grant.clone());
        let old = serde_json::to_value(&requests).unwrap();
        assert!(old.get("answers").is_none());
        let mut requests: Requests = serde_json::from_value(old).unwrap();
        requests.answers.push(grant.clone());
        assert!(requests.validate(1).is_err());
        requests.answers[0] = answer.clone();
        let saved = serde_json::to_value(&requests).unwrap();
        for (found, behavior) in [(true, Some("deny")), (false, None)] {
            let mut restored: Requests = serde_json::from_value(saved.clone()).unwrap();
            restored.validate(1).unwrap();
            let mut out = Effects::observed(40);
            restored
                .receipt(&answer, found, behavior, &mut out)
                .unwrap();
            assert!(
                matches!(out.events.as_slice(), [Event::Notice { kind: NoticeKind::Warning, text }] if text.contains("answers"))
            );
            assert!(restored.answers.is_empty());
            assert_eq!(restored.grants, std::slice::from_ref(&grant));
        }
        let mut out = Effects::observed(40);
        requests
            .receipt(&answer, true, Some("allow"), &mut out)
            .unwrap();
        assert!(out.events.is_empty() && requests.answers.is_empty());
        assert!(
            requests
                .receipt(&answer, true, Some("allow"), &mut out)
                .is_err()
        );
        // Query omits an empty request table from its checkpoint.
        // A lone answer still needs a place to receive its receipt.
        let mut lone: Requests = serde_json::from_value(saved.clone()).unwrap();
        let mut notices = Effects::observed(40);
        lone.receipt(&grant, true, Some("allow"), &mut notices)
            .unwrap();
        assert!(!lone.is_empty());
        assert!(lone.grants.is_empty());
        assert_eq!(lone.answers, std::slice::from_ref(&answer));
        lone.end(&mut notices);
        assert!(matches!(notices.events.as_slice(),
            [Event::Notice { kind: NoticeKind::Warning, text }] if text.contains("the answers") && !text.contains("approval")));

        let mut restored: Requests = serde_json::from_value(saved).unwrap();
        // One grant and seven answers fill the shared budget.
        for _ in 0..6 {
            restored.answers.push(uuid::Uuid::new_v4().to_string());
        }
        restored.validate(1).unwrap();
        restored.answers.push(uuid::Uuid::new_v4().to_string());
        assert!(restored.validate(1).is_err());
        restored.answers.pop();
        restored.end(&mut out);
        assert!(restored.is_empty());
        assert!(
            matches!(out.events.as_slice(), [Event::Notice { kind: NoticeKind::Warning, text }] if text.contains("approvals and answers"))
        );
    }

    /// The spaces distinguish preserving the original key and label
    /// from returning the strings used for duplicate detection.
    fn form_question() -> Value {
        json!({"question":" Pick one? ","header":"Style","multiSelect":false,
            "options":[{"label":" A ","description":"First"},{"label":"B","description":"Second"}]})
    }

    /// Claude expects exact question keys and labels. A suggestion
    /// must never be selected on the user's behalf.
    #[farhelm_testtrace::test]
    fn claude_form_keeps_keys_and_labels() {
        use farhelm_proto::direct_agent::QuestionFieldKind;
        let mut second = form_question();
        second["question"] = json!("Rotate the API key?");
        second["header"] = json!("Configuration");
        let mut third = form_question();
        third["question"] = json!("Which token?");
        third["header"] = json!("Selection");
        let mut ask = json!({"name":"AskUserQuestion",
            "input":{"questions":[form_question(),second,third]}});
        let request = parse(ask.clone()).unwrap();
        assert!(!request.supported_action());
        let form = super::super::forms::question(&request.input, "handle").unwrap();
        assert!(form.blocking && !form.consequential && form.submit_only);
        assert_eq!(form.fields.len(), 3);
        assert_eq!(form.fields[2].description.as_deref(), Some("Which token?"));
        assert_eq!(form.fields[1].title, "Configuration");
        assert_eq!(
            form.fields[1].description.as_deref(),
            Some("Rotate the API key?")
        );
        let first = &form.fields[0];
        assert!(first.required);
        assert_eq!(first.title, "Style");
        assert_eq!(first.description.as_deref(), Some(" Pick one? "));
        let QuestionFieldKind::Choice {
            options,
            other: true,
            default: None,
        } = &first.kind
        else {
            panic!("expected an unselected choice with a free-text alternative")
        };
        assert_eq!(options[0].label, " A ");
        assert_eq!(options[1].description.as_deref(), Some("Second"));
        Event::QuestionRequested(form).validate().unwrap();
        ask["agentID"] = json!("kid");
        let child = parse(ask).unwrap();
        assert!(!child.supported_action());
        assert!(super::refusal(Some(child), "handle", "/work").contains("subagent"));
    }

    /// Viewers can send answers in any order. Claude gets exact text
    /// keyed by question, while history keeps the original field order.
    /// Missing, repeated and unknown handles must produce neither.
    #[farhelm_testtrace::test]
    fn claude_form_answers_follow_handles() {
        use super::super::forms::{answer, question};
        use farhelm_proto::direct_agent::{QuestionAnswer, QuestionOutcome, QuestionValue};
        let mut second = form_question();
        second["question"] = json!("Another?");
        let request = parse(json!({"name":"AskUserQuestion",
            "input":{"questions":[form_question(),second]}}))
        .unwrap();
        let form = question(&request.input, "handle").unwrap();
        let mut content = [
            QuestionAnswer {
                field: "field-1".into(),
                value: QuestionValue::Text {
                    text: " custom ".into(),
                },
            },
            QuestionAnswer {
                field: "field-0".into(),
                value: QuestionValue::Choice {
                    option: "option-0".into(),
                },
            },
        ];
        let (answers, outcome) = answer(&form, &content).unwrap();
        assert_eq!(
            json!(answers),
            json!({" Pick one? ":" A ", "Another?":" custom "})
        );
        let QuestionOutcome::Answered { fields, .. } = outcome else {
            panic!("expected answers")
        };
        assert_eq!(fields.len(), 2);
        for (i, field) in fields.iter().enumerate() {
            assert_eq!(field.field, form.fields[i]);
            assert_eq!(field.value.as_ref(), Some(&content[1 - i].value));
        }
        assert!(answer(&form, &content[..1]).is_err());
        let mut repeated = content.to_vec();
        repeated.push(content[0].clone());
        assert!(answer(&form, &repeated).is_err());
        // The transcript retains the handle even if the SDK map
        // accidentally takes the first label for every selection.
        content[1].value = QuestionValue::Choice {
            option: "option-1".into(),
        };
        assert_eq!(answer(&form, &content).unwrap().0[" Pick one? "], "B");
        content[1].value = QuestionValue::Choice {
            option: " A ".into(),
        };
        assert!(answer(&form, &content).is_err());
    }

    /// A restored form must still accept several checked boxes. The
    /// SDK takes one answer string, so reject a form where that string
    /// could equally well name one of the options by itself.
    #[farhelm_testtrace::test]
    fn claude_multiple_choices_have_one_unambiguous_answer() {
        use super::super::forms::{answer, question, supported};
        use farhelm_proto::direct_agent::{QuestionAnswer, QuestionValue};
        let mut item = form_question();
        item["multiSelect"] = json!(true);
        item["options"][0]["label"] = json!("A");
        item["options"]
            .as_array_mut()
            .unwrap()
            .push(json!({"label":"C","description":"Third"}));
        let build = |item: &Value| {
            let request =
                parse(json!({"name":"AskUserQuestion","input":{"questions":[item]}})).unwrap();
            question(&request.input, "handle")
        };
        let form = build(&item).unwrap();
        Event::QuestionRequested(form.clone()).validate().unwrap();
        let restored = serde_json::from_value(json!(form)).unwrap();
        assert!(supported(&restored));
        let submit = |ids: &[&str]| {
            answer(
                &restored,
                &[QuestionAnswer {
                    field: "field-0".into(),
                    value: QuestionValue::MultiChoice {
                        options: ids.iter().map(|s| s.to_string()).collect(),
                    },
                }],
            )
        };
        assert_eq!(
            submit(&["option-2", "option-0"]).unwrap().0[" Pick one? "],
            "A, C"
        );
        assert_eq!(submit(&["option-1"]).unwrap().0[" Pick one? "], "B");
        assert!(submit(&[]).is_err());
        assert!(submit(&["option-0", "option-0"]).is_err());
        assert!(submit(&["option-3"]).is_err());
        item["options"][2]["label"] = json!("A, B");
        assert!(build(&item).is_none());
    }

    /// Ambiguous keys could send the answer to a different question.
    /// Refuse the entire request even when the first question fits.
    #[farhelm_testtrace::test]
    fn claude_form_rejects_ambiguous_or_incomplete_input() {
        let rejected = |input: Value| {
            let request = parse(json!({"name":"AskUserQuestion","input":input})).unwrap();
            assert!(!request.supported_action());
            assert!(super::super::forms::question(&request.input, "handle").is_none());
        };
        rejected(json!({"questions":[]}));
        rejected(json!({"questions":[form_question()],"answers":{}}));
        rejected(json!({"questions":[form_question(),form_question()]}));
        let mut five = Vec::new();
        for i in 0..5 {
            let mut q = form_question();
            q["question"] = json!(format!("Question {i}?"));
            five.push(q);
        }
        rejected(json!({"questions":five}));
        let mut unknown = form_question();
        unknown["unknown"] = json!(false);
        rejected(json!({"questions":[unknown]}));
        let mut missing = form_question();
        missing.as_object_mut().unwrap().remove("multiSelect");
        rejected(json!({"questions":[missing]}));
        let choices: Vec<_> = (0..5)
            .map(|i| json!({"label":i.to_string(),"description":"Choice"}))
            .collect();
        for (path, value) in [
            ("/question", json!("Pick one?")),
            ("/question", json!("API key?")),
            ("/header", json!("Password")),
            ("/header", json!(" ")),
            ("/multiSelect", json!("true")),
            ("/multiSelect", json!(null)),
            ("/options", json!([])),
            ("/options", json!(&choices[..1])),
            ("/options", json!(choices)),
            ("/options/0", json!(["A", "First"])),
            ("/options/0/label", json!(" B ")),
            ("/options/0/description", json!(" ")),
            ("/options/0/description", json!("x".repeat(65536))),
        ] {
            let mut bad = form_question();
            bad["question"] = json!("Another?");
            *bad.pointer_mut(path).unwrap() = value;
            rejected(json!({"questions":[form_question(),bad]}));
        }
        let mut preview = form_question();
        preview["options"][1]["preview"] = json!("more");
        rejected(json!({"questions":[preview]}));
    }

    /// A server can use a built-in name. Its provenance must survive
    /// even when the name alone would suggest a question form.
    #[farhelm_testtrace::test]
    fn server_names_do_not_identify_questions() {
        let server = json!({"name":"x","source":"user"});
        assert!(parse(json!({"name":"mcp__x__y","mcpServer":server})).is_some());
        let refusal = |fields| super::refusal(Request::parse(fields), "callback", "/work");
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
            json!({"mcpServer":{"name":"x\nFolder: /fake","source":"project"}}),
            json!({"mcpServer":null}),
            json!({"mcpServer":["x","user"]}),
            json!({"matchedAskRule":["user","alias"]}),
            json!({"matchedAskRule":{"source":"user"}}),
            json!({"matchedAskRule":{"source":"user","toolName":"alias","ruleContent":null}}),
            json!({"name":"mcp__s__lookup","matchedAskRule":{"source":"user","toolName":"alias"}}),
            json!({"title":false}),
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
