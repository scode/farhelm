//! One Codex app-server stream per agent host. Only the response to our
//! opening RPC can name a root. The same stream can announce children,
//! issue requests under IDs we also use and change the root's permissions
//! while we're waiting for an unrelated reply.
//!
//! Adoption continues this exchange from the host's write-ahead record.
//! Repeating initialization could race a live thread. Repeating a mutation
//! because we missed its reply could perform it twice.

mod children;
mod compact;
mod input;
mod notices;
mod open;
mod policy;
pub(crate) mod probe;
mod projection;
mod recovery;
mod requests;
mod rpc;
mod settings;

use farhelm_proto::{
    conversation::validate_named_conversation,
    direct_agent::{
        CompactStatus, DirectAgentInput, DirectAgentOutput, NoticeKind, PendingChange,
        QueuedPrompt, Subagents, WaitsOn,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    checkpoint::Restored,
    driver::{
        DirectAgentDriver, DriverPhase, DriverView, Effects, INITIALIZE_MS, LaunchPlan, OpenWork,
        OutboundKind, SessionEnd, StepBound,
    },
    prompts::PromptState,
    transcript::{clamp_text, fits_stream_id},
};
use crate::store::DirectConfigOverrides;
use rpc::ServerId;

const MAX_PENDING: usize = 32;
const MAX_DETAIL: usize = 4096;

/// This limits a single RPC, never a turn or time spent considering an approval.
const RPC_MS: u64 = 60 * 1000;

/// The variant fixes both how to write the request and how to interpret
/// its result. Don't infer the method from the shape of a response.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Call {
    Initialize,
    Gateway,
    Models,
    Requirements,
    Config,
    Start,
    Resume,
    ClearConfig,
    ClearStart,
    Compact,
    CompactGoal,
    Unsubscribe,
    TurnStart,
    Steer,
    Interrupt,
    ChildRead,
    SwitchRead,
    Recovery(recovery::Read),
}

impl Call {
    fn method(&self) -> &'static str {
        match self {
            Self::Initialize => "initialize",
            Self::Gateway => "account/gatewayOAuth/read",
            Self::Models => "model/list",
            Self::Requirements => "configRequirements/read",
            Self::Config | Self::ClearConfig => "config/read",
            Self::Start | Self::ClearStart => "thread/start",
            Self::Resume => "thread/resume",
            Self::Unsubscribe => "thread/unsubscribe",
            Self::Compact => "thread/compact/start",
            Self::CompactGoal => "thread/goal/get",
            Self::TurnStart => "turn/start",
            Self::Steer => "turn/steer",
            Self::Interrupt => "turn/interrupt",
            Self::ChildRead | Self::SwitchRead => "thread/read",
            Self::Recovery(read) => read.method(),
        }
    }

    fn kind(&self) -> OutboundKind {
        match self {
            Self::Interrupt => OutboundKind::Cancel,
            Self::TurnStart | Self::Steer => OutboundKind::Prompt,
            Self::ClearConfig => OutboundKind::NewConversation,
            Self::ClearStart => OutboundKind::ClearSetup,
            Self::Compact => OutboundKind::Compact,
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

/// A turn notification alone cannot distinguish a user turn from a
/// goal turn. Remember which turns have already finished or
/// received a containment interrupt. These are the same two slots the
/// live driver uses while a start is pending.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FailedStart {
    rpc: u64,
    candidate: Option<String>,
    successor: Option<String>,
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
    /// The config read's ID identifies this entire clear to viewers.
    /// Until commit the old root still owns every ordinary notification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clearing: Option<u64>,
    /// Autonomous work can begin before the resume reply. Only that
    /// reply can authorize associating this turn with the session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resume_turn: Option<(String, String)>,
    provider: String,
    failed: Option<String>,
    yolo: bool,
    /// The launch plan stays immutable. This root's effective overrides
    /// and the one turn that can change them live in format 14.
    #[serde(default, skip_serializing_if = "policy::Live::empty")]
    permissions: policy::Live,
    initial_id: Option<String>,
    /// Only the root's turn can be the target of a containment interrupt.
    /// A viewer's Stop also needs proof that a pending start got this ID.
    active_turn: Option<String>,
    /// The oldest stopping point for a history scan when the root is
    /// idle. A committed clear discards this conversation's boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_completed_turn: Option<String>,
    /// Keep input held across adoption until history and fresh live
    /// settings establish that the root can take it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recovery: Option<recovery::Recovery>,
    /// The prompt has already settled. The only work left for this
    /// RPC is to identify a turn that may need interrupting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    failed_start: Option<FailedStart>,
    #[serde(default)]
    input: input::Input,
    #[serde(default)]
    #[serde(skip_serializing_if = "settings::Settings::is_default")]
    settings: settings::Settings,
    #[serde(default)]
    #[serde(skip_serializing_if = "projection::Projection::is_default")]
    projection: projection::Projection,
    #[serde(default)]
    #[serde(skip_serializing_if = "children::Roster::is_default")]
    roster: children::Roster,
    /// Serialize metadata lookups so a burst of spawns cannot fill
    /// the RPC table and prevent the viewer from interrupting work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    child_read: Option<String>,
    #[serde(default)]
    #[serde(skip_serializing_if = "requests::Requests::is_default")]
    requests: requests::Requests,
    /// A settings report can beat thread/start. Until its reply identifies
    /// the root, keep only failed checks and the unrestricted bit by thread.
    /// A later, safer report cannot undo an earlier loss of containment.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    early_failures: std::collections::BTreeMap<String, bool>,
    /// Optional servers may retry. Their failures can be forgotten,
    /// unlike an early permission violation above.
    #[serde(default, skip_serializing_if = "notices::Failures::is_empty")]
    mcp_failures: notices::Failures,
    /// Uncommitted threads have no place in the current transcript.
    /// Discard this set on refusal, including a cancelled clear.
    #[serde(default, skip_serializing_if = "notices::Failures::is_empty")]
    early_mcp_failures: notices::Failures,
    /// A clear starts a new conversation on the same app-server stream.
    /// Its first unknown update has already been reported if this is set.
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

/// Check the writer's vocabulary before serde defaults erase the difference
/// between a missing field and an explicit null. Serde also accepts positional
/// arrays for structs. Require objects wherever these field names matter.
pub(super) fn state_fits_format(format: u16, saved: &Value) -> Result<(), String> {
    use super::checkpoint::{FORMAT_V11, FORMAT_V12, FORMAT_V13};

    if format < FORMAT_V11 {
        return Err("Codex requires format 11".into());
    }
    // The queue type is shared, but only Claude writes a prompt source.
    // Serde also accepts positional input with the queue at index two.
    let input = &saved["input"];
    if let Some(queue) = input
        .get("queue")
        .or_else(|| input.get(2))
        .and_then(Value::as_array)
        && queue
            .iter()
            .any(|entry| entry.get("synthetic").is_some() || entry.get(6).is_some())
    {
        return Err("a Codex queue cannot hold a Claude prompt source".into());
    }
    if format < super::checkpoint::FORMAT_V14 && saved.get("permissions").is_some() {
        return Err("Codex live permissions require format 14".into());
    }
    if format < super::checkpoint::FORMAT_V18
        && (input.get("accepted").is_some() || input.get(5).is_some())
    {
        return Err("accepted Codex steers require format 18".into());
    }
    let settings = &saved["settings"];
    if format < super::checkpoint::FORMAT_V17
        && (settings.get("compact").is_some()
            || settings["context"].get("source").is_some()
            || saved["pending"].as_array().is_some_and(|calls| {
                calls.iter().any(|p| {
                    let call = p.get("call").or_else(|| p.get(1));
                    call.is_some_and(|c| {
                        c == "Compact"
                            || c == "CompactGoal"
                            || c.get("Compact").is_some()
                            || c.get("CompactGoal").is_some()
                    })
                })
            }))
    {
        return Err("Codex compaction requires format 17".into());
    }
    let sent = &settings["sent"];
    if !saved.is_object() || settings.is_array() || sent.is_array() {
        return Err("invalid Codex settings checkpoint".into());
    }
    if format < FORMAT_V13
        && (settings.get("context").is_some() || settings.get("context_interrupted").is_some())
    {
        return Err("Codex context requires format 13".into());
    }
    if format < FORMAT_V12 {
        if saved.get("mcp_failures").is_some() || saved.get("early_mcp_failures").is_some() {
            return Err("Codex MCP failures require format 12".into());
        }
        if settings.get("unverified").is_some()
            || settings.get("retry_model").is_some()
            || sent.get("before").is_some()
            || sent.get("check").is_some()
            || saved["pending"].as_array().is_some_and(|calls| {
                calls.iter().any(|p| {
                    !p.is_object()
                        || p["call"] == "SwitchRead"
                        || p["call"].get("SwitchRead").is_some()
                })
            })
        {
            return Err("a Codex switch check requires format 12".into());
        }
    } else if sent["accepted"] == true && sent["check"].is_null() {
        // Even a second adoption *during* replay carries the explicit
        // legacy state. A missing check here would lose reply ownership.
        return Err("missing Codex switch check".into());
    }
    Ok(())
}

/// Drop display-only state from the encoder's copy before it has to
/// discard history. The live driver keeps its reading.
pub(super) fn omit_context(saved: &mut Value) -> bool {
    let staged = saved
        .pointer_mut("/settings/compact/pending")
        .and_then(Value::as_object_mut)
        .and_then(|p| p.remove("sample"))
        .is_some();
    saved
        .get_mut("settings")
        .and_then(Value::as_object_mut)
        .and_then(|settings| settings.remove("context"))
        .is_some()
        || staged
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
            clearing: None,
            resume_turn: None,
            provider: String::new(),
            failed: None,
            yolo: false,
            permissions: policy::Live::default(),
            initial_id: None,
            active_turn: None,
            last_completed_turn: None,
            recovery: None,
            failed_start: None,
            input: input::Input::default(),
            settings: settings::Settings::default(),
            projection: projection::Projection::default(),
            roster: children::Roster::default(),
            child_read: None,
            requests: requests::Requests::default(),
            early_failures: Default::default(),
            mcp_failures: Default::default(),
            early_mcp_failures: Default::default(),
            warned: false,
        }
    }

    /// Refuse ambiguous reply ownership and phases that could skip the
    /// gateway check. A ready stream is never initialized a second time.
    pub(super) fn restore(saved: Value) -> Result<Self, String> {
        // Serde can quote private input. Only the category survives
        // safely here, since a Value has no source position (R-0PMVC).
        let mut state: Self = serde_json::from_value(saved)
            .map_err(|error| format!("Codex state JSON error ({:?})", error.classify()))?;
        if state.next_id == 0
            || state.failed_start.as_ref().is_some_and(|start| {
                state.failed.is_none()
                    || state.root.is_none()
                    || start.rpc == 0
                    || start.rpc >= state.next_id
                    || start
                        .candidate
                        .as_deref()
                        .is_some_and(|id| !fits_stream_id(id))
                    || start
                        .successor
                        .as_deref()
                        .is_some_and(|id| !fits_stream_id(id))
            })
            || state.early_failures.len() > MAX_PENDING
            || state.early_failures.keys().any(|id| !fits_stream_id(id))
            || (!state.early_failures.is_empty()
                && !state
                    .pending
                    .iter()
                    .any(|p| matches!(p.call, Call::Start | Call::ClearStart)))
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
            || state
                .last_completed_turn
                .as_deref()
                .is_some_and(|id| state.root.is_none() || !fits_stream_id(id))
        {
            return Err("invalid Codex checkpoint bounds or request IDs".into());
        }
        let valid = match state.phase() {
            DriverPhase::Failed(_) => state.pending.is_empty() && state.active_turn.is_none(),
            DriverPhase::NotStarted => state.pending.is_empty() && state.provider.is_empty(),
            DriverPhase::Starting => match state.pending.as_slice() {
                [p] if p.id + 1 == state.next_id => match p.call {
                    Call::Initialize | Call::Gateway => state.provider.is_empty(),
                    Call::Models
                    | Call::Requirements
                    | Call::Config
                    | Call::Start
                    | Call::Resume => !state.provider.is_empty(),
                    Call::TurnStart
                    | Call::Compact
                    | Call::CompactGoal
                    | Call::Steer
                    | Call::Interrupt
                    | Call::ChildRead
                    | Call::SwitchRead
                    | Call::Recovery(_)
                    | Call::ClearConfig
                    | Call::ClearStart
                    | Call::Unsubscribe => false,
                },
                _ => false,
            },
            DriverPhase::Ready => {
                !state.provider.is_empty()
                    && state.pending.iter().all(|p| {
                        matches!(
                            p.call,
                            Call::Interrupt
                                | Call::Compact
                                | Call::CompactGoal
                                | Call::Steer
                                | Call::TurnStart
                                | Call::ChildRead
                                | Call::SwitchRead
                                | Call::Recovery(_)
                                | Call::ClearConfig
                                | Call::ClearStart
                                | Call::Unsubscribe
                        )
                    })
            }
        };
        if !valid {
            return Err("inconsistent Codex checkpoint phase".into());
        }
        let mut reads = state
            .pending
            .iter()
            .filter(|p| matches!(p.call, Call::Recovery(_)));
        match (&state.recovery, reads.next(), reads.next()) {
            (None, None, None) => {}
            (Some(scan), read, None)
                if state.clearing.is_none() && state.phase() == DriverPhase::Ready =>
            {
                scan.validate(read.map(|p| p.deadline_ms))?
            }
            _ => return Err("Inconsistent Codex recovery request.".into()),
        }
        state.permissions.validate(
            state.input.starting(),
            state.root.is_some(),
            &state.provider,
        )?;
        state.settings.validate()?;
        // The reading can outlive its turn, but never a loss of evidence
        // about the root or model. Discard it before journal replay.
        if !state.context_ready()
            || state.settings.context.is_some_and(|pair| {
                pair.source == farhelm_proto::direct_agent::ContextSource::CodexEstimate
                    && state.settings.compact.peer != Some(compact::Peer::V180)
            })
        {
            state.settings.context = None;
        }
        state.validate_opening()?;
        state.validate_compact()?;
        state.validate_mcp_failures()?;
        state.projection.validate()?;
        state.input.queue.restore()?;
        state.validate_switch()?;
        if state.active_turn.is_some() && state.input.active().is_none() {
            // A checkpoint from before local turn numbering can still
            // name running work. Keep it stoppable with an unknown age.
            state.input.restore_unnumbered()?;
        }
        if state
            .pending
            .iter()
            .filter(|p| p.call == Call::ChildRead)
            .count()
            != usize::from(state.child_read.is_some())
        {
            return Err("Inconsistent Codex metadata request.".into());
        }
        state
            .roster
            .validate_requests(state.root.as_deref(), state.child_read.as_deref())?;
        state
            .requests
            .validate(state.run_tag, |thread, turn, child| {
                state.failed.is_none()
                    && if child {
                        state.roster.child(thread, turn).is_some()
                    } else {
                        state.root.as_deref() == Some(thread)
                            && state.active_turn.as_deref() == Some(turn)
                            && state.input.accepts_requests()
                    }
            })?;
        state
            .roster
            .sync_waits(|thread| state.requests.child_waiting(thread));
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
            return Err(
                if matches!(call, Call::Start | Call::Resume | Call::ClearStart) {
                    "The Codex startup request is too large. Shorten the developer instructions on this host.".into()
                } else {
                    "The message is too large for Codex. Shorten it and try again.".into()
                },
            );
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

    /// Nothing depends on this answer. In particular an interrupt timeout
    /// mustn't issue another request or change the original failure.
    fn containment_interrupt(&mut self, root: &str, turn: &str, out: &mut Effects) {
        let _ = self.request(
            Call::Interrupt,
            json!({"threadId":root,"turnId":turn}),
            0,
            out,
        );
        self.pending.clear();
    }

    /// The RPC may have left the pending table through timeout or an
    /// ambiguous error. Neither proves the start didn't reach Codex.
    fn remember_start(&mut self, rpc: u64) {
        self.failed_start = Some(FailedStart {
            rpc,
            candidate: self.active_turn.clone(),
            successor: self.input.successor_id().map(str::to_owned),
        });
    }

    /// A root notification can beat the reply, but it can also be a
    /// goal turn. Interrupt it once and still honor a matching reply
    /// that identifies different work. No ordinary input resumes.
    fn late_start(&mut self, message: rpc::Message<'_>, out: &mut Effects) {
        let (Some(start), Some(root)) = (&mut self.failed_start, self.root.as_deref()) else {
            return;
        };
        let (turn, answered, finished) = match message {
            rpc::Message::Reply(id, result) if id == start.rpc => match result {
                Ok(reply) => (&reply["turn"]["id"], true, false),
                Err(error) if input::refused(error) => {
                    self.failed_start = None;
                    return;
                }
                Err(_) => return,
            },
            rpc::Message::Notification(method @ ("turn/started" | "turn/completed"), params)
                if params["threadId"].as_str() == Some(root) =>
            {
                (&params["turn"]["id"], false, method == "turn/completed")
            }
            _ => return,
        };
        let Some(id) = turn.as_str().filter(|id| fits_stream_id(id)) else {
            return;
        };
        let known =
            start.candidate.as_deref() == Some(id) || start.successor.as_deref() == Some(id);
        if answered {
            self.failed_start = None;
        } else if known {
            return;
        } else if start.candidate.is_none() {
            start.candidate = Some(id.to_owned());
        } else if start.successor.is_none() {
            // Bound unsolicited observations even if the reply never
            // comes. Only the exact RPC can settle the start.
            start.successor = Some(id.to_owned());
        } else {
            return;
        }
        if !known && !finished {
            let root = root.to_owned();
            self.containment_interrupt(&root, id, out);
        }
    }

    /// A containment failure is terminal even when interruption succeeds.
    /// The process and work it launched can outlive this protocol session.
    fn fail(&mut self, why: String, out: &mut Effects) {
        if self.failed.is_some() {
            return;
        }
        self.permissions.lost(out);
        out.withdraw_unsent = true;
        self.recovery = None;
        let before = self.roster.snapshot();
        self.requests.end(out);
        self.child_read = None;
        self.roster.gap();
        self.publish_roster(before, out);
        self.early_failures.clear();
        self.early_mcp_failures = Default::default();
        if let Some(start) = self.pending.iter().find(|p| p.call == Call::TurnStart) {
            self.remember_start(start.id);
        }
        self.pending.clear();
        self.settings.abandon_switch(out);
        let active = self
            .input
            .containment_turn(self.active_turn.as_deref())
            .map(str::to_owned);
        self.active_turn = None;
        self.clearing = None;
        // A resumed goal can already be running before the opening
        // reply authorizes the root. Contain that turn too.
        let early = self.resume_turn.take();
        let detail = if self.root.is_some() || early.is_some() {
            if let Some((root, turn)) = self.root.clone().zip(active).or(early)
                // History can already have released a deferred Stop in this step.
                && !out.outbound.iter().any(|m| m.kind == OutboundKind::Cancel)
            {
                self.containment_interrupt(&root, &turn, out);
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
        self.compact_goal(false, out);
        self.projection.end(self.run_tag, out);
        self.end_input(out);
        self.finish_compact(CompactStatus::Uncertain, out);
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
        end_offset: u64,
    ) -> Result<(), String> {
        match call {
            Call::Compact => return self.compact_reply(result, now_ms, out),
            Call::CompactGoal => {
                let inactive = self
                    .root
                    .as_deref()
                    .zip(result.ok())
                    .is_some_and(|(root, r)| probe::classify(r, root) == probe::Goal::Inactive);
                self.compact_goal(inactive, out);
                return Ok(());
            }
            Call::SwitchRead => {
                self.switch_reply(result.ok(), now_ms, out, end_offset);
                return Ok(());
            }
            Call::ChildRead => {
                self.child_metadata(result.ok().map(|r| &r["thread"]));
                return Ok(());
            }
            Call::ClearConfig | Call::ClearStart => {
                self.clear_reply(call, result, plan, now_ms, out, end_offset);
                return Ok(());
            }
            Call::Unsubscribe => {
                if !matches!(
                    result.ok().and_then(|v| v["status"].as_str()),
                    Some("unsubscribed" | "notSubscribed" | "notLoaded")
                ) {
                    Self::unsubscribe_warning(out);
                }
                return Ok(());
            }
            Call::TurnStart | Call::Steer => {
                return self.settle_input(call, result, false, now_ms, out);
            }
            Call::Interrupt => {
                if result.is_err() {
                    self.interrupt_failed(out, "Codex did not accept the stop request. You can ask to stop the turn again.");
                }
                return Ok(());
            }
            Call::Models => {
                match result {
                    Ok(page) => {
                        if self.settings.page(page, out) {
                            return self.request(
                                Call::Models,
                                self.settings.list(&self.provider),
                                now_ms,
                                out,
                            );
                        }
                    }
                    Err(_) => self.settings.list_failed(out),
                }
                return self.request(Call::Requirements, Value::Null, now_ms, out);
            }
            _ => {}
        }
        // A missing instruction value omits that override. A failed
        // config/read also loses the provider check, so it stops setup.
        let result = result.map_err(|error| rpc::failure(call.method(), error))?;
        match call {
            Call::Recovery(read) => self.history_reply(read, result, plan, now_ms, out),
            Call::Initialize => {
                if !result["codexHome"]
                    .as_str()
                    .is_some_and(|p| std::path::Path::new(p).is_absolute())
                {
                    return Err(
                        "Codex did not report its home folder. Update Codex on this host.".into(),
                    );
                }
                self.settings.compact.initialize(result);
                out.send(OutboundKind::Protocol, &json!({"method":"initialized"}));
                self.request(Call::Gateway, json!({}), now_ms, out)
            }
            Call::Gateway => {
                self.provider = policy::gateway(result)?.to_owned();
                self.request(
                    Call::Models,
                    self.settings.list(&self.provider),
                    now_ms,
                    out,
                )
            }
            Call::Requirements => {
                policy::requirements(result, plan)?;
                self.permissions.requirements(result, plan);
                self.request(
                    Call::Config,
                    json!({"cwd":plan.cwd,"includeLayers":true}),
                    now_ms,
                    out,
                )
            }
            Call::Config => self.open_thread(result, plan, now_ms, out),
            Call::Start | Call::Resume => {
                self.accept_opening(call, result, plan, now_ms, out, end_offset)
            }
            Call::Models
            | Call::Compact
            | Call::CompactGoal
            | Call::Interrupt
            | Call::TurnStart
            | Call::Steer
            | Call::ChildRead
            | Call::SwitchRead
            | Call::ClearConfig
            | Call::ClearStart
            | Call::Unsubscribe => {
                unreachable!("handled above")
            }
        }
    }

    /// Both a saved reading and a fresh one need the same root and
    /// model evidence. A pending clear still belongs to the old root.
    fn context_ready(&self) -> bool {
        self.confirmed
            && self.phase() == DriverPhase::Ready
            && self.recovery.is_none()
            && self
                .settings
                .context_model_known(self.active_turn.is_some())
    }

    /// A child can change settings and run turns on this stream. Its
    /// events say nothing about which work the root is doing or allowing.
    fn notification(
        &mut self,
        method: &str,
        params: &Value,
        plan: &LaunchPlan,
        out: &mut Effects,
        now_ms: u64,
        end_offset: u64,
    ) -> Result<(), String> {
        let thread = params["threadId"].as_str();
        // The current root stays live during a clear. Only prospective
        // roots need buffering before the ordinary thread filter.
        if method == notices::STARTUP
            && let Some(id) = thread
            && Some(id) != self.root.as_deref()
            && self.opening_thread()
        {
            self.early_mcp_failures.observe(id, params, None);
        }
        if method == "thread/settings/updated"
            && (self.root.is_none() || thread != self.root.as_deref())
        {
            self.opening_settings(thread, &params["threadSettings"], plan)?;
        }
        let Some(root) = self.root.as_deref() else {
            return self.observe_resume_turn(method, params, plan);
        };
        if method == "thread/settings/updated" && thread.is_none_or(str::is_empty) {
            return Err("Codex changed settings without identifying the conversation.".into());
        }
        // Track child lifetimes before the transcript's root filter.
        // Even an explicit parent link conveys no authority over a
        // different turn on the same thread.
        self.roster.observe(root, method, params, out.event_time);
        if let Some(thread) = thread {
            let turn = params["turnId"]
                .as_str()
                .or_else(|| params["turn"]["id"].as_str());
            if method == "serverRequest/resolved"
                || turn.is_some_and(|turn| {
                    Self::origin(root, self.decision_turn(), &self.roster, thread, turn).is_some()
                })
            {
                self.requests.observe(method, params, out);
            }
        }
        if thread != Some(root) {
            if thread.is_none_or(str::is_empty)
                && matches!(
                    method,
                    "turn/started"
                        | "turn/completed"
                        | "item/started"
                        | "item/completed"
                        | "thread/tokenUsage/updated"
                        | "model/rerouted"
                )
            {
                self.settings.compact.ambiguous();
            }
            return Ok(());
        }
        if let Some(scan) = &mut self.recovery {
            scan.observe(method, params)?;
        }
        if method == "thread/goal/updated" || method == "thread/goal/cleared" {
            let inactive = method == "thread/goal/cleared"
                || probe::classify(params, root) == probe::Goal::Inactive;
            self.compact_goal(inactive, out);
            return Ok(());
        }
        if self.settings.compact.covers_turn() {
            self.compact_event(method, params, now_ms, out)?;
            // An ordinary automatic compaction is a tool in the
            // transcript. This one already has a visible operation.
            if matches!(method, "item/started" | "item/completed")
                && params["item"]["type"] == "contextCompaction"
                || method == "rawResponse/completed"
            {
                return Ok(());
            }
        }
        let root = self.root.as_deref().expect("filtered root");
        match method {
            notices::STARTUP if self.mcp_failures.observe(root, params, Some(out)) => {}
            "warning" => out.notice(NoticeKind::Warning, notices::warning(params)),
            "thread/settings/updated" => {
                let settings = &params["threadSettings"];
                self.yolo |= plan.guarded && policy::unrestricted(&settings["sandboxPolicy"]);
                self.permissions.report(settings, plan, &self.provider)?;
                let waiting = self.settings.awaiting_confirmation();
                self.settings
                    .updated(settings, end_offset, self.input.active().is_some(), out);
                if waiting && !self.settings.awaiting_confirmation() {
                    // The notification also wins against an outstanding
                    // read or a retry deferred until turn completion.
                    self.pending.retain(|p| p.call != Call::SwitchRead);
                    self.release(now_ms, out);
                }
                self.recovery_settings(now_ms, out)?;
            }
            "turn/started" => {
                self.turn_started(params, out)?;
                if self.clearing.is_some() {
                    self.keep_root(
                        "Codex started work in the current conversation.",
                        now_ms,
                        out,
                    );
                }
            }
            "turn/completed" => self.turn_completed(params, now_ms, out)?,
            "item/started" | "item/completed" if params["item"]["type"] == "userMessage" => {
                self.user_message(params, now_ms, out)?;
            }
            "model/rerouted" => self.reroute_turn(params, out),
            "thread/tokenUsage/updated" => {
                // A pending submission can keep the completed turn on
                // screen until its reply arrives. Its reports are stale.
                if !self.settings.compact.running()
                    && let Some(turn) = params["turnId"].as_str()
                    && self.active_turn.as_deref() == Some(turn)
                    && !self.input.switch_completed()
                    && self.context_ready()
                {
                    self.settings.usage(&params["tokenUsage"], out);
                }
            }
            "serverRequest/resolved" | "thread/status/changed" | "thread/name/updated" => {}
            _ if self
                .projection
                .notification(self.run_tag, method, params, out) => {}
            _ if !self.warned => {
                self.warned = true;
                tracing::warn!(
                    method = notices::method_label(method),
                    "Unhandled Codex update"
                );
                out.notice(
                    NoticeKind::Info,
                    "Codex sent an update this version of Farhelm cannot display.".into(),
                );
            }
            _ => {}
        }
        Ok(())
    }

    /// A request without a proven live origin still needs an explicit
    /// negative reply. The registry also checks that even this reply
    /// couldn't answer a different request under the same server ID.
    fn origin<'a>(
        root: &str,
        live: Option<&str>,
        roster: &'a children::Roster,
        thread: &str,
        turn: &str,
    ) -> Option<requests::Origin<'a>> {
        if root == thread {
            return (live == Some(turn)).then_some(requests::Origin::Root);
        }
        roster.child(thread, turn).map(requests::Origin::Child)
    }

    /// Stop can keep the turn visible while its interrupt is pending.
    /// Don't give later callbacks any authority in this interval.
    fn decision_turn(&self) -> Option<&str> {
        self.active_turn
            .as_deref()
            .filter(|_| self.input.accepts_requests())
    }

    /// The decision and its effect on the child's activity count
    /// belong to the same checkpoint. Never rely on another status
    /// notification to arrive after a viewer's answer.
    fn publish_roster(&mut self, before: Subagents, out: &mut Effects) {
        // A new goal report can't establish whether a lost worker is
        // still running. Keep Compact unavailable on this stream.
        if self.roster.lost_coverage() {
            self.compact_goal(false, out);
        }
        // A child can finish by status alone, including a metadata
        // reply. Don't leave a decision open awaiting an item end.
        if let Some(root) = self.root.as_deref() {
            let live = self
                .active_turn
                .as_deref()
                .filter(|_| self.input.accepts_requests());
            self.requests.retain_active(
                |thread, turn| Self::origin(root, live, &self.roster, thread, turn).is_some(),
                out,
            );
        }
        self.roster
            .sync_waits(|thread| self.requests.child_waiting(thread));
        let after = self.roster.snapshot();
        if before != after {
            out.event(DirectAgentOutput::SubagentsUpdated(after));
        }
    }

    /// Read only metadata for an activity that needs a link. Reserve
    /// room for a settings read, a prompt and an interrupt even if
    /// no child read answers.
    fn read_child(&mut self, now_ms: u64, out: &mut Effects) {
        if self.failed.is_some()
            || self.root.is_none()
            || self.child_read.is_some()
            || self.pending.len() >= MAX_PENDING - 3
        {
            return;
        }
        if let Some(thread) = self.roster.take_read() {
            let params = json!({"threadId":thread,"includeTurns":false});
            self.child_read = Some(thread);
            if self.request(Call::ChildRead, params, now_ms, out).is_err() {
                self.child_metadata(None);
            }
        }
    }

    /// Timeouts and errors leave coverage incomplete. Neither can
    /// turn a provisional thread into a valid approval origin.
    fn child_metadata(&mut self, thread: Option<&Value>) {
        if let (Some(root), Some(expected)) = (&self.root, self.child_read.take()) {
            self.roster
                .metadata(root, &expected, thread.unwrap_or(&Value::Null));
        }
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
        if plan
            .conversation
            .as_deref()
            .is_some_and(|id| validate_named_conversation(id).is_err())
        {
            self.fail(
                "Codex cannot resume an invalid conversation ID.".into(),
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
        self.pending
            .iter()
            .map(|p| p.deadline_ms)
            .chain(self.input.retry_ms)
            .chain(self.settings.compact.deadline())
            .chain(self.switch_deadline())
            .chain(
                self.recovery
                    .as_ref()
                    .and_then(recovery::Recovery::settings_deadline),
            )
            .min()
    }

    fn on_deadline(&mut self, now_ms: u64, out: &mut Effects) {
        if self
            .settings
            .compact
            .deadline()
            .is_some_and(|d| d <= now_ms)
        {
            self.fail("Codex didn't confirm whether compaction finished. The conversation may have been compacted.".into(),out);
            return;
        }
        if self.switch_deadline().is_some_and(|at| at <= now_ms) {
            self.lose_switch(out);
            self.release(now_ms, out);
            return;
        }
        if self
            .recovery
            .as_ref()
            .and_then(recovery::Recovery::settings_deadline)
            .is_some_and(|at| at <= now_ms)
        {
            self.fail(recovery::UNVERIFIED.into(), out);
            return;
        }
        if let Some(index) = self.pending.iter().position(|p| p.deadline_ms <= now_ms) {
            let p = self.pending.remove(index);
            if p.call == Call::CompactGoal {
                // Keep the goal unknown until a live update or another
                // opening establishes it. No retry on a timer.
                return;
            }
            if p.call == Call::SwitchRead {
                self.lose_switch(out);
                self.release(now_ms, out);
                return;
            }
            if p.call == Call::ChildRead {
                let before = self.roster.snapshot();
                self.child_metadata(None);
                self.read_child(now_ms, out);
                self.publish_roster(before, out);
                return;
            }
            if matches!(p.call, Call::ClearConfig | Call::ClearStart) {
                self.keep_root("Codex did not answer in time.", now_ms, out);
                return;
            }
            if p.call == Call::Unsubscribe {
                Self::unsubscribe_warning(out);
                return;
            }
            if p.call == Call::Models {
                self.settings.list_failed(out);
                if let Err(reason) = self.request(Call::Requirements, Value::Null, now_ms, out) {
                    self.fail(reason, out);
                }
                return;
            }
            if p.call == Call::Interrupt {
                self.interrupt_failed(out, "Codex did not confirm the stop request. If work continues, you can ask to stop the turn again.");
                return;
            }
            if p.call == Call::TurnStart {
                self.remember_start(p.id);
            }
            self.fail(
                format!(
                    "Farhelm timed out waiting for Codex to answer {}. The request may have taken effect.",
                    rpc::request_name(p.call.method())
                ),
                out,
            );
        } else if self.input.retry_ms.is_some_and(|at| at <= now_ms) {
            self.release(now_ms, out);
        }
    }

    fn on_line(
        &mut self,
        line: &[u8],
        unsent: Option<&[OutboundKind]>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
        end_offset: u64,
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
        let before = self.roster.snapshot();
        let held = self.requests.holds_input();
        if self.settings.compact.running()
            && unsent.is_some_and(|kinds| kinds.contains(&OutboundKind::Compact))
        {
            // An earlier line can only describe unrelated work. Never
            // attribute it to a write the host couldn't have delivered.
            match &message {
                rpc::Message::Reply(id, _)
                    if self
                        .pending
                        .iter()
                        .any(|p| p.id == *id && p.call == Call::Compact) =>
                {
                    return;
                }
                rpc::Message::Notification(
                    method @ ("turn/started" | "item/started" | "thread/goal/updated"),
                    params,
                ) if params["threadId"].as_str() == self.root.as_deref() => {
                    self.compact_conflict(*method == "turn/started", out)
                }
                _ => {}
            }
        }
        let result = match message {
            rpc::Message::Request(id, method, params) => {
                let live = self.decision_turn();
                let origin = self
                    .root
                    .as_deref()
                    .filter(|_| self.failed.is_none() && self.clearing.is_none())
                    .and_then(|root| {
                        Self::origin(
                            root,
                            live,
                            &self.roster,
                            params["threadId"].as_str()?,
                            params["turnId"].as_str()?,
                        )
                    });
                self.requests
                    .receive(self.run_tag, id, method, params, origin, out);
                if self.requests.waiting() > 0 || !self.requests.questions().is_empty() {
                    self.permissions.intervened(out);
                }
                Ok(())
            }
            _ if self.failed.is_some() => return self.late_start(message, out),
            rpc::Message::UnmatchedReply => return,
            rpc::Message::Notification(method, params) => {
                self.notification(method, params, plan, out, now_ms, end_offset)
            }
            rpc::Message::Reply(id, result) => {
                // A late or repeated reply settles nothing. In particular
                // it can't advance the next stage of setup.
                let Some(index) = self.pending.iter().position(|p| p.id == id) else {
                    return;
                };
                let pending = self.pending.remove(index);
                let reply = self.reply(pending.call, result, plan, now_ms, out, end_offset);
                // A failure after acceptance (e.g. sending a deferred
                // Stop) no longer has an outstanding start.
                if reply.is_err() && pending.call == Call::TurnStart && self.input.starting() {
                    self.remember_start(id);
                }
                reply
            }
        };
        if let Err(reason) = result {
            self.fail(reason, out)
        } else if out.protocol_broken.is_none() {
            if self.roster.background_count() > 0 {
                self.permissions.intervened(out);
            }
            if held && !self.requests.holds_input() {
                self.release(now_ms, out);
            }
            self.read_child(now_ms, out);
            self.publish_roster(before, out);
            // The host may still be writing an earlier message. A
            // decision or background task that arrived meanwhile
            // revokes admission before the compact leaves our queue.
            if self.settings.compact.running()
                && unsent.is_some_and(|kinds| kinds.contains(&OutboundKind::Compact))
                && (!self.context_ready()
                    || self.requests.waiting() != 0
                    || !self.requests.questions().is_empty()
                    || self.roster.background_count() != 0
                    || self.roster.incomplete())
            {
                self.compact_conflict(false, out);
            }
        }
    }

    /// Only an idle root can accept a choice. Prompt admission and
    /// changes share the runtime lock, so this check also fences a race
    /// with the next turn or with a callback from a child.
    fn permission_offer(
        &self,
        plan: &LaunchPlan,
    ) -> Option<Box<farhelm_proto::direct_agent::permissions::PermissionOffer>> {
        let busy = self.settings.compact.running()
            || self.roster.background_count() > 0
            || self.phase() != DriverPhase::Ready
            || self.clearing.is_some()
            || self.recovery.is_some()
            || self.input.active().is_some()
            || !self.input.queue.is_empty()
            || self.requests.waiting() > 0
            || !self.requests.questions().is_empty()
            || self.settings.awaiting_confirmation();
        self.permissions.offer(
            plan,
            busy.then(|| "Wait for Codex to finish before changing permissions.".into()),
            // Unlike a pick, a clear can leave background work running.
            self.clear_refusal(),
        )
    }

    fn change_permission(
        &mut self,
        change: &farhelm_proto::direct_agent::permissions::PermissionChange,
        plan: &LaunchPlan,
        out: &mut Effects,
    ) -> Result<(), String> {
        use farhelm_proto::direct_agent::permissions::PermissionTarget;
        let mut offer = self
            .permission_offer(plan)
            .ok_or("Codex hasn't reported its permissions yet.")?;
        offer.binding = Some(change.binding);
        if !offer.permits(change) {
            return Err("Check the current Codex permissions.".into());
        }
        match &change.target {
            PermissionTarget::Choose(id) => self.permissions.stage(id, change.request),
            PermissionTarget::RestoreOnClear => {
                self.start_clear(plan, out.event_time.unwrap_or_default(), out)
            }
        }
    }

    fn expire_permission(&mut self) -> bool {
        self.permissions.expire()
    }

    fn gather_prompts(&mut self, on: bool) {
        self.input.gathering = on;
    }

    fn release_prompts(&mut self, now_ms: u64, out: &mut Effects) {
        self.release(now_ms, out);
    }

    fn on_input(
        &mut self,
        input: DirectAgentInput,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        match input {
            DirectAgentInput::Compact { request_id, .. } => {
                self.start_compact(request_id, now_ms, out)
            }
            DirectAgentInput::Stop {
                target: farhelm_proto::direct_agent::StopTarget::Compact { request_id },
            } => self.stop_compact(&request_id, now_ms, out),
            // The internal peer turn is never exposed as a Stop target.
            DirectAgentInput::Stop {
                target: farhelm_proto::direct_agent::StopTarget::Turn { .. },
            } if self.settings.compact.covers_turn() => Ok(()),
            DirectAgentInput::SendPrompt { .. }
            | DirectAgentInput::SetConfigOption { .. }
            | DirectAgentInput::NewConversation
                if self.settings.compact.running() =>
            {
                Err("Wait for compaction to finish.".into())
            }
            DirectAgentInput::RespondPermission { .. }
            | DirectAgentInput::RespondQuestion { .. }
                if self.phase() == DriverPhase::Ready && self.clearing.is_none() =>
            {
                if self
                    .recovery
                    .as_ref()
                    .is_some_and(|scan| !scan.settings_verified)
                    && !matches!(&input, DirectAgentInput::RespondPermission {option_id, ..} if matches!(option_id.as_str(), "decline" | "cancel"))
                {
                    return Err(
                        "Wait for Codex to confirm the session permissions before answering."
                            .into(),
                    );
                }
                let before = self.roster.snapshot();
                self.requests.answer(&input, out)?;
                self.publish_roster(before, out);
                self.release(now_ms, out);
                Ok(())
            }
            DirectAgentInput::NewConversation if self.permissions.restores(plan) => {
                Err("Review the launch permissions before clearing.".into())
            }
            DirectAgentInput::NewConversation => self.start_clear(plan, now_ms, out),
            DirectAgentInput::Stop {
                target: farhelm_proto::direct_agent::StopTarget::Pending { id },
            } => {
                if self.clearing == Some(id) {
                    self.keep_root("You stopped the request.", now_ms, out);
                }
                Ok(())
            }
            DirectAgentInput::SendPrompt {
                synthetic: _,
                text,
                attachments,
                recordings,
                prompt_id,
                intent,
                steer_turn,
            } => self.submit(
                super::prompts::QueuedPrompt {
                    synthetic: false,
                    text,
                    attachments,
                    recordings: recordings.into_iter().map(Into::into).collect(),
                    prompt_id: Some(prompt_id),
                    intent: intent.into(),
                    steer_turn,
                },
                now_ms,
                out,
            ),
            DirectAgentInput::Stop { target } => self.stop_input(target, now_ms, out),
            DirectAgentInput::SetConfigOption { option_id, value }
                if self.phase() == DriverPhase::Ready
                    && self.clearing.is_none()
                    && self.recovery.is_none() =>
            {
                if self.blocking_question() {
                    return Err("Answer the question before changing the model or effort.".into());
                }
                self.settings
                    .select(&option_id, &value, self.input.active().is_some(), out)
            }
            _ => Err("Codex is not accepting that input.".into()),
        }
    }

    /// A gap can hide both a settings change and a callback withdrawal.
    /// Preserve the root and pending delivery evidence, but trust no old
    /// callback or child lookup. A normal reattachment skips this path.
    fn on_gap(
        &mut self,
        unsent: &[OutboundKind],
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        if self.phase() == DriverPhase::NotStarted || self.failed.is_some() {
            return;
        }
        out.event_time = None;
        // History can prove prompt delivery but cannot establish the
        // policy that governed a turn whose answer fell in the gap.
        if self.permissions.dispatched() {
            self.fail(
                "Farhelm lost the reply to a Codex permission change.".into(),
                out,
            );
            return;
        }
        self.permissions.gap(out);
        self.settings.compact.gap(self.active_turn.is_some());
        self.compact_goal(false, out);
        // A turn that began before Compact reached Codex is on the
        // viewer's screen, so it needs the same warning as any other.
        if !self.settings.compact.covers_turn() {
            self.input.lose_continuity(out);
        }
        self.settings.context_interrupted = true;
        self.settings
            .set_context(None, self.input.active().is_some(), out);
        // Even an exact prompt echo recovered from history can't tell
        // us whether another turn changed the defaults in the gap.
        self.lose_switch(out);
        self.requests.gap(out);
        // A prompt or grant in the write-ahead suffix could still go
        // out under changed permissions. Only a terminal failure can
        // withdraw that suffix and settle the associated prompt record.
        if self.phase() != DriverPhase::Ready
            || self.clearing.is_some()
            || self.recovery.is_some()
            || unsent
                .iter()
                .any(|kind| !matches!(kind, OutboundKind::Protocol | OutboundKind::Cancel))
        {
            self.fail(
                "Farhelm lost Codex output and can't verify the session settings.".into(),
                out,
            );
            return;
        }
        self.projection.end(self.run_tag, out);
        let before = self.roster.snapshot();
        self.roster.gap();
        self.child_read = None;
        self.pending.retain(|p| p.call != Call::ChildRead);
        self.publish_roster(before, out);
        if let Err(reason) = self.recover(plan, now_ms, out) {
            self.fail(reason, out);
        } else {
            self.read_child(now_ms, out);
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

    fn on_end(&mut self, why: SessionEnd, _now_ms: u64, out: &mut Effects) {
        self.compact_goal(false, out);
        self.permissions.lost(out);
        self.settings.abandon_switch(out);
        self.early_failures.clear();
        self.early_mcp_failures = Default::default();
        self.failed_start = None;
        if matches!(
            self.phase(),
            DriverPhase::NotStarted | DriverPhase::Starting
        ) {
            // Preserve the runtime's special handling of Stop during setup.
            self.failed = Some(super::runtime::ENDED_BEFORE_OPENING.to_owned());
        }
        self.active_turn = None;
        self.recovery = None;
        self.clearing = None;
        self.resume_turn = None;
        self.pending.clear();
        let before = self.roster.snapshot();
        self.child_read = None;
        self.requests.end(out);
        match why {
            SessionEnd::AgentEnded => self.roster = children::Roster::default(),
            SessionEnd::ProtocolBroken => self.roster.gap(),
        }
        self.publish_roster(before, out);
        self.projection.end(self.run_tag, out);
        self.end_input(out);
        self.finish_compact(CompactStatus::Uncertain, out);
    }

    // The runtime gives a broken stdin five seconds to turn into a
    // normal exit. A lost setup message cannot be retried independently.
    fn on_undelivered(&mut self, kind: OutboundKind, _plan: &LaunchPlan, out: &mut Effects) {
        if kind == OutboundKind::Compact {
            self.finish_compact(CompactStatus::Failed, out);
        }
        if matches!(
            kind,
            OutboundKind::NewConversation | OutboundKind::ClearSetup
        ) && self.clearing.is_some()
        {
            self.abandon_clear("The request could not reach Codex.", out);
            self.end_input(out);
        }
        if kind == OutboundKind::Prompt {
            self.input_lost(None, out);
        }
    }

    fn on_prompt_lost(&mut self, id: &str, now_ms: u64, out: &mut Effects) {
        if self.unanswered(id) {
            self.input_lost(Some(now_ms), out);
        }
    }

    fn pending_prompt(&self, id: &str) -> Option<QueuedPrompt> {
        self.input_pending(id)
    }

    fn prompt_turn(&self, id: &str) -> Option<u64> {
        self.input_turn(id)
    }

    fn prompt_ledger(&self) -> String {
        format!("{:016x}", self.run_tag)
    }
    fn set_initial_id(&mut self, id: String) {
        self.initial_id = Some(id);
    }
    // Only a matching RPC result or the exact client ID proves
    // receipt. This driver never infers it from later output activity.
    fn on_prompt_written(&mut self, _id: &str, _ignore_through: Option<u64>) {}

    // The byte position lets adoption check an inherited mutation
    // even when Codex replied before the host acknowledged the write.
    fn on_compact_cancelled_before_handoff(&mut self, out: &mut Effects) {
        self.finish_compact(CompactStatus::Stopped, out);
    }

    fn compact_assigned(&mut self, start: Option<u64>) {
        self.settings.compact.start = start;
    }
    fn on_replay_start(&mut self, _end: u64) {}
    // Keep the submission until on_undelivered or on_prompt_lost can
    // retire the turn and return any held steers in the same step.
    fn forget_prompt(&mut self, _id: &str) {}

    fn restore_prompts(&mut self, restored: &mut Restored) -> Result<(), String> {
        if restored.format < super::checkpoint::FORMAT_V21 && self.input.has_joined() {
            return Err("a turn with several prompts requires format 21".into());
        }
        self.validate_compact_write(restored)?;
        // A steer adds a prompt to a goal without starting it. Only
        // the saved launch distinguishes a possible early resume from
        // a fresh thread. An observed successor started after opening.
        if restored.format < super::checkpoint::FORMAT_V13
            && let Some(turn) = self.input.active()
        {
            let resumed_goal = turn.turn == 1
                && self.root.is_some()
                && self.root == restored.plan.conversation
                && self.input.successor_id().is_none();
            // A successor published after a delayed reply has a new
            // local number and can lose its predecessor's gap marker.
            let possible_loss =
                turn.uncertain || (turn.turn > 1 && self.projection.legacy_gap_possible());
            self.settings
                .restore_legacy_context(possible_loss, resumed_goal);
        }
        // Only the runtime has the saved launch plan here. A damaged
        // checkpoint must not aim an interrupt at a different thread
        // or turn an outstanding named resume into a fresh start.
        if self
            .resume_turn
            .as_ref()
            .is_some_and(|(thread, _)| restored.plan.conversation.as_ref() != Some(thread))
            || self.pending.iter().any(|p| {
                matches!(p.call, Call::Start | Call::Resume)
                    && (p.call == Call::Resume) != restored.plan.conversation.is_some()
            })
        {
            return Err("Codex opening disagrees with the saved launch".into());
        }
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
            self.initial_id = Some(initial.clone());
            return self.restore_input(restored, Some(&initial));
        }
        self.restore_input(restored, None)
    }

    /// Reserve one full prompt, an answer (or the unsubscribe after
    /// a clear), a child lookup, a settings read and enough
    /// short denials to cancel every callback. A grant fits 256 KiB of
    /// scope, a form answer 64 KiB of viewer input plus local IDs. The
    /// extra 512 KiB covers either answer plus the short messages.
    fn step_bound(&self) -> StepBound {
        StepBound {
            messages: 4
                + super::acp::MAX_PENDING_PERMISSIONS
                + farhelm_proto::direct_agent::DIRECT_AGENT_MAX_PENDING_QUESTIONS,
            bytes: agent_host::protocol::MAX_INPUT + 512 * 1024,
        }
    }

    fn on_restored(&mut self, format: u16, _unrecorded_loss: bool, ended: bool, out: &mut Effects) {
        if ended {
            self.settings.context = None;
        }
        if format == super::checkpoint::FORMAT_V11 {
            // The older on_end left picks in place, and no later step
            // reaches a session that is already over.
            if ended || self.failed.is_some() {
                self.settings.abandon_switch(out);
                return;
            }
            self.restore_legacy_switch();
            // Replay can't identify the original turn's settings
            // after a successor or a gap in the output.
            if self.legacy_switch()
                && (self.recovery.is_some() || self.input.successor_id().is_some())
            {
                self.lose_switch(out);
            }
        }
    }
    fn has_unsettled_restored(&self) -> bool {
        self.legacy_switch()
    }
    fn settle_restored(&mut self, now_ms: u64, out: &mut Effects) {
        if self.legacy_switch() {
            self.lose_switch(out);
            self.release(now_ms, out);
        }
    }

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
            turn: self
                .input
                .active()
                .filter(|_| !self.settings.compact.covers_turn())
                .map(|t| t.turn),
            waiting: self.requests.waiting(),
        }
    }
    fn pending_change(&self, _plan: &LaunchPlan) -> Option<PendingChange> {
        self.clearing.map(|id| PendingChange {
            id,
            kind: farhelm_proto::direct_agent::PendingKind::Clear {
                can_give_up: true,
                named: false,
            },
        })
    }
    fn queued_prompts(&self) -> Vec<QueuedPrompt> {
        self.input.listing()
    }
    fn prompt_wait(&self, prompt_id: &str) -> Option<WaitsOn> {
        self.input
            .prompt_wait(prompt_id)
            .filter(|_| !self.settings.compact.covers_turn())
    }
    fn queued(&self, prompt_id: &str) -> bool {
        self.input.queue.contains(prompt_id)
    }

    fn unconfirmed_conversation(&self) -> Option<&str> {
        self.root.as_deref().filter(|_| !self.confirmed)
    }

    fn view(&self) -> DriverView {
        DriverView {
            phase: self.phase(),
            turn: self
                .input
                .active()
                .filter(|_| !self.settings.compact.covers_turn()),
            pending_permissions: self.requests.permissions(),
            pending_questions: self.requests.questions(),
            subagents: self.roster.snapshot(),
            meta: self.settings.meta(self.input.active().is_some()),
            plan: self.projection.plan.clone(),
            yolo_latched: self.yolo,
            conversation: self.root.clone().filter(|_| self.confirmed),
            continues_no_conversation: false,
        }
    }

    fn after_supervisor_restart(&mut self) -> bool {
        // A later restriction never clears an earlier unrestricted report.
        false
    }

    fn settled_config_overrides(&self) -> Option<DirectConfigOverrides> {
        self.settings.settled()
    }
    fn prior_choices(&self) -> Option<DirectConfigOverrides> {
        self.settings.settled()
    }
    fn config_accepted_at(&self) -> u64 {
        self.settings.latest_position()
    }

    fn save(&self) -> Value {
        serde_json::to_value(self).expect("Codex state always encodes")
    }
}

#[cfg(test)]
mod tests;
