//! Codex calls back on the same connection as our own RPCs. The two ID
//! spaces are independent. A server ID names a callback, even when several
//! callbacks ask about the same item. Viewers get a fresh handle for each.
//!
//! The transcript can lose either end of an interaction. Keep everything
//! needed to show and settle it here until the answer and its removal go
//! into the same write-ahead checkpoint. Never reconstruct a callback from
//! history or treat serverRequest/resolved as proof that our answer ran.

use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, DIRECT_AGENT_MAX_PENDING_QUESTIONS,
    DirectAgentInput as Input, DirectAgentOutput as Output, NoticeKind, PatchStatus,
    PermissionOutcome, PermissionRequest, QuestionAction, QuestionOutcome, QuestionRequest,
    StopTarget, ToolBody, question_bytes,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{ServerId, projection};
use crate::direct_agent::{
    acp::{MAX_PENDING_PERMISSION_BYTES, MAX_PENDING_PERMISSIONS, fit_permission_times},
    driver::{Effects, OutboundKind},
};

mod forms;
mod permissions;
#[cfg(test)]
mod tests;

const COMMAND: &str = "item/commandExecution/requestApproval";
const FILE: &str = "item/fileChange/requestApproval";
const ACCESS: &str = "item/permissions/requestApproval";
const QUESTION: &str = "item/tool/requestUserInput";

/// The driver supplies this only for an open, uncancelled turn of the
/// current root or a child the roster can still identify. The stable
/// schema lists the question method but labels it experimental.
pub(super) enum Origin<'a> {
    Root,
    Child(&'a str),
}

/// One registry per driver generation. The counter outlives a clear and
/// the agent's reuse of an RPC ID. Arrival order breaks ties for display.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Requests {
    next: u64,
    pending: Vec<Wait>,
    proposals: Vec<Proposal>,
}

/// One outstanding callback. The handle stays fixed across adoption.
/// Reusing a server ID after settlement creates a new handle and starts
/// the viewer's presentation guard over.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wait {
    rpc: ServerId,
    handle: String,
    item: Item,
    child: Option<String>,
    observed: Option<u64>,
    action: Action,
}

/// The file request itself contains no patch. Its proposal is pinned
/// until the item changes, which invalidates *every* wait on that patch.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Action {
    File { reason: Option<String> },
    Access(permissions::Access),
    Form(forms::Form),
}

/// Codex's file-change `cancel` interrupts the whole turn. A stale
/// patch or a refusal of one request must leave the turn running.
enum Withdrawal {
    Silent,
    Refuse,
    StopTurn,
}

impl Withdrawal {
    /// Only a file approval distinguishes refusing the request from
    /// stopping the turn. An access refusal always grants nothing.
    fn reply(&self, wait: &Wait) -> Option<Value> {
        let decision = match self {
            Self::Silent => return None,
            Self::Refuse => "decline",
            Self::StopTurn => "cancel",
        };
        Some(match wait.action {
            Action::File { .. } => json!({"id":wait.rpc,"result":{"decision":decision}}),
            Action::Access(_) => json!({"id":wait.rpc,"result":permissions::empty()}),
            Action::Form(_) => unsupported(&wait.rpc),
        })
    }
}

/// Item IDs alone cannot distinguish the root's edits from a child's.
#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Item {
    thread: String,
    turn: String,
    id: String,
}

/// Only a live file change with its entire patch can back an approval.
/// The proposal survives between callbacks on that item.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    item: Item,
    changes: Value,
}

/// The enclosing driver is printable. Its diagnostics must never repeat
/// what a form asks or the contents of a proposed patch.
impl std::fmt::Debug for Requests {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Requests")
            .field("pending", &self.pending.len())
            .field("proposals", &self.proposals.len())
            .finish_non_exhaustive()
    }
}

/// Callback routing keys must fit even when escaped for a checkpoint.
fn valid_id(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 128 && !s.contains('\0')
}

impl Item {
    fn read(params: &Value, id: &Value) -> Option<Self> {
        let item = Self {
            thread: params["threadId"].as_str()?.into(),
            turn: params["turnId"].as_str()?.into(),
            id: id.as_str()?.into(),
        };
        item.valid().then_some(item)
    }

    fn valid(&self) -> bool {
        valid_id(&self.thread) && valid_id(&self.turn) && valid_id(&self.id)
    }
}

fn bytes(value: &impl Serialize) -> usize {
    serde_json::to_vec(value)
        .expect("serializable callback")
        .len()
}

impl Requests {
    /// Retain the counter after the last answer. Only an untouched
    /// request table can use the original format 11 opening.
    pub(super) fn is_default(&self) -> bool {
        self.next == 0 && self.pending.is_empty() && self.proposals.is_empty()
    }

    /// A status can describe a lost callback. Only a live one for this
    /// root turn can account for that kind of wait.
    pub(super) fn covers_wait(&self, root: &str, turn: &str, flag: &str) -> bool {
        self.pending.iter().any(|wait| {
            wait.item.thread == root
                && wait.item.turn == turn
                && wait.blocking()
                && match &wait.action {
                    Action::Form(_) => flag == "waitingOnUserInput",
                    Action::Access(_) | Action::File { .. } => flag == "waitingOnApproval",
                }
        })
    }

    /// Call for *all* requests, including unsupported ones and requests
    /// from unrelated threads. Even a negative reply under a reused ID
    /// could reach the wrong callback.
    pub(super) fn receive(
        &mut self,
        run_tag: u64,
        rpc: ServerId,
        method: &str,
        params: &Value,
        origin: Option<Origin<'_>>,
        out: &mut Effects,
    ) {
        if self.pending.iter().any(|w| w.rpc == rpc) {
            self.end(out);
            out.protocol_broken = Some(
                "Codex reused a pending request ID. Restart the session before continuing.".into(),
            );
            return;
        }
        let build = || {
            let item = Item::read(params, &params["itemId"])?;
            let (child, forms) = match origin? {
                Origin::Root => (None, true),
                Origin::Child(label) if label.len() <= 512 => (Some(label.to_owned()), false),
                Origin::Child(_) => return None,
            };
            let action = match method {
                FILE | ACCESS => permissions::read(method, params)?,
                QUESTION if forms => Action::Form(forms::Form::read(params)?),
                _ => return None,
            };
            Some(Wait {
                rpc: rpc.clone(),
                handle: format!("request-{run_tag}-{}", self.next.checked_add(1)?),
                observed: out.event_time,
                item,
                child,
                action,
            })
        };
        if let Some(wait) = build() {
            self.pending.push(wait);
            if self.fit() {
                self.next += 1;
                let wait = self.pending.last().expect("just added");
                out.event(wait.event(&self.proposals).expect("checked at admission"));
                return;
            }
            self.pending.pop();
        }
        refuse(&rpc, method, params, out);
    }

    /// Recheck the complete evidence for every saved action. A checkpoint
    /// that could offer a different action or callback must not be adopted.
    pub(super) fn validate(
        &mut self,
        run_tag: u64,
        active: impl Fn(&str, &str, bool) -> bool,
    ) -> Result<(), String> {
        const ERROR: &str = "Invalid pending Codex request state.";
        if !self.fit() {
            return Err(ERROR.into());
        }
        let mut last = 0;
        for (i, wait) in self.pending.iter().enumerate() {
            let number = wait
                .handle
                .strip_prefix(&format!("request-{run_tag}-"))
                .and_then(|v| v.parse::<u64>().ok())
                .ok_or(ERROR)?;
            if number <= last
                || number > self.next
                || !active(&wait.item.thread, &wait.item.turn, wait.child.is_some())
                || ServerId::parse(&json!(wait.rpc)).as_ref() != Some(&wait.rpc)
                || self.pending[..i].iter().any(|other| other.rpc == wait.rpc)
            {
                return Err(ERROR.into());
            }
            last = number;
        }
        for (i, proposal) in self.proposals.iter().enumerate() {
            if !proposal.item.valid()
                || patches(&proposal.changes).is_none()
                || self.proposals[..i].iter().any(|p| p.item == proposal.item)
            {
                return Err(ERROR.into());
            }
        }
        Ok(())
    }

    /// The snapshot counts viewer objects. The checkpoint also pays for
    /// question IDs, proposal bodies and routing data kept off the stream.
    /// Check the exact objects before dropping any optional times.
    fn fit(&mut self) -> bool {
        if self.pending.len() > MAX_PENDING_PERMISSIONS + DIRECT_AGENT_MAX_PENDING_QUESTIONS
            || self.proposals.len() > 256
            || bytes(&self.proposals) > 2 * MAX_PENDING_PERMISSION_BYTES
            || bytes(&self.pending) > 2 * MAX_PENDING_PERMISSION_BYTES
        {
            return false;
        }
        let mut permissions = Vec::new();
        let mut questions = 0;
        let mut displayed = 0;
        let mut saved = 0;
        for wait in &mut self.pending {
            // A long list of filesystem entries can take much more
            // space in a grant than in its human-readable description.
            // Bound the largest reply independently for step_bound.
            if !wait.item.valid()
                || wait.child.as_ref().is_some_and(|label| label.len() > 512)
                || matches!(&wait.action, Action::Access(access) if bytes(access) > MAX_PENDING_PERMISSION_BYTES)
            {
                return false;
            }
            let Some(event) = wait.event(&self.proposals) else {
                return false;
            };
            if event.validate().is_err() {
                return false;
            }
            match event {
                Output::PermissionRequested(request) => {
                    permissions.push((request, &mut wait.observed))
                }
                Output::QuestionRequested(request) => {
                    questions += 1;
                    displayed += question_bytes(&request);
                    saved += bytes(wait);
                }
                _ => unreachable!(),
            }
        }
        questions <= DIRECT_AGENT_MAX_PENDING_QUESTIONS
            && displayed <= DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES
            && saved <= 2 * DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES
            && permissions.len() <= MAX_PENDING_PERMISSIONS
            && fit_permission_times(permissions.into_iter()).is_ok()
    }

    /// Exact actions for the snapshot, oldest first. The smaller
    /// transcript entries are never a source of approval details.
    pub(super) fn permissions(&self) -> Vec<PermissionRequest> {
        self.pending
            .iter()
            .filter_map(|wait| wait.permission(&self.proposals))
            .collect()
    }

    /// Nonblocking questions never take precedence over a blocking one.
    pub(super) fn questions(&self) -> Vec<QuestionRequest> {
        let mut questions: Vec<_> = self.pending.iter().filter_map(Wait::question).collect();
        questions.sort_by_key(|q| !q.blocking);
        questions
    }

    /// A child can need a decision while the root still accepts input.
    pub(super) fn holds_input(&self) -> bool {
        self.pending
            .iter()
            .any(|w| w.child.is_none() && w.blocking())
    }

    /// Only actionable waits count toward the session's Waiting status.
    pub(super) fn waiting(&self) -> usize {
        self.pending.iter().filter(|w| w.blocking()).count()
    }

    /// Handle viewer decisions under the driver's input lock, after the
    /// driver checks the session and any Stop target. Refusing an invalid
    /// answer leaves the request and everything the user entered intact.
    pub(super) fn answer(&mut self, input: &Input, out: &mut Effects) -> Result<(), String> {
        const GONE: &str = "This request is no longer waiting for an answer.";
        let handle = match input {
            Input::RespondPermission { request_id, .. }
            | Input::RespondQuestion { request_id, .. } => request_id,
            Input::Stop {
                target: StopTarget::Request { request_id },
            } => {
                self.withdraw(
                    |w| w.handle == *request_id && !matches!(w.action, Action::Form(_)),
                    Withdrawal::Refuse,
                    out,
                );
                return Ok(());
            }
            _ => return Err(GONE.into()),
        };
        let index = self
            .pending
            .iter()
            .position(|w| w.handle == *handle)
            .ok_or(GONE)?;
        let wait = &self.pending[index];
        let (kind, result, event) = match input {
            Input::RespondPermission { option_id, .. } => {
                let request = wait.permission(&self.proposals).ok_or(GONE)?;
                if !request.options.iter().any(|opt| opt.id == *option_id) {
                    return Err("That choice is unavailable for this request.".into());
                }
                let result = match &wait.action {
                    Action::File { .. } => json!({"decision":option_id}),
                    Action::Access(access) => access.grant(option_id),
                    Action::Form(_) => return Err(GONE.into()),
                };
                let outcome = PermissionOutcome::Selected {
                    option_id: option_id.clone(),
                };
                (
                    OutboundKind::PermissionAnswer,
                    result,
                    Output::PermissionResolved {
                        request_id: handle.clone(),
                        outcome,
                        resolved_at_ms: out.event_time,
                    },
                )
            }
            Input::RespondQuestion {
                action: QuestionAction::Submit,
                content,
                ..
            } => {
                let Action::Form(form) = &wait.action else {
                    return Err(GONE.into());
                };
                let (result, event) = form.answer(wait, content, out.event_time)?;
                (OutboundKind::QuestionResponse, result, event)
            }
            _ => return Err("Codex only accepts submitted answers to this question.".into()),
        };
        out.send(kind, &json!({"id":wait.rpc,"result":result}));
        self.pending.remove(index);
        out.event(event);
        Ok(())
    }

    /// Observe live item notifications only, after checking their origin.
    /// Replay of historical items cannot supply evidence for a grant.
    pub(super) fn observe(&mut self, method: &str, params: &Value, out: &mut Effects) {
        if method == "serverRequest/resolved" {
            if let Some(id) = ServerId::parse(&params["requestId"]) {
                self.withdraw(
                    |w| w.rpc == id && params["threadId"] == w.item.thread,
                    Withdrawal::Silent,
                    out,
                );
            }
            return;
        }
        if method == "turn/completed" {
            if let (Some(thread), Some(turn)) =
                (params["threadId"].as_str(), params["turn"]["id"].as_str())
            {
                self.finish_turn(thread, turn, Withdrawal::Silent, out);
            }
            return;
        }
        let item = &params["item"];
        let (id, changes) = match method {
            "item/started" => (
                &item["id"],
                (item["type"] == "fileChange" && item["status"] == "inProgress")
                    .then_some(&item["changes"]),
            ),
            "item/fileChange/patchUpdated" => (&params["itemId"], Some(&params["changes"])),
            "item/completed" => (&item["id"], None),
            _ => return,
        };
        let Some(key) = Item::read(params, id) else {
            self.gap(out);
            return;
        };
        let old = self.proposals.iter().position(|p| p.item == key);
        if method == "item/completed" {
            self.withdraw(|w| w.item == key, Withdrawal::Silent, out);
        } else if let Some(index) = old {
            if Some(&self.proposals[index].changes) == changes {
                return;
            }
            if self.withdraw(
                |w| w.item == key && matches!(w.action, Action::File { .. }),
                Withdrawal::Refuse,
                out,
            ) {
                out.notice(
                    NoticeKind::Warning,
                    "Codex changed the proposed edit. Farhelm declined the earlier request.".into(),
                );
            }
        }
        if let Some(index) = old {
            self.proposals.remove(index);
        } else if method != "item/started" {
            // An update without a matching live start can belong to an
            // ended or lost item. Don't revive it under its old key.
            return;
        }
        if let Some(changes) = changes
            && self.proposals.len() < 256
            && bytes(changes) <= MAX_PENDING_PERMISSION_BYTES
            && patches(changes).is_some()
        {
            self.proposals.push(Proposal {
                item: key,
                changes: changes.clone(),
            });
            if bytes(&self.proposals) > 2 * MAX_PENDING_PERMISSION_BYTES {
                self.proposals.pop();
            }
        }
    }

    /// A stop still owes each outstanding callback a negative answer.
    /// Leave a child running when only the root's turn is interrupted.
    pub(super) fn cancel_turn(&mut self, thread: &str, turn: &str, out: &mut Effects) {
        self.finish_turn(thread, turn, Withdrawal::StopTurn, out);
    }

    fn finish_turn(&mut self, thread: &str, turn: &str, withdrawal: Withdrawal, out: &mut Effects) {
        let matches = |i: &Item| i.thread == thread && i.turn == turn;
        self.withdraw(|w| matches(&w.item), withdrawal, out);
        self.proposals.retain(|p| !matches(&p.item));
    }

    /// A callback can precede the child's change of status. Don't count a
    /// child that's waiting on the user as doing background work.
    pub(super) fn child_waiting(&self, thread: &str) -> bool {
        self.pending
            .iter()
            .any(|w| w.child.is_some() && w.item.thread == thread)
    }

    /// A child can end without a turn completion. Call after a change
    /// to the roster, before accepting another viewer decision.
    pub(super) fn retain_active(&mut self, active: impl Fn(&str, &str) -> bool, out: &mut Effects) {
        self.withdraw(
            |w| !active(&w.item.thread, &w.item.turn),
            Withdrawal::Silent,
            out,
        );
        self.proposals
            .retain(|p| active(&p.item.thread, &p.item.turn));
    }

    /// A withdrawal or even reuse of the callback ID could be in the gap.
    /// Sending any answer now risks settling the wrong request.
    pub(super) fn gap(&mut self, out: &mut Effects) {
        self.next = self.next.saturating_add(1);
        if !self.pending.is_empty() {
            out.notice(
                NoticeKind::Warning,
                "Farhelm lost part of Codex’s output and withdrew its pending requests. \
                 Stop the turn if Codex is still waiting."
                    .into(),
            );
        }
        self.end(out);
    }

    /// A lost protocol or exit leaves nobody to receive a reply.
    pub(super) fn end(&mut self, out: &mut Effects) {
        self.withdraw(|_| true, Withdrawal::Silent, out);
        self.proposals.clear();
    }

    /// Return whether a viewer lost a request. Never use server resolution
    /// or a synthetic withdrawal as evidence that a choice was made.
    fn withdraw(
        &mut self,
        take: impl Fn(&Wait) -> bool,
        withdrawal: Withdrawal,
        out: &mut Effects,
    ) -> bool {
        let before = self.pending.len();
        self.pending.retain(|wait| {
            if !take(wait) {
                return true;
            }
            let request_id = wait.handle.clone();
            let resolved_at_ms = out.event_time;
            if let Some(message) = withdrawal.reply(wait) {
                out.send(OutboundKind::Protocol, &message);
            }
            if let Some(request) = wait.question() {
                out.event(Output::QuestionResolved {
                    request_id,
                    message: request.message,
                    tool_call: None,
                    outcome: QuestionOutcome::Withdrawn,
                    resolved_at_ms,
                });
            } else {
                out.event(Output::PermissionResolved {
                    request_id,
                    outcome: PermissionOutcome::Cancelled,
                    resolved_at_ms,
                });
            }
            false
        });
        before != self.pending.len()
    }
}

impl Wait {
    fn blocking(&self) -> bool {
        match &self.action {
            Action::Form(form) => form.blocking,
            _ => true,
        }
    }

    fn question(&self) -> Option<QuestionRequest> {
        match &self.action {
            Action::Form(form) if self.child.is_none() => form.request(self),
            _ => None,
        }
    }

    /// Admission and restore both have to prove a viewer can receive the
    /// whole request with all the choices we would accept.
    fn event(&self, proposals: &[Proposal]) -> Option<Output> {
        match self.action {
            Action::Form(_) => self.question().map(Output::QuestionRequested),
            _ => self.permission(proposals).map(Output::PermissionRequested),
        }
    }
}

/// Only a complete, nonempty proposal can give the ask bar its contents.
/// The projection parses the same patch shape for the transcript, where
/// cutting it for size is allowed. Here even one cut loses the whole ask.
fn patches(changes: &Value) -> Option<Vec<ToolBody>> {
    for change in changes.as_array()? {
        let kind = &change["kind"];
        let fields = match kind["type"].as_str()? {
            "add" | "delete" => 1,
            "update"
                if kind.get("move_path").is_some_and(|path| {
                    path.is_null()
                        || path
                            .as_str()
                            .is_some_and(|s| !s.trim().is_empty() && !s.contains('\u{fffd}'))
                }) =>
            {
                2
            }
            _ => return None,
        };
        if change.as_object()?.len() != 3
            || kind.as_object()?.len() != fields
            || change["path"].as_str()?.contains('\u{fffd}')
        {
            return None;
        }
    }
    let parts = projection::patches(changes, PatchStatus::Proposed)?;
    if parts.is_empty() || parts.len() != changes.as_array()?.len() {
        return None;
    }
    for part in &parts {
        let ToolBody::Patch {
            path,
            patch,
            truncated: false,
            ..
        } = part
        else {
            return None;
        };
        if path.trim().is_empty() || patch.is_empty() {
            return None;
        }
    }
    Some(parts)
}

/// These callbacks have no negative result we can produce. A JSON-RPC
/// method-not-found error says exactly that we don't implement them.
fn unsupported(id: &ServerId) -> Value {
    json!({"id":id,"error":{"code":-32601,"message":"Farhelm does not support this request."}})
}

/// Prefer a documented denial. No secret, untrusted message or question
/// body belongs in an error, warning or log.
fn refuse(id: &ServerId, method: &str, params: &Value, out: &mut Effects) {
    let (message, warning) = match method {
        COMMAND => permissions::deny_command(id, params),
        FILE => (
            json!({"id":id,"result":{"decision":"decline"}}),
            "Farhelm declined a Codex file edit. To ask for approval, Codex must show the full patch without requesting access for the whole session.",
        ),
        ACCESS => (
            json!({"id":id,"result":permissions::empty()}),
            "Farhelm could not verify or show the entire Codex request for access. It granted nothing.",
        ),
        QUESTION => (
            unsupported(id),
            "Farhelm could not safely show this Codex question. Codex may continue without an answer.",
        ),
        "mcpServer/elicitation/request" => (
            json!({"id":id,"result":{"action":"decline","content":null,"_meta":null}}),
            "Farhelm declined an unsupported MCP request for input.",
        ),
        "item/tool/call" => (
            json!({"id":id,"result":{"success":false,"contentItems":[]}}),
            "Farhelm cannot run tools on behalf of Codex. The tool call failed.",
        ),
        _ => (
            unsupported(id),
            "Farhelm refused an unsupported Codex request.",
        ),
    };
    out.send(OutboundKind::Protocol, &message);
    out.notice(NoticeKind::Warning, warning.into());
}
