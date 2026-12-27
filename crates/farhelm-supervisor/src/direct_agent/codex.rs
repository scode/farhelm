//! One Codex app-server stream per agent host. Only the response to our
//! opening RPC can name a root. The same stream can announce children,
//! issue requests under IDs we also use and change the root's permissions
//! while we're waiting for an unrelated reply.
//!
//! Adoption continues this exchange from the host's write-ahead record.
//! Repeating initialization could race a live thread. Repeating a mutation
//! because we missed its reply could perform it twice.

mod input;
mod policy;
mod rpc;

use farhelm_proto::{
    conversation::validate_named_conversation,
    direct_agent::{DirectAgentInput, NoticeKind, PendingChange, QueuedPrompt},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    checkpoint::Restored,
    driver::{
        DirectAgentDriver, DriverPhase, DriverView, Effects, LaunchPlan, OpenWork, OutboundKind,
        SessionEnd, StepBound,
    },
    prompts::PromptState,
    transcript::{clamp_text, fits_stream_id},
};
use crate::store::DirectConfigOverrides;
use rpc::ServerId;

const MAX_PENDING: usize = 32;
const MAX_DETAIL: usize = 4096;

/// Only initialization shares its deadline with the launch shim's
/// checkout preparation. Later requests reach an already running server.
/// Neither budget limits a turn or time spent considering an approval.
const INITIALIZE_MS: u64 = 30 * 60 * 1000;
const RPC_MS: u64 = 60 * 1000;

/// The variant fixes both how to write the request and how to interpret
/// its result. Don't infer the method from the shape of a response.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Call {
    Initialize,
    Gateway,
    Requirements,
    Config,
    Start,
    Interrupt,
}

impl Call {
    fn method(&self) -> &'static str {
        match self {
            Self::Initialize => "initialize",
            Self::Gateway => "account/gatewayOAuth/read",
            Self::Requirements => "configRequirements/read",
            Self::Config => "config/read",
            Self::Start => "thread/start",
            Self::Interrupt => "turn/interrupt",
        }
    }

    fn kind(&self) -> OutboundKind {
        match self {
            Self::Interrupt => OutboundKind::Cancel,
            _ => OutboundKind::Protocol,
        }
    }
}

/// IDs are scoped to this host's one stream. An absolute deadline survives
/// reconnects so a succession of short disconnects can't renew the wait.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pending {
    id: u64,
    call: Call,
    deadline_ms: u64,
}

/// Frozen driver state. Retain the selected provider's identity for
/// subsequent checks. Never retain the settings tree, gateway response
/// or peer diagnostics, any of which could include private data.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CodexDriver {
    run_tag: u64,
    next_id: u64,
    pending: Vec<Pending>,
    root: Option<String>,
    /// A new thread may not yet exist on disk. Keep it separate from
    /// the conversation Restart can offer until Codex accepts a user turn.
    confirmed: bool,
    provider: String,
    failed: Option<String>,
    yolo: bool,
    initial_id: Option<String>,
    /// Only the root's turn can be the target of a containment interrupt.
    active_turn: Option<String>,
    input: input::Input,
    /// A settings report can beat thread/start. Until its reply identifies
    /// the root, keep only failed checks and the unrestricted bit by thread.
    /// A later, safer report cannot undo an earlier loss of containment.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    early_failures: std::collections::BTreeMap<String, bool>,
    warned: bool,
}

/// Explicit gateway handling keeps Codex from opening a browser for us.
/// The supported reviewer doesn't need experimental fields.
fn initialize_params() -> Value {
    json!({
        "clientInfo":{"name":"farhelm","title":"Farhelm","version":env!("CARGO_PKG_VERSION")},
        "capabilities":{"explicitGatewayOauth":true,"experimentalApi":false,"requestAttestation":false}
    })
}

/// A child or ephemeral response is never a Restart target, even if
/// the process also announced an apparently usable thread.
fn root_id(thread: &Value) -> Result<&str, String> {
    let id = thread["id"]
        .as_str()
        .ok_or("Codex did not identify the conversation.")?;
    validate_named_conversation(id)?;
    if thread.get("parentThreadId") != Some(&Value::Null)
        || thread["source"].get("subAgent").is_some()
        || thread["ephemeral"] != false
    {
        return Err("Codex didn't confirm that the main conversation can be resumed.".into());
    }
    Ok(id)
}

impl CodexDriver {
    /// The runtime supplies a fresh tag only for a new host. Reattachment
    /// instead recovers the existing namespace through restore().
    pub(super) fn new(run_tag: u64) -> Self {
        Self {
            run_tag,
            next_id: 1,
            pending: Vec::new(),
            root: None,
            confirmed: false,
            provider: String::new(),
            failed: None,
            yolo: false,
            initial_id: None,
            active_turn: None,
            input: input::Input::default(),
            early_failures: Default::default(),
            warned: false,
        }
    }

    /// Refuse ambiguous reply ownership and phases that could skip the
    /// gateway check. A ready stream is never initialized a second time.
    pub(super) fn restore(saved: Value) -> Result<Self, String> {
        let state: Self =
            serde_json::from_value(saved).map_err(|_| "invalid Codex driver state")?;
        if state.next_id == 0
            || state.early_failures.len() > MAX_PENDING
            || state.early_failures.keys().any(|id| !fits_stream_id(id))
            || (!state.early_failures.is_empty()
                && !state.pending.iter().any(|p| p.call == Call::Start))
            || !state.input.empty()
            || state.next_id > i64::MAX as u64
            || state.pending.len() > MAX_PENDING
            || state.pending.iter().enumerate().any(|(i, p)| {
                p.id == 0
                    || p.id >= state.next_id
                    || p.deadline_ms == 0
                    || state.pending[..i].iter().any(|prior| prior.id == p.id)
            })
            || state
                .failed
                .as_ref()
                .is_some_and(|s| s.is_empty() || s.len() > MAX_DETAIL)
            || state.provider.len() > 128
            || state.provider.contains(char::is_control)
            || (!state.provider.is_empty() && state.provider.trim().is_empty())
            || state
                .initial_id
                .as_ref()
                .is_some_and(|id| !fits_stream_id(id))
            || state
                .active_turn
                .as_ref()
                .is_some_and(|id| !fits_stream_id(id))
            || state
                .root
                .as_ref()
                .is_some_and(|id| validate_named_conversation(id).is_err())
            || state.root.is_none() && (state.confirmed || state.active_turn.is_some())
        {
            return Err("invalid Codex checkpoint bounds or request IDs".into());
        }
        let valid = match state.phase() {
            DriverPhase::Failed(_) => state.pending.is_empty() && state.active_turn.is_none(),
            DriverPhase::NotStarted => state.pending.is_empty() && state.provider.is_empty(),
            DriverPhase::Starting => match state.pending.as_slice() {
                [p] if p.id + 1 == state.next_id => match p.call {
                    Call::Initialize | Call::Gateway => state.provider.is_empty(),
                    Call::Requirements | Call::Config | Call::Start => !state.provider.is_empty(),
                    Call::Interrupt => false,
                },
                _ => false,
            },
            DriverPhase::Ready => !state.provider.is_empty() && state.pending.is_empty(),
        };
        if !valid {
            return Err("inconsistent Codex checkpoint phase".into());
        }
        Ok(state)
    }

    /// Reserve one correlation slot before publishing bytes. Check the
    /// encoded line including the newline. Even a single oversized intent
    /// would make the next checkpoint unreadable.
    fn request(
        &mut self,
        call: Call,
        params: Value,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if self.pending.len() >= MAX_PENDING || self.next_id >= i64::MAX as u64 {
            return Err("Codex reached the request limit. Stop or replace the session.".into());
        }
        let id = self.next_id;
        let mut message = json!({"id":id,"method":call.method()});
        if !params.is_null() {
            message["params"] = params;
        }
        out.send(call.kind(), &message);
        if out
            .outbound
            .last()
            .is_some_and(|m| m.bytes.len() > agent_host::protocol::MAX_INPUT)
        {
            out.outbound.pop();
            return Err(if call == Call::Start {
                "The Codex startup request is too large. Shorten the developer instructions on this host.".into()
            } else {
                "The message is too large for Codex. Shorten it and try again.".into()
            });
        }
        let timeout = if call == Call::Initialize {
            INITIALIZE_MS
        } else {
            RPC_MS
        };
        self.next_id += 1;
        self.pending.push(Pending {
            id,
            call,
            deadline_ms: now_ms.saturating_add(timeout),
        });
        Ok(())
    }

    /// A containment failure is terminal even when interruption succeeds.
    /// The process and work it launched can outlive this protocol session.
    fn fail(&mut self, why: String, out: &mut Effects) {
        if self.failed.is_some() {
            return;
        }
        out.withdraw_unsent = true;
        self.early_failures.clear();
        self.pending.clear();
        let detail = if let Some(root) = self.root.clone() {
            if let Some(turn) = self.active_turn.take() {
                // This is the last request on the stream. Nothing depends
                // on the answer, and a timeout mustn't trigger another one.
                let _ = self.request(
                    Call::Interrupt,
                    json!({"threadId":root,"turnId":turn}),
                    0,
                    out,
                );
                self.pending.clear();
            }
            let actions = if self.confirmed {
                "Stop, Restart or Replace"
            } else {
                "Stop or Replace"
            };
            format!(
                "{why} Farhelm stopped sending messages and approvals. Codex and the work it started may keep running even if the turn is interrupted. Use {actions} to end the process."
            )
        } else {
            format!("{why} No prompt was sent. Use Replace to start a fresh session.")
        };
        let detail = clamp_text(&detail, MAX_DETAIL);
        out.notice(NoticeKind::Error, detail.clone());
        self.failed = Some(detail);
    }

    /// Advance only on a matching result. The gateway read gates *all*
    /// authenticated calls, including discovery. The project config is
    /// read in the thread's directory immediately before opening it.
    fn reply(
        &mut self,
        call: Call,
        result: Result<&Value, &Value>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        // A missing instruction value omits that override. A failed
        // config/read also loses the provider check, so it stops setup.
        let result = result.map_err(|error| rpc::failure(call.method(), error))?;
        match call {
            Call::Initialize => {
                if !result["codexHome"]
                    .as_str()
                    .is_some_and(|p| std::path::Path::new(p).is_absolute())
                {
                    return Err(
                        "Codex did not report its home folder. Update Codex on this host.".into(),
                    );
                }
                out.send(OutboundKind::Protocol, &json!({"method":"initialized"}));
                self.request(Call::Gateway, json!({}), now_ms, out)
            }
            Call::Gateway => {
                self.provider = policy::gateway(result)?.to_owned();
                self.request(Call::Requirements, Value::Null, now_ms, out)
            }
            Call::Requirements => {
                policy::requirements(result, plan)?;
                self.request(
                    Call::Config,
                    json!({"cwd":plan.cwd,"includeLayers":true}),
                    now_ms,
                    out,
                )
            }
            Call::Config => {
                let mut params = json!({"cwd":plan.cwd,"ephemeral":false});
                policy::configure(result, plan, &mut params, &self.provider)?;
                if let Some(instructions) = policy::instructions(result, plan) {
                    params["developerInstructions"] = Value::String(instructions);
                }
                self.request(Call::Start, params, now_ms, out)
            }
            Call::Start => {
                let root = root_id(&result["thread"])?;
                self.yolo |= plan.guarded && policy::unrestricted(&result["sandbox"]);
                if let Some(unrestricted) = std::mem::take(&mut self.early_failures).get(root) {
                    self.yolo |= *unrestricted;
                    return Err("Codex changed permissions while opening the conversation.".into());
                }
                policy::opened(result, plan, &self.provider)?;
                self.root = Some(root.to_owned());
                Ok(())
            }
            Call::Interrupt => Ok(()),
        }
    }

    /// A child can change settings and run turns on this stream. Its
    /// events say nothing about which work the root is doing or allowing.
    fn notification(
        &mut self,
        method: &str,
        params: &Value,
        plan: &LaunchPlan,
        out: &mut Effects,
    ) -> Result<(), String> {
        let Some(root) = self.root.as_deref() else {
            if method == "thread/settings/updated"
                && self.pending.iter().any(|p| p.call == Call::Start)
            {
                let id = params["threadId"]
                    .as_str()
                    .filter(|s| fits_stream_id(s))
                    .ok_or("Codex changed settings without identifying the conversation.")?;
                let settings = &params["threadSettings"];
                if policy::updated(settings, plan, &self.provider).is_err() {
                    *self.early_failures.entry(id.to_owned()).or_default() |=
                        plan.guarded && policy::unrestricted(&settings["sandboxPolicy"]);
                    if self.early_failures.len() > MAX_PENDING {
                        return Err(
                            "Codex reported too many permission changes during startup.".into()
                        );
                    }
                }
            }
            return Ok(());
        };
        let thread = params["threadId"].as_str();
        if method == "thread/settings/updated" && thread.is_none_or(str::is_empty) {
            return Err("Codex changed settings without identifying the conversation.".into());
        }
        if thread != Some(root) {
            return Ok(());
        }
        match method {
            "thread/settings/updated" => {
                let settings = &params["threadSettings"];
                self.yolo |= plan.guarded && policy::unrestricted(&settings["sandboxPolicy"]);
                policy::updated(settings, plan, &self.provider)?;
            }
            "turn/started" => {
                let turn = params["turn"]["id"]
                    .as_str()
                    .filter(|s| fits_stream_id(s))
                    .ok_or("Codex did not identify its running turn.")?;
                self.active_turn = Some(turn.to_owned());
            }
            "turn/completed" => {
                if self.active_turn.as_deref() == params["turn"]["id"].as_str() {
                    self.active_turn = None;
                }
            }
            "thread/status/changed" | "thread/tokenUsage/updated" | "thread/name/updated" => {}
            _ if !self.warned => {
                self.warned = true;
                out.notice(
                    NoticeKind::Info,
                    "Codex sent an update this version of Farhelm cannot display.".into(),
                );
            }
            _ => {}
        }
        Ok(())
    }

    /// Unsupported requests get one negative reply, even while the driver
    /// waits for a result with the very same ID. Never reflect their data.
    fn server_request(&mut self, id: ServerId, _method: &str, _params: &Value, out: &mut Effects) {
        out.send(
            OutboundKind::Protocol,
            &json!({"id":id,"error":{"code":-32601,"message":"Unsupported request"}}),
        );
    }
}

impl DirectAgentDriver for CodexDriver {
    fn replay_partial_stdout(&self) -> bool {
        true
    }

    fn begin(&mut self, plan: &LaunchPlan, out: &mut Effects) {
        if self.phase() != DriverPhase::NotStarted {
            return;
        }
        if plan.conversation.is_some() {
            self.fail("Codex cannot resume this conversation.".into(), out);
        } else if plan.model.is_some() || plan.effort.is_some() {
            self.fail(
                "This driver cannot apply a model or effort choice yet.".into(),
                out,
            );
        } else if let Err(reason) = self.request(
            Call::Initialize,
            initialize_params(),
            out.event_time.unwrap_or_default(),
            out,
        ) {
            self.fail(reason, out);
        }
    }

    fn next_deadline_ms(&self) -> Option<u64> {
        self.pending.iter().map(|p| p.deadline_ms).min()
    }

    fn on_deadline(&mut self, now_ms: u64, out: &mut Effects) {
        if let Some(p) = self.pending.iter().find(|p| p.deadline_ms <= now_ms) {
            self.fail(
                format!(
                    "Farhelm timed out waiting for Codex to answer {}. The request may have taken effect.",
                    rpc::request_name(p.call.method())
                ),
                out,
            );
        }
    }

    fn on_line(
        &mut self,
        line: &[u8],
        unsent: Option<&[OutboundKind]>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
        _end_offset: u64,
    ) {
        let value = rpc::decode(line).ok();
        let Some(message) = value.as_ref().and_then(rpc::classify) else {
            if self.failed.is_none() {
                out.notice(
                    NoticeKind::OutputLost,
                    "Farhelm could not read a Codex message.".into(),
                );
                if let Some(unsent) = unsent {
                    self.on_gap(unsent, plan, now_ms, out);
                }
            }
            return;
        };
        let result = match message {
            rpc::Message::Request(id, method, params) => {
                return self.server_request(id, method, params, out);
            }
            _ if self.failed.is_some() => return,
            rpc::Message::UnmatchedReply => return,
            rpc::Message::Notification(method, params) => {
                self.notification(method, params, plan, out)
            }
            rpc::Message::Reply(id, result) => {
                // A late or repeated reply settles nothing. In particular
                // it can't advance the next stage of setup.
                let Some(index) = self.pending.iter().position(|p| p.id == id) else {
                    return;
                };
                let pending = self.pending.remove(index);
                self.reply(pending.call, result, plan, now_ms, out)
            }
        };
        if let Err(reason) = result {
            self.fail(reason, out)
        }
    }

    fn on_input(
        &mut self,
        input: DirectAgentInput,
        _plan: &LaunchPlan,
        _now_ms: u64,
        _out: &mut Effects,
    ) -> Result<(), String> {
        if matches!(input, DirectAgentInput::Stop { .. }) {
            return Ok(());
        }
        Err("Codex is not accepting input.".into())
    }

    /// Lost output can hide a policy change even if every request is
    /// accounted for. Don't let a later reply reopen the input path.
    fn on_gap(
        &mut self,
        _unsent: &[OutboundKind],
        _plan: &LaunchPlan,
        _now_ms: u64,
        out: &mut Effects,
    ) {
        if self.phase() != DriverPhase::NotStarted {
            self.fail(
                "Farhelm lost Codex output and can't verify the session settings.".into(),
                out,
            );
        }
    }

    fn on_dropped(
        &mut self,
        _head: &[u8],
        unsent: &[OutboundKind],
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        self.on_gap(unsent, plan, now_ms, out);
    }

    fn on_end(&mut self, _why: SessionEnd, _now_ms: u64, _out: &mut Effects) {
        self.early_failures.clear();
        if matches!(
            self.phase(),
            DriverPhase::NotStarted | DriverPhase::Starting
        ) {
            // Preserve the runtime's special handling of Stop during setup.
            self.failed = Some(super::runtime::ENDED_BEFORE_OPENING.to_owned());
        }
        self.active_turn = None;
        self.pending.clear();
    }

    // The runtime gives a broken stdin five seconds to turn into a
    // normal exit. A lost setup message cannot be retried independently.
    fn on_undelivered(&mut self, _kind: OutboundKind, _out: &mut Effects) {}

    fn prompt_ledger(&self) -> String {
        format!("{:016x}", self.run_tag)
    }
    fn set_initial_id(&mut self, id: String) {
        self.initial_id = Some(id);
    }
    fn on_prompt_written(&mut self, _id: &str, _ignore_through: Option<u64>) {}
    fn on_replay_start(&mut self, _end: u64) {}
    fn forget_prompt(&mut self, _id: &str) {}

    fn restore_prompts(&mut self, restored: &mut Restored) -> Result<(), String> {
        if matches!(
            self.phase(),
            DriverPhase::Starting | DriverPhase::NotStarted
        ) && restored.plan.initial_prompt.is_some()
        {
            let initial = self
                .initial_id
                .clone()
                .unwrap_or_else(|| restored.record.initial_id());
            if restored
                .record
                .get(&initial)
                .is_none_or(|p| p.state != PromptState::Waiting)
            {
                return Err("Codex launch prompt is missing from the record".into());
            }
        }
        Ok(())
    }

    /// Initialization sends a small notification and the gateway read.
    /// Every other step writes at most one line, checked in request().
    fn step_bound(&self) -> StepBound {
        StepBound {
            messages: 2,
            bytes: agent_host::protocol::MAX_INPUT,
        }
    }

    fn on_restored(&mut self, _format: u16, _unrecorded_loss: bool, _out: &mut Effects) {}
    fn has_unsettled_restored(&self) -> bool {
        false
    }
    fn settle_restored(&mut self, _now_ms: u64, _out: &mut Effects) {}

    fn phase(&self) -> DriverPhase {
        if let Some(reason) = &self.failed {
            DriverPhase::Failed(reason.clone())
        } else if self.root.is_some() {
            DriverPhase::Ready
        } else if self.next_id == 1 {
            DriverPhase::NotStarted
        } else {
            DriverPhase::Starting
        }
    }

    fn lost_session(&self) -> bool {
        self.failed.is_some() && self.root.is_some()
    }
    fn open_work(&self) -> OpenWork {
        OpenWork {
            turn: None,
            waiting: 0,
        }
    }
    fn pending_change(&self, _plan: &LaunchPlan) -> Option<PendingChange> {
        None
    }
    fn queued_prompts(&self) -> Vec<QueuedPrompt> {
        Vec::new()
    }
    fn queued(&self, _prompt_id: &str) -> bool {
        false
    }

    fn unconfirmed_conversation(&self) -> Option<&str> {
        self.root.as_deref().filter(|_| !self.confirmed)
    }

    fn view(&self) -> DriverView {
        DriverView {
            phase: self.phase(),
            turn: None,
            pending_permissions: Vec::new(),
            pending_questions: Vec::new(),
            meta: Default::default(),
            plan: Vec::new(),
            yolo_latched: self.yolo,
            conversation: self.root.clone().filter(|_| self.confirmed),
            continues_no_conversation: false,
        }
    }

    fn after_supervisor_restart(&mut self) -> bool {
        // An unrestricted report is terminal. There can be no later
        // switch back to Guarded on this stream to unset the warning.
        false
    }

    fn settled_config_overrides(&self) -> Option<DirectConfigOverrides> {
        None
    }
    fn prior_choices(&self) -> Option<DirectConfigOverrides> {
        None
    }
    fn config_accepted_at(&self) -> u64 {
        0
    }

    fn save(&self) -> Value {
        serde_json::to_value(self).expect("Codex state always encodes")
    }
}

#[cfg(test)]
mod tests;
