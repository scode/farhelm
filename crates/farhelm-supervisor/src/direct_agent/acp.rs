//! Layer 2: the Agent Client Protocol (ACP) version 1 driver, JSON-RPC 2.0
//! over newline-delimited JSON on the agent's stdin and stdout.
//!
//! The types here are this crate's own and minimal (`R-WT484`/`R-M19G2`: no
//! dependency for a protocol this small): incoming messages are read as
//! JSON values and only the fields the driver uses are parsed, tolerantly,
//! so an agent that sends more than ACP 1 names (newer fields, `_meta`) is
//! never refused for it. Outgoing messages are built with `serde_json`.
//!
//! What the driver does, in the order a session lives:
//!
//! 1. **Handshake**: `initialize` with protocol version 1 and client
//!    capabilities that offer no file system and no terminal, so the agent
//!    runs its tools itself, in its own working directory and process tree
//!    (R-KT45S/R-BN9KY). An answer with another protocol version fails the
//!    run before anything is opened (`other_protocol_version`).
//! 2. **Open**: `session/new`, or for a launch that continues a
//!    conversation, normally `session/resume` when the agent advertises it,
//!    `session/load` when it advertises that instead or the resume fails
//!    (its history replay is the transcript, so the runtime sets a carried
//!    transcript aside for it). A Restart without conversation content
//!    tries load first, then resume on refusal. After an interrupted load
//!    it tries resume first so a hung load cannot lock the user out.
//!    The replay is the earlier run's: requests
//!    held when the load is sent (made while a failed resume was out) and
//!    any made while it runs are answered cancelled, and the tool calls it
//!    showed are forgotten once it finishes, those left running reported
//!    cancelled, so none lends its command, paths or diff to this run's
//!    requests ([`AcpDriver::forget_replayed_calls`]). When the
//!    conversation cannot be continued (neither is advertised, the one
//!    tried last fails, or the answer names another conversation), the run
//!    fails: neither a named start (R-JE2Q9) nor a Restart (R-75ND8) ever
//!    goes on in another conversation, new or old, in place of the one it
//!    names (`AcpDriver::cannot_continue`). The
//!    adapter's `_meta` rides on whichever call is made.
//! 3. **Configure**: Guarded's mode, model and effort (saved choice IDs
//!    on plain Restart when present, otherwise launch selectors), then
//!    the initial prompt, one step at a time, each waiting for the previous
//!    answer. A Guarded conversation must be in an asking mode before
//!    the other settings go out and stay in one through setup. Losing
//!    Guarded fails the run before its first turn, even if the agent
//!    switches back before answering (R-QJB3P, `AcpDriver::guard_not_applied`).
//! 4. **Turns**: `session/prompt` per prompt, `session/update`
//!    notifications mapped onto the stream's protocol-neutral events, and
//!    the agent's `session/request_permission` requests held until the user
//!    answers. `session/cancel` answers every pending request as cancelled,
//!    as ACP requires of a client. The agent's forms (`elicitation/create`)
//!    are held the same way on a connection that was offered them
//!    ([`AcpDriver::on_elicitation`], [`elicitation`]).
//! 5. **A fresh conversation** (`/clear`,
//!    [`DirectAgentInput::NewConversation`]): only once ready and idle (no
//!    turn, permission request, form, unanswered setting change or other
//!    clear) with no prompt waiting does `session/new` open a new
//!    conversation on the running agent ([`Phase::Clearing`]). Otherwise it
//!    is refused and changes nothing
//!    ([`AcpDriver::new_conversation_refusal`]). It is not a second
//!    startup: the session stays Idle, the initial prompt is never sent
//!    again, and a refusal or an answer naming no new conversation keeps
//!    the current conversation and its transcript, with a warning. A
//!    permission request while it runs, or naming a conversation other than
//!    the run's, is answered cancelled: it belongs to a conversation the
//!    user left or does not have yet (R-BWGME). [`clear`] applies Guarded,
//!    model and effort in the background. Until the final reply, Escape
//!    or a failed setup keeps the old conversation, transcript and capture.
//!    The switch publishes all three together. The YOLO latch belongs to
//!    the run, so it survives even a successful clear.
//!
//! A prompt that arrives while the agent cannot take it waits in a short
//! queue and, unless taken back, goes oldest first as soon as it can.
//! When the agent cannot take one depends on the adapter
//! ([`AcpAdapter::takes_prompt_mid_turn`], copied into the session's meta
//! when it opens and kept across a fresh conversation): an agent that takes
//! prompts only between turns waits for the open turn to end; one that
//! takes them mid-turn gets each at once, the open turn ending as superseded
//! in the same step and its running tool calls carrying over into the new
//! turn, except while a permission request or a form is pending or after a
//! cancel was sent (`CONTRACT.md`, R-S4ME6). Either kind waits while the
//! session starts and while a fresh conversation is opened. What waited
//! goes out together, in one `session/prompt` that opens one turn
//! ([`AcpDriver::send_queued`]). [`TurnEnd`]
//! names the three ways a turn ends here and what each does to its tool
//! calls and the queue.
//!
//! A run that fails ([`Phase::Failed`], at any step) is over for
//! good: the driver forgets every request it was still waiting on, so a
//! late answer cannot reopen the session, refuses every later prompt,
//! permission answer and setting, and answers a permission request the
//! agent makes as cancelled, so nothing the user does reaches the agent.
//! A `session/load` still replaying when the run fails, or when the agent
//! ends, gives the carried transcript back (`Rehydrate::Failed`). The
//! agent's process is left to the session's lifecycle verbs (Stop,
//! Restart, Replace, Delete), as after any failed start.
//!
//! Everything one step sends is bounded ([`STEP_BOUND`]), since the
//! runtime takes a step only while its record of unwritten messages has
//! room for that much (`CONTRACT.md`, R-PS4ZX). The conversation ID, which
//! every prompt, setting and cancel repeats, is part of that: it is held to
//! [`MAX_SENT_CONVERSATION_ID`] bytes when the run opens or resumes a
//! conversation, and a run restored with a longer one (or an empty one, or
//! one holding control characters, which openings refuse too) sends
//! nothing that carries it ([`AcpDriver::conversation_fits`]).
//!
//! A permission request carries the whole action it asks about
//! ([`PermissionWait::details`], R-2G0T3): what the request itself says,
//! merged with what the agent had already reported about the call
//! ([`CallRef::action`]), exact and uncut, so the ask bar never depends on
//! the transcript, whose copy of a call is cut to its event bound and can
//! be trimmed away. An action this driver cannot hold whole (a path the
//! stream cannot carry, content it cannot show, more than the pending
//! budget) gets the request answered cancelled with a warning, never shown
//! in part. The action is fixed when the request arrives: later updates to
//! the call reach its drawer, not the question already asked, so an answer
//! always approves what the viewer was shown under that request's ID.
//!
//! When output is lost, the driver can no longer say what the agent's tool
//! calls do: a call may have changed, ended or started in the lost part.
//! [`AcpState::tool_state_lost`] records that, and until the agent answers a
//! turn, only a call the agent starts after the loss can be asked about.
//! A switch replaces this guard with the new conversation's own,
//! including losses during setup. The calls that the loss ended
//! stay refused after that answer (below). A message Farhelm has to
//! ignore in a live conversation ([`AcpDriver::conversation_live`]) is such
//! a loss too when it may have been a tool call message: a notification
//! dropped for its length or damaged, another broken JSON object, a tool call
//! message that does not say which call it is about. Such a message is a
//! milder loss ([`AcpDriver::lose_kept_actions`]): the calls running then go
//! on, and can be asked about again once the agent has given their whole
//! action again. A damaged message that is not a notification may have been
//! an answer or a request, so it is lost output like a gap, not this milder
//! loss. Forgetting a running call there to make room for another
//! ([`AcpDriver::remember_call`]) is the mildest: what is known of the calls
//! still remembered holds, so they can be asked about as before.
//!
//! A call can also end here while the agent still works on it: its turn is
//! over, or output was lost. What it does is forgotten then, so a request
//! about it could show only its own wording. While the call is remembered,
//! such a request is refused until the agent ends the call itself or starts
//! it again ([`CallRef::ended_by_agent`], R-2G0T3).
//!
//! A checkpoint carries [`AcpState`] whole. That includes pending
//! request IDs in both directions, the permission requests and forms
//! ([`elicitation`]) waiting for an answer (with the agent's own JSON-RPC
//! IDs, so an answer given after a supervisor restart still reaches the
//! request it answers), the turn in progress, the queued prompts and the
//! YOLO latch.
//! The latch is kept as saved through every restore. A switch during
//! initial setup becomes visible only if the run starts. From then on
//! only a supervisor restart may clear it, never set it
//! ([`DirectAgentDriver::after_supervisor_restart`], R-P951M).

use std::collections::VecDeque;

use farhelm_proto::direct_agent::permissions::*;
use farhelm_proto::direct_agent::{
    ActiveTurn, ClearObstacle, CommandInfo, ConfigCategory, ConfigChoice, ConfigOption,
    ContextUsage, DIRECT_AGENT_MAX_ID_BYTES, DIRECT_AGENT_MAX_LIST,
    DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES, DIRECT_AGENT_MAX_QUEUED_PROMPTS, DirectAgentInput,
    DirectAgentOutput, IfWaiting, MidTurnBehavior, ModeInfo, NoticeKind, PendingChange,
    PendingKind, PermissionOption, PermissionOptionKind, PermissionOutcome, PermissionRequest,
    PlanEntry, PlanStatus, QuestionAction, QuestionAnswer, QuestionOutcome, SessionMeta,
    StopReason, StopTarget, ToolBody, ToolDiffTotals, ToolKind, ToolLocation, ToolOutcome, WaitsOn,
    diff_as_drawn,
};
use serde::de::{DeserializeOwned, IgnoredAny, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};

use super::antigravity::AcpAdapter;
use super::checkpoint::{
    FORMAT_V1, FORMAT_V3, FORMAT_V4, FORMAT_V5, FORMAT_V6, FORMAT_V7, FORMAT_V8, FORMAT_V9,
    FORMAT_V10, FORMAT_V14, FORMAT_V16, FORMAT_V18, FORMAT_V20, FORMAT_V21,
};
use super::driver::{
    DirectAgentDriver, DriverPhase, DriverView, Effects, LaunchPlan, OpenWork, OutboundKind,
    Rehydrate, SessionEnd, StepBound, UnreadWait, is_false,
};
use super::prompts::{
    MAX_JOINED, MAX_MIGRATED_OPEN, PromptQueue, PromptState, QueuedPrompt, QueuedRecording, joined,
};
use super::transcript::{
    MAX_KEPT_LABEL, MAX_KEPT_LIST, OUTPUT_LOST_TEXT, clamp_label, clamp_text, context_fits,
    fit_body_with_omitted, fit_locations, fits_stream_id, tool_wire_id, wire_id, wire_path,
};
use crate::store::DirectConfigOverrides;

mod clear;
mod elicitation;

use clear::Clear;

pub(crate) use elicitation::{MAX_PENDING_QUESTIONS, names_a_credential};
use elicitation::{QuestionWait, questions_fit, questions_inconsistent};

/// The ACP protocol version this driver speaks.
pub(crate) const ACP_PROTOCOL_VERSION: u64 = 1;

/// The most permission requests held at once. An agent asks one question
/// at a time in practice; the bound keeps a misbehaving one from growing
/// the state (and every snapshot) without limit. A request past it is
/// answered as cancelled at once, with a notice.
pub(crate) const MAX_PENDING_PERMISSIONS: usize = 8;

/// The most bytes the pending permission requests take together, encoded
/// as a snapshot carries them ([`fit_permissions`]). The count bound alone
/// does not bound their size: a request may carry 64 options whose labels,
/// made of control characters, encode to six times their length. A request
/// that exceeds the budget even without times is answered as cancelled at
/// once, with a notice; an ordinary request takes a few hundred bytes.
///
/// Budget even a restored request hidden until cancellation (R-2G0T3).
/// Each request we offer must fit whole, so this,
/// [`MAX_QUEUED_PROMPT_BYTES`] and what
/// `transcript::snapshot` trims the rest of the state to must fit the
/// stream's output bound together. A quarter of that bound for the
/// requests and an eighth for the queue leave the rest of the state, once
/// trimmed to the current mode, well within the half of the bound the
/// snapshot keeps for its state.
pub(crate) const MAX_PENDING_PERMISSION_BYTES: usize = 256 * 1024;

/// The most bytes the actions of running tool calls take together, encoded
/// as the driver's state holds them ([`CallRef::action`]). A request about a
/// running call that leaves out a field (a diff, the paths) takes that field
/// from the call as the agent last reported it, so the driver keeps each
/// running call's action whole beside its cut transcript copy. This bounds
/// what that costs the checkpoint: twice the pending requests' budget,
/// small beside the transcript's, since a call holding more than one
/// request's worth could never be asked about whole anyway. Past it, the
/// call whose action would cross it keeps none, and a later request about
/// it is answered cancelled: the driver no longer knows the call's own
/// title, so it could not tell whether the request's title hides it
/// ([`AcpDriver::on_request`]).
const MAX_RETAINED_ACTION_BYTES: usize = 2 * MAX_PENDING_PERMISSION_BYTES;

/// The limit here applies to every prompt held at the supervisor, whoever
/// sent it: a viewer, or another agent's delivery (R-D4659). It lives in the
/// protocol crate so the desktop app can refuse a prompt this queue would
/// refuse while it still has the draft to keep.
pub(crate) const MAX_QUEUED_PROMPTS: usize = DIRECT_AGENT_MAX_QUEUED_PROMPTS;

/// The most bytes the queued prompts take together, each measured as the
/// checkpoint encodes it ([`QueuedPrompt::bytes`]). The protocol crate's
/// constant says why the snapshot can afford this much beside the pending
/// permission requests (at most [`MAX_PENDING_PERMISSION_BYTES`]); it is
/// shared with the desktop app for the same reason as
/// [`MAX_QUEUED_PROMPTS`].
pub(crate) const MAX_QUEUED_PROMPT_BYTES: usize = DIRECT_AGENT_MAX_QUEUED_PROMPT_BYTES;

/// The most tool calls the driver remembers ([`AcpState::calls`]): the
/// running ones, for routing the agent's updates and cancelling them when
/// their turn ends, and as many recently ended ones as fit beside them.
/// Formats 1 and 2 held their running list to the same bound.
const MAX_OPEN_TOOLS: usize = 256;

/// How far a gap in the agent's output moves the counts that tool calls,
/// forms and permission requests are numbered from
/// ([`AcpState::next_call`], `next_question`, `next_permission`) before the
/// next one is numbered.
///
/// The checkpoint can trail what viewers were shown, so a supervisor that
/// stops in that window leaves calls viewers saw, under IDs it minted,
/// past the checkpoint. If the host's journal then drops that output, the
/// adopting supervisor restores the count from the checkpoint and meets the
/// gap first (agent host R-00SKY); counting on from there would give the
/// first calls after the gap the lost calls' IDs, and with them any fold
/// the user set on those (R-5B6V2). A few MiB of lost output cannot hold
/// 2^32 tool calls, so skipping that many puts every later call past any
/// number the lost output used. The skip is fixed, so every adoption from
/// the same checkpoint through the same gap mints the same IDs.
///
/// A permission request or a form in the lost output has the same problem
/// with worse consequences, since an answer names it by its number: the
/// user's Allow for the lost request would approve the next one. The skip
/// keeps the numbers apart. The cases below stay open for these too, but no
/// old answer gets through in them: an attachment ends with the supervisor
/// it was made on, and within one supervisor the runtime refuses input made
/// over a state it has since rebuilt (`runtime::CoreInstall`, R-HCKBW).
///
/// Because the count, not the output, decides an ID, some cases stay open,
/// accepted in R-5B6V2. All of them need output the journal dropped and a
/// supervisor that stopped before checkpointing calls it had shown. A later
/// adoption from the same checkpoint can then mint numbers an earlier
/// supervisor of the same run already used past that checkpoint: through a
/// longer gap than an earlier adoption met, or through a gap a live
/// supervisor had already skipped past after minting calls of its own. And a call whose start
/// survives the gap is minted again past the skip, under a new ID. Minting
/// from each message's output offset instead of a count would close them
/// all; the redesign was judged not worth what they cost a viewer, which is
/// a fold choice.
const GAP_CALL_STRIDE: u64 = 1 << 32;

/// The highest tool call count a checkpoint may hold
/// ([`AcpState::next_call`]). A writer reaches it only through 2^31 gaps
/// in one run, so a higher count is corrupt or forged (R-HADPJ). The bound
/// leaves room for that many more gap strides below the top: mints and
/// strides saturate rather than wrap, and a count stuck at the top would
/// give every later call the same ID.
pub(crate) const MAX_NEXT_CALL: u64 = u64::MAX / 2;

/// The highest request, turn, permission or form count a checkpoint may hold
/// ([`AcpState::next_id`], `next_turn`, `next_permission`,
/// `next_question`). Each grows by one per message, and the permission and
/// form counts also by [`GAP_CALL_STRIDE`] per gap in the output, so no
/// writer comes near it.
/// A higher one is corrupt or forged (R-HADPJ); below it, the increments can
/// never overflow.
const MAX_NEXT_COUNT: u64 = u64::MAX / 2;

/// The most bytes of a launch's initial prompt a restored startup step may
/// hold: what a create lets in for its text fields together
/// (`CONTRACT/session-creation.md`, R-34SJ0), which keeps the prompt's
/// message within [`STEP_BOUND`].
const MAX_RESTORED_PROMPT_BYTES: usize = 64 * 1024;

/// The most distinct unhandled kinds remembered for diagnostics.
const MAX_UNHANDLED_KINDS: usize = 64;

/// The most bytes kept for one unhandled kind in a checkpoint.
const MAX_UNHANDLED_KIND_BYTES: usize = 128;

/// The longest failure detail a run keeps ([`Phase::Failed`]), in bytes.
///
/// The detail is the run's error in every session listing, and one
/// listing carries every session on the host in a single bounded frame
/// (R-17MFR), so an agent's error text cannot pass into it whole. The
/// bound is a turn failure's (`clamp_text(.., 4096)` in `on_response`)
/// rather than a label's: a driver's own failure can embed up to three
/// labels and the way out (`cannot_continue` after a refused resume and a
/// refused load names the conversation and both refusals, each up to a
/// label long, before its recovery guidance, about 3.3 KiB in all), and
/// that must reach the user whole. An agent's own message is clamped to a
/// label before it is embedded, so this bound only backs that up.
const MAX_FAILURE_DETAIL: usize = 4096;

/// Only the code belongs in the log. The message and details go to the
/// conversation, where each recipient already bounds its own notice.
fn response_error(error: &Value, line: &[u8]) -> String {
    if let Some(Value::Number(code)) = error.get("code") {
        tracing::debug!(%code, "ACP request failed");
    }
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("an error without a message");
    let mut text = message.to_owned();
    // The session list escapes line breaks, so keep our separators inline.
    let readable = |value: &str| !value.trim().is_empty() && !message.contains(value);
    match error.get("data") {
        Some(Value::String(value)) if readable(value) => {
            text.push_str(" — ");
            text.push_str(value);
        }
        Some(Value::Object(_)) => {
            // Value can sort object keys. Revisit only this uncommon kind
            // of reply in wire order without changing how other messages
            // or saved state serialize across the workspace.
            #[derive(Deserialize)]
            struct Reply {
                error: Details,
            }
            #[derive(Deserialize)]
            struct Details {
                data: super::json::Json,
            }
            // Ambiguous objects with repeated keys leave the message alone.
            use super::json::Json;
            if let Ok(reply) = serde_json::from_slice::<Reply>(line)
                && let Json::Object(fields) = reply.error.data
            {
                for (key, field) in fields.0 {
                    if let Json::Text(value) = field
                        && readable(&value)
                    {
                        text.push_str(" — ");
                        text.push_str(&key);
                        text.push_str(": ");
                        text.push_str(&value);
                    }
                }
            }
        }
        _ => {}
    }
    text
}

/// The warning for a damaged message that counts as lost output
/// ([`DirectAgentDriver::on_line`]). A message too long to read has the same
/// effect and gets the runtime's own warning.
const DAMAGED_MESSAGE: &str = "Farhelm ignored an unreadable message from the agent.";

/// Cap stray lines separately before and after the initialize reply.
const NOISE_NOTICES: u32 = 3;

/// The most requests this driver has unanswered at once: one per startup
/// step and one per turn, plus user-driven settings changes.
const MAX_PENDING_REQUESTS: usize = 64;

/// The most configure steps a launch queues (a mode, two settings, the
/// initial prompt).
const MAX_STARTUP_STEPS: usize = 8;

/// JSON-RPC's "method not found", the answer to requests this client does
/// not serve (file system and terminal requests among them, which its
/// capabilities never offered).
const METHOD_NOT_FOUND: i64 = -32601;

/// JSON-RPC's "invalid params", the answer to a form whose parameters are
/// not what ACP defines or whose mode was never offered.
const INVALID_PARAMS: i64 = -32602;

/// What the run's error says when the agent uses one JSON-RPC ID for two
/// requests that are both waiting ([`AcpDriver::on_request`]).
const REQUEST_ID_REUSED: &str =
    "the agent asked two things under one request ID, so an answer could reach the wrong one";

/// The longest conversation ID this driver sends, in bytes: the size bound
/// [`AcpAdapter::accepts_conversation`] holds a fresh conversation to after
/// `/clear` (the capture's own bound, `MAX_CONVERSATION_ID_LEN`), applied
/// to every conversation the run opens or resumes too (`CONTRACT.md`,
/// R-A6JEC). Size only: the capture's character rules still decide only
/// what a clear switches to.
///
/// The ID rides on every `session/prompt`, setting and cancel, so it is
/// what keeps those messages, and with them [`STEP_BOUND`], bounded. A
/// conversation the agent names past it fails the start rather than open
/// a session whose every prompt would carry an unbounded copy; a saved run
/// that already holds a longer one (from a build before this bound) takes
/// no further work that would send it ([`AcpDriver::conversation_fits`]).
pub(crate) const MAX_SENT_CONVERSATION_ID: usize =
    farhelm_proto::conversation::MAX_CONVERSATION_ID_LEN;

/// The most bytes one message of a step's own takes: the launch's opening
/// (`session/new`, `session/resume` or `session/load`), the initial prompt,
/// a viewer's prompt sent at once, a setting, or an answer to the agent.
///
/// The opening and the initial prompt carry the launch's own text, which a
/// create holds to 64 KiB together (`CONTRACT/session-creation.md`,
/// R-34SJ0), the instructions pointer beside it, and a conversation ID of
/// at most [`MAX_SENT_CONVERSATION_ID`]; JSON escapes a byte to at most six
/// (`\u0001`), so they stay under 400 KiB. A viewer's prompt is held to
/// `DIRECT_AGENT_MAX_PROMPT_MESSAGE` as JSON, and its `session/prompt` is
/// at most four times that ([`HELD_PROMPT_EXPANSION`]) plus
/// [`PROMPT_OVERHEAD`]. Every other message is far smaller.
const STEP_OWN_MESSAGE_BYTES: usize = 512 * 1024;

/// The most bytes a short message takes: a cancel, an answer to a
/// permission request (an `id` and an `optionId` of at most
/// `DIRECT_AGENT_MAX_ID_BYTES` each, which escaping can double, and the
/// envelope), or a form's refusal, which has no `optionId`.
const SHORT_MESSAGE_BYTES: usize = 2 * 1024;

/// How much larger a prompt's `session/prompt` can be than the prompt as a
/// queue entry encodes it ([`QueuedPrompt::bytes`]): the text is escaped
/// the same way in both, and an attachment's path, escaped once in the
/// entry, goes out as a percent-encoded `file://` URI (three bytes for one
/// at most) and an escaped name (at most the entry's own encoding).
const HELD_PROMPT_EXPANSION: usize = 4;

/// What one `session/prompt` adds beyond [`HELD_PROMPT_EXPANSION`] of its
/// prompt: the JSON-RPC envelope, the conversation ID escaped (at most six
/// times [`MAX_SENT_CONVERSATION_ID`]), and each attachment's
/// `resource_link` wrapper (`DIRECT_AGENT_MAX_ATTACHMENTS` of them, about
/// 60 bytes each).
const PROMPT_OVERHEAD: usize = 4 * 1024;

/// The most one step of this driver adds to the write-ahead record
/// ([`DirectAgentDriver::step_bound`]), summed over everything any step can
/// send, though no single step sends all of it: one message of its own
/// ([`STEP_OWN_MESSAGE_BYTES`]), a cancel, an answer to every pending
/// permission request and every waiting form (a cancel, an output gap or a
/// failed start withdraws them all), and every held prompt let go at once
/// (a permission answer, a form's answer or withdrawal, a cancel, a turn's
/// end, a gap, a finished clear or the session opening releases the queue to
/// an agent that takes prompts mid-turn). The held prompts are bounded by the queue's own byte budget
/// ([`MAX_QUEUED_PROMPT_BYTES`]).
///
/// The answer to a form is a message of the step's own: its values are held
/// to `DIRECT_AGENT_MAX_QUESTION_RESPONSE` as JSON, and the property names
/// and option values it repeats to the waiting forms' budget
/// (`elicitation::questions_fit`).
///
/// About 1.1 MiB, so the runtime admits a step only while the unwritten
/// messages stay under about 0.9 MiB and 4060 messages: far more than an
/// agent that reads its input ever leaves unwritten.
const STEP_BOUND: StepBound = StepBound {
    messages: 1 + 1 + MAX_PENDING_PERMISSIONS + MAX_PENDING_QUESTIONS + MAX_QUEUED_PROMPTS,
    bytes: STEP_OWN_MESSAGE_BYTES
        + SHORT_MESSAGE_BYTES * (1 + MAX_PENDING_PERMISSIONS + MAX_PENDING_QUESTIONS)
        + HELD_PROMPT_EXPANSION * MAX_QUEUED_PROMPT_BYTES
        + PROMPT_OVERHEAD * MAX_QUEUED_PROMPTS,
};

// ---- State --------------------------------------------------------------------

/// Format 14 records the difference between a mode the agent reported
/// and a request whose reply might never arrive. A legacy mode list may
/// already have been trimmed or deduplicated, so it cannot grant access.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LiveModes {
    valid: bool,
    /// A withdrawn menu needs an uncertainty warning even if the
    /// conversation never left its initial mode. Older saves with no
    /// evidence at all retain their read-only display.
    #[serde(default, skip_serializing_if = "is_false")]
    lost: bool,
    observed: bool,
    possible: bool,
    /// Only the typed route creates this correlation. Legacy calls keep
    /// their existing retirement rules but never confirm a live choice.
    request: Option<[u8; 16]>,
    /// Skip permissions leaves the agent's native mode alone. Remember
    /// which mode it supplied so a later report can be compared with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opening: Option<String>,
    /// A live pick can change what clearing the conversation will do.
    /// Keep the disclosure required even if the next menu is malformed.
    changed: bool,
}

impl LiveModes {
    /// Omit the field when there is no evidence or request to recover.
    fn empty(&self) -> bool {
        self == &Self::default()
    }

    /// Validate before any trimming. A malformed sibling or duplicate
    /// could be a second meaning for the label the user selects.
    fn valid_menu(options: &[Value], id: &str) -> bool {
        let mut matching = options.iter().filter(|option| option["id"] == id);
        let Some(option) = matching.next() else {
            return false;
        };
        if matching.next().is_some() || option["type"] != "select" {
            return false;
        }
        let Some(choices) = option["options"].as_array() else {
            return false;
        };
        let mut ids = std::collections::HashSet::new();
        !choices.is_empty()
            && choices.len() <= MAX_PERMISSION_CHOICES
            && choices.iter().all(|choice| {
                choice.get("options").is_none()
                    && choice["value"].as_str().is_some_and(|value| {
                        !value.trim().is_empty() && fits_stream_id(value) && ids.insert(value)
                    })
                    && choice["name"]
                        .as_str()
                        .is_some_and(|name| !name.trim().is_empty() && clamp_label(name) == name)
            })
            && option["currentValue"]
                .as_str()
                .is_some_and(|current| ids.contains(current))
    }
}

/// The ACP driver's checkpointed state. Part of checkpoint formats 1 to
/// 20. Format 14 adds live mode evidence. Format 16 records whether a
/// Restart asks for history and how far it got. Format 20 keeps a
/// clear's setup alongside the run. Each format stays frozen,
/// so a new variant of one of its enums or a new field needs a new format
/// (`super::checkpoint`; format 2 added [`Phase::Clearing`] and
/// [`Call::NewConversation`]; format 3 replaced `open_tools` with
/// `run_tag`, `next_call` and `calls`. Format 4 added saved settings and
/// the pending choice and fallback flags. Format 5 added a pending
/// request's observation time. Format 6 added a waiting prompt's
/// recordings. Format 7 added `tool_state_lost` and a waiting prompt's
/// ID. Format 8 added `forms_offered`, `next_question` and `questions`, see
/// [`state_fits_format`]. Format 9 added nothing. Format 10 added prompt
/// requests and the prompt ID on a turn). Fields of
/// the stream's own types (`meta`, `plan`) are read tolerantly: a later
/// stream format that cannot read an older one costs the advertised choices
/// until the agent advertises them again, never the session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AcpState {
    next_id: u64,
    phase: Phase,
    /// `agentCapabilities.loadSession`.
    load_session: bool,
    /// `agentCapabilities.sessionCapabilities.resume` was advertised.
    resume: bool,
    session_id: Option<String>,
    /// Requests sent and not yet answered.
    requests: Vec<PendingRpc>,
    /// What remains of the configure step, front first.
    startup: VecDeque<StartupStep>,
    /// Format 4. The last accepted pair, independent of later unsolicited
    /// changes to the live configuration. A pair with both IDs absent
    /// still overrides the launch's selectors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    persisted_overrides: Option<SavedChoices>,
    /// Format 4. Keep the accepting reply's position across replay. The
    /// checkpoint itself may be much newer if a gap hid a later switch.
    /// A pair carried into a fresh host starts at zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    accepted_at: u64,
    /// A saved choice was unavailable or refused. A checkpoint can land
    /// between that warning and the last setup answer, when we finally
    /// know which pair the agent kept.
    #[serde(default, skip_serializing_if = "is_false")]
    config_fallback: bool,
    permissions: Vec<PermissionWait>,
    next_permission: u64,
    turn: Option<Turn>,
    next_turn: u64,
    queued: PromptQueue,
    /// Format 10. Separate from requests that still hold a turn open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    prompt_requests: Vec<PromptRpc>,
    /// Formats 1 and 2's record of the tool calls still running, oldest
    /// first, by the stream ID each was shown under (the agent's own ID as
    /// `wire_id` fitted it). Read only: [`AcpDriver::restore`] turns each
    /// into an entry of `calls` that keeps its ID, and no newer format
    /// writes it.
    #[serde(default, skip_serializing_if = "VecDeque::is_empty")]
    open_tools: VecDeque<String>,
    #[serde(deserialize_with = "tolerant_meta")]
    meta: SessionMeta,
    #[serde(deserialize_with = "tolerant")]
    plan: Vec<PlanEntry>,
    /// A switch during the initial setup only counts if the run starts.
    /// Keep the evidence across reattachment, but publish it only once
    /// setup succeeds. A clear is already part of a running session.
    /// The view only needs to hide this during `Configuring`. Before
    /// the opening reply the list of modes is empty, so no switch can
    /// latch YOLO yet.
    yolo: bool,
    #[serde(default, skip_serializing_if = "LiveModes::empty")]
    live_modes: LiveModes,
    /// Distinct kinds logged so far. Several can share one notice.
    unhandled: Vec<String>,
    /// Stray stdout lines since launch or the successful initialize reply.
    noise_lines: u32,
    /// The agent's `initialize` was answered, advertising neither
    /// `session/resume` nor `session/load`: Farhelm knows this agent can
    /// continue no conversation, so the session is not offered Restart
    /// ([`DriverView::continues_no_conversation`], R-3XDE5). Not the same as
    /// `!resume && !load_session`, which also holds before `initialize`
    /// is answered and after it failed, when nothing is known.
    ///
    /// Added to format 1 after its other fields, so it is written only
    /// when set: a state without it encodes as it always did, and one
    /// stored without it reads as not known.
    #[serde(default, skip_serializing_if = "is_false")]
    continues_none: bool,
    /// This run's own part of every stream ID it mints for a tool call
    /// ([`mint_call_id`]): random per run, chosen by whoever builds the
    /// driver ([`AcpDriver::new`]), so the driver itself reads no clock and
    /// no randomness. A Restart's run starts with a fresh driver and a
    /// fresh tag, so its IDs never meet those of the earlier run whose
    /// transcript it carries, even when its agent numbers its calls the
    /// same way. A state adopted from format 1 or 2 has none (0): it is
    /// the session's only run to mint under it, since a fresh tag is never
    /// 0 (`super::fresh_run_tag`).
    ///
    /// Format 3, like `next_call` and `calls`.
    #[serde(default)]
    run_tag: u64,
    /// The number of the next tool call this run mints a stream ID for.
    /// Never reset within a run, a `/clear` included, so no ID a viewer
    /// has seen is given to another call.
    #[serde(default)]
    next_call: u64,
    /// The tool calls this run remembers, oldest first: each agent call
    /// instance's key and the stream ID minted for it (R-5B6V2). Holds the
    /// running ones, for routing updates and for `end_turn` and
    /// `lose_tool_state` to report cancelled, and the most recently ended
    /// ones, so a late update to a call reported done still reaches it, and a
    /// request about one that Farhelm ended is refused (R-2G0T3). Bounded by
    /// [`MAX_OPEN_TOOLS`] ([`AcpDriver::remember_call`]). A `session/load` that finishes
    /// forgets the earlier run's calls its replay showed
    /// ([`AcpDriver::forget_replayed_calls`]), so only this run's own calls
    /// are remembered after that. A state saved during the replay holds
    /// the replayed calls, and the restored driver forgets them the same way.
    #[serde(default)]
    calls: VecDeque<CallRef>,
    /// Format 7. Farhelm lost track of what the agent's tool calls do, and
    /// how. While set, a permission request about a call not remembered as
    /// running is answered cancelled ([`AcpDriver::on_request`], R-2G0T3):
    /// what was lost or forgotten may have held the call's command, and a
    /// request can leave that command out and give only a summary of it.
    ///
    /// The agent's answer to the open turn's prompt clears this guard.
    /// A switch replaces it with the new conversation's own guard,
    /// which may already be set. Ending a turn here doesn't clear it
    /// ([`AcpDriver::end_turn`]). The agent works on until it has read a
    /// cancel, and a superseding prompt leaves its calls running, so either
    /// can still be followed by a request about a call from before the loss.
    ///
    /// Not the same as [`Turn::uncertain`], which says whether the turn may
    /// already be over and whether its times can be trusted. That is gone
    /// with the turn, and a loss outside any turn never sets it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tool_state_lost: Option<ToolStateLoss>,
    /// Format 8, like the two below. This connection's `initialize` offered
    /// the agent form elicitation. It is settled once per connection and
    /// adopted with it: a supervisor that learned to answer forms must not
    /// take one from an agent it never told so, and one that adopts such a
    /// connection must go on answering.
    #[serde(default, skip_serializing_if = "is_false")]
    forms_offered: bool,
    /// The number of the next form this run mints a stream ID for
    /// ([`elicitation::mint_question_id`]). Never reset within a run, a
    /// `/clear` included.
    #[serde(default, skip_serializing_if = "is_zero")]
    next_question: u64,
    /// The forms waiting for the user, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    questions: Vec<QuestionWait>,
    /// Format 16. Adoption before initialize must make the same choice,
    /// and adoption during configuration must preserve any notice owed.
    #[serde(default)]
    replay_policy: ReplayPolicy,
    /// Set before sending the preferred load. An exit or lost reply
    /// consumes pending requests but must leave the next Restart a way in.
    #[serde(default)]
    interrupted_load: Option<String>,
    /// Format 20. While this is present all the run's own fields still
    /// describe the old conversation, including the ID Restart captures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clear: Option<Clear>,
}

/// Only a Restart without conversation content asks for history first.
/// Older checkpoints retain the opening order their writer chose.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReplayPolicy {
    #[default]
    Ordinary,
    PreferLoad,
    /// The agent refused the replay and we are trying resume once.
    Refused,
    /// A previous run never finished loading this ID. Try resume first.
    Interrupted,
}

/// How Farhelm lost track of the agent's tool calls
/// ([`AcpState::tool_state_lost`]), so that a cancelled request's warning can
/// name the cause. Frozen with [`AcpState`] (format 7, with setup
/// activity added in format 20). A later loss replaces
/// an earlier one's cause: either is reason enough to cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ToolStateLoss {
    /// Output was lost ([`DirectAgentDriver::on_gap`]), or may have been in a
    /// session saved by an older build
    /// ([`DirectAgentDriver::on_restored`]).
    Gap,
    /// A message Farhelm had to ignore may have reported a tool call. It was
    /// a notification dropped for its length
    /// ([`DirectAgentDriver::on_dropped`]), a damaged notification or
    /// another line that starts as a JSON object but does not parse
    /// ([`DirectAgentDriver::on_line`]), or a tool call message without a
    /// readable call ID ([`AcpDriver::on_update`]). R-2G0T3 gives them all
    /// the same effect. A damaged message that is not a notification is a
    /// [`Self::Gap`], unless it is stdout's unfinished last line.
    ///
    /// NOTE: The name is from when only the first counted. Checkpoints hold
    /// it, so it stays.
    DroppedNotification,
    /// More calls ran at once than the driver remembers
    /// ([`MAX_OPEN_TOOLS`]), so it forgot one that was still running
    /// ([`AcpDriver::remember_call`]).
    EvictedRunning,
    /// We left tool activity out of the new transcript during setup.
    /// A request may depend on the details we didn't keep.
    ClearSetup,
}

impl ToolStateLoss {
    /// Why a request is cancelled while this loss lasts, as
    /// [`cancel_permission`] words it.
    fn refusal(self) -> &'static str {
        match self {
            Self::ClearSetup => {
                "after tool activity during the new conversation's setup, so Farhelm cannot tell \
                 exactly what the request would allow"
            }
            Self::Gap => {
                "after some of its output may have been lost, so Farhelm cannot tell exactly what \
                 the request would allow"
            }
            // Must be true of every message this cause covers. Which one it
            // was is not saved, and a notice usually said so when the
            // message was ignored.
            Self::DroppedNotification => {
                "about a tool call whose details may have been in a message that Farhelm had to \
                 ignore"
            }
            Self::EvictedRunning => {
                "after running more tools at once than Farhelm keeps track of, and Farhelm cannot \
                 tell exactly what the request would allow"
            }
        }
    }
}

/// One tool call instance the driver remembers ([`AcpState::calls`]).
/// Frozen with [`AcpState`] (format 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CallRef {
    /// Only a live report can identify command output. On adoption the
    /// drawer stays literal until the agent supplies this evidence again.
    #[serde(skip)]
    is_execute: bool,
    /// A repeated start can redraw a kept body. Its source matters even
    /// when the new message itself describes a running command (R-TVR0D).
    #[serde(skip)]
    cleaned_content: bool,
    /// The agent's tool call ID, as [`tool_wire_id`] fits it: what the
    /// agent's later messages about the call are matched by. Two of the
    /// agent's IDs never share a key, but one key names a new call each
    /// time the agent starts it again after the last one under it ended.
    key: String,
    /// The stream ID every event and permission request about this call
    /// carries. Minted ([`mint_call_id`]) for every call this format
    /// started; a call adopted from format 1 or 2 keeps the ID it was
    /// already shown under, its key.
    id: String,
    /// The call has not ended here: the agent has reported no final status,
    /// its turn has not ended with it, and no output was lost since it
    /// started (`lose_tool_state`). After either of the last two the agent
    /// may still be working on it unseen ([`Self::ended_by_agent`]).
    running: bool,
    /// The agent itself reported this call's end, so a request under its
    /// agent ID is about a new call and hides nothing. An ended call
    /// without this was ended by Farhelm ([`AcpDriver::cancel_running_calls`]),
    /// which dropped its action, and a request about it is refused
    /// ([`AcpDriver::on_request`], R-2G0T3).
    ///
    /// Never saved, so the state's format is unchanged and every ended call
    /// of a restored driver counts as ended by Farhelm. False is the safe
    /// reading: a place that forgets to set this refuses a request, where a
    /// wrong `true` would show one without its command.
    #[serde(skip)]
    ended_by_agent: bool,
    /// What the call does, as the agent last reported it, whole: what a
    /// permission request about it that leaves a field out takes that field
    /// from. Its title is the call's own, as the agent's `tool_call` and
    /// `tool_call_update` messages last gave it; a request's title never
    /// replaces it ([`CallAction::title`]). `None` when the driver does not
    /// know it whole: the call ended (a request then names a new call or is
    /// refused, [`Self::ended_by_agent`]), the agent reported something of it
    /// the stream cannot carry
    /// ([`CallRef::unshowable`]), it was adopted from a format before 9,
    /// which kept no actions or ones this build does not trust
    /// ([`DirectAgentDriver::on_restored`]), keeping it would pass
    /// [`MAX_RETAINED_ACTION_BYTES`], or a message that may have changed it
    /// was ignored ([`AcpDriver::lose_kept_actions`]).
    ///
    /// Written only when set, and read as unknown when absent, so a format
    /// 3 state from before calls kept their actions reads as knowing none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    action: Option<CallAction>,
    /// The running call's action is unknown because the agent reported
    /// something of it the stream cannot carry (content it cannot show, a
    /// path it cannot hold, too many parts) or Farhelm cannot read
    /// ([`ToolCallFields::malformed`]), not because it was too large to
    /// keep: only so a request that leans on it is cancelled naming the
    /// real cause. Written only when set.
    #[serde(default, skip_serializing_if = "is_false")]
    unshowable: bool,
}

/// The stream ID of the `number`th tool call a run tagged `run_tag` mints:
/// `c`, the tag in 16 hex digits, `-` and the number. Under 40 bytes, so
/// always inside the stream's identifier bound (R-77XBE). Distinct runs
/// differ in the tag and calls of one run in the number, so this run's IDs
/// never repeat another run's (R-5B6V2).
///
/// An ID adopted from format 1 or 2 is the agent's own, and could take
/// this shape. Under a fresh run's random tag that takes a guess of 60
/// random bits; but an adopted state mints under tag 0, which an agent
/// could predict: one whose own running call was named
/// `c0000000000000000-0` at the upgrade would share its ID with the first
/// call minted after it. That costs only the agent's own two calls: they
/// share a drawer and its fold, as calls under one agent ID did before
/// format 3. A permission request about either still shows only its own
/// action, because the driver looks a kept action up by the call's place in
/// [`AcpState::calls`], never by this ID.
fn mint_call_id(run_tag: u64, number: u64) -> String {
    format!("c{run_tag:016x}-{number}")
}

/// A checkpoint short on space can omit the reading without changing
/// the live driver's metadata or anything the agent needs to continue.
pub(super) fn omit_context(saved: &mut Value) -> bool {
    saved
        .get_mut("meta")
        .and_then(Value::as_object_mut)
        .and_then(|meta| meta.remove("context"))
        .is_some()
}

/// Normalize before validation. An older writer could keep duplicate
/// modes, or expose the mode as an ordinary setting. Keep one extra
/// distinct mode so an oversized menu still fails validation.
fn restore_meta(meta: &mut SessionMeta, adapter: &dyn AcpAdapter) -> bool {
    for mode in std::mem::take(&mut meta.modes) {
        keep_mode(&mut meta.modes, mode, adapter, DIRECT_AGENT_MAX_LIST + 1);
        if meta.modes.len() > DIRECT_AGENT_MAX_LIST {
            break;
        }
    }
    if DirectAgentOutput::SessionMetaUpdated(meta.clone())
        .validate()
        .is_err()
    {
        return false;
    }
    meta.config_options
        .retain(|option| adapter.mode_config_option_id() != Some(option.id.as_str()));
    true
}

/// A bad optional reading mustn't cost a restored session its settings.
/// Check it separately before applying the ordinary metadata fallback.
fn tolerant_meta<'de, D: Deserializer<'de>>(deserializer: D) -> Result<SessionMeta, D::Error> {
    let mut value = Value::deserialize(deserializer)?;
    if let Some(meta) = value.as_object_mut() {
        // The shared decoder knows about other agents' commands and
        // estimates. A saved view cannot opt an ACP host into either.
        meta.remove("compact_supported");
        meta.remove("compact");
        if meta
            .get("context")
            .is_some_and(|pair| context_usage(pair).is_none() || pair.get("source").is_some())
        {
            meta.remove("context");
        }
    }
    // Older checkpoints have a boolean here. An absent flag predates
    // mid-turn delivery and must keep waiting, even for an adapter
    // that would split turns if the session were started today.
    let split = value.get("mid_turn_prompts") == Some(&Value::Bool(true));
    let mut meta: SessionMeta = serde_json::from_value(value).unwrap_or_default();
    // Serde can also read a positional struct.
    meta.compact_supported = false;
    meta.compact = None;
    meta.context = meta
        .context
        .filter(|pair| pair.source == farhelm_proto::direct_agent::ContextSource::Reported);
    if split {
        meta.mid_turn_behavior = MidTurnBehavior::Split;
    }
    Ok(meta)
}

/// ACP v1 reports the current window in tokens. Neither count alone
/// says how full it is. Ignore cost and any private fields.
/// https://agentclientprotocol.com/protocol/v1/schema
fn context_usage(pair: &Value) -> Option<ContextUsage> {
    ContextUsage::new(pair.get("used")?.as_u64()?, pair.get("size")?.as_u64()?)
}

/// Read a value of the stream's own types, falling back to its default when
/// the stored shape no longer decodes.
fn tolerant<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Where the protocol session stands. Frozen with [`AcpState`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
enum Phase {
    NotStarted,
    Initializing,
    Opening,
    Configuring,
    Ready,
    Failed {
        detail: String,
    },
    /// The session stays Idle while a clear waits for its opening or a
    /// setup reply. Queued prompts wait for the switch or abandonment.
    /// Only a clear saved past the switch by a pre-20 writer uses
    /// [`AcpState::startup`] here. All others use [`AcpState::clear`].
    Clearing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PendingRpc {
    id: u64,
    call: Call,
}

/// What a request this driver sent was for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
enum Call {
    Initialize,
    /// The launch's own `session/new`.
    NewSession,
    /// The `session/new` of a fresh conversation the user asked for
    /// mid-run (`/clear`), never the launch's own: its answer is handled by
    /// [`AcpDriver::new_conversation_opened`], which keeps the current
    /// conversation until setup succeeds, and never sends the
    /// initial prompt. A variant of its own rather than `NewSession` read
    /// by phase, so how its answer is handled never hangs on the phase
    /// being right. Added in checkpoint format 2, whose number keeps a
    /// supervisor that reads only format 1 from ever meeting it
    /// (`super::checkpoint`).
    NewConversation,
    LoadSession {
        /// Why the `session/resume` this load follows failed, if it
        /// follows one: a load that fails too names both, so a Restart's
        /// error says why neither way worked. (The warning that said so
        /// at the time lands in the replay, which a failed load drops.)
        ///
        /// Added to format 1 after the variant was a bare tag, so it is
        /// written only when set: `{"t":"load_session"}` still reads, as
        /// a load that follows no resume.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after_resume: Option<String>,
    },
    ResumeSession {
        /// Preserve both the reason and the fact that load has already
        /// failed. A rejected resume must not bounce back to it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after_load: Option<String>,
    },
    Prompt {
        turn: u64,
    },
    /// Already sent by a pre-migration supervisor. Its acknowledgement
    /// carries no configuration, so completion still needs the target ID.
    SetMode {
        mode_id: String,
        startup: bool,
    },
    SetConfig {
        option_id: String,
        value: String,
        startup: bool,
        /// An explicit model or effort change. The agent can replace the
        /// list of options while this request waits, so classify it at
        /// send time. Earlier formats leave only the live list to go by.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        explicit_override: Option<bool>,
        /// Frozen spelling. With `Some(true)` above, true means effort
        /// and false means model. With `Some(false)`, older writers
        /// always omitted this bit and older readers ignored it. True
        /// there records a user switch to a known unrestricted mode.
        /// Neither value makes that mode a saved model or effort.
        #[serde(default, skip_serializing_if = "is_false")]
        effort_override: bool,
    },
}

/// Keep the classification from the menu the user picked from. A later
/// menu can withdraw or rename that choice before the answer or a gap,
/// including across supervisor adoption. This evidence alone never
/// establishes a switch or confirms Guarded.
struct ModeSwitch {
    id: String,
    unrestricted: bool,
}

impl Call {
    /// Decode the pending switch at the checkpoint boundary. Legacy
    /// SetMode requests have only the live menu to go by. A setting
    /// other than the adapter's mode can never count as a switch.
    fn user_mode_switch(&self, mode_option: Option<&str>) -> Option<ModeSwitch> {
        match self {
            Self::SetMode {
                mode_id,
                startup: false,
            } => Some(ModeSwitch {
                id: mode_id.clone(),
                unrestricted: false,
            }),
            Self::SetConfig {
                option_id,
                value,
                startup: false,
                explicit_override,
                effort_override,
            } if mode_option == Some(option_id.as_str()) => Some(ModeSwitch {
                id: value.clone(),
                unrestricted: *explicit_override == Some(false) && *effort_override,
            }),
            _ => None,
        }
    }

    /// A mode or setting change the user made in a ready session, which can
    /// go unanswered without a turn or a clear to show for it.
    fn is_user_setting(&self) -> bool {
        matches!(
            self,
            Self::SetMode { startup: false, .. } | Self::SetConfig { startup: false, .. }
        )
    }

    /// What a running `/clear` waits for: its opening or a step of its
    /// setup. A launch's own setup uses the same steps, so a caller has to
    /// know that a clear is running ([`Phase::Clearing`]).
    fn is_clear_step(&self) -> bool {
        matches!(
            self,
            Self::NewConversation
                | Self::SetMode { startup: true, .. }
                | Self::SetConfig { startup: true, .. }
        )
    }
}

/// Why the driver stops waiting for a clear or a setting change the agent
/// never answered, for the words of the warning
/// ([`AcpDriver::clear_cut_short`], [`AcpDriver::retire_setting_changes`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum CutShort {
    /// Its answer may have been in output that was lost.
    OutputLost,
    /// The user stopped waiting for it (`CONTRACT.md`, R-HCKBW).
    GivenUp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
enum StartupStep {
    /// Frozen for adoption. New openings schedule SetConfig instead.
    SetMode {
        mode_id: String,
    },
    SetConfig {
        option_id: String,
        value: String,
    },
    Prompt {
        text: String,
    },
    /// Set `setting` to `value` on a fresh conversation a clear opened, as
    /// the conversation it replaced had it (R-BWGME), or a launch's effort
    /// behind the model change it may depend on (R-A6JEC, `opened`). A
    /// clear's `value` is a choice ID, matched by ID alone
    /// ([`carried_choice`]); a launch's is its selector (or, when the
    /// stream cannot carry that, the choice ID it named before the change),
    /// matched by ID or label ([`launch_choice`]). A plain Restart with
    /// saved choices matches IDs alone, like a clear. Resolved to an
    /// option and a choice only when the step is due, against the
    /// configuration as the agent last reported it. For a candidate
    /// only replies count. An earlier step (the model) can change
    /// the options a later one (the effort) picks from,
    /// or reset its value. `unknown` says the configuration this driver
    /// holds may not be what the agent has now, so the value is sent even
    /// where it looks current. That is so while the agent has not reported
    /// the conversation's options in full (`reported_config_options` clears
    /// it), and again for an effort whose turn comes right after a model
    /// change the agent answered without listing them (`on_response`).
    /// Added in checkpoint format 2.
    Carry {
        setting: Carried,
        value: String,
        unknown: bool,
    },
}

/// A setting an explicit switch selects or setup carries over
/// ([`StartupStep::Carry`]). The driver's own name for it, not the
/// stream's [`ConfigCategory`], so the checkpoint's frozen state does not
/// follow the stream's types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Carried {
    Model,
    Effort,
}

impl Carried {
    fn category(self) -> ConfigCategory {
        match self {
            Carried::Model => ConfigCategory::Model,
            Carried::Effort => ConfigCategory::Effort,
        }
    }

    /// How a warning names it.
    fn noun(self) -> &'static str {
        match self {
            Carried::Model => "model",
            Carried::Effort => "effort",
        }
    }
}

/// A permission request waiting for the user, with what is needed to
/// answer the agent's own request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PermissionWait {
    /// The agent's JSON-RPC ID, echoed in the answer.
    rpc_id: Value,
    /// The stream's ID for it.
    request_id: String,
    tool_call: Option<String>,
    /// What the request asks to do, exact. Formats 1 and 2 cut it to
    /// [`super::transcript::MAX_KEPT_LABEL`]; format 3 keeps it whole.
    title: String,
    options: Vec<WaitOption>,
    /// The rest of the action asked about, whole (R-2G0T3): fixed when the
    /// request arrived and listed with it whenever offered, so an answer
    /// approves exactly what a viewer was shown under this request's ID.
    /// `None` for a request adopted from format 1 or 2, which kept only the
    /// title (possibly cut) and left the details to a transcript that may
    /// have lost them, and for a format 3 request written before requests
    /// carried their action: such a request is answered only as a refusal
    /// (R-2G0T3, [`approves`], [`permission_request`]), and the restore
    /// from format 1 or 2 says why. No released build wrote the format 3
    /// kind, so it gets no warning. Dropped, with a warning, for a request
    /// from a format 3 to 8 checkpoint, whose writer may have misread,
    /// shortened or lost part of it ([`DirectAgentDriver::on_restored`]).
    ///
    /// Read as unknown when absent; an older format's request never holds
    /// it ([`state_fits_format`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    details: Option<Details>,
    /// The wait can outlive the transcript row that announced it. Older
    /// checkpoints, replay and a tight permission budget leave it undated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    requested_at_ms: Option<u64>,
}

/// The locations and body of an action as the agent gave them, a diff
/// without the byte-identical lines around its change that a viewer does
/// not draw ([`Supplied::of`], R-BGGMT).
/// The driver's own frozen copy of the stream's [`ToolLocation`] and
/// [`ToolBody`] (format 3), so the checkpoint's strict state does not
/// follow the stream's types (R-FTVTY): a later stream format that changes
/// those must not make a held request unreadable, nor read it as one
/// without details.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Details {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    locations: Vec<KeptLocation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    body: Vec<KeptPart>,
}

/// A file an action touches ([`Details`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptLocation {
    path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
}

/// One part of an action's body ([`Details`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
enum KeptPart {
    Diff {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        old_text: Option<String>,
        new_text: String,
    },
    Text {
        text: String,
    },
}

/// A running call's action as the agent last reported it, whole
/// ([`CallRef::action`]): its title, when it gave one, and its details.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CallAction {
    /// The call's own title: the one its `tool_call` and `tool_call_update`
    /// messages last gave. A permission request's paths and body replace
    /// the call's, but its title does not, though ACP makes it the call's
    /// and the drawer shows it: a request can title its call with a short
    /// summary, and the call's own title (often the command it runs) must
    /// stay known so every later request about the call can still show it
    /// (R-2G0T3). A call that no such message gave a non-empty title (one a
    /// request started, say) takes the first title a held request gives it
    /// instead, since it has no title of the agent's to hide; a later
    /// message's title then replaces it as usual. `None` while nothing has
    /// titled the call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    details: Details,
    /// What it counts against [`MAX_RETAINED_ACTION_BYTES`]: its encoded
    /// size, measured when it is set (or restored) rather than on every
    /// update to every call.
    #[serde(skip)]
    bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WaitOption {
    /// The stream's ID: minted from the option's position when the request
    /// arrived, so the viewer's answer names exactly the option it showed.
    id: String,
    /// The agent's `optionId`.
    acp_id: String,
    label: String,
    /// ACP's option kind (`allow_once` and so on).
    kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    turn: u64,
    started_at_ms: u64,
    /// The `session/prompt` request whose answer ends the turn.
    rpc_id: u64,
    /// Output was lost since it started: its answer may never come, so a
    /// cancel ends it here.
    uncertain: bool,
    cancel_sent: bool,
    /// A stop may name this prompt even after adoption. Only turns
    /// opened before format 10 can lack it on restore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    prompt_id: Option<String>,
    /// Format 21. The prompts after `prompt_id` that opened the turn with
    /// it. A stop naming any of them stops the turn they share.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "joined"
    )]
    joined: Vec<String>,
    /// Format 21. The turn came from the queue and a command in it kept the
    /// rest behind ([`AcpDriver::is_command`]). An agent that takes prompts
    /// mid-turn would cut this turn short for them at once, so they wait
    /// for its end, or for a new message that ends it anyway. Lost output
    /// lets them go too, since it may have held that end.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    holds_rest: bool,
}

impl Turn {
    /// Whether this is the turn that `id` opened, alone or with others.
    fn opened_by(&self, id: &str) -> bool {
        self.prompt_id
            .iter()
            .chain(&self.joined)
            .any(|prompt| prompt == id)
    }
}

/// A prompt can outlive its turn. A mid-turn send ends the previous
/// turn locally, but its eventual RPC reply still proves a read. Keep
/// that request number on its successor even when the predecessor was
/// already read and no longer has an entry of its own. Prompts that went
/// out in one request have an entry each, next to each other and under
/// the same `rpc_id` (format 21).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PromptRpc {
    rpc_id: u64,
    prompt_id: String,
    split: Option<u64>,
    /// Before format 10 a split erased the previous request. Even after
    /// another checkpoint we can't assume this prompt went out alone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    prior_work_unknown: bool,
    written: Option<PromptWrite>,
    /// Format 18. Whether a turn was open when the prompt went out, so
    /// only later output can show a read. `split` can't say so. The
    /// earlier turn's answer clears it even when that proves no read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    into_open_turn: bool,
}

/// A write discovered at adoption may postdate output still to replay.
/// Remember that boundary even across a second checkpoint mid-replay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PromptWrite {
    /// None while output is deferred, including in the checkpoint
    /// that lets the runtime reconnect and read the deferred output.
    ignore_through: Option<u64>,
    alone: bool,
}

impl PromptWrite {
    /// Only an answer to the prompt itself (or a later one) proves a
    /// read while this line could have preceded the write.
    fn precedes(&self, line_end: u64) -> bool {
        self.ignore_through.is_some_and(|end| line_end > end)
    }
}

/// How a turn ends, which decides what becomes of its running tool calls
/// and of the prompts queued behind it ([`AcpDriver::end_turn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TurnEnd {
    /// The agent answered the turn's prompt, or the turn ended here for good
    /// (a cancelled uncertain turn): its running tool calls are reported
    /// cancelled, and the queued prompts go.
    Over,
    /// The agent ended (`on_end`): its running tool calls are reported
    /// cancelled, and nothing more is sent, so the queue is left for
    /// `on_end` to drop with a warning per prompt rather than "send" one to
    /// an agent that is gone.
    AgentEnded,
    /// A newer prompt ends it, to an agent that takes a prompt mid-turn: its
    /// running tool calls carry over into the new turn, still running, since
    /// the agent keeps the commands it started (a background server, say)
    /// and reports their end under the new turn.
    Superseded,
}

/// Format 4 freezes these fields independently of the database encoding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedChoices {
    model: Option<String>,
    effort: Option<String>,
}

impl SavedChoices {
    /// Resolve the IDs only as they come due. Guarded can still be
    /// outstanding, and a model switch can replace the effort list.
    fn steps(&self, unknown: bool) -> impl Iterator<Item = StartupStep> + '_ {
        [
            (Carried::Model, &self.model),
            (Carried::Effort, &self.effort),
        ]
        .into_iter()
        .filter_map(move |(setting, value)| {
            Some(StartupStep::Carry {
                setting,
                value: value.clone()?,
                unknown,
            })
        })
    }
}

/// One conversation's settings between ACP messages. The checkpoint
/// splits these across three places in the run. Moving them out for
/// setup keeps that format intact and avoids copying large menus.
/// Format 20 also saves this directly for the candidate. Unknown
/// fields are tolerated like those in the run's stream metadata.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct ConversationSettings {
    modes: Vec<ModeInfo>,
    current_mode: Option<String>,
    config_options: Vec<ConfigOption>,
    /// Indices whose display value is the first choice because the
    /// agent gave none. The candidate needs the choices for setup,
    /// but can't use those defaults to skip a request or save a pair.
    /// Format 20 keeps the distinction across adoption, including in
    /// the candidate's display update. The run keeps its usual menu.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unstated: Vec<usize>,
    startup: VecDeque<StartupStep>,
    config_fallback: bool,
    valid: bool,
    lost: bool,
    opening: Option<String>,
    changed: bool,
}

impl AcpState {
    /// Restore the flat fields before the caller can publish metadata,
    /// fail the run or take the next step. Run-long permission evidence
    /// and request correlation stay here even on a conversation change.
    fn with_settings<T>(&mut self, update: impl FnOnce(&mut ConversationSettings) -> T) -> T {
        let mut settings = ConversationSettings {
            modes: std::mem::take(&mut self.meta.modes),
            current_mode: self.meta.current_mode.take(),
            config_options: std::mem::take(&mut self.meta.config_options),
            unstated: Vec::new(),
            startup: std::mem::take(&mut self.startup),
            config_fallback: std::mem::take(&mut self.config_fallback),
            valid: self.live_modes.valid,
            lost: self.live_modes.lost,
            opening: self.live_modes.opening.take(),
            changed: self.live_modes.changed,
        };
        let result = update(&mut settings);
        self.install_settings(settings);
        result
    }

    /// Installing settings leaves the run's context reading alone.
    /// Its caller knows whether the conversation or model changed.
    fn install_settings(&mut self, settings: ConversationSettings) {
        self.meta.modes = settings.modes;
        self.meta.current_mode = settings.current_mode;
        self.meta.config_options = settings.config_options;
        self.startup = settings.startup;
        self.config_fallback = settings.config_fallback;
        self.live_modes.valid = settings.valid;
        self.live_modes.lost = settings.lost;
        self.live_modes.opening = settings.opening;
        self.live_modes.changed = settings.changed;
    }
}

/// Mode checks and warning labels need the menu as it stood at the
/// time of the report. Borrow it from either the advertised metadata
/// or the settings being configured.
struct Menu<'a> {
    adapter: &'static dyn AcpAdapter,
    modes: &'a [ModeInfo],
    current_mode: Option<&'a str>,
    config_options: &'a [ConfigOption],
    valid: bool,
    opening: Option<&'a str>,
    changed: bool,
}

impl AcpDriver {
    /// Read the run's advertised choices without moving the menu out
    /// of the metadata that viewers and checkpoints need.
    fn menu(&self) -> Menu<'_> {
        Menu {
            adapter: self.adapter,
            modes: &self.state.meta.modes,
            current_mode: self.state.meta.current_mode.as_deref(),
            config_options: &self.state.meta.config_options,
            valid: self.state.live_modes.valid,
            opening: self.state.live_modes.opening.as_deref(),
            changed: self.state.live_modes.changed,
        }
    }

    /// Judge the run's current mode against its own menu. An
    /// unrestricted opening counts as an observation, and only a
    /// positive match keeps the old latch on supervisor restart.
    fn current_mode_is_unrestricted(&self) -> bool {
        self.menu().current_mode_is_unrestricted()
    }

    /// Explain the failed confirmation against the menu the agent
    /// left in the run, including a name that conflicts with the ID.
    fn unconfirmed_mode_warning(&self, requested: &str) -> String {
        self.menu().unconfirmed_mode_warning(requested)
    }
}

impl ConversationSettings {
    /// When the caller has an exact position, resolve names and
    /// categories in that control alone. Otherwise use the ordinary
    /// menu, which matches the first control with the requested ID.
    fn request_menu(&self, adapter: &'static dyn AcpAdapter, position: Option<usize>) -> Menu<'_> {
        let mut menu = self.menu(adapter);
        if let Some(index) = position {
            menu.config_options = std::slice::from_ref(&self.config_options[index]);
        }
        menu
    }

    /// The adapter decides which option controls permissions and
    /// which of its choices count as asking.
    fn menu(&self, adapter: &'static dyn AcpAdapter) -> Menu<'_> {
        Menu {
            adapter,
            modes: &self.modes,
            current_mode: self.current_mode.as_deref(),
            config_options: &self.config_options,
            valid: self.valid,
            opening: self.opening.as_deref(),
            changed: self.changed,
        }
    }
}

impl Menu<'_> {
    /// Context and Restart both follow the first advertised option of
    /// the category, by choice ID even if the agent renames it.
    fn active_option(&self, category: ConfigCategory) -> Option<&ConfigOption> {
        self.config_options
            .iter()
            .find(|option| option.category == category)
    }

    /// The option's current ID can outlive its entry in the choice list.
    fn active_choice(&self, category: ConfigCategory) -> Option<String> {
        self.active_option(category)
            .map(|option| option.current.clone())
    }

    /// Switching models can change or remove the effort option. Always
    /// take both IDs from the same configuration, as a clear does.
    fn active_choices(&self) -> SavedChoices {
        SavedChoices {
            model: self.active_choice(ConfigCategory::Model),
            effort: self.active_choice(ConfigCategory::Effort),
        }
    }

    /// Only the categories exposed by /model and /effort affect Restart.
    fn model_or_effort(&self, id: &str) -> Option<Carried> {
        match self
            .config_options
            .iter()
            .find(|option| option.id == id)?
            .category
        {
            ConfigCategory::Model => Some(Carried::Model),
            ConfigCategory::Effort => Some(Carried::Effort),
            ConfigCategory::Other => None,
        }
    }
}

impl AcpState {
    fn new(run_tag: u64) -> Self {
        AcpState {
            next_id: 0,
            phase: Phase::NotStarted,
            load_session: false,
            resume: false,
            session_id: None,
            requests: Vec::new(),
            startup: VecDeque::new(),
            persisted_overrides: None,
            accepted_at: 0,
            config_fallback: false,
            permissions: Vec::new(),
            next_permission: 0,
            turn: None,
            next_turn: 1,
            queued: PromptQueue::default(),
            prompt_requests: Vec::new(),
            open_tools: VecDeque::new(),
            meta: SessionMeta::default(),
            plan: Vec::new(),
            yolo: false,
            live_modes: LiveModes::default(),
            unhandled: Vec::new(),
            noise_lines: 0,
            continues_none: false,
            run_tag,
            next_call: 0,
            calls: VecDeque::new(),
            tool_state_lost: None,
            forms_offered: false,
            next_question: 0,
            questions: Vec::new(),
            replay_policy: ReplayPolicy::Ordinary,
            interrupted_load: None,
            clear: None,
        }
    }
}

// ---- Incoming message shapes ------------------------------------------------------
//
// Only what the driver reads; every struct ignores unknown fields. A field
// that is not an `Option` reads an explicit `null` as its default
// ([`null_as_default`]), the same as when the agent leaves it out: serde's
// `default` covers only a missing field, and a `null` in one field failed
// the whole message, which [`parse`] then read as entirely default (a
// `"loadSession": null` lost the agent's other capabilities with it).
//
// Messages about tool calls and permission requests are read by hand
// instead ([`ToolCallFields::read`]): there, a field that cannot be read
// must be told from one left out, and must not take the others with it.

/// Deserialize a field an agent may send as `null` as its default.
fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct InitializeResult {
    #[serde(deserialize_with = "null_as_default")]
    agent_capabilities: AgentCapabilities,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct AgentCapabilities {
    #[serde(deserialize_with = "null_as_default")]
    load_session: bool,
    #[serde(deserialize_with = "null_as_default")]
    session_capabilities: SessionCapabilities,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct SessionCapabilities {
    resume: Option<Value>,
}

/// Only an omitted or null ID lets a resume or load assume the agent
/// continued the conversation Farhelm asked for (R-A6JEC).
enum OpeningId {
    Omitted,
    Text(String),
    Unreadable,
}

/// Read the two fields independently. An unusable menu must never hide
/// which conversation the agent opened.
struct SessionResult {
    session_id: OpeningId,
    config_options: Option<Vec<Value>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct PromptResult {
    stop_reason: Option<String>,
}

/// What one agent message (a `tool_call`, a `tool_call_update`, a
/// permission request's `toolCall`) says about a call. Each field is read
/// on its own ([`ToolCallFields::read`]), so one Farhelm cannot read never
/// loses the call's ID with it: dropping the whole message would leave the
/// call showing its older details to a later permission request (R-2G0T3).
#[derive(Debug)]
struct ToolCallFields {
    tool_call_id: Option<String>,
    title: Option<String>,
    kind: Option<String>,
    status: Option<String>,
    content: Option<Vec<Value>>,
    locations: Option<Vec<AcpLocation>>,
    /// The message gave an ID, title, content or locations Farhelm cannot
    /// read. The field itself reads as left out, so this is the only sign
    /// that the agent said something about the call the driver does not
    /// know, and [`Supplied::of`] refuses the message for it. An unreadable
    /// `kind` or `status` does not count: neither is part of what a user
    /// approves.
    ///
    /// An unreadable ID matters here only for a permission request. A
    /// `tool_call` or `tool_call_update` without a readable one names no
    /// call to apply the rest to ([`AcpDriver::on_update`]).
    malformed: bool,
}

impl CallRef {
    /// Only the displayed copy can change. Permission requests, including
    /// requests for an already drawn action, use the original bytes from
    /// Supplied and CallAction (R-07RYQ, R-2G0T3).
    fn command_output(&mut self, fields: &ToolCallFields, permission: bool) -> bool {
        if let Some(kind) = &fields.kind {
            self.is_execute = kind == "execute";
        }
        let eligible = !permission
            && self.is_execute
            && matches!(
                fields.status.as_deref(),
                Some("in_progress" | "completed" | "failed")
            );
        if fields.content.is_some() {
            self.cleaned_content = eligible;
        }
        eligible && self.cleaned_content
    }
}

/// Diffs in an execute drawer are evidence, just as they are in an edit.
fn clean_command_text(parts: &mut [ToolBody]) {
    for part in parts {
        if let ToolBody::Text { text } = part {
            *text = super::ansi::output(text);
        }
    }
}

impl ToolCallFields {
    /// Read `message` field by field. A field that is null reads as left
    /// out, as everywhere in ACP.
    fn read(mut message: Value) -> Self {
        let mut malformed = !message.is_object() && !message.is_null();
        let kind = given(&mut message, "kind").and_then(string);
        let status = given(&mut message, "status").and_then(string);
        let tool_call_id = read_field(&mut message, "toolCallId", string, &mut malformed);
        let title = read_field(&mut message, "title", string, &mut malformed);
        let content = read_field(&mut message, "content", array, &mut malformed);
        let locations = read_field(
            &mut message,
            "locations",
            |locations| array(locations)?.iter().map(AcpLocation::read).collect(),
            &mut malformed,
        );
        Self {
            tool_call_id,
            title,
            kind,
            status,
            content,
            locations,
            malformed,
        }
    }
}

#[derive(Debug)]
struct AcpLocation {
    path: String,
    line: Option<u32>,
}

impl AcpLocation {
    /// `None` for anything but an object with a string `path` and, when it
    /// gives a `line`, one a `u32` holds.
    fn read(location: &Value) -> Option<Self> {
        Some(Self {
            path: location.get("path")?.as_str()?.to_string(),
            line: match location.get("line") {
                None | Some(Value::Null) => None,
                Some(line) => Some(u32::try_from(line.as_u64()?).ok()?),
            },
        })
    }
}

/// Take the field `name` out of `message`; `None` when it is left out or
/// null.
fn given(message: &mut Value, name: &str) -> Option<Value> {
    message
        .get_mut(name)
        .map(Value::take)
        .filter(|value| !value.is_null())
}

/// Take the field `name` out of `message` as `read` reads it, setting
/// `malformed` when the message gave one `read` cannot.
fn read_field<T>(
    message: &mut Value,
    name: &str,
    read: impl FnOnce(Value) -> Option<T>,
    malformed: &mut bool,
) -> Option<T> {
    let field = read(given(message, name)?);
    *malformed |= field.is_none();
    field
}

fn string(value: Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text),
        _ => None,
    }
}

fn array(value: Value) -> Option<Vec<Value>> {
    match value {
        Value::Array(items) => Some(items),
        _ => None,
    }
}

/// A `session/request_permission`'s parameters, each read on its own, so a
/// malformed `toolCall` hides neither the conversation the request names
/// (R-BWGME) nor its choices, and is refused for what it is.
#[derive(Debug)]
struct PermissionParams {
    /// As given: a value that is not a string must not read as naming no
    /// conversation, and as it is it never equals the run's own.
    session_id: Option<Value>,
    tool_call: ToolCallFields,
    /// Empty when any choice, or the list, cannot be read, so a choice that
    /// cannot be read is never silently missing from the ones offered.
    options: Vec<AcpPermissionOption>,
}

impl PermissionParams {
    fn read(mut params: Value) -> Self {
        Self {
            session_id: given(&mut params, "sessionId"),
            tool_call: ToolCallFields::read(given(&mut params, "toolCall").unwrap_or_default()),
            options: given(&mut params, "options")
                .and_then(array)
                // serde would also read a struct from an array's items.
                .filter(|options| options.iter().all(Value::is_object))
                .and_then(|options| serde_json::from_value(Value::Array(options)).ok())
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct AcpPermissionOption {
    #[serde(deserialize_with = "null_as_default")]
    option_id: String,
    #[serde(deserialize_with = "null_as_default")]
    name: String,
    #[serde(deserialize_with = "null_as_default")]
    kind: String,
}

// ---- The driver -----------------------------------------------------------------

/// The ACP driver for one agent run, with its harness's adapter.
pub(crate) struct AcpDriver {
    state: AcpState,
    /// Position supplied for this line alone. Only a reply that settles
    /// a new choice copies it into the checkpoint.
    line_end: u64,
    adapter: &'static dyn AcpAdapter,
    /// A launch's first send has no viewer to supply its ID.
    initial_id: String,
    /// A pre-10 checkpoint can hold viewers' prompts for a clear whose
    /// opening is still undecided. Later entries come from other agents
    /// and may go to either conversation.
    legacy_clear: Vec<String>,
    /// A group of prompts is still arriving
    /// ([`DirectAgentDriver::gather_prompts`]).
    gathering: bool,
}

impl AcpDriver {
    /// A driver with nothing sent yet, for a run tagged `run_tag`
    /// ([`AcpState::run_tag`]): the caller picks a random one per run
    /// (`super::fresh_run_tag`), and a test a fixed one.
    pub(crate) fn new(adapter: &'static dyn AcpAdapter, run_tag: u64) -> Self {
        AcpDriver {
            state: AcpState::new(run_tag),
            line_end: 0,
            adapter,
            initial_id: format!("initial-{run_tag:016x}"),
            legacy_clear: Vec::new(),
            gathering: false,
        }
    }

    /// A driver continuing from a checkpoint's saved state.
    ///
    /// The state is untrusted (`super::checkpoint`): its lists are held to
    /// the bounds this driver keeps them within, and what it would show a
    /// viewer must validate. The session's advertised meta and plan are
    /// dropped when they do not (the agent advertises them again); a
    /// permission request that does not is an error, since dropping it
    /// would leave the agent waiting for an answer nobody can give.
    ///
    /// The saved YOLO latch is kept as it is. A restore also follows a lost
    /// connection within one supervisor, and a refused Restart that puts
    /// the previous run back, where the latch must hold for the rest of the
    /// run (R-P951M). Only the runtime of a supervisor that just started may
    /// clear it, through [`DirectAgentDriver::after_supervisor_restart`].
    ///
    /// A conversation ID this build would not open (past
    /// [`MAX_SENT_CONVERSATION_ID`], empty, or holding control characters)
    /// is not refused: earlier builds opened such conversations, and their
    /// sessions stay readable, transcript and all. The run then sends
    /// nothing that carries the ID ([`Self::conversation_fits`]).
    ///
    /// Parts that contradict each other are refused too
    /// ([`consistency_refusal`]): no build ever saved them, and a run
    /// continued from one could send its launch prompt twice or into an
    /// open turn.
    pub(crate) fn restore(adapter: &'static dyn AcpAdapter, saved: Value) -> Result<Self, String> {
        // A Value no longer has source positions. Serde's message can
        // include private text from the checkpoint, even in a field name.
        let mut state: AcpState = serde_json::from_value(saved)
            .map_err(|error| format!("ACP state JSON error ({:?})", error.classify()))?;
        if state
            .interrupted_load
            .as_deref()
            .is_some_and(|id| !sendable_conversation(id))
        {
            return Err("invalid interrupted conversation ID".to_string());
        }
        let bounds = [
            (
                "pending requests",
                state.requests.len(),
                MAX_PENDING_REQUESTS,
            ),
            ("startup steps", state.startup.len(), MAX_STARTUP_STEPS),
            (
                "permission requests",
                state.permissions.len(),
                MAX_PENDING_PERMISSIONS,
            ),
            (
                "unread prompts",
                state.prompt_requests.len(),
                MAX_MIGRATED_OPEN,
            ),
            ("open tool calls", state.open_tools.len(), MAX_OPEN_TOOLS),
            ("tool calls", state.calls.len(), MAX_OPEN_TOOLS),
            (
                "unhandled kinds",
                state.unhandled.len(),
                MAX_UNHANDLED_KINDS,
            ),
            // Counted here although `questions_fit` counts them again below:
            // the consistency check compares every form with every other.
            (
                "pending questions",
                state.questions.len(),
                MAX_PENDING_QUESTIONS,
            ),
        ];
        for (what, len, max) in bounds {
            if len > max {
                return Err(format!("{len} {what}, over {max}"));
            }
        }
        state.restore_clear(adapter)?;
        if let Some(why) = consistency_refusal(&state) {
            return Err(why);
        }
        if state.next_call > MAX_NEXT_CALL {
            return Err(format!(
                "a tool call count of {}, over {MAX_NEXT_CALL}",
                state.next_call
            ));
        }
        for (what, count) in [
            ("request", state.next_id),
            ("turn", state.next_turn),
            ("permission request", state.next_permission),
            ("question", state.next_question),
        ] {
            if count > MAX_NEXT_COUNT {
                return Err(format!("a {what} count of {count}, over {MAX_NEXT_COUNT}"));
            }
        }
        // The conversation rides on every later request. One this build
        // would not open (too long, empty, or holding control characters) is
        // kept and handled where it would be sent
        // ([`Self::conversation_fits`]): earlier builds opened conversations
        // with any ID, and their sessions stay readable (R-AE47K).
        // What a pending request or a startup step still sends, or waits
        // to match, is an identifier the agent advertised, which the
        // driver keeps only when the stream can carry it (`wire_id`), or
        // the launch's own prompt.
        let mut sent_ids = Vec::new();
        if let Some(pair) = &state.persisted_overrides {
            sent_ids.extend(pair.model.iter().chain(&pair.effort));
        }
        for request in &state.requests {
            match &request.call {
                Call::SetMode { mode_id, .. } => sent_ids.push(mode_id),
                Call::SetConfig {
                    option_id, value, ..
                } => sent_ids.extend([option_id, value]),
                Call::Initialize
                | Call::NewSession
                | Call::NewConversation
                | Call::LoadSession { .. }
                | Call::ResumeSession { .. }
                | Call::Prompt { .. } => {}
            }
        }
        for step in &state.startup {
            match step {
                StartupStep::SetMode { mode_id } => sent_ids.push(mode_id),
                StartupStep::SetConfig { option_id, value } => {
                    sent_ids.extend([option_id, value]);
                }
                StartupStep::Carry { value, .. } => sent_ids.push(value),
                StartupStep::Prompt { text } => {
                    if text.len() > MAX_RESTORED_PROMPT_BYTES {
                        return Err(format!(
                            "an initial prompt of {} bytes, over {MAX_RESTORED_PROMPT_BYTES}",
                            text.len()
                        ));
                    }
                }
            }
        }
        if sent_ids.into_iter().any(|id| !fits_stream_id(id)) {
            return Err("a setting the stream cannot carry".into());
        }

        // Text kept only to be shown is clamped to what this build writes
        // rather than refused, like a failed run's detail below.
        for kind in &mut state.unhandled {
            if kind.len() > MAX_UNHANDLED_KIND_BYTES {
                *kind = clamp_text(kind, MAX_UNHANDLED_KIND_BYTES);
            }
        }
        for request in &mut state.requests {
            if let Call::LoadSession {
                after_resume: Some(why),
            }
            | Call::ResumeSession {
                after_load: Some(why),
            } = &mut request.call
                && why.len() > MAX_KEPT_LABEL
            {
                *why = clamp_label(why);
            }
        }
        // Every tool call ID restored goes out on the stream again (in an
        // update, an ending, a cancel), so each must be one a viewer's
        // decode takes, as every ID this driver mints or keys by is.
        if state
            .open_tools
            .iter()
            .chain(state.calls.iter().flat_map(|call| [&call.key, &call.id]))
            .any(|id| !fits_stream_id(id))
        {
            return Err("a tool call ID the stream cannot carry".into());
        }
        // Formats 1 and 2 kept only the running calls, under the stream ID
        // each was shown with. That ID is also its key: `tool_wire_id` maps
        // every agent ID not shaped like a digest as the `wire_id` that
        // made it did, so the agent's later updates and the call's ending
        // still reach it under the ID its drawer already has (the
        // digest-shaped exception is R-AE47K's first accepted gap). Calls that
        // had ended were never saved, so the agent's later updates to them
        // reach nothing (its second gap). Neither format mixes the two lists,
        // so nothing exceeds the bound checked above.
        let legacy = std::mem::take(&mut state.open_tools);
        state.calls.extend(legacy.into_iter().map(|id| CallRef {
            is_execute: false,
            cleaned_content: false,
            key: id.clone(),
            id,
            running: true,
            ended_by_agent: false,
            action: None,
            unshowable: false,
        }));
        if state.calls.len() > MAX_OPEN_TOOLS {
            return Err(format!(
                "{} tool calls, over {MAX_OPEN_TOOLS}",
                state.calls.len()
            ));
        }
        // A kept action becomes part of a permission request listed whole in
        // every snapshot, so it is held to what `keep_action` lets in: the
        // stream's bounds, one request's worth, and the budget for all of
        // them together. Its size is measured again, since it is not saved.
        let mut retained = 0usize;
        for call in &mut state.calls {
            let Some(action) = call.action.as_mut() else {
                continue;
            };
            action.measure();
            DirectAgentOutput::ToolCallUpdated {
                diff_totals: None,
                omitted_parts: 0,
                id: call.id.clone(),
                title: None,
                locations: Some(action.details.locations()),
                body: Some(action.details.body()),
            }
            .validate()
            .map_err(|error| format!("a tool call's kept action: {error}"))?;
            if action.bytes > MAX_PENDING_PERMISSION_BYTES {
                return Err(format!(
                    "a tool call's kept action of {} bytes, over {MAX_PENDING_PERMISSION_BYTES}",
                    action.bytes
                ));
            }
            retained = retained.saturating_add(action.bytes);
        }
        if retained > MAX_RETAINED_ACTION_BYTES {
            return Err(format!(
                "{retained} bytes of kept tool call actions, over {MAX_RETAINED_ACTION_BYTES}"
            ));
        }
        state.queued.restore()?;
        let mut seen = std::collections::HashSet::new();
        let mut previous = None;
        for p in &state.prompt_requests {
            if !fits_stream_id(&p.prompt_id)
                || !seen.insert(&p.prompt_id)
                || p.rpc_id >= state.next_id
                || previous.is_some_and(|prev| prev > p.rpc_id)
                || p.split.is_some_and(|id| id >= p.rpc_id)
            {
                return Err("invalid prompt request".into());
            }
            previous = Some(p.rpc_id);
        }
        if state.turn.as_ref().is_some_and(|turn| {
            turn.joined.len() > MAX_JOINED
                || turn
                    .prompt_id
                    .iter()
                    .chain(&turn.joined)
                    .any(|id| !fits_stream_id(id))
        }) {
            return Err("invalid turn prompt ID".into());
        }
        // A failed run's detail is its error in every listing. Earlier builds
        // stored some unclamped (an agent's refusal to start, word for word),
        // so an oversized one is clamped rather than refused: the run stays
        // readable, with a shorter error.
        if let Phase::Failed { detail } = &mut state.phase
            && detail.len() > MAX_FAILURE_DETAIL
        {
            *detail = clamp_text(detail, MAX_FAILURE_DETAIL);
        }
        if !restore_meta(&mut state.meta, adapter) {
            state.meta = SessionMeta::default();
        }
        let plan = DirectAgentOutput::PlanUpdated {
            entries: state.plan.clone(),
        };
        if plan.validate().is_err() {
            state.plan.clear();
        }
        // Even a request hidden until cancellation counts toward the
        // pending byte budget. Keep checking the entire checkpoint here.
        // Whether an agent's choices are safe to offer is a separate
        // question (R-2G0T3) and must not cost the user the conversation.
        if let Err(permission_bytes) = fit_permissions(state.permissions.iter_mut()) {
            return Err(format!(
                "{permission_bytes} bytes of pending permission requests, over \
                 {MAX_PENDING_PERMISSION_BYTES}"
            ));
        }
        for wait in &state.permissions {
            DirectAgentOutput::PermissionRequested(permission_request(wait))
                .validate()
                .map_err(|error| format!("a pending permission request: {error}"))?;
            // The identifiers an answer echoes are held to the bounds
            // `on_request` keeps (see there).
            if !fits_rpc_id(&wait.rpc_id)
                || !wait
                    .options
                    .iter()
                    .all(|option| fits_agent_id(&option.acp_id) && fits_agent_id(&option.kind))
            {
                return Err("a pending permission request with an unbounded id".to_string());
            }
        }
        questions_fit(&state.questions)?;
        // The saved correlation cannot identify an arbitrary startup
        // step or grant permission to retry an unmatched native write.
        if state.live_modes.request.is_some()
            && (state.phase != Phase::Ready
                || state
                    .requests
                    .iter()
                    .filter(|rpc| {
                        rpc.call
                            .user_mode_switch(adapter.mode_config_option_id())
                            .is_some()
                    })
                    .count()
                    != 1)
        {
            return Err("a live permission change without its mode request".into());
        }
        // Earlier writers could have saved a replayed menu as current.
        // Discard it before even the first viewer can see the adopted run.
        if state
            .requests
            .iter()
            .any(|rpc| matches!(rpc.call, Call::LoadSession { .. }))
        {
            state.meta.config_options.clear();
        }
        Ok(AcpDriver {
            initial_id: format!("initial-{:016x}", state.run_tag),
            legacy_clear: Vec::new(),
            gathering: false,
            state,
            line_end: 0,
            adapter,
        })
    }

    /// Mint the next request ID, recording what the request is for.
    fn request(&mut self, call: Call) -> u64 {
        let id = self.state.next_id;
        self.state.next_id += 1;
        self.state.requests.push(PendingRpc { id, call });
        id
    }

    /// The run's conversation on the wire. A setup request takes
    /// its destination explicitly so it can address a different one.
    fn session_id(&self) -> Value {
        self.state
            .session_id
            .as_ref()
            .map_or(Value::Null, |id| Value::String(id.clone()))
    }

    /// The run failed to start, for good: `detail` is shown as an error
    /// notice and is the run's error (R-N0Z5E).
    ///
    /// Nothing left over may still reach the agent. The configure steps not
    /// yet sent are dropped (the initial prompt among them); prompts queued
    /// while it started can never be sent, so they leave the queue with a
    /// warning rather than wait in every snapshot for good; and a permission
    /// request the agent made meanwhile is answered cancelled, so no viewer
    /// can answer it for an agent whose run is over.
    ///
    /// The requests still unanswered are forgotten too. A run fails only
    /// while it starts, or during a clear an older writer already
    /// switched ([`Phase::Clearing`]), with no turn running either way, so they
    /// are all startup or set-up requests, and a late answer to one would
    /// otherwise carry on where the failure stopped: open the session,
    /// configure it and send the initial prompt, or fail the run a second
    /// time. An answer to a forgotten
    /// request is ignored, like any answer to nothing this driver waits on.
    /// A `session/load` among them was replaying the conversation over the
    /// carried transcript, which goes back first ([`Self::abandon_load`]).
    ///
    /// No turn runs, but a call can: an agent may start one between turns,
    /// and one still running then is reported cancelled
    /// ([`Self::settle_calls`]).
    ///
    /// `detail` is held to [`MAX_FAILURE_DETAIL`] whoever built it, since
    /// it is the run's error for good.
    fn fail(&mut self, detail: String, out: &mut Effects) {
        let detail = clamp_text(&detail, MAX_FAILURE_DETAIL);
        self.abandon_load(out);
        out.notice(NoticeKind::Error, detail.clone());
        // A failed start never took work. A clear keeps the run's
        // evidence, including the switch that failed this clear. Its
        // session had long started, so the dropped prompts must not blame
        // a failed start.
        let why = if self.state.phase == Phase::Clearing {
            "the new conversation could not be set up"
        } else {
            self.state.yolo = false;
            "the agent's session failed to start"
        };
        self.state.phase = Phase::Failed { detail };
        self.state.prompt_requests.clear();
        self.state.startup.clear();
        self.state.requests.clear();
        self.settle_calls(out);
        self.withdraw_permissions(true, out);
        self.withdraw_questions(true, out);
        self.drop_queued(why, out);
    }

    /// A `session/load` that is still replaying will never finish (the run
    /// failed, or the agent ended): put back the transcript the runtime set
    /// aside for the replay, so a Restart keeps the history it carried
    /// (`CONTRACT.md`, R-A6JEC). The runtime applies this before the
    /// effects' events, so whatever is said next lands after that history.
    fn abandon_load(&self, out: &mut Effects) {
        if self.loading() {
            out.rehydrate = Some(Rehydrate::Failed);
        }
    }

    /// A `session/load` is out: the agent is replaying the conversation's
    /// history, the earlier run's calls among it.
    fn loading(&self) -> bool {
        self.state
            .requests
            .iter()
            .any(|request| matches!(request.call, Call::LoadSession { .. }))
    }

    /// Whether what the agent says of its tool calls now is about a
    /// conversation this run has or is opening, so that missing some of it
    /// can leave a later permission request showing the wrong action
    /// (R-2G0T3).
    ///
    /// The wait for `session/new` counts, though the agent has not named the
    /// conversation yet, and so do the setup after it and a running clear. A
    /// clear can still fail, and the old conversation then goes on with the
    /// calls it had. A `session/load`'s replay doesn't count: it reports
    /// the earlier run's calls, which are forgotten once it finishes
    /// ([`AcpDriver::forget_replayed_calls`]), so counting it would have a
    /// Restart refuse its first turn's requests over old history (R-A6JEC).
    /// Before anything is being opened, a stray line is the shell's or a
    /// wrapper's, and a failed run cancels every request anyway.
    fn conversation_live(&self) -> bool {
        match self.state.phase {
            Phase::Opening => !self.loading(),
            Phase::Configuring | Phase::Ready | Phase::Clearing => true,
            Phase::NotStarted | Phase::Initializing | Phase::Failed { .. } => false,
        }
    }

    /// The host is live while session/load sends historical output.
    /// Suppress the whole step, including the answer or failure that
    /// ends replay. A prompt dispatched here still starts at now_ms.
    fn omit_replay_time(&self, out: &mut Effects) {
        if self.loading() {
            out.event_time = None;
        }
    }

    /// Whether the agent advertised a way to continue a conversation
    /// (`session/resume` or `session/load`). Only then does the run report
    /// the conversation it opens for capture ([`DriverView::conversation`]):
    /// Restart is offered only for a conversation Farhelm can resume
    /// (R-3XDE5).
    fn can_continue(&self) -> bool {
        self.state.resume || self.state.load_session
    }

    /// The runtime settles the whole batch before viewers see the
    /// empty queue. A waiting prompt has no echo to recover its text from.
    fn drop_queued(&mut self, why: &str, out: &mut Effects) {
        self.legacy_clear.clear();
        self.drop_first(DIRECT_AGENT_MAX_QUEUED_PROMPTS, why, out);
    }

    /// Only the prefix held at migration was typed for the new
    /// conversation. A failed opening must never release it into the old one.
    fn drop_legacy_clear(&mut self, out: &mut Effects) {
        let count = self.legacy_clear.len();
        self.legacy_clear.clear();
        self.drop_first(count, "the conversation was not cleared", out);
    }

    fn drop_first(&mut self, count: usize, why: &str, out: &mut Effects) {
        if count == 0 || self.state.queued.is_empty() {
            return;
        }
        for prompt in self.state.queued.drop_first(count) {
            out.dropped_prompts.push((prompt, why.to_string()));
        }
        self.queue_changed(None, out);
    }

    /// Tell viewers the queue as it now stands (R-6A50T), naming the prompt
    /// a viewer took back when that is what changed it.
    fn queue_changed(&self, retracted: Option<String>, out: &mut Effects) {
        out.event(DirectAgentOutput::QueueUpdated {
            prompts: self.state.queued.listing(),
            retracted,
        });
    }

    /// Whether the run's conversation ID is one this driver may send: none
    /// yet, or one [`sendable_conversation`] accepts. Only a state saved by
    /// a build that opened conversations without those checks can hold
    /// another; such a run sends nothing that carries it (no prompt,
    /// setting or cancel), and says why when asked
    /// ([`Self::unsendable_conversation`]). A `/clear` still works, since
    /// its `session/new` names no conversation, and the one it opens is
    /// held to the checks.
    fn conversation_fits(&self) -> bool {
        self.state
            .session_id
            .as_deref()
            .is_none_or(sendable_conversation)
    }

    /// Why a run whose saved conversation ID fails
    /// [`Self::conversation_fits`] takes no more work, as its refusals and
    /// its warnings about prompts it cannot send say it.
    fn unsendable_conversation(&self) -> String {
        match self.state.session_id.as_deref() {
            Some("") => "this conversation's ID is empty, which Farhelm does not send to the agent"
                .to_string(),
            Some(id) if id.chars().any(char::is_control) => {
                "this conversation's ID holds control characters, which Farhelm does not send \
                 to the agent"
                    .to_string()
            }
            _ => format!(
                "this conversation's ID is longer than the {MAX_SENT_CONVERSATION_ID} bytes \
                 Farhelm sends to the agent"
            ),
        }
    }

    /// Refuse input that would send the run's conversation ID when that ID
    /// cannot be sent ([`Self::conversation_fits`]).
    fn refuse_overlong_conversation(&self) -> Result<(), String> {
        if self.conversation_fits() {
            Ok(())
        } else {
            Err(format!(
                "{}; /clear starts a new conversation once the agent is idle, and Replace \
                 starts the session over",
                self.unsendable_conversation()
            ))
        }
    }

    // ---- Opening and configuring ----------------------------------------------

    fn open(&mut self, plan: &LaunchPlan, out: &mut Effects) {
        self.state.phase = Phase::Opening;
        let call = match &plan.conversation {
            None => Call::NewSession,
            // The capture and a named start's own check already hold the ID
            // to this; a plan that does not (one saved by a build without
            // those checks) would put an unbounded copy in every request.
            Some(conversation) if conversation.len() > MAX_SENT_CONVERSATION_ID => {
                self.cannot_continue(
                    format!(
                        "its ID is {} bytes, longer than the {MAX_SENT_CONVERSATION_ID} bytes \
                         Farhelm sends to the agent",
                        conversation.len()
                    ),
                    plan,
                    out,
                );
                return;
            }
            Some(id)
                if self.state.load_session
                    && self.state.replay_policy == ReplayPolicy::PreferLoad =>
            {
                self.state.interrupted_load = Some(id.clone());
                Call::LoadSession { after_resume: None }
            }
            Some(_) if self.state.resume => Call::ResumeSession { after_load: None },
            Some(_) if self.state.load_session => Call::LoadSession { after_resume: None },
            Some(_) => {
                self.cannot_continue(
                    "the agent can neither resume nor load a conversation".to_string(),
                    plan,
                    out,
                );
                return;
            }
        };
        self.open_with(call, plan, out);
    }

    /// The conversation `plan` names cannot be continued (`why`): the agent
    /// advertises no way to, or the last way it advertised failed.
    ///
    /// Neither a named start nor a Restart opens a new conversation in its
    /// place: the user asked for that conversation (R-JE2Q9), and Restart
    /// always preserves it (R-75ND8, R-3XDE5: the only fresh Restart is
    /// R-KFY26's, a Claude one). The run fails with an error naming the
    /// conversation, saying why and that Replace starts the session over.
    /// A silent swap to a fresh conversation would look like the named one
    /// had lost its history. Any carried transcript stays (a failed load
    /// has already put it back).
    ///
    /// That covers an agent that opened another conversation instead
    /// ([`Self::opened`]), so the error's fixed words don't claim that none
    /// was opened, only that the session did not start.
    ///
    /// When a resume or load failed, which may be passing, the session's
    /// capture is untouched, so the user can try Restart again; when the
    /// agent advertised neither, Farhelm knows no retry of this launch can
    /// work, and the view's [`DriverView::continues_no_conversation`] has
    /// the session stop offering Restart, keeping the capture for a
    /// Restart with a launch that can continue it (R-3XDE5).
    fn cannot_continue(&mut self, why: String, plan: &LaunchPlan, out: &mut Effects) {
        let conversation = clamp_label(plan.conversation.as_deref().unwrap_or(""));
        let detail = if plan.restart {
            format!(
                "Restart could not continue conversation {conversation}: {why}. Restart never \
                 switches to another conversation, so the session did not start. Replace starts \
                 the session over."
            )
        } else {
            // Replace never sends an initial prompt again, so a prompt the
            // user typed for this start would otherwise vanish unremarked.
            let prompt = if plan.initial_prompt.is_some() {
                " and the initial prompt was not sent"
            } else {
                ""
            };
            format!(
                "Could not continue conversation {conversation}: {why}. Farhelm never switches to \
                 a different conversation when you ask for a specific one, so the session did not \
                 start{prompt}. Replace starts the session over."
            )
        };
        self.fail(detail, out);
    }

    fn open_with(&mut self, call: Call, plan: &LaunchPlan, out: &mut Effects) {
        let method = match call {
            Call::ResumeSession { .. } => "session/resume",
            Call::LoadSession { .. } => "session/load",
            _ => "session/new",
        };
        let mut params = json!({ "cwd": plan.cwd, "mcpServers": [] });
        if matches!(call, Call::ResumeSession { .. } | Call::LoadSession { .. }) {
            params["sessionId"] = json!(plan.conversation);
        }
        if let Some(meta) = self.adapter.session_meta(plan) {
            params["_meta"] = meta;
        }
        if matches!(call, Call::LoadSession { .. }) {
            self.withdraw_before_load(out);
            out.rehydrate = Some(Rehydrate::Begin);
        }
        // A clear's request is the user's own message, written ahead and
        // reported when lost like a prompt (R-650Q4, R-BWGME); the
        // launch's opening is the runtime's.
        let kind = match call {
            Call::NewConversation => OutboundKind::NewConversation,
            _ => OutboundKind::Protocol,
        };
        let id = self.request(call);
        out.send(
            kind,
            &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
        );
    }

    /// Answer cancelled, each with a warning, the permission requests held
    /// when a `session/load` is about to be sent, and forget the calls
    /// remembered then: in practice what the agent reported while a
    /// `session/resume` was out that then failed (R-A6JEC). The agent could
    /// not resume the conversation those requests were asked in, and the
    /// load's replay can report a call of the earlier run under the same
    /// agent ID. Kept, a request's call would take that replayed call as
    /// itself, showing that run's command in its drawer or ending it under
    /// a question still waiting, so what the request asks about cannot be
    /// established and it is not left for the user to approve. Forgotten,
    /// the calls leave the replay to mint its own IDs, so every call the
    /// load's end forgets is a replayed one
    /// ([`AcpDriver::forget_replayed_calls`]). Their drawers need no ending
    /// from here: they are in the transcript the load sets aside, and the
    /// runtime closes them if a failed load brings it back
    /// ([`Rehydrate::Failed`]).
    ///
    /// The answers go to the agent before the load, as real protocol
    /// answers; viewers get each resolution and warning after the carried
    /// transcript is set aside, so they land ahead of the replay. A load
    /// that fails puts that transcript back with its open calls closed and
    /// otherwise as it was when the load went out, so the resolutions and
    /// warnings are gone from it and the request shows there unanswered;
    /// nothing waits on it, though, since the pending requests viewers
    /// attach with no longer hold it.
    fn withdraw_before_load(&mut self, out: &mut Effects) {
        for wait in &self.state.permissions {
            out.notice(
                NoticeKind::Warning,
                format!(
                    "the agent asked for permission ({}) before the conversation could be resumed; \
                     the request was cancelled, since what it asked about cannot be established \
                     once the conversation is loaded instead",
                    clamp_label(&wait.title)
                ),
            );
        }
        self.withdraw_permissions(true, out);
        self.state.calls.clear();
        // A failed resume may already have advertised choices. Withdraw
        // them before viewers reattach, even if the load never answers.
        self.state.meta.config_options.clear();
    }

    /// The session is open: record what it advertises, then queue the
    /// launch's settings and initial prompt. `now_ms` dates the initial
    /// prompt's turn when nothing needs applying before it.
    ///
    /// Only a resume or load that omits the ID or gives null can use the
    /// requested ID. A new session needs its own. An unreadable ID or one
    /// the driver cannot send back ([`sendable_conversation`]) fails the
    /// start before any setting or prompt goes out. Held prompts become
    /// undelivered and a load gives the carried transcript back.
    ///
    /// An answer naming another conversation than the one the launch asked
    /// for fails the start too ([`Self::cannot_continue`]). It is refused
    /// before the run takes that conversation as its own, so nothing is sent
    /// there and nothing is reported for capture: an earlier capture stays,
    /// and Restart can still continue it (R-A6JEC, R-H4XZZ).
    fn opened(
        &mut self,
        result: SessionResult,
        after_load: Option<String>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        // A successful RPC can still name the wrong conversation. Keep the
        // first refusal until we know the fallback opened the requested ID.
        let previous = after_load.as_ref().map_or_else(|| {
            plan.conversation.as_deref().map_or_else(String::new, |id| {
                format!("Could not continue conversation {}. ", clamp_label(id))
            })
        }, |reason| {
            format!(
                "The agent couldn't load conversation {} ({reason}). Farhelm then tried to resume it. ",
                clamp_label(plan.conversation.as_deref().unwrap_or(""))
            )
        });
        let conversation = match result.session_id {
            OpeningId::Text(id) => Some(id),
            OpeningId::Unreadable => {
                take_back_load(out);
                return self.fail(
                    format!(
                        "{previous}The agent returned an unreadable conversation ID, so the session did not start. \
                         No prompt was sent. Replace starts the session over."
                    ),
                    out,
                );
            }
            OpeningId::Omitted => self
                .state
                .session_id
                .clone()
                .or_else(|| plan.conversation.clone()),
        };
        // Every later request echoes the conversation, so one the agent
        // never named (a `session/new` answer without a `sessionId`), an
        // empty one, or one holding control characters would make each of
        // them malformed; the run fails here rather than go Ready on it.
        let unusable = match &conversation {
            None => Some("The agent opened a session without naming its conversation"),
            Some(id) if id.is_empty() => {
                Some("The agent opened a session with an empty conversation ID")
            }
            Some(id) if id.chars().any(char::is_control) => {
                Some("The agent opened a conversation whose ID holds control characters")
            }
            Some(_) => None,
        };
        if let Some(why) = unusable {
            take_back_load(out);
            self.fail(
                format!(
                    "{previous}{why}, so the session did not start and no prompt was sent. Replace starts \
                     the session over."
                ),
                out,
            );
            return;
        }
        if let Some(id) = &conversation
            && id.len() > MAX_SENT_CONVERSATION_ID
        {
            take_back_load(out);
            self.fail(
                format!(
                    "{previous}The agent opened a conversation whose ID is {} bytes, longer than the \
                     {MAX_SENT_CONVERSATION_ID} bytes Farhelm sends to the agent, so the session \
                     did not start and no prompt was sent. Replace starts the session over.",
                    id.len()
                ),
                out,
            );
            return;
        }
        if let (Some(asked), Some(opened)) = (&plan.conversation, &conversation)
            && asked != opened
        {
            // No `session/load` after a `session/resume` that went astray:
            // the agent has just opened the wrong conversation, and asking
            // again would rest on a guess.
            take_back_load(out);
            let opened = clamp_label(opened);
            let why = match after_load {
                Some(load) => format!(
                    "the agent couldn't load it ({load}), and resuming opened conversation {opened} instead. Farhelm didn't send anything to it"
                ),
                None => format!(
                    "the agent opened conversation {opened} instead, and Farhelm didn't send anything to it"
                ),
            };
            self.cannot_continue(why, plan, out);
            return;
        }
        // Only an accepted ID settles a replay. An unusable reply must
        // leave the interruption visible even after the RPC is gone.
        if out.rehydrate == Some(Rehydrate::Done) {
            self.state.interrupted_load = None;
            self.state.replay_policy = ReplayPolicy::Ordinary;
        }
        self.state.session_id = conversation;
        self.apply_opening_config(result.config_options.as_deref(), plan.guarded);
        // The adapter's answer lives only here, in the advertised meta: viewers
        // read it from there, and the driver reads its own decision back from
        // it ([`Self::mid_turn_open`]), so a run restored from a checkpoint
        // written before the flag existed keeps queueing until its next start.
        self.state.meta.mid_turn_behavior = if self.adapter.takes_prompt_mid_turn() {
            MidTurnBehavior::Split
        } else {
            MidTurnBehavior::Wait
        };
        out.event(DirectAgentOutput::SessionMetaUpdated(
            self.state.meta.clone(),
        ));

        let mut steps = VecDeque::new();
        if plan.guarded {
            match self.guarded_step(out) {
                Ok(step) => steps.extend(step),
                Err(()) => return,
            }
        }
        if plan.exact_config_overrides {
            let pair = SavedChoices {
                model: plan.model.clone(),
                effort: plan.effort.clone(),
            };
            steps.extend(pair.steps(false));
            self.state.persisted_overrides = Some(pair);
        } else {
            self.launch_selectors(plan, &mut steps, out);
        }
        if let Some(text) = &plan.initial_prompt {
            steps.push_back(StartupStep::Prompt { text: text.clone() });
        }
        self.state.startup = steps;
        self.state.phase = Phase::Configuring;
        self.next_startup_step(plan, now_ms, out);
    }

    /// Only the launch's own selectors may name choices by label.
    fn launch_selectors(
        &self,
        plan: &LaunchPlan,
        steps: &mut VecDeque<StartupStep>,
        out: &mut Effects,
    ) {
        let mut model_step = false;
        for (wanted, category, what) in [
            (&plan.model, ConfigCategory::Model, "model"),
            (&plan.effort, ConfigCategory::Effort, "effort"),
        ] {
            let Some(wanted) = wanted else { continue };
            let found = find_choice(&self.state.meta.config_options, category, wanted);
            // A model change can change the efforts offered or reset the
            // current one (R-A6JEC), so the effort is resolved only once the
            // model step is answered, by ID or label like any selector
            // (`launch_choice`), and sent even where it looks current unless
            // that answer reports the options it left (`unknown`, which
            // `on_response` sets again if it doesn't).
            //
            // The step keeps the selector as typed when the stream can carry
            // it (a checkpoint holds it), and otherwise the choice ID it
            // names now. One that is neither is judged now instead, so it
            // ends in the warning below.
            if category == ConfigCategory::Effort && model_step {
                let value = if fits_stream_id(wanted) {
                    Some(wanted.clone())
                } else {
                    found.as_ref().map(|(_, value, _)| value.clone())
                };
                if let Some(value) = value {
                    steps.push_back(StartupStep::Carry {
                        setting: Carried::Effort,
                        value,
                        unknown: true,
                    });
                    continue;
                }
            }
            match found {
                Some((option, value, current)) => {
                    if !current {
                        model_step |= category == ConfigCategory::Model;
                        steps.push_back(StartupStep::SetConfig {
                            option_id: option,
                            value,
                        });
                    }
                }
                None => out.notice(
                    NoticeKind::Warning,
                    format!(
                        "the agent does not offer {what} {}; it keeps its own",
                        clamp_label(wanted)
                    ),
                ),
            }
        }
    }

    /// A launch has nowhere else to send
    /// prompts if the new conversation can't be guarded.
    /// On `Err` the run has failed and the caller must stop.
    fn guarded_step(&mut self, out: &mut Effects) -> Result<Option<StartupStep>, ()> {
        self.menu().guarded_step().map_err(|why| {
            self.guard_not_applied(why, out);
        })
    }
}

impl Menu<'_> {
    /// Without a mode to switch to, only an asking mode already
    /// confirmed in this conversation lets Guarded setup continue.
    fn guarded_step(&self) -> Result<Option<StartupStep>, &'static str> {
        let option = self.adapter.mode_config_option_id();
        match option.zip(self.adapter.guarded_mode(self.modes)) {
            Some((option_id, mode)) if self.current_mode != Some(mode.as_str()) => {
                Ok(Some(StartupStep::SetConfig {
                    option_id: option_id.to_string(),
                    value: mode,
                }))
            }
            Some(_) => Ok(None),
            None if self.current_mode_is_guarded() => Ok(None),
            None => Err("the agent offers no mode that asks before acting"),
        }
    }

    /// A definite sample for the YOLO latch needs a listed mode. The
    /// driver keeps only a prefix of the list, so a negative answer here
    /// says nothing about whether the mode is safe for Guarded.
    fn current_mode_is_unrestricted(&self) -> bool {
        self.current_mode
            .is_some_and(|current| self.mode_is_unrestricted(current))
    }

    /// Whether `mode_id` names a listed mode that does not ask before
    /// acting. Like [`Self::current_mode_is_unrestricted`], `false` says
    /// nothing about safety when the mode is not in the kept prefix.
    fn mode_is_unrestricted(&self, mode_id: &str) -> bool {
        self.modes
            .iter()
            .find(|mode| mode.id == mode_id)
            .is_some_and(|mode| self.adapter.is_unrestricted_mode(mode))
    }

    /// Guarded needs a positive match in the same report. An unlisted
    /// current ID gives us no name to check for a conflicting bypass
    /// label, even if the ID itself looks familiar (R-3CZP5).
    fn current_mode_is_guarded(&self) -> bool {
        let Some(current) = self.current_mode else {
            return false;
        };
        self.adapter.is_guarded_mode(current)
            && self
                .modes
                .iter()
                .any(|mode| mode.id == current && !self.adapter.is_unrestricted_mode(mode))
    }

    /// A successful request can leave the active mode unknown. Never
    /// claim the agent refused it, even when Guarded has to stop.
    fn missing_mode_warning(requested_label: &str) -> String {
        format!(
            "The agent accepted the request for mode {requested_label} but didn't confirm which mode is active."
        )
    }

    /// Explain a bare success or a matching ID the menu disqualifies.
    /// [`Self::setting_not_taken`] covers other incomplete replies.
    fn unconfirmed_mode_warning(&self, requested: &str) -> String {
        if self.current_mode.is_none() {
            return Self::missing_mode_warning(&self.setting_choice_label(None, requested));
        }
        if self.current_mode_is_unrestricted() {
            // Either the ID or the name can be the evidence against
            // Guarded. Keep both even when the menu has no duplicate.
            let id = clamp_label(requested);
            let mode = match self.modes.iter().find(|mode| mode.id == requested) {
                Some(mode) if !mode.name.trim().is_empty() && mode.name != id => {
                    format!("{} ({id})", mode.name)
                }
                _ => id,
            };
            format!(
                "The name or ID of mode {mode} suggests it bypasses permissions, so Farhelm will not use it for Guarded."
            )
        } else {
            let mode = self.setting_choice_label(None, requested);
            format!(
                "The agent reported mode {mode}, but did not list it among its available modes."
            )
        }
    }
}

impl AcpDriver {
    /// Fail a Guarded launch unless the current mode asks before acting
    /// (R-QJB3P, `CONTRACT.md` R-3CZP5). Returns whether the run failed for it.
    ///
    /// When the agent is already known to run in a mode Guarded accepts, the
    /// guard holds and the launch goes on. Otherwise nothing shows that a
    /// safety check stands between the agent and its actions, and no product
    /// rule lets a Guarded launch run unguarded, so the run fails before its
    /// first turn ([`Self::fail`]): the initial prompt is never sent, and
    /// nothing the user sends later reaches the agent. The error names the
    /// mode the agent runs in, and that a YOLO launch is the one that runs it
    /// there, so the user can choose that knowingly. No YOLO latch is
    /// needed: the agent never works in this run.
    ///
    /// A pre-20 writer may already have switched away from the old
    /// conversation. That setup also has nowhere to go on failure.
    /// Modern clears judge their own candidate and can drop it instead.
    fn guard_not_applied(&mut self, why: &str, out: &mut Effects) -> bool {
        if self.menu().current_mode_is_guarded() {
            return false;
        }
        let mode = match self.state.meta.current_mode.as_deref() {
            Some(mode) => format!("mode {}", clamp_label(mode)),
            None => "a mode Farhelm could not identify".to_string(),
        };
        if self.state.phase == Phase::Clearing {
            let detail = format!(
                "Guarded could not be applied to the new conversation ({why}), so it takes no \
                 prompt: the agent runs in {mode}, and a YOLO launch runs it in that mode"
            );
            self.interrupt_switched_clear(true, detail, out);
        } else {
            let detail = format!(
                "Guarded could not be applied ({why}), so the session did not start and no \
                 prompt was sent: the agent runs in {mode}, and a YOLO launch runs it in that mode"
            );
            self.fail(detail, out);
        }
        true
    }

    /// Run the next configure step, or finish configuring. Nothing, once the
    /// run has failed ([`Self::fail`]): a failed run never becomes ready.
    ///
    /// A carried setting ([`StartupStep::Carry`]) that needs nothing sent
    /// (already current, or not offered, with a warning) is passed over for
    /// the step after it.
    ///
    /// Only Guarded's own switch can run without an asking mode. Recheck
    /// before advancing even though we watch mode updates as they arrive.
    /// An older checkpoint can resume here with a setting outstanding
    /// and no evidence that the agent still asks.
    fn next_startup_step(&mut self, plan: &LaunchPlan, now_ms: u64, out: &mut Effects) {
        if let Phase::Failed { .. } = self.state.phase {
            return;
        }
        // Only a start saved by a build that opened conversations with any
        // ID gets here with one it cannot send (`opened` refuses them
        // now): every step left would carry it, so the start fails as a new
        // one would.
        if !self.conversation_fits() {
            self.fail(
                format!(
                    "The session did not finish starting and no further prompt was sent: {}; \
                     Replace starts the session over",
                    self.unsendable_conversation()
                ),
                out,
            );
            return;
        }
        let switching = match self.state.startup.front() {
            Some(StartupStep::SetMode { .. }) => true,
            Some(StartupStep::SetConfig { option_id, .. }) => {
                self.menu().is_mode_config_option(option_id)
            }
            _ => false,
        };
        if plan.guarded
            && !switching
            && self.guard_not_applied("the agent is not known to be in an asking mode", out)
        {
            return;
        }
        let setup = if self.state.phase == Phase::Clearing {
            SetupKind::LegacyClear
        } else {
            SetupKind::Launch
        };
        let saved_pair = self.state.persisted_overrides.is_some();
        let step = self.state.with_settings(|settings| {
            settings.next_step(plan, setup, saved_pair, |text| {
                out.notice(NoticeKind::Warning, text)
            })
        });
        match step {
            NextStep::LegacyMode(mode_id) => self.send_set_mode(self.session_id(), mode_id, out),
            NextStep::Config(option_id, value, _) => {
                self.send_set_config(Some(self.session_id()), option_id, value, out);
            }
            NextStep::Ready(prompt) => {
                self.setup_finished(out);
                // The initial prompt comes first in the first turn. What
                // the user sent while the agent started goes with it.
                if let Some(text) = prompt {
                    let prompt = QueuedPrompt {
                        text,
                        attachments: Vec::new(),
                        recordings: Vec::new(),
                        prompt_id: Some(self.initial_id.clone()),
                        intent: Default::default(),
                        steer_turn: None,
                        synthetic: false,
                    };
                    if self.takes_prompt_now() {
                        self.send_queued_with(vec![prompt], now_ms, out);
                    } else {
                        self.send_prompts(vec![prompt], now_ms, out);
                    }
                }
                self.send_queued(now_ms, out);
            }
        }
    }
}

/// Only a candidate has a separate menu of reply evidence. A clear
/// adopted from an older supervisor already switched conversations
/// and still resolves carries against the run's live menu.
#[derive(Clone, Copy, PartialEq)]
enum SetupKind {
    Launch,
    LegacyClear,
    Candidate,
}

/// A carried choice has been resolved by the time the driver sees it.
/// Only a launch can supply an initial prompt.
enum NextStep {
    LegacyMode(String),
    /// The menu position disambiguates two controls sharing one ID
    /// when a candidate gets only a bare acknowledgment.
    Config(String, String, Option<usize>),
    Ready(Option<String>),
}

impl ConversationSettings {
    /// Resolve each carried choice only when its turn comes. A model
    /// reply can replace the effort menu. The caller must check Guarded
    /// before allowing a prompt to go out.
    fn next_step(
        &mut self,
        plan: &LaunchPlan,
        setup: SetupKind,
        saved_pair: bool,
        mut warn: impl FnMut(String),
    ) -> NextStep {
        while let Some(step) = self.startup.pop_front() {
            match step {
                StartupStep::SetMode { mode_id } => return NextStep::LegacyMode(mode_id),
                StartupStep::SetConfig { option_id, value } => {
                    return NextStep::Config(option_id, value, None);
                }
                StartupStep::Prompt { text } => return NextStep::Ready(Some(text)),
                StartupStep::Carry {
                    setting,
                    value,
                    unknown,
                } => match if setup != SetupKind::Launch || plan.exact_config_overrides {
                    carried_choice(self, setting.category(), &value, unknown, setup)
                } else {
                    launch_choice(&self.config_options, setting.category(), &value, unknown)
                } {
                    CarriedChoice::Current => continue,
                    CarriedChoice::Set(option_id, choice, position) => {
                        return NextStep::Config(option_id, choice, position);
                    }
                    CarriedChoice::NotOffered => {
                        self.config_fallback |= saved_pair;
                        warn(if setup != SetupKind::Launch {
                            format!(
                                "the new conversation does not offer {} {}; it keeps the agent's own",
                                setting.noun(),
                                clamp_label(&value)
                            )
                        } else {
                            format!(
                                "the agent does not offer {} {}; it keeps its own",
                                setting.noun(),
                                clamp_label(&value)
                            )
                        });
                    }
                },
            }
        }
        NextStep::Ready(None)
    }
}

impl AcpDriver {
    /// Commit a fallback only on normal completion. A clear cut short
    /// by lost output (unless that fails a Guarded run) or broken stdin
    /// also reaches Ready, but we don't know what the agent kept in that
    /// case.
    fn setup_finished(&mut self, out: &mut Effects) {
        // The opening reply alone doesn't mean the user can continue. In
        // particular Guarded setup can still fail. Consume the notice here
        // so it precedes held input and can't recur on a later clear.
        match std::mem::take(&mut self.state.replay_policy) {
            ReplayPolicy::Refused => out.notice(NoticeKind::Warning, format!(
                "{} resumed the conversation, but Farhelm couldn't show any earlier messages.",
                self.adapter.display_name()
            )),
            _ if self.state.interrupted_load.is_some() => out.notice(NoticeKind::Warning,
                "The previous attempt to show earlier messages was interrupted. Farhelm resumed the conversation without them.".to_string()),
            ReplayPolicy::Ordinary | ReplayPolicy::PreferLoad | ReplayPolicy::Interrupted => {}
        }
        self.state.interrupted_load = None;
        if std::mem::take(&mut self.state.config_fallback) {
            self.accept_pair(self.menu().active_choices());
        }
        self.state.phase = Phase::Ready;
    }

    /// A clear's setup step has its own kind so `on_undelivered`
    /// can retire it on broken stdin without mistaking other
    /// protocol traffic for the one request the clear waits for.
    fn setting_kind(&self, startup: bool) -> OutboundKind {
        if startup && self.state.phase == Phase::Clearing {
            OutboundKind::ClearSetup
        } else {
            OutboundKind::Protocol
        }
    }

    /// Only a queued step restored from an older checkpoint can get here.
    fn send_set_mode(&mut self, session_id: Value, mode_id: String, out: &mut Effects) {
        let id = self.request(Call::SetMode {
            mode_id: mode_id.clone(),
            startup: true,
        });
        out.send(
            self.setting_kind(true),
            &json!({ "jsonrpc": "2.0", "id": id, "method": "session/set_mode",
                     "params": { "sessionId": session_id, "modeId": mode_id } }),
        );
    }

    /// Setup supplies its own conversation ID. A user pick always
    /// addresses the run's conversation, using its advertised menu.
    fn send_set_config(
        &mut self,
        setup_session: Option<Value>,
        option_id: String,
        value: String,
        out: &mut Effects,
    ) {
        let startup = setup_session.is_some();
        let session_id = setup_session.unwrap_or_else(|| self.session_id());
        // Encode the classification once, while the menu that admitted
        // this request is still current (see Call::user_mode_switch).
        let (explicit_override, effort_override) = if startup {
            (None, false)
        } else if self.menu().is_mode_config_option(&option_id) {
            (Some(false), self.menu().mode_is_unrestricted(&value))
        } else {
            let setting = self.menu().model_or_effort(&option_id);
            (Some(setting.is_some()), setting == Some(Carried::Effort))
        };
        let id = self.request(Call::SetConfig {
            option_id: option_id.clone(),
            value: value.clone(),
            startup,
            explicit_override,
            effort_override,
        });
        out.send(
            self.setting_kind(startup),
            &json!({ "jsonrpc": "2.0", "id": id, "method": "session/set_config_option",
                     "params": { "sessionId": session_id, "configId": option_id, "value": value } }),
        );
    }
}

impl Menu<'_> {
    /// The option ID is stable even if a reply drops the option or
    /// changes its category while a request is outstanding.
    fn is_mode_config_option(&self, id: &str) -> bool {
        self.adapter.mode_config_option_id() == Some(id)
    }
}

impl AcpDriver {
    /// Even a Restart into the same conversation needs a new context
    /// sample. A candidate takes its own opening sample in `clear`.
    fn apply_opening_config(&mut self, options: Option<&[Value]>, guarded: bool) {
        self.state.meta.context = None;
        self.state.with_settings(|settings| {
            settings.apply_opening_config(self.adapter, options, None, guarded)
        });
        self.state.live_modes.observed |= self.current_mode_is_unrestricted();
    }

    /// Only the launch and an already switched clear need to fail the
    /// run if confirmation is lost. A reply has already removed its
    /// request, so the caller identifies a model or effort reply.
    fn setup_guard(&self, plan: &LaunchPlan, in_startup_setting: bool) -> SetupGuard {
        if !matches!(
            self.state.phase,
            Phase::Configuring | Phase::Ready | Phase::Clearing
        ) {
            return SetupGuard::Unopened;
        }
        // While a candidate exists, all startup requests belong to it.
        // A report for the run can only change the old conversation.
        if !plan.guarded || self.state.clear.is_some() {
            return SetupGuard::None;
        }
        if in_startup_setting {
            return SetupGuard::Setting;
        }
        let mut guard = SetupGuard::None;
        for request in &self.state.requests {
            match &request.call {
                Call::SetMode { startup: true, .. } => guard = SetupGuard::Switching,
                Call::SetConfig {
                    startup: true,
                    option_id,
                    ..
                } => {
                    if !self.menu().is_mode_config_option(option_id) {
                        return SetupGuard::Setting;
                    }
                    guard = SetupGuard::Switching;
                }
                _ => {}
            }
        }
        guard
    }

    /// A configuration update for the run can invalidate its context
    /// sample and end a Guarded startup even before the next reply.
    fn reported_config_options(&mut self, options: &[Value], plan: &LaunchPlan, out: &mut Effects) {
        let guard = self.setup_guard(plan, false);
        let report = self.state.with_settings(|settings| {
            settings.reported_config_options(self.adapter, options, None, guard, plan, None)
        });
        self.apply_report(report, out);
    }

    /// Only reports about the run's conversation can affect its
    /// warnings or failure state.
    fn apply_report(&mut self, report: SettingsReport, out: &mut Effects) {
        if report.model_changed {
            self.state.meta.context = None;
        }
        self.state.yolo |= report.switched;
        self.state.live_modes.observed |= report.observed;
        if let Some(why) = report.guard_failure {
            self.guard_not_applied(why, out);
        }
    }
}

/// While Guarded's own request is out, the agent may still be in
/// its opening mode. By the first ordinary setting it must be asking.
#[derive(Clone, Copy, PartialEq)]
enum SetupGuard {
    /// Ignore mode reports before opening and after failure.
    Unopened,
    None,
    Switching,
    Setting,
}

/// Effects of a single settings report. Opening in an unrestricted
/// mode counts as an observation. Only switching to one sets the latch.
#[derive(Default)]
struct SettingsReport {
    observed: bool,
    switched: bool,
    model_changed: bool,
    guard_failure: Option<&'static str>,
}

/// A request can outlive the menu that classified it. In particular
/// a model the user picked still counts after its control disappears.
struct ConfigChange<'a> {
    option_id: &'a str,
    /// Only the candidate keeps its reply menu stable while waiting.
    position: Option<usize>,
    /// Only candidate setup has to retain choices for the next
    /// carry and possibly a final permission confirmation.
    targets: Option<clear::MenuTargets>,
    value: &'a str,
    startup: bool,
    clearing: bool,
    superseded: bool,
    explicit: Option<Carried>,
    requested_mode: Option<ModeSwitch>,
}

/// An RPC error leaves earlier confirmation intact. A bare success
/// confirms an ordinary choice but withdraws confirmation of Guarded.
#[derive(Default)]
struct ConfigReply {
    report: SettingsReport,
    /// Even an empty listing replaces the candidate's display update.
    listed: bool,
    warning: Option<String>,
    accepted: bool,
    bare: bool,
    refused: bool,
}

impl ConversationSettings {
    /// Judge the choice and update this conversation in one place.
    /// The caller owns any warning and decides when to publish it.
    fn config_reply(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        plan: &LaunchPlan,
        guard: SetupGuard,
        change: ConfigChange<'_>,
        result: Result<Value, String>,
    ) -> ConfigReply {
        let ConfigChange {
            option_id,
            position,
            targets,
            value,
            startup,
            clearing,
            superseded,
            explicit,
            requested_mode,
        } = change;
        let menu = self.menu(adapter);
        // If two controls share an ID, the warning still needs the
        // label of the one whose choice the candidate asked for.
        let category = position.map(|i| self.config_options[i].category);
        let requested = self.request_menu(adapter, position);
        let result = match result {
            Ok(result) => result,
            Err(message) => {
                return ConfigReply {
                    refused: true,
                    warning: Some(format!(
                        "The agent didn't set {} to {}: {}",
                        requested.setting_label(option_id),
                        requested.setting_choice_label(Some(option_id), value),
                        clamp_label(&message)
                    )),
                    ..Default::default()
                };
            }
        };
        let mut reply = ConfigReply {
            accepted: !superseded,
            ..Default::default()
        };
        let is_mode = menu.is_mode_config_option(option_id);
        let requested_mode = requested_mode.filter(|_| !superseded);
        // A setting reply cannot switch conversations. An unrelated
        // ID must not hide the reported choices.
        match session_result(result).config_options {
            Some(mut options) => {
                let label = requested.setting_label(option_id);
                let requested_label = requested.setting_choice_label(Some(option_id), value);
                // A candidate can still identify the exact control
                // that supplied the request. Let it resolve the choice
                // in the parsed menu by category as well as ID. The
                // launch and live picks keep their existing ID match.
                if !superseded && !is_mode && category.is_none() {
                    fill_unstated_current(&mut options, option_id, value);
                }
                reply.report = self.reported_config_options(
                    adapter,
                    &options,
                    requested_mode,
                    guard,
                    plan,
                    targets.as_ref(),
                );
                if !superseded {
                    // If this report ends Guarded setup the run has
                    // already failed by the time the warning is shown.
                    // Name the agent as for a failed launch.
                    let clearing = clearing && reply.report.guard_failure.is_none();
                    reply.warning = if let Some(category) = category {
                        self.check_candidate_choice(
                            adapter,
                            category,
                            (Some(option_id), value),
                            &label,
                            requested_label,
                        )
                    } else {
                        self.menu(adapter).setting_not_taken(
                            (option_id, value, clearing),
                            &label,
                            requested_label,
                            &options,
                        )
                    };
                    reply.accepted = reply.warning.is_none();
                }
                reply.listed = true;
            }
            None if is_mode => {
                if startup {
                    self.current_mode = None;
                } else if let Some(switch) = requested_mode {
                    reply.report.switched = self.assume_unrestricted_switch(adapter, switch, false);
                    reply.warning = Some(Menu::missing_mode_warning(
                        &self.menu(adapter).setting_choice_label(None, value),
                    ));
                }
            }
            None => {
                reply.bare = true;
                let model = menu.active_choice(ConfigCategory::Model);
                self.set_current(option_id, value, position);
                // A bare success can confirm a model even after an
                // intervening update withdrew its control.
                let new_model = if !superseded && explicit == Some(Carried::Model) {
                    Some(value.to_owned())
                } else {
                    self.menu(adapter).active_choice(ConfigCategory::Model)
                };
                reply.report.model_changed = new_model != model;
            }
        }
        reply
    }

    /// A bare success confirms just one value, even if it already
    /// matched the display default. A later menu may have withdrawn
    /// that control, in which case there's nothing to update.
    fn set_current(&mut self, option_id: &str, value: &str, position: Option<usize>) {
        if let Some((index, option)) = self
            .config_options
            .iter_mut()
            .enumerate()
            .find(|(index, option)| option.id == option_id && position.is_none_or(|i| i == *index))
        {
            value.clone_into(&mut option.current);
            self.unstated.retain(|&position| position != index);
        }
    }

    /// Only an unconfirmed mode stops setup. An ordinary fallback
    /// changes an existing saved pair only on normal completion.
    fn setup_reply(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        option_id: &str,
        reply: &ConfigReply,
        saved_pair: bool,
    ) -> Result<(), &'static str> {
        let menu = self.menu(adapter);
        if menu.is_mode_config_option(option_id) {
            if !menu.current_mode_is_guarded() {
                return Err(if reply.refused {
                    "the agent refused to switch to its asking mode"
                } else {
                    "the agent did not confirm its asking mode"
                });
            }
        } else {
            self.config_fallback |= !reply.accepted && saved_pair;
            // The model may have reset effort. Only its own listing
            // reply settles that, even if an earlier report cleared
            // the mark. A refusal tells us as little as a bare success.
            // A permission mode change gives no reason to doubt the
            // reported effort (R-A6JEC).
            if (reply.bare || reply.refused)
                && let Some(StartupStep::Carry {
                    setting: Carried::Effort,
                    unknown,
                    ..
                }) = self.startup.front_mut()
            {
                *unknown = true;
            }
        }
        Ok(())
    }

    /// Only the opening reply establishes the starting mode. A clear
    /// with no configuration can reuse the old choices to request a
    /// switch, but never the old current mode to confirm Guarded.
    fn apply_opening_config(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        options: Option<&[Value]>,
        targets: Option<&clear::MenuTargets>,
        guarded: bool,
    ) {
        let mode_id = adapter.mode_config_option_id();
        self.changed = false;
        self.lost = false;
        self.valid = mode_id
            .zip(options)
            .is_some_and(|(id, opts)| LiveModes::valid_menu(opts, id));
        self.current_mode = None;
        if targets.is_none() || options.is_some() {
            (self.modes, self.current_mode) = mode_id
                .and_then(|id| mode_from_config_options(options?, id, adapter))
                .unwrap_or_default();
        }
        if let Some(options) = options {
            self.config_options = if targets.is_some() {
                config_options_with_defaults(options, mode_id, &mut self.unstated, targets)
            } else {
                config_options(options, mode_id)
            };
        }
        self.opening = if !guarded && self.valid {
            self.current_mode.clone()
        } else {
            None
        };
    }

    /// Replace the options in full. A carried choice can now be judged
    /// against this conversation's own menu. A later model reply can
    /// still put the effort back in doubt.
    ///
    /// Only an unsuperseded user request supplies `requested_mode`.
    /// A load can replay historical updates, so until opening completes
    /// the mode in such a report counts for nothing.
    fn reported_config_options(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        options: &[Value],
        requested_mode: Option<ModeSwitch>,
        guard: SetupGuard,
        plan: &LaunchPlan,
        targets: Option<&clear::MenuTargets>,
    ) -> SettingsReport {
        let mode_id = adapter.mode_config_option_id();
        let model = self.menu(adapter).active_choice(ConfigCategory::Model);
        self.config_options =
            config_options_with_defaults(options, mode_id, &mut self.unstated, targets);
        let mut report = SettingsReport {
            model_changed: self.menu(adapter).active_choice(ConfigCategory::Model) != model,
            ..Default::default()
        };
        if let Some(id) = mode_id
            && guard != SetupGuard::Unopened
        {
            let listed = mode_from_config_options(options, id, adapter);
            if LiveModes::valid_menu(options, id) {
                self.valid = true;
                self.lost = false;
            } else {
                let reported = listed.as_ref().and_then(|(_, current)| current.as_deref());
                self.lose_mode_evidence(adapter, plan, reported);
            }
            // Only an omitted current value permits the conservative
            // inference. Dropping the whole option withdraws the menu.
            let unconfirmed = match &listed {
                Some((_, None)) => requested_mode,
                _ => None,
            };
            let (modes, current) = listed.unwrap_or_default();
            self.reported_mode(adapter, modes, current, unconfirmed, guard, &mut report);
        }
        for step in &mut self.startup {
            if let StartupStep::Carry { unknown, .. } = step {
                *unknown = false;
            }
        }
        report
    }
}

/// An omitted control and a listed control with no established value
/// explain different fallbacks. A display default is neither evidence
/// of acceptance nor a value to quote in a warning.
enum ReportedSetting {
    Missing,
    Unstated,
    Current(String),
}

impl Menu<'_> {
    /// Warn when the agent accepts a request without confirming the
    /// setting. Its reply (`reported`) can give a different value,
    /// omit the setting or leave the active mode unknown.
    /// Without the warning the prompt strip
    /// would quietly show the agent's value as if the change had gone
    /// through (R-0GZCQ, R-QHC43), and a setting a clear carries could fall
    /// back silently, where R-BWGME warns only about one the new
    /// conversation does not offer. Both labels come from the menu before
    /// the answer, which may withdraw the setting or the requested choice.
    ///
    /// This path judges the raw reply rather than the driver's kept configuration,
    /// which fills in a missing current value with the first choice and
    /// drops options it cannot keep: a warning names only a value the agent
    /// stated. Only ordinary settings infer an omitted value when the
    /// requested choice is still offered ([`fill_unstated_current`]).
    /// Guarded always needs explicit confirmation. For the model and
    /// effort of a candidate, [`ConversationSettings::check_candidate_choice`]
    /// can use the parsed menu because it preserves omitted values.
    ///
    /// `None` when the stated value is the one asked for. The caller skips
    /// superseded replies ([`AcpDriver::setting_superseded`]). Answers are
    /// assumed to come in request order: an earlier change answered after a
    /// later one is judged on its own and may warn about the later value.
    /// Telling those apart would take a checkpointed record of the last
    /// change sent per option, which nothing else needs.
    fn setting_not_taken(
        &self,
        call: (&str, &str, bool),
        label: &str,
        requested_label: String,
        reported: &[Value],
    ) -> Option<String> {
        let option_id = call.0;
        let listed = reported
            .iter()
            .find(|option| option.get("id").and_then(Value::as_str) == Some(option_id));
        let answer = match listed {
            None => ReportedSetting::Missing,
            Some(option) => {
                let current = if self.is_mode_config_option(option_id) {
                    reported_mode_id(option)
                } else {
                    match option.get("currentValue") {
                        Some(Value::String(current)) => Some(current.clone()),
                        Some(other) if !other.is_null() => Some(other.to_string()),
                        _ => None,
                    }
                };
                current.map_or(ReportedSetting::Unstated, ReportedSetting::Current)
            }
        };
        self.setting_warning(
            (Some(option_id), call.1, call.2),
            label,
            requested_label,
            answer,
        )
    }

    /// The caller identifies the control and resolves any permitted
    /// inference first. For a candidate's model and effort this menu
    /// isolates the selected control so another label can't hide a
    /// fallback. A withdrawn control has no ID in the new menu.
    fn setting_warning(
        &self,
        call: (Option<&str>, &str, bool),
        label: &str,
        mut requested_label: String,
        answer: ReportedSetting,
    ) -> Option<String> {
        let (option_id, value, clearing) = call;
        let stated = match answer {
            ReportedSetting::Missing => "It no longer offers that setting.".to_string(),
            ReportedSetting::Unstated
                if option_id.is_some_and(|id| self.is_mode_config_option(id)) =>
            {
                return Some(Self::missing_mode_warning(&requested_label));
            }
            ReportedSetting::Unstated => "It no longer offers that choice.".to_string(),
            ReportedSetting::Current(current) if current == value => return None,
            ReportedSetting::Current(current) => {
                let mut reported_label = self.setting_choice_label(option_id, &current);
                // The same name can designate different IDs across
                // two menus even if it was unique in each one.
                if requested_label == reported_label {
                    requested_label = format!("{requested_label} ({})", clamp_label(value));
                    reported_label = format!("{reported_label} ({})", clamp_label(&current));
                }
                format!("It reports {reported_label}.")
            }
        };
        // A clear's setup sets what the conversation it replaced had, so the
        // warning names the new conversation and the setting's noun, as the
        // clear's other carry warning does; a launch's setup and the user's
        // own change name the agent.
        Some(if clearing {
            format!("The new conversation didn't use {label} {requested_label}. {stated}")
        } else {
            format!("The agent didn't set {label} to {requested_label}. {stated}")
        })
    }
}

impl AcpDriver {
    /// Whether a change of `option_id` sent after request `id` still waits for
    /// its answer. The agent may already report that later value when it
    /// answers the earlier change, which is no fallback; the later answer
    /// is judged, and fills in what it reports, on its own. Request IDs only
    /// grow, across restarts too (they are checkpointed), so a higher ID is
    /// a change sent later.
    fn setting_superseded(&self, id: u64, option_id: &str) -> bool {
        self.state.requests.iter().any(|request| {
            request.id > id
                && matches!(&request.call, Call::SetConfig { option_id: later, .. } if later == option_id)
        })
    }
}

impl Menu<'_> {
    /// How a warning names the setting `option_id`: "permissions" for the
    /// adapter's mode option (kept outside the list), "model" or "effort" for
    /// those categories, as the clear's carry warnings say them, another
    /// option by the name the agent gave it (already clamped), and the
    /// option ID when the configuration does not list it.
    fn setting_label(&self, option_id: &str) -> String {
        if self.is_mode_config_option(option_id) {
            return "permissions".to_string();
        }
        match self
            .config_options
            .iter()
            .find(|option| option.id == option_id)
        {
            Some(option) => match option.category {
                ConfigCategory::Model => Carried::Model.noun().to_string(),
                ConfigCategory::Effort => Carried::Effort.noun().to_string(),
                ConfigCategory::Other => option.name.clone(),
            },
            None => clamp_label(option_id),
        }
    }

    /// Name the choice as the user saw it. A reply may have outlived the
    /// menu, in which case the ID is all we have. Both the old SetMode
    /// request and the mode option use the separate permissions menu.
    fn setting_choice_label(&self, option_id: Option<&str>, value: &str) -> String {
        /// Only a different ID with this name makes the choice ambiguous
        /// (R-QHC43). Ordinary menus can repeat a choice verbatim.
        fn label<'a>(
            mut choices: impl Iterator<Item = (&'a str, &'a str)> + Clone,
            value: &str,
        ) -> String {
            let Some((_, name)) = choices
                .clone()
                .find(|&(id, name)| id == value && !name.trim().is_empty())
            else {
                return clamp_label(value);
            };
            if choices.any(|(id, other)| id != value && other == name) {
                format!("{name} ({})", clamp_label(value))
            } else {
                name.to_string()
            }
        }

        if let Some(id) = option_id.filter(|id| !self.is_mode_config_option(id)) {
            let Some(option) = self.config_options.iter().find(|option| option.id == id) else {
                return clamp_label(value);
            };
            label(
                option
                    .choices
                    .iter()
                    .map(|choice| (choice.id.as_str(), choice.name.as_str())),
                value,
            )
        } else {
            label(
                self.modes
                    .iter()
                    .map(|mode| (mode.id.as_str(), mode.name.as_str())),
                value,
            )
        }
    }
}

impl ConversationSettings {
    /// Once a Guarded launch has an asking mode, it must stay in
    /// one through the last setting. Waiting for a setting's answer
    /// would let a second report erase a switch out of Guarded, even
    /// when replaying the host's journal. A candidate has another
    /// option. It records the contradiction and requests confirmation
    /// once more before switching.
    fn reported_mode(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        modes: Vec<ModeInfo>,
        current: Option<String>,
        unconfirmed: Option<ModeSwitch>,
        guard: SetupGuard,
        report: &mut SettingsReport,
    ) {
        // An older checkpoint may already show a loss. Check before
        // replacing its evidence with the first report after adoption.
        let was_guarded = guard != SetupGuard::None && self.menu(adapter).current_mode_is_guarded();
        if guard == SetupGuard::Setting && !was_guarded {
            report.guard_failure = Some("the asking mode was lost during setup");
            return;
        }
        // The choice can disappear between sending the request and
        // reading the answer. Keep evidence from the intervening menu.
        let unconfirmed = unconfirmed.map(|mut switch| {
            switch.unrestricted |= self.menu(adapter).mode_is_unrestricted(&switch.id);
            switch
        });
        self.modes = modes;
        if let Some(mode) = current {
            report.switched = self.mode_changed(adapter, mode);
        } else if let Some(switch) = unconfirmed {
            report.switched = self.assume_unrestricted_switch(adapter, switch, true);
        } else {
            self.current_mode = None;
        }
        report.observed = self.menu(adapter).current_mode_is_unrestricted();
        if was_guarded && !self.menu(adapter).current_mode_is_guarded() {
            report.guard_failure = Some("the agent switched out of its asking mode");
        }
    }

    /// A legacy incomplete reply can count as a switch into a withdrawn
    /// unrestricted mode. With no evidence of bypass, a bare reply keeps
    /// the last mode but a replacement menu withdraws it.
    fn assume_unrestricted_switch(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        switch: ModeSwitch,
        replaced: bool,
    ) -> bool {
        if switch.unrestricted || self.menu(adapter).mode_is_unrestricted(&switch.id) {
            let changed = self.current_mode.as_ref() != Some(&switch.id);
            self.current_mode = Some(switch.id);
            return changed;
        }
        if replaced {
            self.current_mode = None;
        }
        false
    }

    /// Return whether to latch YOLO. The agent may repeat an unrestricted
    /// opening mode, which counts as an observation alone (R-3CZP5).
    fn mode_changed(&mut self, adapter: &'static dyn AcpAdapter, mode_id: String) -> bool {
        if self.current_mode.as_ref() == Some(&mode_id) {
            return false;
        }
        self.current_mode = Some(mode_id);
        self.menu(adapter).current_mode_is_unrestricted()
    }
}

impl AcpDriver {
    // ---- A fresh conversation (`/clear`) -----------------------------------------
    //
    // It starts a new conversation or does nothing (R-BWGME). `Clearing`
    // keeps the session Idle without repeating the handshake or the launch
    // prompt.

    /// What keeps a `/clear` from opening a fresh conversation now, in the
    /// words the app uses for what it can see itself ([`ClearObstacle`]).
    ///
    /// A turn, a permission request and a form belong to the conversation
    /// the user sees. A late answer to a mode or setting change would be
    /// applied to the wrong conversation. A waiting prompt was written for
    /// the conversation the user would leave, and may be the only copy of
    /// its text, so nothing here may drop it (R-BWGME). Name what waits for
    /// the user even during a turn, so they can see what the agent is
    /// waiting for.
    fn new_conversation_refusal(&self, plan: &LaunchPlan) -> Option<&'static str> {
        let obstacle = match &self.state.phase {
            Phase::Ready if !self.state.permissions.is_empty() => ClearObstacle::Permission,
            Phase::Ready if !self.state.questions.is_empty() => ClearObstacle::Question,
            Phase::Ready if self.state.turn.is_some() => ClearObstacle::Working,
            Phase::Ready if !self.state.requests.is_empty() => ClearObstacle::Setting,
            Phase::Ready if !self.state.queued.is_empty() => ClearObstacle::Working,
            Phase::Ready => return None,
            Phase::Clearing if self.can_give_up_clear(plan) => ClearObstacle::Clearing,
            Phase::Clearing => ClearObstacle::SettingUp {
                restart: !self.state.continues_none,
                waiting: !self.state.queued.is_empty(),
            },
            Phase::Failed { .. } => return Some("the agent's session is not open"),
            Phase::NotStarted | Phase::Initializing | Phase::Opening | Phase::Configuring => {
                return Some("the agent's session is not ready");
            }
        };
        Some(obstacle.reason())
    }

    /// Escape can always discard a candidate. Only an adopted Guarded
    /// clear already past the switch has no safe conversation to keep.
    fn can_give_up_clear(&self, plan: &LaunchPlan) -> bool {
        self.state.clear.is_some() || !plan.guarded
    }

    /// Stop waiting on the user's mode and setting changes up to request
    /// `through`, for the reason `why`: lost output, which may have held
    /// their answers (R-2G0T3), or the user, who gave up on the ones shown
    /// (R-HCKBW). Left pending, such a change waits for an answer that may
    /// never come, and every `/clear` is refused while it does
    /// ([`Self::new_conversation_refusal`]), for the rest of the run, since
    /// the request rides in every checkpoint. A late answer finds no request
    /// and is ignored by its ID ([`Self::on_response`]), so it can never be
    /// applied to a conversation a later clear opened. That includes an
    /// answer read after the gap: a reconnect replays the journal's tail
    /// after this runs, and the runtime still writes a change it had not
    /// sent yet. One warning names every change retired, since whether the
    /// agent made any of them is unknown.
    ///
    /// A typed request has a separate saved warning. Retire it without
    /// reporting a current value that the agent never confirmed.
    ///
    /// For legacy requests a switch to a mode that does not ask counts as made: the
    /// session shows that mode, and the YOLO latch fires as it would had
    /// the retired switches been answered in order (R-3CZP5). Ignoring its
    /// answer would otherwise hide a switch the agent may well have made,
    /// leaving the session showing an asking mode while the agent runs
    /// unrestricted. Showing the switch as made is wrong only in the safe
    /// direction. The mode shown has to be the unrestricted one, not just
    /// the latch, since a supervisor restart keeps the latch only while the
    /// current mode does not ask ([`Self::after_supervisor_restart`]). With
    /// several such switches the last one is shown.
    ///
    /// A retired model change forgets the context reading, since the window
    /// it described may no longer be the one in use (R-GB1W8).
    ///
    /// A change not yet written to the agent goes too: its kind is shared
    /// with other protocol traffic, so the unsent kinds `on_gap` gets cannot
    /// single it out, and the warning is true of it as well. Startup steps
    /// are not this function's: a ready session has none, and a clear's own
    /// setup is settled by `clear_cut_short`.
    fn retire_setting_changes(&mut self, through: u64, why: CutShort, out: &mut Effects) {
        let mut retired = Vec::new();
        let mut switches = Vec::new();
        let mut settings = Vec::new();
        let mode_option = self.adapter.mode_config_option_id();
        // Keep request order in the warning. Borrow the menu while
        // filtering the calls, before inferring any change of mode.
        let mut requests = std::mem::take(&mut self.state.requests);
        requests.retain(|request| {
            if request.id > through {
                return true;
            }
            if let Some(switch) = request.call.user_mode_switch(mode_option) {
                retired.push(format!(
                    "setting permissions to {}",
                    self.menu().setting_choice_label(None, &switch.id)
                ));
                switches.push(switch);
                false
            } else if let Call::SetConfig {
                option_id,
                value,
                startup: false,
                explicit_override,
                effort_override,
            } = &request.call
            {
                settings.push((option_id.clone(), *explicit_override, *effort_override));
                retired.push(format!(
                    "setting {} to {}",
                    self.menu().setting_label(option_id),
                    self.menu().setting_choice_label(Some(option_id), value)
                ));
                false
            } else {
                true
            }
        });
        self.state.requests = requests;
        if retired.is_empty() {
            return;
        }
        let which = if retired.len() == 1 {
            "this change"
        } else {
            "these changes"
        };
        let why = match why {
            CutShort::OutputLost => "Some of the agent's output was lost, so Farhelm",
            CutShort::GivenUp => "Farhelm stopped waiting for confirmation and",
        };
        out.notice(
            NoticeKind::Warning,
            format!(
                "{why} cannot tell whether the agent made {which}: {}",
                retired.join(", ")
            ),
        );
        if settings.iter().any(|(option, explicit, effort)| {
            self.explicit_change(option, *explicit, *effort) == Some(Carried::Model)
        }) {
            self.set_context(None, out);
        }
        if !switches.is_empty() && self.state.live_modes.request.take().is_some() {
            // A cancelled wait does not cancel a native permission change.
            // Leave the exact legacy inference below for older calls.
            self.state.live_modes.possible |= switches
                .iter()
                .any(|s| s.unrestricted || self.menu().mode_is_unrestricted(&s.id));
            self.state.live_modes.changed = true;
            self.state.meta.current_mode = None;
            out.event(DirectAgentOutput::SessionMetaUpdated(
                self.state.meta.clone(),
            ));
            return;
        }
        // Replay the switches in the order they were asked for, from the
        // mode shown now: each one into a mode that does not ask, from any
        // other mode, would have latched had its answer been read
        // (R-3CZP5). The latch is set here rather than through
        // `mode_changed`, because the mode shown at the end can be the one
        // shown now (out of `yolo` and back), which that treats as no switch.
        let mut from = self.state.meta.current_mode.clone();
        let (mut shown, mut latch) = (None, false);
        for switch in switches {
            if switch.unrestricted || self.menu().mode_is_unrestricted(&switch.id) {
                latch |= from.as_ref() != Some(&switch.id);
                shown = Some(switch.id.clone());
            }
            from = Some(switch.id);
        }
        let Some(mode_id) = shown else {
            return;
        };
        // Without a latch every switch into `mode_id` started from it, the
        // first from the mode shown now, so nothing would change.
        if !latch {
            return;
        }
        out.notice(
            NoticeKind::Warning,
            format!(
                "Farhelm treats mode {} as current in case the agent switched. \
                 It may bypass permission checks.",
                self.menu().setting_choice_label(None, &mode_id)
            ),
        );
        self.state.meta.current_mode = Some(mode_id);
        self.state.yolo |= latch;
        out.event(DirectAgentOutput::SessionMetaUpdated(
            self.state.meta.clone(),
        ));
    }

    /// Whether a setting request changes the model or the effort. The
    /// request says so itself, except one from an earlier format, which has
    /// only the live options to go by ([`Call::SetConfig`]).
    fn explicit_change(
        &self,
        option_id: &str,
        explicit_override: Option<bool>,
        effort_override: bool,
    ) -> Option<Carried> {
        match explicit_override {
            _ if self.menu().is_mode_config_option(option_id) => None,
            None => self.menu().model_or_effort(option_id),
            Some(false) => None,
            Some(true) if effort_override => Some(Carried::Effort),
            Some(true) => Some(Carried::Model),
        }
    }

    /// The user's `/clear`: open a fresh conversation, or do nothing and say
    /// what is in the way. It never touches the queue, so a refusal costs
    /// the user nothing (R-BWGME).
    fn clear(&mut self, plan: &LaunchPlan, out: &mut Effects) -> Result<(), String> {
        if let Some(why) = self.new_conversation_refusal(plan) {
            return Err(why.to_string());
        }
        self.state.phase = Phase::Clearing;
        self.state.clear = Some(Clear::opening(self.state.next_id));
        self.open_with(Call::NewConversation, plan, out);
        Ok(())
    }

    /// An opening must give us a distinct ID we can both address and
    /// capture. Until setup completes, Restart and viewers stay on the
    /// old conversation. Only the input read evidence survives a drop.
    fn new_conversation_opened(
        &mut self,
        result: SessionResult,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        let session_id = match result.session_id {
            OpeningId::Text(id) if !id.is_empty() => id,
            OpeningId::Omitted | OpeningId::Text(_) => {
                return self.keep_conversation("the agent named no new conversation", now_ms, out);
            }
            OpeningId::Unreadable => {
                return self.keep_conversation(
                    "the agent returned an unreadable conversation ID",
                    now_ms,
                    out,
                );
            }
        };
        // The conversation being left, named again: prompts would still go
        // to it, so clearing the transcript would only hide what the agent
        // still has in context.
        if self.state.session_id.as_deref() == Some(session_id.as_str()) {
            self.keep_conversation(
                "the agent named the conversation it already had",
                now_ms,
                out,
            );
            return;
        }
        // An ID the session cannot capture (too long, or not a plain
        // literal) would be the run's conversation without ever being the
        // one Restart resumes, so Restart would go back to the one the user
        // left; it is also echoed in every later request, which the host's
        // input bound must hold.
        if !sendable_conversation(&session_id) || !self.adapter.accepts_conversation(&session_id) {
            self.keep_conversation(
                "the agent named a conversation Farhelm cannot record",
                now_ms,
                out,
            );
            return;
        }
        let mut pair = self.menu().active_choices();
        // A bare acknowledgment can outlive the menu entry it changed.
        // Carry that choice too, without overriding a later live value.
        // Only a clear fills these holes. Doing so when saving a switch
        // would revive an effort a new model no longer offers.
        if let Some(saved) = &self.state.persisted_overrides {
            pair.model = pair.model.or_else(|| saved.model.clone());
            pair.effort = pair.effort.or_else(|| saved.effort.clone());
        }
        // A successful session/new follows all prior prompt requests
        // on the same input stream. Waiting prompts still belong to
        // the queue and have no RPC yet.
        self.read_through(u64::MAX, out);
        self.prepare_candidate(
            session_id,
            pair,
            result.config_options.as_deref(),
            plan,
            now_ms,
            out,
        );
    }

    /// Only a checkpoint from before format 20 can leave us setting
    /// up a conversation we've already switched to. Its old ID is gone.
    /// Without confirmation a Guarded run must fail (so Escape isn't
    /// offered). Otherwise only the carried choices are in doubt.
    fn interrupt_switched_clear(&mut self, guarded: bool, reason: String, out: &mut Effects) {
        self.state
            .requests
            .retain(|request| !request.call.is_clear_step());
        self.state.startup.clear();
        self.state.config_fallback = false;
        if guarded {
            self.fail(reason, out);
        } else {
            self.state.phase = Phase::Ready;
            out.notice(
                NoticeKind::Warning,
                format!("{reason}. Its model or effort may not match the previous conversation."),
            );
        }
    }

    /// Stopping a wait and losing its answer both retire the RPC.
    /// The caller releases the queue once any loss has been applied.
    fn clear_cut_short(&mut self, why: CutShort, plan: &LaunchPlan, out: &mut Effects) {
        if self.state.clear.is_some() {
            self.abandon_clear(
                match why {
                    CutShort::GivenUp => {
                        "Farhelm stopped waiting for the agent to set up a new conversation"
                    }
                    CutShort::OutputLost => "some of the agent's output was lost",
                },
                clear::CONTINUES,
                out,
            );
            return;
        }
        let reason = match why {
            CutShort::GivenUp => {
                "Farhelm stopped waiting for the agent to finish setting up the new conversation"
            }
            CutShort::OutputLost if plan.guarded => {
                "Some of the agent's output was lost while the new conversation was being set up, so Farhelm could not confirm that it is in guarded mode. No prompts will be sent."
            }
            CutShort::OutputLost => {
                "Some of the agent's output was lost while the new conversation was being set up"
            }
        };
        self.interrupt_switched_clear(plan.guarded, reason.to_string(), out);
    }

    // ---- Turns ----------------------------------------------------------------

    /// Send the prompts' text and file links as the next turn. The agent
    /// never sees the recording metadata or Farhelm's prompt IDs. Even the
    /// launch prompt has one. A turn still open here is one the agent
    /// takes a prompt in ([`Self::mid_turn_open`], the only way a prompt is
    /// sent during one): it ends as superseded in this same step, before the
    /// new prompts' `UserPrompt`s and `TurnStarted`, so the session goes from
    /// one turn to the next with nothing in between that reads as idle
    /// (`CONTRACT.md`, R-N0Z5E).
    fn send_prompts(&mut self, prompts: Vec<QueuedPrompt>, now_ms: u64, out: &mut Effects) {
        let split = self.state.turn.as_ref().map(|turn| turn.rpc_id);
        if split.is_some() {
            debug_assert!(self.mid_turn_open(), "a prompt sent into a closed turn");
            self.end_turn(StopReason::Superseded, TurnEnd::Superseded, now_ms, out);
        }
        let turn = self.state.next_turn;
        self.state.next_turn += 1;
        let id = self.request(Call::Prompt { turn });
        let mut blocks = Vec::new();
        for prompt in &prompts {
            if let Some(prompt_id) = &prompt.prompt_id {
                self.state.prompt_requests.push(PromptRpc {
                    rpc_id: id,
                    prompt_id: prompt_id.clone(),
                    split,
                    prior_work_unknown: false,
                    written: None,
                    into_open_turn: split.is_some(),
                });
            }
            // ACP doesn't say what separates two text blocks. The blank
            // line keeps messages apart for an agent that just joins them.
            let gap = if blocks.is_empty() { "" } else { "\n\n" };
            blocks.push(json!({ "type": "text", "text": format!("{gap}{}", prompt.text) }));
            for path in &prompt.attachments {
                let name = path.rsplit('/').next().unwrap_or(path);
                blocks
                    .push(json!({ "type": "resource_link", "uri": file_uri(path), "name": name }));
            }
        }
        out.send(
            OutboundKind::Prompt,
            &json!({ "jsonrpc": "2.0", "id": id, "method": "session/prompt",
                     "params": { "sessionId": self.session_id(), "prompt": blocks } }),
        );
        out.outbound
            .last_mut()
            .expect("just sent")
            .carries(prompts.iter().filter_map(|p| p.prompt_id.as_deref()));
        let mut ids = Vec::with_capacity(prompts.len());
        for prompt in prompts {
            ids.extend(prompt.prompt_id.clone());
            let recordings = prompt.stream_recordings();
            out.event(DirectAgentOutput::UserPrompt {
                synthetic: false,
                text: prompt.text,
                attachments: prompt.attachments,
                recordings,
                prompt_id: prompt.prompt_id,
            });
        }
        let mut ids = ids.into_iter();
        out.event(DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms: now_ms,
        });
        self.state.turn = Some(Turn {
            turn,
            started_at_ms: now_ms,
            rpc_id: id,
            uncertain: false,
            cancel_sent: false,
            prompt_id: ids.next(),
            joined: ids.collect(),
            holds_rest: false,
        });
    }

    /// Whether the agent would take this prompt as one of its own commands.
    /// ACP has no other way to run one than a prompt that starts with its
    /// name, so next to another message it would be ordinary text. An agent
    /// can open a conversation before it lists its commands. Until it does,
    /// anything that looks like one counts.
    fn is_command(&self, prompt: &QueuedPrompt) -> bool {
        let commands = &self.state.meta.commands;
        prompt
            .text
            .strip_prefix('/')
            .and_then(|text| text.split_whitespace().next())
            .is_some_and(|name| commands.is_empty() || commands.iter().any(|c| c.name == name))
    }

    /// Whether a prompt may go to the agent while the open turn runs: the
    /// agent takes one mid-turn (the session's meta says so), a turn is open,
    /// no cancel was sent on it (the agent answers a cancel promptly, and the
    /// turn must end as cancelled, never as superseded), and neither a
    /// permission request nor a form waits on the user, who is asked first
    /// (nobody has checked what an agent does with a prompt during one, and
    /// ending the turn would withdraw the form unanswered). An uncertain
    /// turn (output lost, R-2G0T3) takes one like any other: ending it here
    /// is what a cancel already does to it, and its late answer is ignored
    /// either way (`CONTRACT.md`, R-S4ME6).
    fn mid_turn_open(&self) -> bool {
        self.state.meta.mid_turn_behavior == MidTurnBehavior::Split
            && self.state.permissions.is_empty()
            && self.state.questions.is_empty()
            && self
                .state
                .turn
                .as_ref()
                .is_some_and(|turn| !turn.cancel_sent)
    }

    /// Whether a prompt sent now goes to the agent rather than waiting: the
    /// session is ready, no permission request waits on the user, and no
    /// turn is open or the open one takes a prompt ([`Self::mid_turn_open`]).
    ///
    /// The permission check stands on its own, not only inside
    /// `mid_turn_open`: a request can wait with no turn open (one the agent
    /// made between turns, or one a checkpoint kept), and a prompt waits for
    /// the user's answer then too (`CONTRACT/harness-antigravity.md`,
    /// R-7SXR6). Answering it sends what waited. A form needs no check of
    /// its own here, since it never outlives its turn
    /// ([`Self::withdraw_questions`]).
    fn takes_prompt_now(&self) -> bool {
        !self.gathering
            && self.state.phase == Phase::Ready
            && self.state.permissions.is_empty()
            && (self.state.turn.is_none() || self.mid_turn_open())
    }

    /// Send the queued prompts the agent takes now, oldest first and all in
    /// one turn. Apart they would be several turns: an agent that takes
    /// prompts only between turns would act on each without the next, and
    /// one that takes them mid-turn would have each cut short by the next
    /// before it had read them all. Only a command of the agent's goes by
    /// itself ([`Self::is_command`]), and what is behind it waits for that
    /// turn to end.
    ///
    /// In a ready run whose conversation ID cannot be sent
    /// ([`Self::conversation_fits`]) none can ever go, so each is dropped
    /// with a warning naming it instead of waiting in every snapshot for
    /// good: prompts a restore finds held ([`DirectAgentDriver::on_restored`]),
    /// and those held for a `/clear` that ends keeping that conversation.
    fn send_queued(&mut self, now_ms: u64, out: &mut Effects) {
        if self.state.phase == Phase::Ready && !self.conversation_fits() {
            self.drop_queued(&self.unsendable_conversation(), out);
            return;
        }
        while self.takes_prompt_now()
            && !self.state.turn.as_ref().is_some_and(|t| t.holds_rest)
            && !self.state.queued.is_empty()
        {
            self.send_queued_with(vec![], now_ms, out);
        }
    }

    /// `first` holds a prompt that comes ahead of the queue, or nothing.
    /// The caller has checked that the agent takes a prompt now.
    fn send_queued_with(&mut self, first: Vec<QueuedPrompt>, now_ms: u64, out: &mut Effects) {
        let ahead = first.len();
        let mut queue = std::mem::take(&mut self.state.queued);
        let batch = queue.dequeue_together(first, |first, next| {
            !self.is_command(first) && !self.is_command(next)
        });
        self.state.queued = queue;
        // The queue update goes before the prompts' `UserPrompt`s, never
        // between them and their `TurnStarted`, which viewers rely on
        // reading back to back (R-6A50T).
        if batch.len() > ahead {
            self.queue_changed(None, out);
        }
        self.send_prompts(batch, now_ms, out);
        // For an agent that takes nothing mid-turn that is so anyway.
        let splits = self.state.meta.mid_turn_behavior == MidTurnBehavior::Split;
        if let Some(turn) = &mut self.state.turn {
            turn.holds_rest = splits && !self.state.queued.is_empty();
        }
    }

    /// End the turn in progress, if any, with `stop_reason`; `how` says what
    /// happens to its running tool calls and to the queue ([`TurnEnd`]).
    fn end_turn(&mut self, stop_reason: StopReason, how: TurnEnd, now_ms: u64, out: &mut Effects) {
        let Some(turn) = self.state.turn.take() else {
            return;
        };
        // NOTE: `tool_state_lost` stays as it is, however the turn ends: only
        // the agent's own answer clears it (`on_response`).
        if how != TurnEnd::Superseded {
            self.cancel_running_calls(out);
        }
        // A late answer can still settle an unread prompt. Remove only
        // the request that holds the turn open. No reply to this turn
        // can finish another turn or prevent a clear.
        self.state
            .requests
            .retain(|request| request.id != turn.rpc_id);
        // A permission request still waiting when the turn it was asked in
        // is over can never be acted on: the agent has moved on (a cancel
        // raced the request, or the agent gave up on it), so it is answered
        // cancelled rather than left to hold the session in Waiting and
        // every later prompt behind it (`CONTRACT.md`, R-HCKBW). An agent
        // that ended is told nothing here (`on_end` resolves its requests
        // for viewers), and a superseded turn had none (`mid_turn_open`).
        if how == TurnEnd::Over {
            self.withdraw_permissions(true, out);
        }
        // A form goes with the turn it was asked in whichever way that turn
        // ends. An agent that ended has had its forms withdrawn already,
        // without an answer (`on_end`).
        self.withdraw_questions(true, out);
        out.event(DirectAgentOutput::TurnFinished {
            turn: turn.turn,
            stop_reason,
            // The real end could have fallen in the gap. This includes a local cancel.
            // A superseded turn never has a finish time (R-MG4R6).
            finished_at_ms: out
                .event_time
                .filter(|_| !turn.uncertain && how != TurnEnd::Superseded),
        });
        if how == TurnEnd::Over {
            self.send_queued(now_ms, out);
        }
    }

    /// Answer every waiting permission request as cancelled: to the agent
    /// too when `answer` (a cancelled turn, a lost gap), only to viewers
    /// when the agent can no longer be told (it ended).
    fn withdraw_permissions(&mut self, answer: bool, out: &mut Effects) {
        for wait in std::mem::take(&mut self.state.permissions) {
            withdraw_permission(wait, answer, out);
        }
    }

    // ---- Stops (`CONTRACT.md`, R-HCKBW) -------------------------------------------
    //
    // A stop names what the user saw. Each target is looked up in the state
    // of this very step and left alone when it is gone, without a word: the
    // user pressed a key at something that ended on its own, and whatever
    // took its place was not what they asked to stop.

    /// Only a real removal needs a checkpoint. A late press already has
    /// a queue update on its way and must leave the turn alone.
    fn take_back(&mut self, prompt_id: String, out: &mut Effects) {
        if self.state.queued.retract(&prompt_id) {
            self.legacy_clear.retain(|id| id != &prompt_id);
            out.taken_back = Some(prompt_id.clone());
            out.queue_removed = true;
            self.queue_changed(Some(prompt_id), out);
        }
    }

    fn stop(
        &mut self,
        target: StopTarget,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        match target {
            StopTarget::Turn { turn } => self.stop_turn(turn, now_ms, out),
            StopTarget::Compact { .. } => Ok(()),
            StopTarget::Queued { prompt_id } => {
                self.take_back(prompt_id, out);
                Ok(())
            }
            StopTarget::Prompt {
                prompt_id,
                if_waiting,
            } if self.queued(&prompt_id) => {
                match if_waiting {
                    Some(IfWaiting::TakeBack) => self.take_back(prompt_id, out),
                    Some(IfWaiting::Turn(turn)) => return self.stop_turn(turn, now_ms, out),
                    None => {}
                }
                Ok(())
            }
            StopTarget::Prompt { prompt_id, .. } => {
                let started = self
                    .state
                    .turn
                    .as_ref()
                    .filter(|turn| turn.opened_by(&prompt_id))
                    .map(|turn| turn.turn);
                match started {
                    Some(turn) => self.stop_turn(turn, now_ms, out),
                    None => Ok(()),
                }
            }
            StopTarget::Request { request_id } => {
                self.stop_request(&request_id, now_ms, out);
                Ok(())
            }
            StopTarget::Pending { id } => {
                self.stop_pending(id, plan, now_ms, out);
                Ok(())
            }
        }
    }

    /// Cancel turn `turn` if it is the open one, and withdraw what it asked
    /// the user. The agent's answer ends the turn, except an uncertain one,
    /// whose answer may already be lost, which ends here.
    fn stop_turn(&mut self, turn: u64, now_ms: u64, out: &mut Effects) -> Result<(), String> {
        if self
            .state
            .turn
            .as_ref()
            .is_none_or(|open| open.turn != turn)
        {
            return Ok(());
        }
        // `session/cancel` names the conversation.
        self.refuse_overlong_conversation()?;
        let Some(open) = self.state.turn.as_mut() else {
            return Ok(());
        };
        let uncertain = open.uncertain;
        if !open.cancel_sent {
            open.cancel_sent = true;
            out.send(
                OutboundKind::Cancel,
                &json!({ "jsonrpc": "2.0", "method": "session/cancel",
                         "params": { "sessionId": self.session_id() } }),
            );
        }
        self.withdraw_permissions(true, out);
        self.withdraw_questions(true, out);
        if uncertain {
            self.end_turn(StopReason::Cancelled, TurnEnd::Over, now_ms, out);
        }
        Ok(())
    }

    /// Refuse one permission request that waits with no turn open, then
    /// send what waited behind it, as a user's own answer does. One a turn
    /// has open is left to the stop of that turn, which the viewer names
    /// instead: refusing it alone would leave the turn running.
    fn stop_request(&mut self, request_id: &str, now_ms: u64, out: &mut Effects) {
        if self.state.turn.is_some() {
            return;
        }
        let Some(index) = self
            .state
            .permissions
            .iter()
            .position(|wait| wait.request_id == request_id)
        else {
            return;
        };
        withdraw_permission(self.state.permissions.remove(index), true, out);
        self.send_queued(now_ms, out);
    }

    /// Give up on the change shown under request `id`.
    ///
    /// A setting stop covers every change through that ID, even if a
    /// turn has since opened. A clear has one stop target throughout.
    /// An old checkpoint already past the switch keeps its step's ID
    /// instead, and a Guarded one refuses Escape (R-3CZP5).
    fn stop_pending(&mut self, id: u64, plan: &LaunchPlan, now_ms: u64, out: &mut Effects) {
        if self.state.phase != Phase::Clearing {
            if self.state.phase == Phase::Ready {
                self.retire_setting_changes(id, CutShort::GivenUp, out);
            }
            return;
        }
        let shown = self.pending_change(plan);
        if shown.is_some_and(|pending| {
            pending.id == id
                && matches!(
                    pending.kind,
                    PendingKind::Clear {
                        can_give_up: true,
                        ..
                    }
                )
        }) {
            self.clear_cut_short(CutShort::GivenUp, plan, out);
            self.send_queued(now_ms, out);
        }
    }

    /// Take back every waiting form without an answer of the user's: the
    /// agent is told each is cancelled when `answer`, as
    /// [`Self::withdraw_permissions`] does, and viewers that it is gone.
    fn withdraw_questions(&mut self, answer: bool, out: &mut Effects) {
        for wait in std::mem::take(&mut self.state.questions) {
            if answer {
                refuse_form(&wait.rpc_id, "cancel", OutboundKind::Protocol, out);
            }
            out.event(wait.resolved(QuestionOutcome::Withdrawn, out.event_time));
        }
    }

    // ---- Incoming ---------------------------------------------------------------

    /// ACP reads a single ordered stream. A reply to a later prompt
    /// covers earlier ones even when a gap swallowed their replies.
    fn read_through(&mut self, rpc_id: u64, out: &mut Effects) {
        let n = self
            .state
            .prompt_requests
            .partition_point(|p| p.rpc_id <= rpc_id);
        out.read_prompts
            .extend(self.state.prompt_requests.drain(..n).map(|p| p.prompt_id));
    }

    /// A split can leave several prompts unanswered. Only the first
    /// could have gone out alone, even if a later turn is open now.
    /// Output of either turn proves the agent read at least that far.
    fn work_observed(&mut self, out: &mut Effects) {
        if let Some(first) = self.state.prompt_requests.first()
            && first
                .written
                .as_ref()
                .is_some_and(|w| w.alone && w.precedes(self.line_end))
        {
            self.read_through(first.rpc_id, out);
        }
    }

    /// A request can introduce a new call. It can also be a late
    /// request about a command Farhelm cancelled at a previous turn's
    /// end, which tells us nothing about the next prompt.
    fn request_observed(&mut self, tool_id: Option<&str>, out: &mut Effects) {
        if let Some(raw) = tool_id
            && let Some(index) = self.newest_call(&tool_wire_id(raw))
            && !self.state.calls[index].running
        {
            return;
        }
        self.work_observed(out);
    }

    fn on_response(
        &mut self,
        id: u64,
        result: Result<Value, String>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        // A split turn's request is gone from requests. Its answer can
        // still prove a read of the successor, but only after the write.
        let mut through = None;
        for p in &mut self.state.prompt_requests {
            if p.rpc_id == id {
                through = Some(id);
            }
            if p.split == Some(id) {
                p.split = None;
                if p.written
                    .as_ref()
                    .is_some_and(|w| w.precedes(self.line_end))
                {
                    through = Some(p.rpc_id);
                }
            }
        }
        if let Some(rpc) = through {
            self.read_through(rpc, out);
        }
        let Some(index) = self.state.requests.iter().position(|r| r.id == id) else {
            // An answer to nothing this driver is waiting for: a request
            // whose turn already ended here (a cancel that ended an
            // uncertain turn), a mode or setting change lost output retired
            // (`retire_setting_changes`, which already kept the warning such a
            // switch needs), or a confused agent. What the
            // agent reports in it is given up: the warning at retirement
            // already said its outcome is unknown.
            return;
        };
        // Replay may contain this very answer. Leave the request in
        // place until replay ends so a second adoption sees the same
        // unreadable candidate and still owes the refusal.
        if self.unreadable_candidate() {
            return;
        }
        let call = self.state.requests.remove(index).call;
        if self.state.clear.is_some()
            && let Call::SetConfig {
                ref option_id,
                ref value,
                startup: true,
                ..
            } = call
        {
            return self.candidate_reply(option_id, value, result, plan, now_ms, out);
        }
        let requested_mode = call.user_mode_switch(self.adapter.mode_config_option_id());
        if let Some(switch) = &requested_mode
            && self.state.live_modes.request.take().is_some()
        {
            // The reply is authoritative only for this session and RPC.
            // Retiring the correlation before inspecting a success also
            // makes a duplicate or late answer incapable of confirming it.
            match result {
                Err(message) => out.notice(
                    NoticeKind::Warning,
                    format!(
                        "The agent refused to set permissions to {}: {}",
                        self.menu().setting_choice_label(None, &switch.id),
                        clamp_label(&message)
                    ),
                ),
                Ok(result) => {
                    let correct_session = result
                        .get("sessionId")
                        .is_none_or(|id| id.as_str() == self.state.session_id.as_deref());
                    let options = result
                        .get("configOptions")
                        .and_then(Value::as_array)
                        .filter(|_| correct_session);
                    let unrestricted =
                        switch.unrestricted || self.menu().mode_is_unrestricted(&switch.id);
                    let requested_label = self.menu().setting_choice_label(None, &switch.id);
                    if let Some(options) = options {
                        self.reported_config_options(options, plan, out);
                    }
                    // Even a malformed success can have applied the pick.
                    // Record it after processing a possible menu withdrawal.
                    self.state.live_modes.changed = true;
                    if options.is_none() || !self.state.live_modes.valid {
                        self.state.meta.current_mode = None;
                        self.state.live_modes.possible |= unrestricted;
                        out.notice(
                            NoticeKind::Warning,
                            Menu::missing_mode_warning(&requested_label),
                        );
                    } else if self.state.meta.current_mode.as_ref() != Some(&switch.id) {
                        out.notice(
                            NoticeKind::Warning,
                            "The agent reported a different permission mode. Check Permissions."
                                .into(),
                        );
                    }
                    out.event(DirectAgentOutput::SessionMetaUpdated(
                        self.state.meta.clone(),
                    ));
                }
            }
            return;
        }
        match (call, result) {
            (Call::Initialize, Ok(result)) => {
                // Nothing is opened over a protocol this driver doesn't
                // know, and nothing is recorded: another version of the
                // agent or of Farhelm may continue the conversation, so
                // Restart stays offered (R-A6JEC). The error names the
                // conversation the launch asked for, so that the user has
                // its ID for Restart with, where the desktop sends a session
                // without a capture (R-1DHJ0).
                if let Some(version) = other_protocol_version(&result) {
                    let outcome = plan.conversation.as_ref().map_or_else(
                        || "The session did not start".to_string(),
                        |id| format!("Conversation {} was not opened", clamp_label(id)),
                    );
                    return self.fail(
                        format!(
                            "The agent reported protocol version {}, but Farhelm only supports \
                             version {ACP_PROTOCOL_VERSION}. {outcome} and no prompt was sent. \
                             Update Farhelm or use a compatible version of the agent.",
                            clamp_label(&version)
                        ),
                        out,
                    );
                }
                let result: InitializeResult = parse(result);
                self.state.load_session = result.agent_capabilities.load_session;
                self.state.resume = result
                    .agent_capabilities
                    .session_capabilities
                    .resume
                    .is_some_and(|value| !value.is_null());
                self.state.continues_none = !self.can_continue();
                // Startup banners disappear once ready. They mustn't spend
                // the warnings that tell the user about later stray output.
                self.state.noise_lines = 0;
                self.open(plan, out);
            }
            // The agent's own message is clamped like every other refusal's
            // here: it becomes the run's error, which the session list
            // carries (R-17MFR).
            (Call::Initialize, Err(message)) => self.fail(
                format!(
                    "the agent refused to start its protocol: {}",
                    clamp_label(&message)
                ),
                out,
            ),
            (Call::NewSession, Ok(result)) => {
                self.opened(session_result(result), None, plan, now_ms, out);
            }
            (Call::NewSession, Err(message)) => {
                self.fail(
                    format!(
                        "the agent could not open a session: {}",
                        clamp_label(&message)
                    ),
                    out,
                );
            }
            (Call::NewConversation, Ok(result)) => {
                self.new_conversation_opened(session_result(result), plan, now_ms, out);
            }
            (Call::NewConversation, Err(message)) => self.keep_conversation(
                &format!(
                    "the agent could not start a new one ({})",
                    clamp_label(&message)
                ),
                now_ms,
                out,
            ),
            (Call::LoadSession { .. }, Ok(result)) => {
                let requested_history = self.state.replay_policy != ReplayPolicy::Ordinary;
                out.rehydrate = Some(Rehydrate::Done);
                let ended = self.forget_replayed_calls();
                let at = out.events.len();
                self.opened(session_result(result), None, plan, now_ms, out);
                // The replayed calls end in the replay they belong to, ahead
                // of what the opening says. A start that fails here instead
                // (`opened` refuses the conversation) puts the carried
                // transcript back, which holds none of those calls, so their
                // endings are not reported at all.
                if out.rehydrate == Some(Rehydrate::Done) {
                    if requested_history {
                        out.rehydrate = Some(Rehydrate::History(self.adapter.display_name()));
                    }
                    out.events.splice(at..at, ended);
                }
            }
            (Call::LoadSession { after_resume }, Err(message)) => {
                // The carried transcript goes back before anything else is
                // said, so the notice below lands after it.
                out.rehydrate = Some(Rehydrate::Failed);
                self.state.interrupted_load = None;
                let load = clamp_label(&message);
                if after_resume.is_none()
                    && self.state.resume
                    && self.state.replay_policy == ReplayPolicy::PreferLoad
                {
                    // Replay permissions and forms have already been refused.
                    // Drop the replay's drawers and presentation state with
                    // its transcript. Keep the queue and monotonic IDs.
                    self.state.calls.clear();
                    self.state.plan.clear();
                    self.state.meta = SessionMeta::default();
                    self.state.replay_policy = ReplayPolicy::Refused;
                    self.open_with(
                        Call::ResumeSession {
                            after_load: Some(load),
                        },
                        plan,
                        out,
                    );
                    return;
                }
                let why = match after_resume {
                    Some(resume) => {
                        format!("the agent could not resume it ({resume}), nor load it: {load}")
                    }
                    None => format!("the agent could not load it: {load}"),
                };
                self.cannot_continue(why, plan, out);
            }
            (Call::ResumeSession { after_load }, Ok(result)) => {
                self.opened(session_result(result), after_load, plan, now_ms, out);
            }
            (
                Call::ResumeSession {
                    after_load: Some(load),
                },
                Err(message),
            ) => {
                self.cannot_continue(
                    format!(
                        "the agent couldn't load it ({load}) or resume it ({})",
                        clamp_label(&message)
                    ),
                    plan,
                    out,
                );
            }
            (Call::ResumeSession { after_load: None }, Err(message)) if self.state.load_session => {
                let resume = clamp_label(&message);
                out.notice(
                    NoticeKind::Warning,
                    format!(
                        "the agent could not resume conversation {} ({resume}); loading it instead",
                        clamp_label(plan.conversation.as_deref().unwrap_or("")),
                    ),
                );
                self.open_with(
                    Call::LoadSession {
                        after_resume: Some(resume),
                    },
                    plan,
                    out,
                );
            }
            (Call::ResumeSession { .. }, Err(message)) => self.cannot_continue(
                format!("the agent could not resume it: {}", clamp_label(&message)),
                plan,
                out,
            ),
            (Call::Prompt { turn }, result) => {
                if self.state.turn.as_ref().map(|t| t.turn) != Some(turn) {
                    return;
                }
                // The agent has answered for this turn, an error included,
                // so a call this driver doesn't remember is taken as a new
                // one again (R-2G0T3, which accepts that it can be one
                // Farhelm ended and has since forgotten). The calls that the
                // loss ended, and those the turn's end ends below, are
                // remembered as ended here: the agent may still be working
                // on one, and a request about it stays refused
                // ([`CallRef::ended_by_agent`]).
                self.state.tool_state_lost = None;
                let reason = match result {
                    Ok(result) => stop_reason(parse::<PromptResult>(result).stop_reason.as_deref()),
                    Err(message) => {
                        out.notice(
                            NoticeKind::Error,
                            format!("the turn failed: {}", clamp_text(&message, 4096)),
                        );
                        StopReason::Error
                    }
                };
                self.end_turn(reason, TurnEnd::Over, now_ms, out);
            }
            (Call::SetMode { mode_id, startup }, result) => {
                match result {
                    Ok(_) => {
                        self.state.yolo |= self
                            .state
                            .with_settings(|settings| settings.mode_changed(self.adapter, mode_id));
                        out.event(DirectAgentOutput::SessionMetaUpdated(
                            self.state.meta.clone(),
                        ));
                    }
                    Err(message) => {
                        out.notice(
                            NoticeKind::Warning,
                            format!(
                                "The agent didn't set permissions to {}: {}",
                                self.menu().setting_choice_label(None, &mode_id),
                                clamp_label(&message)
                            ),
                        );
                        // A startup switch is only ever Guarded's (`opened`);
                        // a failed run takes no next step below.
                        if startup {
                            self.guard_not_applied(
                                "the agent refused to switch to its asking mode",
                                out,
                            );
                        }
                    }
                }
                if startup {
                    self.next_startup_step(plan, now_ms, out);
                }
            }
            (
                Call::SetConfig {
                    option_id,
                    value,
                    startup,
                    explicit_override,
                    effort_override,
                },
                result,
            ) => {
                let explicit = self.explicit_change(&option_id, explicit_override, effort_override);
                let change = ConfigChange {
                    option_id: &option_id,
                    position: None,
                    targets: None,
                    value: &value,
                    startup,
                    clearing: startup && self.state.phase == Phase::Clearing,
                    superseded: self.setting_superseded(id, &option_id),
                    explicit,
                    requested_mode,
                };
                let guard = self.setup_guard(
                    plan,
                    startup && !self.menu().is_mode_config_option(&option_id),
                );
                let saved_pair = self.state.persisted_overrides.is_some();
                // A report that lost Guarded during setup fails the run
                // before the warning about the setting. Guarded's own
                // reply is checked separately, after showing the menu
                // and any warning about the mode the agent actually set.
                let (reply, checked) = self.state.with_settings(|settings| {
                    let reply = settings.config_reply(self.adapter, plan, guard, change, result);
                    let checked = if startup && reply.report.guard_failure.is_none() {
                        settings.setup_reply(self.adapter, &option_id, &reply, saved_pair)
                    } else {
                        Ok(())
                    };
                    (reply, checked)
                });
                self.apply_report(reply.report, out);
                if let Some(warning) = reply.warning {
                    out.notice(NoticeKind::Warning, warning);
                }
                if !reply.refused {
                    out.event(DirectAgentOutput::SessionMetaUpdated(
                        self.state.meta.clone(),
                    ));
                }
                if startup {
                    if matches!(self.state.phase, Phase::Failed { .. }) {
                        return;
                    }
                    if let Err(why) = checked {
                        if reply.accepted {
                            out.notice(NoticeKind::Warning, self.unconfirmed_mode_warning(&value));
                        }
                        self.guard_not_applied(why, out);
                        return;
                    }
                    self.next_startup_step(plan, now_ms, out);
                } else if reply.accepted
                    && let Some(setting) = explicit
                {
                    let mut pair = self.menu().active_choices();
                    // The reply confirms this side even if an intervening
                    // update withdrew its control. Don't put the control
                    // back in the menu. A full reply supplies both sides.
                    if reply.bare {
                        match setting {
                            Carried::Model => pair.model = Some(value),
                            Carried::Effort => pair.effort = Some(value),
                        }
                    }
                    self.accept_pair(pair);
                }
            }
        }
    }

    /// A request from the agent. `session/request_permission` is served, and
    /// `elicitation/create` on a connection that was offered forms
    /// ([`Self::on_elicitation`]); anything else is refused as "method not
    /// found".
    ///
    /// Everything of the request this driver keeps or echoes back is held to
    /// the stream's identifier bound (`fits_agent_id`): its JSON-RPC `id`,
    /// which every answer repeats, and each option's `optionId` and `kind`,
    /// which a pending request keeps in the driver's state and so in every
    /// checkpoint. An agent that chose unbounded ones could otherwise grow
    /// the state past the checkpoint's budget, or an answer past the host's
    /// `MAX_INPUT`, and wedge the session (R-PS4ZX). A request whose `id`
    /// does not fit cannot be answered without echoing it, so it is dropped
    /// with a notice; one whose `id` fits but whose options do not is
    /// answered as cancelled, with a notice. So is one with more options
    /// than [`MAX_KEPT_LIST`], one worded past [`MAX_KEPT_LABEL`], a blank
    /// label or a missing, empty or duplicate answer ID (R-2G0T3).
    ///
    /// An `id` another waiting request already has breaks the protocol
    /// ([`Effects::protocol_broken`]). Whatever is sent under it could
    /// settle the other request, a user's Allow included, so nothing is
    /// sent, not even that the method is unknown. A request stops waiting
    /// here when its answer is taken, so an ID reused after that is taken
    /// as free, though the agent may not have read the answer yet
    /// (R-FW5K0's accepted gap).
    ///
    /// `line` is the request as the agent wrote it, which a form is read
    /// from: `params` has lost its order and any repeated member.
    fn on_request(
        &mut self,
        id: Value,
        method: &str,
        params: Value,
        line: &[u8],
        now_ms: u64,
        out: &mut Effects,
    ) {
        let candidate = self.is_candidate(params.get("sessionId").and_then(Value::as_str));
        if !fits_rpc_id(&id) {
            // We cannot echo the ID in a reply. Keep the explanation
            // with the conversation that will otherwise lose it when
            // the old transcript goes away. One notice covers every
            // method, including unknown ones (R-GB1W8).
            if candidate {
                return self.candidate_warning(
                    "While setting up the new conversation, Farhelm ignored a request with an invalid ID.",
                    now_ms,
                    out,
                );
            }
            out.notice(
                NoticeKind::Warning,
                format!(
                    "ignored a request from the agent ({}) whose id is too long or not a string \
                     or number",
                    clamp_label(method)
                ),
            );
            return;
        }
        let permission_ids = self.state.permissions.iter().map(|wait| &wait.rpc_id);
        let question_ids = self.state.questions.iter().map(|wait| &wait.rpc_id);
        if permission_ids.chain(question_ids).any(|live| *live == id) {
            out.protocol_broken = Some(REQUEST_ID_REUSED.to_string());
            return;
        }
        if candidate && method == "session/request_permission" {
            send_permission_cancel(&id, out);
            return self.candidate_warning(
                "Farhelm refused a permission request while the new conversation was being set up.",
                now_ms,
                out,
            );
        }
        if method == "elicitation/create" && self.state.forms_offered {
            self.on_elicitation(id, line, candidate, now_ms, out);
            return;
        }
        if method != "session/request_permission" {
            out.send(
                OutboundKind::Protocol,
                &json!({ "jsonrpc": "2.0", "id": id,
                         "error": { "code": METHOD_NOT_FOUND, "message": "method not found" } }),
            );
            return;
        }
        let params = PermissionParams::read(params);
        // A failed run takes no answer from anyone (`fail`), so a request
        // then could only wait for good.
        //
        // A request while a clear runs, or one naming a conversation other
        // than the run's, belongs to a conversation the user has left or
        // not yet got (R-BWGME): kept, it would show over the fresh
        // conversation, and the user's answer would go to the old one. A
        // request that names no conversation, or comes before the driver
        // knows its own, is taken as the run's, as before any clear.
        let other_conversation = matches!(
            (params.session_id.as_ref(), self.state.session_id.as_deref()),
            (Some(theirs), Some(ours)) if theirs != ours
        );
        if !other_conversation && params.session_id.is_some() {
            self.request_observed(params.tool_call.tool_call_id.as_deref(), out);
        }
        // Even a request with unusable options can name a running action.
        // During replay or a switch the same ID may belong to another run.
        let key = params.tool_call.tool_call_id.as_deref().map(tool_wire_id);
        let running = key.as_deref().and_then(|key| self.running_call(key));
        let title = params
            .tool_call
            .title
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                if other_conversation || self.loading() || self.state.phase != Phase::Ready {
                    return None;
                }
                self.state.calls[running?].action.as_ref()?.title.as_deref()
            });
        let mut next_step = None;
        let refusal = if let Phase::Failed { .. } = self.state.phase {
            Some("after its session failed to start")
        } else if self.state.phase == Phase::Clearing {
            Some("while the conversation was being cleared")
        } else if self.loading() {
            // The replay is the earlier run's history (R-A6JEC): a request
            // under the agent ID of a call it shows running could be about
            // that call or a new one, and only the one would show the
            // earlier run's command. Neither can be told from the other, so
            // nothing is asked until the replay is over
            // ([`AcpDriver::forget_replayed_calls`]).
            Some("while the conversation was being loaded")
        } else if other_conversation {
            Some("for a conversation that is no longer the session's")
        } else if self
            .state
            .turn
            .as_ref()
            .is_some_and(|turn| turn.cancel_sent)
        {
            // The user already cancelled this turn, and the cancel answered
            // every request pending then. One the agent wrote before it read
            // the cancel would otherwise hold the cancelled turn in Waiting
            // until a second cancel (`CONTRACT.md`, R-HCKBW). It is answered
            // as the cancel answered the others, with no notice: the race is
            // an ordinary interrupt's, and the user asked for exactly this.
            out.send(
                OutboundKind::PermissionAnswer,
                &json!({ "jsonrpc": "2.0", "id": id,
                         "result": { "outcome": { "outcome": "cancelled" } } }),
            );
            return;
        } else if self.state.permissions.len() >= MAX_PENDING_PERMISSIONS {
            next_step = Some("Answer or refuse a waiting permission request first.");
            Some("while too many requests were waiting")
        } else if params.options.is_empty() {
            Some("and offered no choice")
        } else if params.options.len() > MAX_KEPT_LIST {
            // Never the first ones alone: the user would answer without
            // knowing that there was another choice (R-N40W8, R-2G0T3).
            Some("with more choices than Farhelm can show")
        } else if !params
            .options
            .iter()
            .all(|option| fits_agent_id(&option.option_id) && fits_agent_id(&option.kind))
        {
            Some("with a choice whose id or kind is too long")
        } else if params
            .options
            .iter()
            .any(|option| option.name.len() > MAX_KEPT_LABEL)
        {
            // Never a cut one: the missing part may say what the choice
            // allows beyond this one action.
            Some("with a choice too long for Farhelm to show")
        } else {
            invalid_permission_options(
                params
                    .options
                    .iter()
                    .map(|o| (o.name.as_str(), o.option_id.as_str())),
            )
        };
        if let Some(refusal) = refusal {
            cancel_permission(id, title, refusal, next_step, out);
            return;
        }
        // The call the request is about, by the stream ID its start and
        // updates use, so its drawer is that call's own and never another
        // call's ("Tool calls" below): the one running under the agent's ID,
        // or else a new call, whose start (from the request's content or
        // paths, or the agent's own `tool_call` after it) takes the ID named
        // here. A call under that ID that the agent ended, or one from an
        // earlier run, is never named, so its command cannot stand in for
        // this one: a Restart's driver starts remembering no calls, and the
        // calls a `session/load` replays are forgotten once it finishes
        // ([`AcpDriver::forget_replayed_calls`]). A request about a call
        // that Farhelm ended is refused below.
        // Without a loss, a call not remembered here is taken as a new one,
        // and the request as all there is to say about it (R-2G0T3 accepts
        // that it can be one Farhelm ended and has since forgotten). After one, the call's start or
        // an update to it may be in the lost part, or the call may be one
        // this driver forgot while it ran, with a command this request
        // leaves out or replaces by a summary, so nobody could be shown
        // what an Allow approves (R-2G0T3). A request naming no call
        // is no better: it may be about such a call too. A call the agent
        // started after the loss is running and goes on below.
        if running.is_none()
            && let Some(loss) = self.state.tool_state_lost
        {
            cancel_permission(
                id,
                title,
                loss.refusal(),
                Some(if loss == ToolStateLoss::ClearSetup {
                    "Farhelm will keep refusing requests like this until the agent finishes a turn (stopping it may not be enough). Let the turn finish, then ask again."
                } else {
                    "Farhelm will keep refusing requests like this until the agent finishes a turn \
                 (stopping it may not be enough) or you use /clear. Let the turn finish, then ask again."
                }),
                out,
            );
            return;
        }
        // A call that ended here without the agent saying so may still be at
        // work: its turn's end or lost output ended it, or it was restored
        // as ended, which doesn't say who ended it. What it does is gone, so
        // a request that leaves the command out, or gives a summary of it,
        // would be shown with no more than that ([`CallRef::ended_by_agent`],
        // R-2G0T3). Only the agent's own word settles it: the call's end, or
        // a new start under the ID.
        //
        // A call a format 1 or 2 checkpoint left running is keyed by the ID
        // it was saved under, and an agent ID shaped like a digest
        // replacement now maps to a fresh digest, so a request naming such a
        // call misses it above (R-AE47K's first accepted gap). Minting a new
        // call would make the request's title that call's own and show it
        // as the whole action, while the agent may have titled the call
        // with the very command this request approves. The driver keeps
        // nothing of an adopted call, so the request is cancelled as one
        // about any call whose action was not kept is (below), while the
        // call runs and after its end here. The end the agent reports misses
        // the call too, so only a call it starts under the ID, which the
        // fresh digest does find, lifts that. A minted ID never has the
        // `id-` shape, so only an adopted call can match a digest-shaped ID
        // here.
        if running.is_none()
            && let (Some(raw), Some(key)) = (&params.tool_call.tool_call_id, &key)
        {
            let newest = self.newest_call(key);
            let ended_here = newest.is_some_and(|index| !self.state.calls[index].ended_by_agent);
            let adopted = self.state.calls.iter().any(|call| {
                call.key == *raw && call.id == *raw && (call.running || newest.is_none())
            });
            if ended_here || adopted {
                cancel_permission(
                    id,
                    title,
                    "about a tool call whose earlier details Farhelm did not keep",
                    None,
                    out,
                );
                return;
            }
        }
        let tool_call = match (running, &key) {
            (Some(index), _) => Some(self.state.calls[index].id.clone()),
            (None, Some(_)) => Some(mint_call_id(self.state.run_tag, self.state.next_call)),
            (None, None) => None,
        };
        // The action asked about (R-2G0T3): what the request gives, in place
        // of what a running call last reported, field by field, so a request
        // that leaves the diff out still shows the diff its call carries and
        // one that gives a new diff shows that one. A new call has nothing
        // reported yet. All of it whole, or the request is not held: the ask
        // bar must never show part of what the user approves.
        const DESCRIBE: &str =
            "Ask the agent to describe the change in plain text or in smaller steps.";
        const SMALLER: &str = "Ask the agent for smaller changes.";
        let Some(supplied) = Supplied::of(&params.tool_call) else {
            cancel_permission(
                id,
                title,
                "with details Farhelm cannot show in full",
                Some(DESCRIBE),
                out,
            );
            return;
        };
        // A running call whose action the driver did not keep (past the
        // bounds on kept actions, holding a field Farhelm cannot read or
        // content the stream cannot show, adopted from a checkpoint older
        // than format 9, or running when a message about it may have been
        // ignored) is never asked about, even by a request that gives every
        // field: the driver does not know the call's own title then, so it
        // cannot tell whether the request's title hides a command the user
        // would then approve unseen (below).
        // The agent's own update giving the call's whole action makes it
        // known again.
        let base = match running.map(|index| &self.state.calls[index]) {
            Some(call) => match call.action.clone() {
                Some(base) => base,
                None => {
                    let refusal = if call.unshowable {
                        "about a tool call whose earlier details hold what Farhelm cannot show"
                    } else {
                        "about a tool call whose earlier details Farhelm did not keep"
                    };
                    cancel_permission(id, title, refusal, call.unshowable.then_some(DESCRIBE), out);
                    return;
                }
            },
            None => CallAction::default(),
        };
        let action = base.with(&supplied);
        // What the request shows. A request can give its running call a
        // title of its own: a short summary over a call whose title is the
        // command it runs, say. By ACP's update rule that title becomes the
        // call's, in its drawer too, so the command would be on screen
        // nowhere while the user decides. So when the request's title
        // differs from the call's own (the one the agent's call messages
        // gave, which no request replaces: see the end of this function),
        // the call's own title leads the request's body, whole, and the ask
        // bar shows both (R-2G0T3). An empty part follows it when more body
        // does, since a viewer draws a body's text parts with nothing
        // between them and the command must not run into the call's output.
        // These parts count toward the list bound like any other, and a
        // request they would take past it cannot be shown whole.
        let mut details = action.details.clone();
        if let (Some(own), Some(asked)) = (base.title.as_deref(), supplied.title.as_deref())
            && !own.is_empty()
            && own != asked
        {
            let mut lead = vec![KeptPart::Text {
                text: own.to_owned(),
            }];
            if !details.body.is_empty() {
                lead.push(KeptPart::Text {
                    text: String::new(),
                });
            }
            if details.body.len() + lead.len() > DIRECT_AGENT_MAX_LIST {
                cancel_permission(
                    id,
                    Some(own),
                    "with more details beside its tool call's own title than Farhelm shows",
                    Some(SMALLER),
                    out,
                );
                return;
            }
            details.body.splice(0..0, lead);
        }
        let request_id = format!("p{}", self.state.next_permission);
        let options: Vec<WaitOption> = params
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| WaitOption {
                id: format!("o{index}"),
                acp_id: option.option_id.clone(),
                // Every choice, whole: the refusals above hold the list and
                // each wording to their bounds.
                label: option.name.clone(),
                kind: option.kind.clone(),
            })
            .collect();
        let mut wait = PermissionWait {
            requested_at_ms: out.event_time,
            rpc_id: id,
            request_id,
            tool_call,
            // Whole: the pending budget below is what bounds it.
            // An empty title names nothing, so it gets the generic words.
            title: action
                .title
                .clone()
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| GENERIC_PERMISSION_TITLE.to_string()),
            options,
            details: Some(details),
        };
        if fit_permissions(self.state.permissions.iter_mut().chain([&mut wait])).is_err() {
            cancel_permission(
                wait.rpc_id,
                Some(&wait.title),
                "with more text than Farhelm holds for the requests waiting on the user",
                Some(SMALLER),
                out,
            );
            return;
        }
        self.state.next_permission += 1;
        // A request is also the agent's word on its call: the call's drawer
        // shows what it gave (cut to the transcript's bounds, as any update
        // is), and the call keeps the merged paths and body for the next
        // request. It keeps its own title, though, not the request's
        // ([`CallAction::title`]): a later request about the call then
        // shows the command again, as its title when it gives none and
        // ahead of its body when it repeats this one's summary or gives
        // another, and never shows this summary in the command's place.
        // Only a call no `tool_call` or `tool_call_update` has given a
        // non-empty title (one a request started, say) takes the request's
        // title as its own:
        // there is no title of the agent's for it to hide, and a later
        // request that gives none then still shows the name the agent gave.
        // Only a request that is held does this, so the ID named above is
        // the one `remember_call` mints now.
        let call = match (running, key) {
            (None, Some(key)) => {
                // A request about a call the transcript has not seen yet
                // starts its drawer when it brings anything to show in one
                // (a diff, a command, the paths it touches). Let start_tool
                // mint the ID so it can distinguish this first observation
                // from a repeated start (R-5B6V2).
                let index =
                    if params.tool_call.content.is_some() || params.tool_call.locations.is_some() {
                        self.start_tool(key, &params.tool_call, true, out)
                    } else {
                        self.remember_call(key, true)
                    };
                debug_assert_eq!(wait.tool_call.as_ref(), Some(&self.state.calls[index].id));
                Some(index)
            }
            (Some(index), _) => {
                let id = self.state.calls[index].id.clone();
                // Only what the request changes about the call: one that
                // repeats the call's title (the usual case) is no news for
                // its drawer. The comparison is with the call's own title,
                // so a request repeating an earlier request's summary sends
                // the drawer that summary again, which changes nothing it
                // shows.
                if let Some(update) =
                    drawer_update(id, &params.tool_call, Some(&base), &supplied, false)
                {
                    out.event(update);
                }
                Some(index)
            }
            (None, None) => None,
        };
        // After the match, not before: `start_tool` above keeps what the
        // request gave, its title included, as the new call's action, and
        // this replaces that with the merged action under the rule above.
        // Moved ahead of the start, it would be overwritten in turn.
        if let Some(call) = call {
            self.state.calls[call].command_output(&params.tool_call, true);
            let kept = CallAction::of(
                base.title
                    .clone()
                    .filter(|title| !title.is_empty())
                    .or_else(|| supplied.title.clone()),
                action.details.locations,
                action.details.body,
            );
            self.keep_action(call, Some(kept), false);
        }
        out.event(DirectAgentOutput::PermissionRequested(permission_request(
            &wait,
        )));
        self.state.permissions.push(wait);
    }

    /// A form the agent asks the user to fill in: hold it for the user, or
    /// answer it at once and say why.
    ///
    /// What it gets depends on what is wrong with it, in this order. A form
    /// that is not what ACP defines is an error. One that belongs to no turn
    /// the user can see is cancelled, like a permission request then. One
    /// Farhelm cannot show as the agent means it is declined, never cut or
    /// reworded into something it can: the user would answer another
    /// question than the agent asked. The notices name the reason and never
    /// the form's contents, since a declined one may ask for a secret.
    fn on_elicitation(
        &mut self,
        id: Value,
        line: &[u8],
        candidate: bool,
        now_ms: u64,
        out: &mut Effects,
    ) {
        let asked = match elicitation::read(line) {
            Ok(asked) => asked,
            Err(why) => {
                out.send(
                    OutboundKind::Protocol,
                    &json!({ "jsonrpc": "2.0", "id": id,
                             "error": { "code": INVALID_PARAMS,
                                        "message": format!("invalid params: {why}") } }),
                );
                let warning = "The agent asked for input in a way Farhelm doesn't support, so it was refused.";
                if candidate {
                    return self.candidate_warning(warning, now_ms, out);
                }
                out.notice(NoticeKind::Warning, warning.to_string());
                return;
            }
        };
        // Malformed forms get the protocol error above even during
        // setup. Only a valid form can be cancelled for being out
        // of turn, before checking whether we can show it (R-FW5K0).
        if candidate {
            refuse_form(&id, "cancel", OutboundKind::Protocol, out);
            return self.candidate_warning("The agent asked a question while the new conversation was being set up, so it was cancelled.", now_ms, out);
        }
        let turn = self.state.turn.as_ref();
        let out_of_scope = if let Phase::Failed { .. } = self.state.phase {
            Some("after its session failed to start")
        } else if self.state.phase == Phase::Clearing {
            Some("while the conversation was being cleared")
        } else if self.loading() {
            Some("while the conversation was being loaded")
        } else if self.state.phase != Phase::Ready {
            Some("while its session was starting")
        } else if asked.session_id.is_none() {
            Some("that doesn't belong to this conversation")
        } else if asked.session_id != self.state.session_id {
            Some("for another conversation")
        } else if turn.is_none() {
            Some("outside a turn")
        } else {
            None
        };
        if let Some(why) = out_of_scope {
            refuse_form(&id, "cancel", OutboundKind::Protocol, out);
            out.notice(
                NoticeKind::Warning,
                format!("The agent asked a question {why}, so it was cancelled."),
            );
            return;
        }
        let Some(turn) = turn else { return };
        if turn.cancel_sent {
            // The race of an ordinary interrupt, as for a permission request
            // the agent wrote before it read the cancel (`on_request`).
            refuse_form(&id, "cancel", OutboundKind::Protocol, out);
            return;
        }
        let turn = turn.turn;
        let decline = |why: &str, out: &mut Effects| {
            refuse_form(&id, "decline", OutboundKind::Protocol, out);
            out.notice(
                NoticeKind::Warning,
                format!("The agent asked a question {why}, so it was declined."),
            );
        };
        let fields = match asked.fields {
            Ok(fields) => fields,
            Err(why) => return decline(why, out),
        };
        self.request_observed(asked.tool_call_id.as_deref(), out);
        if self.state.questions.len() >= MAX_PENDING_QUESTIONS {
            return decline("while too many questions were waiting", out);
        }
        // Only a call the driver knows to be running now, under the ID the
        // stream gave it. A call the agent has not reported, or one lost with
        // some output, is no call a viewer could find (R-5B6V2).
        let tool_call = asked
            .tool_call_id
            .as_deref()
            .and_then(|raw| self.running_call(&tool_wire_id(raw)))
            .map(|index| self.state.calls[index].id.clone());
        let wait = QuestionWait {
            rpc_id: id.clone(),
            request_id: elicitation::mint_question_id(self.state.run_tag, self.state.next_question),
            turn,
            tool_call,
            message: asked.message,
            title: asked.title,
            description: asked.description,
            fields,
            requested_at_ms: out.event_time,
        };
        // Judged with the forms already waiting, whose budget it shares.
        self.state.questions.push(wait);
        if questions_fit(&self.state.questions).is_err() {
            self.state.questions.pop();
            return decline(
                "that is over Farhelm's size limit for waiting questions",
                out,
            );
        }
        self.state.next_question += 1;
        if let Some(wait) = self.state.questions.last() {
            out.event(DirectAgentOutput::QuestionRequested(wait.request()));
        }
    }

    /// `$/cancel_request`: the agent no longer wants an answer to a request
    /// of its own. Only a waiting form is taken back by it. ACP still
    /// expects that request to be answered, so it is, as cancelled; the
    /// notification itself never is.
    ///
    /// An ID nothing waits under says nothing: the user's answer won the
    /// race, or the request was one this driver does not hold. A permission
    /// request stays, as it always has: a cancel of the turn or its end is
    /// what settles it (R-HCKBW).
    fn on_cancel_request(&mut self, params: Option<&Value>, now_ms: u64, out: &mut Effects) {
        let Some(id) = params.and_then(|params| params.get("requestId")) else {
            return;
        };
        let waiting = &mut self.state.questions;
        let Some(index) = waiting.iter().position(|wait| wait.rpc_id == *id) else {
            return;
        };
        let wait = waiting.remove(index);
        refuse_form(&wait.rpc_id, "cancel", OutboundKind::Protocol, out);
        out.event(wait.resolved(QuestionOutcome::Withdrawn, out.event_time));
        self.send_queued(now_ms, out);
    }

    /// The user's answer to a waiting form: sent once, to the request it was
    /// asked under, and the form is gone. A form is judged by what was kept
    /// of it, never by what the viewer sent along, so a viewer that showed
    /// something else cannot have it accepted.
    ///
    /// The `Err` is the viewer's to show beside the form it still has. It
    /// repeats nothing the user typed (R-FW5K0).
    fn respond_question(
        &mut self,
        request_id: &str,
        action: QuestionAction,
        content: Vec<QuestionAnswer>,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        const GONE: &str = "This question is no longer waiting for an answer.";
        let waiting = &mut self.state.questions;
        let index = waiting
            .iter()
            .position(|wait| wait.request_id == request_id)
            .ok_or(GONE)?;
        let outcome = match action {
            QuestionAction::Submit => {
                let wait = &waiting[index];
                wait.request()
                    .check_answers(&content)
                    .map_err(|problem| problem.to_string())?;
                let answer = wait.content(&content).ok_or(GONE)?;
                out.send(
                    OutboundKind::QuestionResponse,
                    &json!({ "jsonrpc": "2.0", "id": wait.rpc_id,
                             "result": { "action": "accept", "content": answer } }),
                );
                wait.answered(content)
            }
            QuestionAction::Decline => {
                let rpc_id = &waiting[index].rpc_id;
                refuse_form(rpc_id, "decline", OutboundKind::QuestionResponse, out);
                QuestionOutcome::Declined
            }
            QuestionAction::Cancel => {
                let rpc_id = &waiting[index].rpc_id;
                refuse_form(rpc_id, "cancel", OutboundKind::QuestionResponse, out);
                QuestionOutcome::Cancelled
            }
        };
        let wait = waiting.remove(index);
        out.event(wait.resolved(outcome, out.event_time));
        // Prompts the form held go now, after the answer, unless something
        // else still waits on the user.
        self.send_queued(now_ms, out);
        Ok(())
    }

    /// Refuse a mode or setting change while a form waits for the user.
    ///
    /// A change can make the agent drop what it was doing, and the form
    /// would then stay on screen with nobody left to read its answer. The
    /// user can answer, decline or cancel it first, so nothing is lost by waiting.
    fn refuse_while_asking(&self) -> Result<(), String> {
        if self.state.questions.is_empty() {
            Ok(())
        } else {
            Err("The agent is waiting for an answer to its question. \
                 Answer, decline or cancel it before changing this setting."
                .to_string())
        }
    }

    /// A usage-only publication replaces all metadata on older viewers
    /// too. Skip it if a live replacement could trim their commands.
    /// Keep the reading for a later settings refresh with room for it.
    fn set_context(&mut self, context: Option<ContextUsage>, out: &mut Effects) {
        if self.state.meta.context != context {
            self.state.meta.context = context;
            if context_fits(&self.state.meta) {
                out.event(DirectAgentOutput::SessionMetaUpdated(
                    self.state.meta.clone(),
                ));
            }
        }
    }

    fn on_update(
        &mut self,
        session_id: Option<&str>,
        update: Value,
        plan: &LaunchPlan,
        out: &mut Effects,
    ) {
        let kind = update
            .get("sessionUpdate")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        match kind.as_str() {
            "agent_message_chunk" | "agent_thought_chunk" | "user_message_chunk" => {
                let text = update.get("content").and_then(content_text);
                match (kind.as_str(), text) {
                    (role @ ("agent_message_chunk" | "agent_thought_chunk"), Some(text)) => {
                        // ACP gives a chunk no message ID. The journal counts
                        // every line exactly once, including across adoption
                        // and gaps. Reserve the first two transcript budgets
                        // for unkeyed history a prior supervisor left behind.
                        let number = u128::from(self.line_end)
                            + 2 * super::transcript::TRANSCRIPT_EVENTS as u128;
                        let event = super::transcript::append_text(
                            self.state.run_tag,
                            number,
                            role == "agent_thought_chunk",
                            text,
                            out.event_time,
                            out.previous_text.take(),
                        );
                        out.event(event);
                    }
                    // Outside a load the viewer would mistake an echo for a
                    // prompt it sent and wait for a turn that never starts.
                    // An unreadable block can't stand in for a prompt even
                    // during replay (R-6A50T, R-GB1W8).
                    ("user_message_chunk", Some(text)) if self.loading() => {
                        out.event(DirectAgentOutput::UserPrompt {
                            synthetic: false,
                            text,
                            attachments: Vec::new(),
                            recordings: Vec::new(),
                            // The agent never saw the prompt's ID, so its
                            // history can't name it.
                            prompt_id: None,
                        })
                    }
                    ("user_message_chunk", Some(_)) => self.unhandled("user_message_chunk", out),
                    ("user_message_chunk", None) => {
                        self.unhandled("user_message_chunk content", out)
                    }
                    (_, None) => {
                        // Leave a mark at every gap in the reply. A single
                        // compatibility notice would hide later omissions.
                        let message = match update["content"]["type"].as_str() {
                            Some("image") => "The agent sent an image that Farhelm can't show.",
                            Some("audio") => "The agent sent audio that Farhelm can't show.",
                            Some("resource" | "resource_link") => {
                                "The agent sent a resource that Farhelm can't show."
                            }
                            _ => "The agent sent content that Farhelm can't show.",
                        };
                        out.notice(NoticeKind::Info, message.to_string());
                    }
                    _ => {}
                }
            }
            "tool_call" | "tool_call_update" => {
                let fields = ToolCallFields::read(update);
                let Some(key) = fields.tool_call_id.as_deref().map(tool_wire_id) else {
                    // It says what some call does, and not which, so a drawer
                    // of its own could show a running call twice and a
                    // guess could change the wrong one. Every call it may
                    // have been about is one a request could then show
                    // wrongly (R-2G0T3).
                    self.lose_kept_actions();
                    self.unhandled(&format!("{kind} without a readable ID"), out);
                    return;
                };
                if kind == "tool_call" {
                    self.start_tool(key, &fields, false, out);
                } else {
                    self.update_tool(&key, fields, out);
                }
                // A failed run's process may live on and keep reporting, and
                // nothing but its exit would then end a call opened here.
                // Its session is over all the same, so no call of it may
                // read as running (R-MG4R6).
                if matches!(self.state.phase, Phase::Failed { .. }) {
                    self.settle_calls(out);
                }
            }
            "plan" => {
                let entries = update
                    .get("entries")
                    .and_then(Value::as_array)
                    .map(|entries| plan_entries(entries))
                    .unwrap_or_default();
                self.state.plan = entries.clone();
                out.event(DirectAgentOutput::PlanUpdated { entries });
            }
            "available_commands_update" => {
                self.state.meta.commands = update
                    .get("availableCommands")
                    .and_then(Value::as_array)
                    .map(|commands| commands_of(commands))
                    .unwrap_or_default();
                out.event(DirectAgentOutput::SessionMetaUpdated(
                    self.state.meta.clone(),
                ));
            }
            // Dual-emitting agents may disagree across the two APIs.
            // The config option is authoritative.
            "current_mode_update" => {}
            // A historical choice says nothing about what's offered now.
            // Only the load answer can supply the opening menu.
            "config_option_update" if self.loading() => {}
            "config_option_update" => {
                if let Some(options) = update.get("configOptions").and_then(Value::as_array) {
                    self.reported_config_options(options, plan, out);
                    out.event(DirectAgentOutput::SessionMetaUpdated(
                        self.state.meta.clone(),
                    ));
                }
            }
            // Unlike other updates, usage must name this conversation.
            // The old conversation stays live during background setup.
            // Exclude load history and launch configuration.
            "usage_update" => {
                if (self.state.phase == Phase::Ready || self.state.clear.is_some())
                    && session_id.is_some()
                    && session_id == self.state.session_id.as_deref()
                    && let Some(context) = context_usage(&update)
                {
                    self.set_context(Some(context), out);
                }
            }
            // Farhelm keeps its own session titles and activity times.
            // https://agentclientprotocol.com/protocol/v1/session-list
            "session_info_update" => {}
            other => {
                let other = if other.is_empty() { "update" } else { other };
                // Checkpoints also store private diagnostic keys here.
                // They contain spaces, unlike ACP identifiers. An agent
                // sending one as an update mustn't spend its real notice.
                if other.contains(' ') {
                    self.unhandled(&format!("update {other}"), out);
                } else {
                    self.unhandled(other, out);
                }
            }
        }
    }

    /// A wrapper can print a banner before the agent answers initialize.
    /// Show it with the other startup output. A line that looks like a
    /// message can mean something was lost even then, so keep its warning
    /// visible after startup (R-GB1W8).
    ///
    /// Where the agent may ask forms, a line that looks like a message is
    /// not quoted, since it may hold a form, and what a form says stays out of
    /// warnings (R-FW5K0). A damaged form is normally lost output and never
    /// comes here ([`DirectAgentDriver::on_line`]), but one inside a list, one
    /// on stdout's unfinished last line or one whose ID follows its payload
    /// does.
    fn noise(&mut self, line: &[u8], out: &mut Effects) {
        if line.iter().all(u8::is_ascii_whitespace) {
            return;
        }
        self.state.noise_lines = self.state.noise_lines.saturating_add(1);
        if self.state.noise_lines > NOISE_NOTICES {
            return;
        }
        let message_like = matches!(line.trim_ascii_start().first(), Some(b'{' | b'['));
        let excerpt = || clamp_text(&String::from_utf8_lossy(line), 240);
        if self.state.phase == Phase::Initializing && !message_like {
            out.notice(NoticeKind::CheckoutPrep, excerpt());
        } else if self.state.forms_offered && message_like {
            out.notice(
                NoticeKind::Warning,
                "Ignored an unreadable line of output from the agent.".to_string(),
            );
        } else {
            out.notice(
                NoticeKind::Warning,
                format!("Ignored unexpected output from the agent: {}", excerpt()),
            );
        }
    }

    /// Remember each distinct kind for debugging, but show each explanation
    /// only once. Derive both decisions from the same checkpointed list so
    /// adoption doesn't repeat the notices (R-GB1W8).
    fn unhandled(&mut self, kind: &str, out: &mut Effects) {
        let kind = clamp_text(kind, MAX_UNHANDLED_KIND_BYTES);
        let seen = &mut self.state.unhandled;
        if seen.contains(&kind) {
            return;
        }
        let first = unhandled_notice(&kind).filter(|message| {
            !seen
                .iter()
                .any(|old| unhandled_notice(old) == Some(*message))
        });
        if seen.len() >= MAX_UNHANDLED_KINDS {
            // A full checkpoint, even from an older build, has many
            // generic kinds. Trade one for a missing explanation. The
            // list stays full, so the displaced kind can't be logged again.
            let generic = unhandled_notice("message");
            if first.is_none() || first == generic {
                return;
            }
            let Some(slot) = seen.iter().position(|old| unhandled_notice(old) == generic) else {
                return;
            };
            seen.swap_remove(slot);
        }
        tracing::debug!(kind = unhandled_log_label(&kind), "Unhandled ACP update");
        if let Some(message) = first {
            out.notice(NoticeKind::Info, message.to_string());
        }
        seen.push(kind);
    }

    // ---- Tool calls -----------------------------------------------------------
    //
    // One call is everything the agent reports about one call instance: from
    // the `tool_call` that starts it, under the agent's tool call ID, to the
    // status that ends it (or its turn's end, `end_turn`, or lost output,
    // `lose_tool_state`). The agent's ID is only a label it may use again
    // once the call ended, and a Restart's agent may number its calls as the
    // earlier run's did, so the stream ID is minted per instance
    // ([`mint_call_id`]) and never reused (R-5B6V2).
    // `calls` maps the agent's ID (as `tool_wire_id` keys it, so two of its
    // IDs never share an entry) to the instance it names now. A call's
    // updates, its ending and a permission request about it then reach that
    // call's drawers and no other call's, even when it carries over into a
    // later turn beside newer calls (R-S4ME6), and after a supervisor
    // restart, since `calls` is checkpointed.
    //
    // NOTE: Name a call by its index in `calls`, never by its stream ID. An
    // adopted checkpoint can hold two calls with one ID ([`mint_call_id`]),
    // and finding a kept action by ID would then offer one call's action for
    // approval in the other's place (R-2G0T3). An index is good only until an
    // entry is removed: [`AcpDriver::remember_call`] may evict one.

    /// The index of the newest call remembered under `key`, running or ended.
    fn newest_call(&self, key: &str) -> Option<usize> {
        self.state.calls.iter().rposition(|call| call.key == key)
    }

    /// The index of the call running under `key`, if one is.
    fn running_call(&self, key: &str) -> Option<usize> {
        self.newest_call(key)
            .filter(|&index| self.state.calls[index].running)
    }

    /// Mint a stream ID for a new call under `key` and remember it, running
    /// or already ended. Returns its index.
    ///
    /// The list keeps [`MAX_OPEN_TOOLS`] entries. Past that, the oldest
    /// ended one goes first, so remembering ended calls (for their late
    /// updates) never costs a running call its place; only when every entry
    /// runs does the oldest running one go, as the running list's oldest
    /// did before format 3. A call forgotten that way is not reported
    /// cancelled when its turn ends, and its later messages show nowhere.
    ///
    /// In a live conversation ([`AcpDriver::conversation_live`]) it is also
    /// recorded as lost ([`AcpState::tool_state_lost`], R-2G0T3), silently.
    /// A request about it would otherwise pass for one about a new call, and
    /// show only what the request itself says. The calls still remembered
    /// keep their actions, since nothing about them was lost.
    ///
    /// Forgetting an ended call records nothing, also when Farhelm ended it
    /// ([`CallRef::ended_by_agent`]): a request about that one then passes for
    /// one about a new call (R-2G0T3's accepted gap). Guarding against it
    /// would refuse requests all through a long conversation.
    fn remember_call(&mut self, key: String, running: bool) -> usize {
        let id = mint_call_id(self.state.run_tag, self.state.next_call);
        // Never wraps, which would mint an ID viewers saw: restore bounds
        // the count well below the top ([`MAX_NEXT_CALL`]).
        self.state.next_call = self.state.next_call.saturating_add(1);
        if self.state.calls.len() >= MAX_OPEN_TOOLS {
            let evict = self
                .state
                .calls
                .iter()
                .position(|call| !call.running)
                .unwrap_or(0);
            let evicted = self.state.calls.remove(evict);
            if evicted.is_some_and(|call| call.running) && self.conversation_live() {
                self.mark_tool_loss(ToolStateLoss::EvictedRunning);
            }
        }
        self.state.calls.push_back(CallRef {
            is_execute: false,
            cleaned_content: false,
            key,
            id,
            running,
            ended_by_agent: false,
            action: None,
            unshowable: false,
        });
        self.state.calls.len() - 1
    }

    /// Show a call the agent started (`tool_call`), or the call a permission
    /// request brought with its content or paths. `key` is the agent's ID for
    /// it, as [`tool_wire_id`] fits it.
    ///
    /// A start under the ID of a call still running is that call again, not
    /// a second one, and keeps its stream ID: the agent cannot tell two
    /// running calls with one ID apart in its updates either, so there is
    /// nothing to keep apart. Any other start is a new call with a new
    /// stream ID, even under an ID an ended call used. A start that already
    /// carries an ending (a call reported only once it is done) ends the
    /// call, which then no longer runs: kept as running, a call reported
    /// again as done would have the ending it was given replaced with
    /// "cancelled" when its turn ends.
    ///
    /// A new call's start describes it afresh: a title, paths or content it
    /// leaves out are empty. A repeated start is an update to its call: what
    /// it leaves out stays as last reported, both in the action kept for
    /// later permission requests and in this event. A start carries its call
    /// whole, so a field left out of it reads as empty, where one left out
    /// of an update reads as unchanged. Had the kept action been emptied the
    /// same way, a request giving only a summary could be allowed without
    /// the command it hides (R-2G0T3). For a call whose action was not kept,
    /// a sparse repeat makes it no better known ([`CallAction::merged`]);
    /// this event then carries only what the repeat gives. The kind is the
    /// exception: the display kind is per message, so a repeat without one shows as
    /// [`ToolKind::Other`].
    ///
    /// Only a first report of a running call establishes its start time.
    /// Repeating a start must never replace an unknown or trimmed start,
    /// but it can supply the first finish. A single report of a completed
    /// call gives neither endpoint of a measurable span (R-MG4R6).
    ///
    /// Returns the call's index.
    fn start_tool(
        &mut self,
        key: String,
        fields: &ToolCallFields,
        permission: bool,
        out: &mut Effects,
    ) -> usize {
        let outcome = tool_outcome(fields.status.as_deref());
        let running = self.running_call(&key);
        let repeated = running.is_some();
        let base = match running {
            Some(index) => self.state.calls[index].action.clone(),
            None => Some(CallAction::default()),
        };
        let index = running.unwrap_or_else(|| self.remember_call(key, outcome.is_none()));
        let call = &mut self.state.calls[index];
        call.running = outcome.is_none();
        call.ended_by_agent = outcome.is_some();
        self.note_report(index, base.as_ref(), fields);
        // Not read back from the call: a repeat that also ends it has just
        // cleared the action there, and this event still needs it.
        let known = base.unwrap_or_default();
        let id = self.state.calls[index].id.clone();
        let clean = self.state.calls[index].command_output(fields, permission);
        let (body, diff_totals, omitted_parts) = match &fields.content {
            Some(content) => tool_body(content, clean),
            None => fit_drawer(known.details.body(), clean, 0, false),
        };
        out.event(DirectAgentOutput::ToolCallStarted {
            diff_totals,
            omitted_parts,
            started_at_ms: out.event_time.filter(|_| !repeated && outcome.is_none()),
            id: id.clone(),
            kind: tool_kind(fields.kind.as_deref()),
            title: clamp_label(
                fields
                    .title
                    .as_deref()
                    .or(known.title.as_deref())
                    .unwrap_or(""),
            ),
            locations: match &fields.locations {
                Some(locations) => tool_locations(locations),
                None => fit_locations(known.details.locations()),
            },
            body,
        });
        if let Some(outcome) = outcome {
            out.event(DirectAgentOutput::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                id,
                finished_at_ms: out.event_time.filter(|_| repeated),
                outcome,
                body: None,
            });
        }
        index
    }

    /// Apply a `tool_call_update` to the newest call under its ID (`key`, as
    /// [`tool_wire_id`] fits it), running or ended: an ending stops it
    /// running; anything else changes what it shows. An update for a call
    /// this run does not remember (forgotten past [`MAX_OPEN_TOOLS`], ended
    /// before a format 1 or 2 checkpoint was adopted, or replayed by a
    /// `session/load` that has finished,
    /// [`AcpDriver::forget_replayed_calls`]) goes nowhere: no drawer is
    /// known to be its call, and sending it under another call's ID is
    /// what R-5B6V2 rules out.
    ///
    /// The call's kept action takes what the update gives in place of what
    /// it had, field by field, as a later permission request about the call
    /// does; an update that gives none of them leaves it be. One that gives
    /// a field Farhelm cannot read leaves the call keeping no action, even
    /// when that is all it gives.
    fn update_tool(&mut self, key: &str, fields: ToolCallFields, out: &mut Effects) {
        let outcome = tool_outcome(fields.status.as_deref());
        let Some(index) = self.newest_call(key) else {
            return;
        };
        let call = &mut self.state.calls[index];
        let was_running = call.running;
        let clean = call.command_output(&fields, false);
        if outcome.is_some() {
            call.running = false;
            // Also for a call that had ended here: the agent is done with it.
            call.ended_by_agent = true;
        }
        let id = call.id.clone();
        match outcome {
            Some(outcome) => {
                let (body, diff_totals, omitted_parts) =
                    updated_body(fields.content.as_deref(), clean);
                self.keep_action(index, None, false);
                // A late report can still carry content for the drawer,
                // but cannot date the call's end a second time.
                out.event(DirectAgentOutput::ToolCallFinished {
                    exit_code: None,
                    diff_totals,
                    omitted_parts,
                    id,
                    outcome,
                    body,
                    finished_at_ms: out.event_time.filter(|_| was_running),
                });
            }
            None => {
                if fields.malformed
                    || fields.title.is_some()
                    || fields.locations.is_some()
                    || fields.content.is_some()
                {
                    let base = self.state.calls[index].action.clone();
                    self.note_report(index, base.as_ref(), &fields);
                }
                if let Some(update) = drawer_update(id, &fields, None, &Supplied::NOTHING, clean) {
                    out.event(update);
                }
            }
        }
    }

    /// Take what one agent message (a new call's start over an empty action,
    /// a repeated start or an update over what the call kept) gave about the
    /// call at `index` as the action it keeps ([`AcpDriver::keep_action`]). A message
    /// holding something the stream cannot carry leaves the call keeping
    /// nothing and marked [`CallRef::unshowable`]. Only a message giving the
    /// call's whole action again clears the mark: until then its action is
    /// unknown because of what could not be shown, even once a later
    /// message has replaced that part.
    fn note_report(&mut self, index: usize, base: Option<&CallAction>, fields: &ToolCallFields) {
        match Supplied::of(fields) {
            None => self.keep_action(index, None, true),
            Some(supplied) => {
                let action = CallAction::merged(base, &supplied);
                let unshowable = action.is_none() && self.state.calls[index].unshowable;
                self.keep_action(index, action, unshowable);
            }
        }
    }

    /// Have the call at `index` keep `action` as what it
    /// does, or keep nothing. Only a running call keeps one (a request
    /// about an ended call's agent ID names a new call or is refused,
    /// [`CallRef::ended_by_agent`]), and only within one request's worth and,
    /// with every other call's, [`MAX_RETAINED_ACTION_BYTES`]; past either
    /// it keeps nothing, so a later request about it is answered
    /// cancelled. `unshowable` is
    /// why it keeps nothing ([`CallRef::unshowable`]); a call that keeps an
    /// action, or no longer runs, is never marked.
    fn keep_action(&mut self, index: usize, action: Option<CallAction>, unshowable: bool) {
        let others = self
            .state
            .calls
            .iter()
            .enumerate()
            .filter(|&(other, _)| other != index)
            .filter_map(|(_, call)| call.action.as_ref())
            .fold(0usize, |sum, action| sum.saturating_add(action.bytes));
        let call = &mut self.state.calls[index];
        call.action = action.filter(|action| {
            call.running
                && action.bytes <= MAX_PENDING_PERMISSION_BYTES
                && others.saturating_add(action.bytes) <= MAX_RETAINED_ACTION_BYTES
        });
        call.unshowable = unshowable && call.running && call.action.is_none();
    }

    /// Leave no call running once the run is over: the agent ended, its
    /// protocol was lost, or the run failed ([`Self::on_end`],
    /// [`Self::fail`]). A call an agent still reports after its run failed
    /// is settled as it is reported ([`Self::on_update`]). Whether a turn is
    /// open makes no difference, since an agent may start a call between
    /// turns (R-MG4R6).
    ///
    /// Calls a `session/load` replayed are the exception. When the load is
    /// given up in the same step ([`Self::abandon_load`]), the transcript
    /// that comes back holds none of them, so they are forgotten without an
    /// ending: one would name a call viewers don't have (R-A6JEC). What that
    /// transcript itself left running, the runtime closes as it puts it back
    /// ([`Rehydrate::Failed`]).
    fn settle_calls(&mut self, out: &mut Effects) {
        if out.rehydrate == Some(Rehydrate::Failed) {
            self.state.calls.clear();
        } else {
            self.cancel_running_calls(out);
        }
    }

    /// Report every running call cancelled and stop treating it as running,
    /// for calls whose ending was not seen: their turn ended, the run is over
    /// ([`Self::settle_calls`]), or output that may have held it was lost.
    ///
    /// The finish carries no time, since nobody observed one (R-MG4R6). The
    /// call stays remembered as ended, so an ending the agent reports later
    /// still reaches its drawer, and a start under its agent ID is a new
    /// call (R-5B6V2). What it does is dropped, so it counts as ended by
    /// Farhelm until then, and a request about it is refused
    /// ([`CallRef::ended_by_agent`], R-2G0T3).
    fn cancel_running_calls(&mut self, out: &mut Effects) {
        for call in self.state.calls.iter_mut().filter(|call| call.running) {
            call.running = false;
            call.action = None;
            call.unshowable = false;
            out.event(DirectAgentOutput::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                id: call.id.clone(),
                finished_at_ms: None,
                outcome: ToolOutcome::Cancelled,
                body: None,
            });
        }
    }

    /// Output was lost, or may have been, so nothing known about the agent's
    /// tool calls can be relied on any more: a running one may have changed
    /// what it does, or ended and given its ID to another, and others may
    /// have started. Drop the running ones with their kept actions, and
    /// refuse requests about calls the agent does not start from here on
    /// ([`AcpState::tool_state_lost`], R-2G0T3).
    ///
    /// Keeping such a call running without its action would refuse requests
    /// about it too, but a new call under the same agent ID would then take
    /// its stream ID and drawer (R-5B6V2).
    fn lose_tool_state(&mut self, out: &mut Effects) {
        self.cancel_running_calls(out);
        self.mark_tool_loss(ToolStateLoss::Gap);
    }

    /// Farhelm had to ignore a message that may have been about a tool call,
    /// and cannot say which ([`ToolStateLoss::DroppedNotification`] lists
    /// them). In a live conversation ([`AcpDriver::conversation_live`]), it
    /// may have started a call or changed what a running one does, so no
    /// running call's kept action can be trusted, and requests about calls
    /// the agent does not start from here on are refused
    /// ([`AcpState::tool_state_lost`], R-2G0T3). Outside one this does
    /// nothing.
    ///
    /// Unlike after lost output ([`AcpDriver::lose_tool_state`]) the running
    /// calls stay running: only one message is missing, so what the agent
    /// says of them next still reaches their drawers, and an update giving a
    /// call's whole action makes it one that can be asked about again.
    /// Nothing else the driver waits on is settled here either, so a start
    /// or a clear goes on: every message that ends up here either is taken
    /// not to have been an answer or a request, or shows no sign of having been
    /// a protocol message at all. One that may have been either is lost output
    /// ([`DirectAgentDriver::on_gap`]). The exception is stdout's unfinished
    /// last line, which may have been an answer: the agent's exit, or the
    /// error for a closed stdout, settles what waits for it.
    fn lose_kept_actions(&mut self) {
        if !self.conversation_live() {
            return;
        }
        for call in self.state.calls.iter_mut().filter(|call| call.running) {
            call.action = None;
            call.unshowable = false;
        }
        self.mark_tool_loss(ToolStateLoss::DroppedNotification);
    }

    /// Forget every call a finished `session/load` replayed, so that
    /// nothing of the earlier run's calls reaches this run's requests,
    /// starts or updates (R-A6JEC, R-2G0T3, R-5B6V2); returns the endings
    /// to report for the ones the replay left running.
    ///
    /// The replay is the conversation's history as the earlier run left
    /// it, and that run's process is gone: a call it shows without an
    /// ending (one the earlier run was stopped in the middle of, say) runs
    /// nowhere. The agent may number this run's calls as it numbered the
    /// earlier run's, so a replayed call kept as running would be this
    /// run's call under its agent ID: a permission request reusing the ID
    /// before this run's `tool_call` would take the replayed call's
    /// command, paths and diff in place of those it left out and show them
    /// for the user to allow, and a start under it would join the replayed
    /// call's drawer. Forgotten, the ID names a new call, whose action is
    /// only what this run's agent says of it. A replayed call that ended is
    /// forgotten too, so a later update under its ID goes nowhere rather
    /// than rewriting the earlier run's drawer. The ones left running are
    /// reported cancelled, as a turn's end reports its running calls, so no
    /// drawer stays drawn running. The count of minted IDs is untouched, so
    /// no ID is minted twice.
    ///
    /// Every call remembered when the load is answered is a replayed one:
    /// no turn runs before the session opens, the calls and requests held
    /// when the load was sent were dropped then
    /// ([`AcpDriver::withdraw_before_load`]), and a request asked during the
    /// replay is refused ([`AcpDriver::on_request`]).
    /// The exception is a state an older supervisor saved during the replay,
    /// which can hold a request asked then: it keeps the action it was asked
    /// with, while its call is forgotten like the rest.
    fn forget_replayed_calls(&mut self) -> Vec<DirectAgentOutput> {
        std::mem::take(&mut self.state.calls)
            .into_iter()
            .filter(|call| call.running)
            .map(|call| DirectAgentOutput::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                finished_at_ms: None,
                id: call.id,
                outcome: ToolOutcome::Cancelled,
                body: None,
            })
            .collect()
    }
}

/// What the start of a line that is not whole JSON still shows of a JSON-RPC
/// message: which of its members can be read ahead of the first `params`,
/// `result` or `error`. The line was dropped for its length (so only its
/// first bytes are here, cut anywhere) or is damaged.
///
/// Damage and size usually come from the payload. Even if the ID follows
/// it, the method alone can tell us the agent expects an answer (R-2G0T3).
#[derive(Default)]
struct Envelope {
    /// A member name was read, whatever it was.
    named: bool,
    /// The line opens with a quoted member name that cannot be read.
    first_name_damaged: bool,
    jsonrpc: bool,
    method: bool,
    request_method: bool,
    /// A raw method could not be borrowed. On the retry skip its value
    /// the same way we skip the other fields.
    skip_method: bool,
    /// Only the retry needs to know whether another method might have
    /// named a request.
    repeated_method: bool,
    id: bool,
    /// `params`, `result` or `error` was reached, where the walk stops.
    payload: bool,
}

impl<'de> Visitor<'de> for &mut Envelope {
    type Value = ();
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a JSON-RPC message")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(key) = map.next_key::<String>()? {
            self.named = true;
            match key.as_str() {
                "params" | "result" | "error" => {
                    self.payload = true;
                    return Ok(());
                }
                "jsonrpc" => self.jsonrpc = true,
                "method" if !self.skip_method => {
                    self.method = true;
                    let raw = map
                        .next_value::<&serde_json::value::RawValue>()
                        .inspect_err(|_| self.skip_method = true)?;
                    self.request_method |= is_request_method(raw.get());
                    continue;
                }
                "method" => {
                    self.repeated_method |= self.method;
                    self.method = true;
                }
                "id" => self.id = true,
                _ => {}
            }
            map.next_value::<IgnoredAny>()?;
        }
        Ok(())
    }
}

/// Only the two question methods rule out a notification on their own.
/// A method might be a huge string or even an object. Decode a string
/// only if it fits the longer name with each ASCII byte escaped as
/// `\uXXXX`, plus the quotes. A lone surrogate cannot match either name.
fn is_request_method(raw: &str) -> bool {
    const PERMISSION: &str = "session/request_permission";
    raw.len() <= 2 + 6 * PERMISSION.len()
        && raw.starts_with('"')
        && serde_json::from_str::<String>(raw)
            .is_ok_and(|name| matches!(name.as_str(), PERMISSION | "elicitation/create"))
}

impl Envelope {
    /// Walk the members of the object `line` starts as until its payload.
    /// serde reports where the line is cut off or damaged as an error, which
    /// is expected and ignored: what was read before it is all this needs.
    fn read(line: &[u8]) -> Self {
        let mut envelope = Envelope::default();
        let mut reader = serde_json::Deserializer::from_slice(line);
        let _ = reader.deserialize_map(&mut envelope);
        if envelope.skip_method {
            // RawValue requires UTF-8, but IgnoredAny can skip a string
            // with bad bytes and still reach the payload. Keep treating
            // such updates as notifications. Broken syntax stops both
            // reads before the payload and still counts as lost output.
            envelope = Self {
                skip_method: true,
                ..Self::default()
            };
            let _ = serde_json::Deserializer::from_slice(line).deserialize_map(&mut envelope);
            if envelope.payload && !envelope.id && envelope.repeated_method {
                // A second method could name a request even though one
                // was unreadable. Only for that case, pay for a lossy
                // copy of the bounded line. A replacement character
                // cannot form either ASCII method name. Keep all other
                // facts from the original bytes, in particular whether
                // we could read the keys up to the payload.
                let text = String::from_utf8_lossy(line);
                let mut methods = Self::default();
                let _ = serde_json::Deserializer::from_str(&text).deserialize_map(&mut methods);
                envelope.request_method = methods.request_method;
            }
        }
        envelope.first_name_damaged = !envelope.named
            && line
                .trim_ascii_start()
                .strip_prefix(b"{")
                .is_some_and(|members| members.trim_ascii_start().starts_with(b"\""));
        envelope
    }

    /// A damaged update must not fail every load that replays it. Count a
    /// method without an ID ahead of the payload as a notification, except
    /// for permission and form requests whose ID can follow it (R-2G0T3).
    /// Other requests with the ID last still look like notifications and
    /// get no answer, so the agent may wait for one indefinitely.
    ///
    /// A second message on the same line could be a request too. Look
    /// for trailing data only after a whole object in the bytes we kept.
    /// `IgnoredAny` can skip a lone surrogate in a diff, so we can still
    /// tell where that update ends even though we couldn't decode it.
    fn is_notification(&self, line: &[u8]) -> bool {
        if !self.payload || !self.method || self.id || self.request_method {
            return false;
        }
        let mut reader = serde_json::Deserializer::from_slice(line);
        IgnoredAny::deserialize(&mut reader).is_err() || reader.end().is_ok()
    }

    /// Whether the line could have been a protocol message at all: one of
    /// the names a JSON-RPC message starts with was read, or the first name
    /// is itself damaged and may have been one.
    ///
    /// This keeps a wrapper's `{ welcome to the build host`, or its log line
    /// cut short, from counting as an answer that never came, which would
    /// fail every start on that host. A stray line that does open with one of
    /// these names (`{"id": 1},` from a list printed over several lines)
    /// cannot be told apart and counts as a message.
    fn could_be_message(&self) -> bool {
        self.first_name_damaged || self.jsonrpc || self.method || self.id || self.payload
    }
}

/// Whether `head`, the first bytes of a stdout line dropped for its length,
/// shows a notification ([`Envelope::is_notification`]).
fn is_notification_head(head: &[u8]) -> bool {
    Envelope::read(head).is_notification(head)
}

impl AcpDriver {
    /// A gap belongs to the conversation whose mode the user saw.
    fn lose_mode_evidence(&mut self, plan: &LaunchPlan, reported: Option<&str>) {
        self.state
            .with_settings(|settings| settings.lose_mode_evidence(self.adapter, plan, reported));
    }
}

impl ConversationSettings {
    /// Preserve any disclosure already due before discarding the menu.
    /// A malformed menu can still announce a switch. A gap supplies
    /// no ID, so retain the previous comparison.
    fn lose_mode_evidence(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        plan: &LaunchPlan,
        reported: Option<&str>,
    ) {
        if self.valid {
            let menu = self.menu(adapter);
            self.changed = match (reported, menu.restore_mode(plan)) {
                (Some(current), Some(target)) => current != target,
                _ => menu.needs_restoration(plan),
            };
            self.lost = true;
            self.valid = false;
        }
    }
}

impl Menu<'_> {
    /// Guarded setup selects an asking mode. With the launch bypass,
    /// the agent itself chooses the initial mode of a new conversation.
    fn restore_mode(&self, plan: &LaunchPlan) -> Option<String> {
        if plan.guarded {
            self.adapter.guarded_mode(self.modes)
        } else {
            self.opening.map(str::to_owned)
        }
    }

    /// Reports can change the mode without a local pick. Conversely, a
    /// pick back to the launch mode makes an ordinary clear sufficient.
    fn needs_restoration(&self, plan: &LaunchPlan) -> bool {
        if self.valid
            && let Some(target) = self.restore_mode(plan)
        {
            return self.current_mode != Some(target.as_str());
        }
        self.changed
    }
}

impl AcpDriver {
    /// Even an identical pair is a new decision. After a gap the store
    /// can hold a later choice than the one the driver recovered.
    fn accept_pair(&mut self, pair: SavedChoices) {
        self.state.persisted_overrides = Some(pair);
        self.state.accepted_at = self.line_end;
    }

    /// The checkpoint holds the previous pair until setup finishes normally.
    fn saved_pair(&self) -> Option<DirectConfigOverrides> {
        let pair = self.state.persisted_overrides.as_ref()?;
        Some(DirectConfigOverrides {
            accepted_at: self.state.accepted_at,
            model: pair.model.clone(),
            effort: pair.effort.clone(),
        })
    }
}

impl DirectAgentDriver for AcpDriver {
    fn prepare_restart(&mut self, has_conversation: bool, interrupted_load: Option<String>) {
        // A prior resume can itself have produced conversation content
        // before readiness. Keep the interruption warning independent of
        // whether a subsequent empty load warrants a notice.
        self.state.replay_policy = if has_conversation {
            ReplayPolicy::Ordinary
        } else if interrupted_load.is_some() {
            ReplayPolicy::Interrupted
        } else {
            ReplayPolicy::PreferLoad
        };
        self.state.interrupted_load = interrupted_load;
    }

    fn interrupted_load(&self) -> Option<&str> {
        self.state.interrupted_load.as_deref()
    }

    fn keep_replay_notice(&self, text: &str) -> bool {
        // Clearing unhandled would log the same kind twice (R-GB1W8).
        // Keep only explanations the same record would suppress later.
        self.state.replay_policy == ReplayPolicy::Refused
            && self
                .state
                .unhandled
                .iter()
                .any(|kind| unhandled_notice(kind) == Some(text))
    }

    fn config_accepted_at(&self) -> u64 {
        self.state.accepted_at
    }

    fn settled_config_overrides(&self) -> Option<DirectConfigOverrides> {
        // DriverPhase::Ready includes Clearing. The pair isn't settled
        // until the last setup answer, even if the agent reads Idle.
        if self.state.phase != Phase::Ready {
            return None;
        }
        self.saved_pair()
    }

    fn prior_choices(&self) -> Option<DirectConfigOverrides> {
        match self.state.phase {
            Phase::Clearing | Phase::Failed { .. } => self.saved_pair(),
            _ => None,
        }
    }

    fn begin(&mut self, _plan: &LaunchPlan, out: &mut Effects) {
        if self.state.phase != Phase::NotStarted {
            return;
        }
        self.state.phase = Phase::Initializing;
        // Saved because the agent is told once: whichever supervisor adopts
        // this connection later has to answer forms just as it was promised,
        // and one that adopts a connection opened before Farhelm offered
        // them must not (R-FW5K0).
        self.state.forms_offered = true;
        let id = self.request(Call::Initialize);
        out.send(
            OutboundKind::Protocol,
            &json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "initialize",
                "params": {
                    "protocolVersion": ACP_PROTOCOL_VERSION,
                    "clientCapabilities": {
                        "fs": { "readTextFile": false, "writeTextFile": false },
                        "terminal": false,
                        // Only what is named here is offered. Farhelm opens
                        // no page for an agent, so `url` stays out.
                        "elicitation": { "form": {} },
                    },
                    "clientInfo": { "name": self.adapter.client_name(), "version": env!("CARGO_PKG_VERSION") },
                },
            }),
        );
    }

    /// Healthy clears have no timeout. A restored unreadable menu
    /// already needs a refusal, but it can release prompts only once
    /// replay has ended and the runtime has space for another step.
    fn next_deadline_ms(&self) -> Option<u64> {
        self.unreadable_candidate().then_some(0)
    }

    fn on_deadline(&mut self, now_ms: u64, out: &mut Effects) {
        if self.unreadable_candidate() {
            self.keep_conversation(
                "Farhelm could not read the saved settings for the new conversation",
                now_ms,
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
        end_offset: u64,
    ) {
        self.line_end = end_offset;
        self.omit_replay_time(out);
        let message = match serde_json::from_slice::<Value>(line) {
            Ok(Value::Object(message)) => message,
            Ok(_) => {
                self.noise(line, out);
                return;
            }
            Err(_) => {
                // One bad character anywhere fails the whole line: a diff
                // that holds half of an emoji (`\ud83d` alone) is enough. So
                // a line that starts as an object may have been a message
                // (R-2G0T3). A banner or a log line normally does not start
                // as one, and costs nothing.
                if line.trim_ascii_start().starts_with(b"{") {
                    let envelope = Envelope::read(line);
                    // It may have been an answer or a request, and neither
                    // comes twice: whatever waits for it, here or in the
                    // agent, would wait for good. So it is lost output, as a
                    // line too long to read is (`on_dropped`). Farhelm sends
                    // the agent no reply, since the ID to reply under cannot
                    // be relied on.
                    //
                    // stdout's unfinished last line (no `unsent`) is left
                    // out: the agent's exit, or the error for a closed
                    // stdout, settles everything that waits. Lost output
                    // there would turn an ordinary exit during a `/clear`
                    // into a failed session (R-N0Z5E).
                    if let Some(unsent) = unsent
                        && envelope.could_be_message()
                        && !envelope.is_notification(line)
                    {
                        // Said each time, unlike a stray line: this one costs
                        // the user a request or a turn's ending, and
                        // `on_gap` is silent about some of that. Never
                        // quoted: it may be a form (R-FW5K0).
                        out.notice(NoticeKind::Warning, DAMAGED_MESSAGE.to_string());
                        self.on_gap(unsent, plan, now_ms, out);
                        return;
                    }
                    self.lose_kept_actions();
                }
                self.noise(line, out);
                return;
            }
        };
        let method = message.get("method").and_then(Value::as_str);
        let id = message.get("id").cloned();
        match (method, id) {
            (Some(method), Some(id)) => {
                let params = message.get("params").cloned().unwrap_or(Value::Null);
                self.on_request(id, method, params, line, now_ms, out);
            }
            (Some("$/cancel_request"), None) => {
                self.on_cancel_request(message.get("params"), now_ms, out);
            }
            (Some("session/update"), None) => {
                // A failed opening can leave the process replaying history after a gap.
                // The load request is gone, so those chunks would look like live replies
                // in the transcript we just restored. Requests still need cancellation.
                if matches!(self.state.phase, Phase::Failed { .. })
                    && self.state.session_id.is_none()
                {
                    return;
                }
                let params = message.get("params").cloned().unwrap_or(Value::Null);
                let session_id = params.get("sessionId").and_then(Value::as_str);
                if let Some(update) = params.get("update") {
                    if self.is_candidate(session_id) {
                        return self.candidate_update(update, plan, now_ms, out);
                    }
                    if session_id.is_none() {
                        self.ambiguous_update(update);
                    }
                }
                let ours = match (session_id, &self.state.session_id) {
                    (Some(theirs), Some(ours)) => theirs == ours,
                    _ => true,
                };
                if ours && let Some(update) = params.get("update") {
                    if session_id.is_some() {
                        match update.get("sessionUpdate").and_then(Value::as_str) {
                            Some("agent_message_chunk" | "agent_thought_chunk")
                                if update.get("content").and_then(content_text).is_some() =>
                            {
                                self.work_observed(out)
                            }
                            Some("tool_call")
                                if update.get("toolCallId").is_some_and(Value::is_string) =>
                            {
                                self.work_observed(out)
                            }
                            // A locally cancelled or forgotten command
                            // can still report its end. Only a call running
                            // here had a start we can place after a write
                            // that went out with no commands running.
                            Some("tool_call_update")
                                if update
                                    .get("toolCallId")
                                    .and_then(Value::as_str)
                                    .is_some_and(|id| {
                                        self.running_call(&tool_wire_id(id)).is_some()
                                    }) =>
                            {
                                self.work_observed(out)
                            }
                            Some("plan") if update.get("entries").is_some_and(Value::is_array) => {
                                self.work_observed(out)
                            }
                            _ => {}
                        }
                    }
                    self.on_update(session_id, update.clone(), plan, out);
                }
            }
            (Some(other), None) => self.unhandled(&format!("notification {other}"), out),
            (None, Some(id)) => {
                let Some(id) = id.as_u64() else { return };
                // `"error": null` beside a result is how some JSON-RPC
                // libraries answer success; only an error object fails.
                let error = message.get("error").filter(|error| !error.is_null());
                let result = match (message.get("result"), error) {
                    (_, Some(error)) => Err(response_error(error, line)),
                    (Some(result), None) => Ok(result.clone()),
                    // JSON-RPC answers with a result or an error (an
                    // explicit `"result": null` is a result). A line naming
                    // a request id with neither is not an answer, whatever
                    // the request: taken as success it would confirm a setup
                    // step the agent never confirmed, Guarded's mode switch
                    // among them (R-3CZP5). So it is skipped like any other
                    // non-protocol line (R-GB1W8), and the request keeps
                    // waiting for a real reply.
                    (None, None) => {
                        self.noise(line, out);
                        return;
                    }
                };
                self.on_response(id, result, plan, now_ms, out);
            }
            (None, None) => self.unhandled("message", out),
        }
    }

    /// A native report and a launch override are independent. Even an
    /// agent with no mode menu must keep the launch warning visible.
    fn permission_offer(&self, plan: &LaunchPlan) -> Option<Box<PermissionOffer>> {
        let option = self.adapter.mode_config_option_id()?;
        let live = &self.state.live_modes;
        // Older saves carry the displayed mode but no proof that the
        // whole option was checked. Keep their existing read-only view
        // until fresh evidence arrives. A startup bypass is always known.
        if plan.guarded && live.empty() && !self.state.yolo {
            return None;
        }
        let modes = &self.state.meta.modes;
        let choices: Vec<_> = modes
            .iter()
            .map(|mode| {
                let unrestricted = self.adapter.is_unrestricted_mode(mode);
                PermissionChoice {
                    id: mode.id.clone(),
                    name: mode.name.clone(),
                    explanation: self
                        .adapter
                        .mode_explanation(mode, !plan.guarded)
                        .map(str::to_owned),
                    risk: if unrestricted {
                        PermissionRisk::Unrestricted
                    } else if self.adapter.is_guarded_mode(&mode.id) {
                        PermissionRisk::Restricted
                    } else {
                        PermissionRisk::Unknown
                    },
                }
            })
            .collect();
        let current = live
            .valid
            .then(|| self.state.meta.current_mode.clone())
            .flatten();
        let active = choices
            .iter()
            .find(|choice| Some(&choice.id) == current.as_ref());
        let pending = live.request.and_then(|request| {
            let switch = self
                .state
                .requests
                .iter()
                .find_map(|rpc| rpc.call.user_mode_switch(Some(option)))?;
            Some(PendingPermissionChange {
                request,
                choice: switch.id,
                dispatched: true,
            })
        });
        let restore_on_clear = if self.menu().needs_restoration(plan) {
            Some(if plan.guarded {
                let guarded = self.adapter.guarded_mode(modes);
                choices
                    .iter()
                    .find(|c| Some(&c.id) == guarded.as_ref())
                    .cloned()
                    .unwrap_or_else(|| PermissionChoice {
                        id: "guarded".into(),
                        name: "Guarded".into(),
                        risk: PermissionRisk::Restricted,
                        explanation: None,
                    })
            } else {
                choices
                    .iter()
                    .find(|c| Some(&c.id) == live.opening.as_ref())
                    .cloned()
                    .unwrap_or_else(|| PermissionChoice {
                        id: "launch".into(),
                        name: "the agent's starting mode".into(),
                        risk: PermissionRisk::Unknown,
                        explanation: None,
                    })
            })
        } else {
            None
        };
        // With no usable mode list, finishing a turn cannot make the
        // menu actionable. Keep that explanation stable across turns.
        let unavailable = if !live.valid || choices.is_empty() {
            Some("The agent hasn't supplied a usable list of modes.".into())
        } else if !self.conversation_fits() {
            Some("This conversation's ID isn't valid, so you can't change permissions here.".into())
        } else {
            self.new_conversation_refusal(plan).map(|reason| {
                format!(
                    "Can't change permissions: {}.",
                    reason.trim_end_matches('.')
                )
            })
        };
        let summary = PermissionSummary {
            risk: active.map_or(PermissionRisk::Unknown, |c| c.risk),
            source: if active.is_some() {
                PermissionEvidence::Reported
            } else {
                PermissionEvidence::Unknown
            },
            launch_bypass: !plan.guarded,
            observed_unrestricted: live.observed,
            possible_bypass: live.possible || (self.state.yolo && !live.observed),
            pending_elevation: pending.as_ref().is_some_and(|p| {
                !choices
                    .iter()
                    .any(|c| c.id == p.choice && c.risk == PermissionRisk::Restricted)
            }),
            ..Default::default()
        };
        Some(Box::new(PermissionOffer {
            binding: None,
            scope: PermissionScope::Immediately,
            choices,
            current,
            pending,
            summary,
            // The new conversation gets its own list of modes, so losing this
            // one's leaves the clear as the way out. The runtime still refuses
            // it over a list it can't show for review.
            clear_unavailable: restore_on_clear
                .is_some()
                .then(|| self.new_conversation_refusal(plan))
                .flatten()
                .map(farhelm_proto::direct_agent::clear_refused),
            restore_on_clear,
            unavailable,
        }))
    }

    /// The runtime has already bound consent to this viewer. Recheck
    /// availability here under the prompt lock before creating the RPC.
    fn change_permission(
        &mut self,
        change: &PermissionChange,
        plan: &LaunchPlan,
        out: &mut Effects,
    ) -> Result<(), String> {
        let mut offer = self
            .permission_offer(plan)
            .ok_or("This agent doesn't offer modes.")?;
        offer.binding = Some(change.binding);
        if !offer.permits(change) {
            return Err("Check the current permission choices.".into());
        }
        match &change.target {
            PermissionTarget::RestoreOnClear => self.clear(plan, out),
            PermissionTarget::Choose(id) => {
                let option = self
                    .adapter
                    .mode_config_option_id()
                    .ok_or("No mode setting.")?;
                self.state.live_modes.request = Some(change.request);
                self.send_set_config(None, option.into(), id.clone(), out);
                Ok(())
            }
        }
    }

    fn gather_prompts(&mut self, on: bool) {
        self.gathering = on;
    }

    fn release_prompts(&mut self, now_ms: u64, out: &mut Effects) {
        self.send_queued(now_ms, out);
    }

    fn on_input(
        &mut self,
        input: DirectAgentInput,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<(), String> {
        if self.state.live_modes.request.is_some()
            && matches!(
                &input,
                DirectAgentInput::SendPrompt { .. }
                    | DirectAgentInput::SetConfigOption { .. }
                    | DirectAgentInput::SetMode { .. }
                    | DirectAgentInput::NewConversation
            )
        {
            return Err("Wait for the permission change or stop waiting before continuing.".into());
        }
        if matches!(&input, DirectAgentInput::NewConversation)
            && self.new_conversation_refusal(plan).is_none()
            && self.menu().needs_restoration(plan)
        {
            return Err("Review the launch permissions before clearing.".into());
        }
        self.omit_replay_time(out);
        match input {
            DirectAgentInput::SendPrompt {
                synthetic: _,
                text,
                attachments,
                recordings,
                prompt_id,
                intent,
                steer_turn,
            } => {
                if steer_turn.is_some()
                    || intent != farhelm_proto::direct_agent::PromptIntent::Default
                {
                    return Err("This agent doesn't support steering or explicit queueing.".into());
                }
                let prompt_id = Some(prompt_id);
                if let Phase::Failed { .. } = self.state.phase {
                    return Err("the agent's session is not open".to_string());
                }
                self.refuse_overlong_conversation()?;
                let prompt = QueuedPrompt {
                    intent: Default::default(),
                    steer_turn: None,
                    synthetic: false,
                    text,
                    attachments,
                    recordings: recordings.into_iter().map(QueuedRecording::from).collect(),
                    prompt_id,
                };
                // A prompt that waits goes behind the ones already waiting,
                // so the agent gets them in the order they came.
                if !self.takes_prompt_now() || !self.state.queued.is_empty() {
                    self.state.queued.enqueue(prompt)?;
                    // A new message ends the open turn. What already waited
                    // for that goes ahead of it.
                    if let Some(turn) = &mut self.state.turn {
                        turn.holds_rest = false;
                    }
                    self.queue_changed(None, out);
                    self.send_queued(now_ms, out);
                    return Ok(());
                }
                self.send_prompts(vec![prompt], now_ms, out);
                Ok(())
            }
            DirectAgentInput::HoldPrompt { .. } => Err(super::driver::UNGROUPED.to_string()),
            DirectAgentInput::Stop { target } => self.stop(target, plan, now_ms, out),
            DirectAgentInput::RespondPermission {
                request_id,
                option_id,
            } => {
                // `fail` answered every request cancelled already; this
                // keeps a failed run's refusal explicit.
                if let Phase::Failed { .. } = self.state.phase {
                    return Err("the agent's session is not open".to_string());
                }
                let Some(index) = self.state.permissions.iter().position(|wait| {
                    wait.request_id == request_id && wait.invalid_choices().is_none()
                }) else {
                    return Err("that permission request is no longer waiting".to_string());
                };
                let Some(option) = self.state.permissions[index]
                    .options
                    .iter()
                    .find(|option| option.id == option_id)
                    .cloned()
                else {
                    return Err("that permission request offers no such choice".to_string());
                };
                // A request adopted without its action, from a format before 9,
                // can't show a viewer the whole of what it asks, so nothing may
                // approve it (R-2G0T3); a refusal still answers it. Viewers
                // are offered only the refusals ([`permission_request`]); this
                // refuses an approval from a viewer still holding the list an
                // older supervisor showed, or from any client that names one,
                // or, with no refusal to offer, answers it cancelled (below).
                if self.state.permissions[index].details.is_none() && approves(&option.kind) {
                    let refusable = self.state.permissions[index]
                        .options
                        .iter()
                        .any(|option| !approves(&option.kind));
                    if refusable {
                        return Err(
                            "Farhelm cannot show what this request asks to do, so it can only be refused"
                                .to_string(),
                        );
                    }
                    // With no choice that refuses, every choice is listed and
                    // any of them ends the request as cancelled, the one
                    // refusal ACP always allows: an error here would leave the
                    // viewer's ask bar waiting on an answer that never comes.
                    let wait = self.state.permissions.remove(index);
                    cancel_permission(
                        wait.rpc_id,
                        Some(&wait.title),
                        "about an action Farhelm did not keep, offering no choice that refuses",
                        None,
                        out,
                    );
                    out.event(DirectAgentOutput::PermissionResolved {
                        resolved_at_ms: out.event_time,
                        request_id: wait.request_id,
                        outcome: PermissionOutcome::Cancelled,
                    });
                    self.send_queued(now_ms, out);
                    return Ok(());
                }
                let wait = self.state.permissions.remove(index);
                out.send(
                    OutboundKind::PermissionAnswer,
                    &json!({ "jsonrpc": "2.0", "id": wait.rpc_id,
                             "result": { "outcome": { "outcome": "selected", "optionId": option.acp_id } } }),
                );
                out.event(DirectAgentOutput::PermissionResolved {
                    resolved_at_ms: out.event_time,
                    request_id: wait.request_id,
                    outcome: PermissionOutcome::Selected { option_id },
                });
                // Prompts held while the request waited go now to an agent
                // that takes them mid-turn.
                self.send_queued(now_ms, out);
                Ok(())
            }
            DirectAgentInput::SetConfigOption { option_id, value } => {
                if self.state.phase != Phase::Ready {
                    return Err("the agent's session is not ready".to_string());
                }
                self.refuse_overlong_conversation()?;
                self.refuse_while_asking()?;
                let offered = if self.menu().is_mode_config_option(&option_id) {
                    self.state.meta.modes.iter().any(|mode| mode.id == value)
                } else {
                    self.state.meta.config_options.iter().any(|option| {
                        option.id == option_id
                            && option.choices.iter().any(|choice| choice.id == value)
                    })
                };
                if !offered {
                    return Err("the agent does not offer that choice".to_string());
                }
                if self.state.requests.len() >= MAX_PENDING_REQUESTS / 2 {
                    return Err("the agent has not answered earlier changes yet".to_string());
                }
                self.send_set_config(None, option_id, value, out);
                Ok(())
            }
            DirectAgentInput::SetMode { mode_id } => {
                if self.state.phase != Phase::Ready {
                    return Err("the agent's session is not ready".to_string());
                }
                self.refuse_overlong_conversation()?;
                self.refuse_while_asking()?;
                if !self.state.meta.modes.iter().any(|mode| mode.id == mode_id) {
                    return Err("the agent does not offer that mode".to_string());
                }
                if self.state.requests.len() >= MAX_PENDING_REQUESTS / 2 {
                    return Err("the agent has not answered earlier changes yet".to_string());
                }
                let option_id = self
                    .adapter
                    .mode_config_option_id()
                    .ok_or_else(|| "the agent does not offer that mode".to_string())?;
                self.send_set_config(None, option_id.to_string(), mode_id, out);
                Ok(())
            }
            DirectAgentInput::NewConversation => self.clear(plan, out),
            DirectAgentInput::Compact { .. } => {
                Err("/compact is unavailable in this session.".into())
            }
            // The submission's ID names it only in a refusal, which the
            // attachment it came on writes (`service::direct_stream`).
            DirectAgentInput::RespondQuestion {
                request_id,
                submission_id: _,
                action,
                content,
            } => self.respond_question(&request_id, action, content, now_ms, out),
        }
    }

    fn on_gap(
        &mut self,
        _unsent: &[OutboundKind],
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        self.omit_replay_time(out);
        // A gap before `begin` is no loss to the protocol: nothing was
        // sent, so no answer can be among the lost bytes, and the agent
        // host's journal is shared with stderr under one cap, which a
        // noisy checkout preparation can overflow before the agent says
        // anything (`crates/agent-host/CONTRACT.md`, R-02TNB, R-G7KCV).
        // The runtime has already told viewers what was lost.
        //
        // Returning before the stride is deliberate too: outbound messages
        // are write-ahead (`runtime.rs` module docs, "Delivery of outbound
        // messages"), so a stored `NotStarted` means no supervisor sent
        // anything or minted a tool call ID that the stride would have to
        // step over. A phase that has begun keeps the stride below.
        if self.state.phase == Phase::NotStarted {
            return;
        }
        self.lose_mode_evidence(plan, None);
        // Even a gap during a clear that leaves the old conversation
        // open may have hidden a model switch.
        self.set_context(None, out);
        // Before the phase match: a gap during a clear returns early
        // below, but the run goes on minting after it ([`GAP_CALL_STRIDE`]).
        // A form or a permission request shown in the lost output took a
        // number no saved state knows of either, and an answer or a draft may
        // still name it.
        self.state.next_call = self.state.next_call.saturating_add(GAP_CALL_STRIDE);
        self.state.next_question = self.state.next_question.saturating_add(GAP_CALL_STRIDE);
        self.state.next_permission = self.state.next_permission.saturating_add(GAP_CALL_STRIDE);
        match self.state.phase {
            Phase::Ready => {}
            Phase::Failed { .. } => return,
            // A whole line after the gap is still read, but it cannot
            // revive this clear. A setup request in transit addresses
            // only the discarded conversation.
            Phase::Clearing => {
                self.withdraw_permissions(true, out);
                self.lose_tool_state(out);
                self.clear_cut_short(CutShort::OutputLost, plan, out);
                self.send_queued(now_ms, out);
                return;
            }
            _ => {
                self.fail(
                    "the agent's output was lost while its session was starting".to_string(),
                    out,
                );
                return;
            }
        }
        // A request lost in the gap cannot be answered, and one seen before
        // it may have been withdrawn in it: both are resolved now rather
        // than left hanging (R-VVYHG).
        self.withdraw_permissions(true, out);
        // The agent may have taken a form back in the lost output, so an
        // answer to it could no longer mean what the user means by it. A
        // cancel is what the agent gets either way.
        let withdrawn = match self.state.questions.len() {
            0 => None,
            1 => Some("question was"),
            _ => Some("questions were"),
        };
        if let Some(withdrawn) = withdrawn {
            out.notice(
                NoticeKind::Warning,
                format!(
                    "Some of the agent's output was lost, so its waiting {withdrawn} withdrawn."
                ),
            );
        }
        self.withdraw_questions(true, out);
        self.lose_tool_state(out);
        self.retire_setting_changes(u64::MAX, CutShort::OutputLost, out);
        if let Some(turn) = self.state.turn.as_mut() {
            turn.uncertain = true;
            // The answer that ends the turn may be what was lost. What waits
            // behind a command would then never go.
            turn.holds_rest = false;
            // A possible answer that was dropped for its length or
            // damaged follows this same path without an OutputGap row.
            // Viewers need the signal either way.
            out.event(DirectAgentOutput::TurnUncertain { turn: turn.turn });
            out.notice(NoticeKind::OutputLost, OUTPUT_LOST_TEXT.to_string());
        }
        // With the requests withdrawn, prompts they held go now to an agent
        // that takes them mid-turn.
        self.send_queued(now_ms, out);
    }

    fn on_dropped(
        &mut self,
        head: &[u8],
        unsent: &[OutboundKind],
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        // A notification answers nothing and asks nothing, so whatever this
        // driver waits on is still to come: a dropped one settles no request,
        // no setting change and no turn. Everything else, an unreadable head
        // included, may have been an answer or a request and is lost output
        // (R-2G0T3).
        if !is_notification_head(head) {
            self.on_gap(unsent, plan, now_ms, out);
            return;
        }
        // It may have been a tool call message, though (a whole-file diff is
        // what makes one this long), and the head does not reliably reach
        // far enough to say.
        self.lose_kept_actions();
    }

    fn on_end(&mut self, why: SessionEnd, now_ms: u64, out: &mut Effects) {
        self.state.prompt_requests.clear();
        self.omit_replay_time(out);
        // An agent that dies mid-replay (a damaged conversation that crashes
        // its load, say) must not take the carried transcript with it.
        self.abandon_load(out);
        self.withdraw_permissions(false, out);
        self.withdraw_questions(false, out);
        if self.state.turn.is_some() {
            let unfinished = match why {
                SessionEnd::AgentEnded => "it finished the turn",
                SessionEnd::ProtocolBroken => "the turn finished",
            };
            out.notice(
                NoticeKind::Error,
                format!("{} before {unfinished}", why.words()),
            );
            self.end_turn(StopReason::Error, TurnEnd::AgentEnded, now_ms, out);
        }
        // The turn's end settled the calls that ran with it. An agent may
        // also start a call with no turn open, and nothing else would ever
        // end that one's drawer.
        self.settle_calls(out);
        // Each prompt still waiting for a turn is said to be lost, as the
        // runtime does for a message it could not write.
        self.drop_queued(why.words(), out);
        // An exit can overtake the mode reply. Retire the correlation
        // with its RPC so the final checkpoint remains readable and
        // carries the same warning as an interrupted wait.
        if self.state.live_modes.request.is_some() {
            self.retire_setting_changes(u64::MAX, CutShort::GivenUp, out);
        }
        self.state.requests.clear();
        match self.state.phase {
            Phase::Ready | Phase::Failed { .. } => {}
            // The run had opened a conversation before the user cleared it,
            // so its end is an ordinary exit, never the early end a startup
            // reports (R-BDDCN): the fresh conversation just never came.
            Phase::Clearing => {
                self.state.clear = None;
                self.state.startup.clear();
                self.state.config_fallback = false;
                self.state.phase = Phase::Ready;
            }
            Phase::NotStarted | Phase::Initializing | Phase::Opening | Phase::Configuring => {
                self.state.yolo = false;
                self.state.phase = Phase::Failed {
                    detail: super::runtime::ENDED_BEFORE_OPENING.to_string(),
                };
            }
        }
    }

    /// Only a clear waits on a delivery: its requests go out under kinds
    /// of their own (`session/new` as `NewConversation`, then one setup
    /// step at a time as `ClearSetup`), so a lost one of those is the
    /// request the clear waits for. Anything
    /// else lost is left as before, other protocol traffic included: a
    /// turn or a permission answer is settled when the agent ends, and a
    /// startup message lost while the agent stays alive fails the start
    /// from the runtime, once the grace an ending agent gets has passed
    /// (`runtime::INPUT_CLOSED_BEFORE_OPENING`, R-650Q4).
    fn on_undelivered(&mut self, kind: OutboundKind, plan: &LaunchPlan, out: &mut Effects) {
        if self.state.phase == Phase::Clearing
            && matches!(
                kind,
                OutboundKind::NewConversation | OutboundKind::ClearSetup
            )
        {
            if self.state.clear.is_some() {
                self.abandon_clear(
                    "the agent stopped reading its input",
                    "This conversation stays open, but the agent can't take more prompts.",
                    out,
                );
            } else {
                let why = if plan.guarded {
                    "The agent stopped reading its input, so Farhelm could not confirm Guarded permissions for the new conversation. No prompts will be sent."
                } else {
                    "The new conversation was not fully set up because the agent stopped reading its input"
                };
                self.interrupt_switched_clear(plan.guarded, why.to_string(), out);
            }
            self.drop_queued("the agent stopped reading its input", out);
        }
    }

    fn step_bound(&self) -> StepBound {
        STEP_BOUND
    }

    /// A ready run restored with a conversation ID it cannot send (saved
    /// by a build that opened conversations with any ID) can deliver
    /// none of the prompts it holds, so each is dropped now with a warning
    /// naming it ([`Self::send_queued`]); later input that would send the
    /// ID is refused ([`Self::refuse_overlong_conversation`]). A restore of
    /// the state this leaves finds nothing held and says nothing. A start
    /// or a clear restored mid-way settles its own conversation at its next
    /// step ([`Self::next_startup_step`], [`Self::new_conversation_opened`]).
    ///
    /// A waiting request saved before format 9 can only be refused (R-2G0T3,
    /// R-AE47K). Formats 1 and 2 kept its title alone. Later ones kept its
    /// action, but the build that wrote it could misread, shorten or lose
    /// part of that, and an Allow could approve what nobody was shown. A
    /// restore can only tell viewers, not answer the agent, so the request
    /// stays, without its action: viewers are offered only its refusing
    /// choices, or any choice cancels it ([`permission_request`]). A request
    /// with unusable choices is hidden and cancelled later (R-2G0T3).
    /// Each other request gets a warning, since the ask bar would show it
    /// with its Allow missing and no reason. The state saved next is in this
    /// build's format, so a later restore says nothing again. A request that
    /// a format 3 to 8 state holds without its action was explained when it
    /// lost it.
    ///
    /// For the same reason such a state's running calls forget their action,
    /// so a request about one is cancelled until the agent gives the whole
    /// action again. Not through [`AcpDriver::lose_kept_actions`]: no message
    /// is missing here, so requests about calls the driver has not seen are
    /// fine.
    ///
    /// A run that lost output before format 7 recorded what else that cost,
    /// or that may have (`unrecorded_loss`, an open turn marked uncertain),
    /// is treated as losing it now (R-AE47K). The older state cannot say
    /// which of its calls started after the loss, so all are dropped. The
    /// turn is not marked uncertain here and setting changes stay: the
    /// older build did both at the loss itself, where there was one. The
    /// next checkpoint has the loss recorded, which keeps a later restore
    /// from saying so again. The uncertain mark needs no format check: a
    /// format 7 state whose open turn is uncertain always has the loss
    /// recorded, since the answer that clears the one ends the other.
    fn on_restored(&mut self, format: u16, unrecorded_loss: bool, _ended: bool, out: &mut Effects) {
        if self.state.phase == Phase::Ready && !self.conversation_fits() {
            self.drop_queued(&self.unsendable_conversation(), out);
        }
        if format < FORMAT_V9 {
            for wait in &mut self.state.permissions {
                let why = if wait.details.take().is_some() {
                    DETAILS_OUTDATED
                } else if format < FORMAT_V3 {
                    DETAILS_NOT_SAVED
                } else {
                    continue;
                };
                if wait.invalid_choices().is_none() {
                    out.notice(NoticeKind::Warning, refusal_only_notice(why, wait));
                }
            }
            for call in &mut self.state.calls {
                call.action = None;
            }
        }
        if self.state.tool_state_lost.is_none()
            && (unrecorded_loss || self.state.turn.as_ref().is_some_and(|turn| turn.uncertain))
        {
            self.lose_tool_state(out);
        }
    }

    fn has_unsettled_restored(&self) -> bool {
        self.state
            .permissions
            .iter()
            .any(|wait| wait.invalid_choices().is_some())
    }

    /// Keep the order of the remaining requests. A prompt can go only
    /// after the last answer and only if nothing else still holds it.
    fn settle_restored(&mut self, now_ms: u64, out: &mut Effects) {
        for wait in std::mem::take(&mut self.state.permissions) {
            let Some(reason) = wait.invalid_choices() else {
                self.state.permissions.push(wait);
                continue;
            };
            let action = match wait.title.trim() {
                "" | GENERIC_PERMISSION_TITLE => String::new(),
                _ => format!(" ({})", clamp_label(&wait.title)),
            };
            out.notice(
                NoticeKind::Warning,
                format!("Farhelm cancelled a pending permission request{action} {reason}."),
            );
            withdraw_permission(wait, true, out);
        }
        self.send_queued(now_ms, out);
    }

    fn prompt_ledger(&self) -> String {
        format!("{:016x}", self.state.run_tag)
    }

    fn set_initial_id(&mut self, id: String) {
        self.initial_id = id;
    }

    fn on_prompt_written(&mut self, id: &str, ignore_through: Option<u64>) {
        // Prompts of one request are equally alone. Output that proves the
        // agent read the first of them proves it for all.
        let first = self.state.prompt_requests.first().map(|p| p.rpc_id);
        if let Some(p) = self
            .state
            .prompt_requests
            .iter_mut()
            .find(|p| p.prompt_id == id)
        {
            p.written = Some(PromptWrite {
                ignore_through,
                alone: first == Some(p.rpc_id)
                    && !p.prior_work_unknown
                    && p.split.is_none()
                    && self.state.tool_state_lost.is_none()
                    && !self.state.calls.iter().any(|call| call.running)
                    && !self.state.requests.iter().any(|r| r.id < p.rpc_id),
            });
        }
    }

    fn on_replay_start(&mut self, end: u64) {
        for prompt in &mut self.state.prompt_requests {
            if let Some(write) = &mut prompt.written {
                write.ignore_through.get_or_insert(end);
            }
        }
    }

    fn forget_prompt(&mut self, id: &str) {
        self.state.prompt_requests.retain(|p| p.prompt_id != id);
    }

    fn prompt_turn(&self, id: &str) -> Option<u64> {
        self.state
            .turn
            .as_ref()
            .filter(|turn| turn.opened_by(id))
            .map(|turn| turn.turn)
    }

    fn restore_prompts(
        &mut self,
        restored: &mut super::checkpoint::Restored,
    ) -> Result<(), String> {
        if restored
            .intents
            .iter()
            .any(|intent| intent.kind == OutboundKind::Compact)
        {
            return Err("ACP cannot have a pending compaction write".into());
        }
        if restored.format < FORMAT_V21
            && (self
                .state
                .turn
                .as_ref()
                .is_some_and(|turn| !turn.joined.is_empty() || turn.holds_rest)
                || self
                    .state
                    .prompt_requests
                    .windows(2)
                    .any(|pair| pair[0].rpc_id == pair[1].rpc_id))
        {
            return Err(
                "a turn that several prompts share or wait behind requires format 21".into(),
            );
        }
        if restored.format < FORMAT_V18 {
            // The closest an older supervisor recorded.
            for request in &mut self.state.prompt_requests {
                request.into_open_turn = request.split.is_some();
            }
        }
        let record = &mut restored.record;
        let initial = restored.plan.initial_prompt.is_some();
        self.initial_id = record.initial_id();
        let starting = matches!(
            self.phase(),
            DriverPhase::Starting | DriverPhase::NotStarted
        );
        if restored.format < FORMAT_V10 {
            if initial && starting {
                record.accept(self.initial_id.clone(), 0);
            }
            // Old checkpoints only kept the current turn's request. The
            // write-ahead messages still name every outstanding RPC.
            // Prompt intents are a suffix of all prompts issued. The
            // host writes one at a time, in order. Match their turns by
            // number so a dropped or unreadable transcript row can't
            // give its neighbour the wrong ID. Replayed history has no
            // TurnStarted. Stay within this run even across a Restart.
            let mut remaining = restored
                .intents
                .iter()
                .filter(|i| i.kind == OutboundKind::Prompt)
                .count();
            let history = restored
                .transcript
                .rsplit(|event| {
                    matches!(event, DirectAgentOutput::Notice { text, .. }
                if text == farhelm_proto::direct_agent::RESTART_SEPARATOR)
                })
                .next()
                .unwrap_or_default();
            let mut echoes = std::collections::HashMap::new();
            for pair in history.windows(2) {
                if let [
                    DirectAgentOutput::UserPrompt {
                        prompt_id: Some(id),
                        ..
                    },
                    DirectAgentOutput::TurnStarted { turn, .. },
                ] = pair
                {
                    echoes.insert(*turn, id);
                }
            }
            for (index, intent) in restored.intents.iter_mut().enumerate() {
                if intent.kind != OutboundKind::Prompt {
                    continue;
                }
                let turn = self.state.next_turn.saturating_sub(remaining as u64);
                // Bound the space spent on old, arbitrary-length IDs in
                // three places (record, RPC, intent). Earlier excess
                // intents get compact names that survive re-adoption.
                let id = echoes
                    .get(&turn)
                    .filter(|id| {
                        remaining <= super::prompts::MAX_UNREAD
                            && record.get(id).is_none()
                            && !id.starts_with(&format!("legacy-{}-", record.ledger))
                    })
                    .map_or_else(|| record.legacy_id(index), |id| (*id).clone());
                remaining -= 1;
                let request = serde_json::from_slice::<Value>(&intent.bytes).ok();
                let entry = record.accept(id.clone(), 0);
                entry.legacy_turn = Some(turn);
                // Old checkpoints can already have lost the echo. The
                // outstanding request still has one link per attachment.
                if let Some(blocks) = request
                    .as_ref()
                    .and_then(|v| v.pointer("/params/prompt")?.as_array())
                {
                    entry.missing_files = blocks
                        .iter()
                        .filter(|block| block["type"] == "resource_link")
                        .take(farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ATTACHMENTS)
                        .count() as u8;
                }
                record.change(&id, PromptState::Sent, 0);
                intent.prompt_id = Some(id.clone());
                if let Some(rpc_id) = request.and_then(|v| v.get("id")?.as_u64()).filter(|n| {
                    *n < self.state.next_id
                        && self
                            .state
                            .prompt_requests
                            .last()
                            .is_none_or(|p| p.rpc_id < *n)
                }) {
                    if let Some(turn) = &mut self.state.turn
                        && turn.rpc_id == rpc_id
                    {
                        turn.prompt_id = Some(id.clone());
                    }
                    self.state.prompt_requests.push(PromptRpc {
                        rpc_id,
                        prompt_id: id,
                        split: None,
                        prior_work_unknown: true,
                        written: None,
                        into_open_turn: false,
                    });
                }
            }
            if let Some(turn) = &mut self.state.turn
                && turn.prompt_id.is_none()
            {
                turn.prompt_id = Some(echoes.get(&turn.turn).map_or_else(
                    || format!("turn-{}-{}", record.ledger, turn.turn),
                    |id| (*id).clone(),
                ));
            }
            for (index, held) in self.state.queued.iter().enumerate() {
                let id = held
                    .prompt_id
                    .clone()
                    .filter(|id| record.get(id).is_none())
                    .unwrap_or_else(|| {
                        let mut id = format!("held-{}-{index}", record.ledger);
                        while record.get(&id).is_some() {
                            id.push('-');
                        }
                        id
                    });
                record.accept(id, 0).legacy_clear = self.state.clear.is_some();
            }
            record.recorded_through(1);
        } else {
            if starting
                && initial
                && let Some(first) = record
                    .entries
                    .iter()
                    .find(|p| p.state == PromptState::Waiting)
            {
                // Restart carries the ledger, so the new launch need not have its default ID.
                self.initial_id.clone_from(&first.prompt_id);
            }
            let unread: std::collections::HashSet<_> = record
                .entries
                .iter()
                .filter(|p| p.state == PromptState::Sent && !p.read)
                .map(|p| &p.prompt_id)
                .collect();
            if self
                .state
                .prompt_requests
                .iter()
                .any(|p| !unread.contains(&p.prompt_id))
            {
                return Err("a prompt request has no open prompt".into());
            }
            if self
                .state
                .turn
                .as_ref()
                .is_some_and(|t| t.prompt_id.is_none())
            {
                return Err("a turn has no prompt ID".into());
            }
            if starting
                && initial
                && record
                    .get(&self.initial_id)
                    .is_none_or(|p| p.state != PromptState::Waiting)
            {
                return Err("the launch prompt is missing from the prompt record".into());
            }
        }
        self.legacy_clear = record
            .entries
            .iter()
            .filter(|p| p.legacy_clear)
            .map(|p| p.prompt_id.clone())
            .collect();
        self.state.queued.bind(
            record
                .entries
                .iter()
                .filter(|p| {
                    p.state == PromptState::Waiting
                        && !(starting && initial && p.prompt_id == self.initial_id)
                })
                .map(|p| p.prompt_id.clone()),
            restored.format < FORMAT_V10,
        )
    }

    fn phase(&self) -> DriverPhase {
        match &self.state.phase {
            Phase::NotStarted => DriverPhase::NotStarted,
            Phase::Initializing | Phase::Opening | Phase::Configuring => DriverPhase::Starting,
            // A mid-run clear is not a startup: the session stays Idle
            // through it (`DriverPhase::Ready`'s docs).
            Phase::Ready | Phase::Clearing => DriverPhase::Ready,
            Phase::Failed { detail } => DriverPhase::Failed(detail.clone()),
        }
    }

    fn open_work(&self) -> OpenWork {
        OpenWork {
            turn: self.state.turn.as_ref().map(|turn| turn.turn),
            waiting: self
                .state
                .permissions
                .iter()
                .filter(|wait| wait.invalid_choices().is_none())
                .count()
                + self.state.questions.len(),
        }
    }

    fn queued_prompts(&self) -> Vec<farhelm_proto::direct_agent::QueuedPrompt> {
        self.state.queued.listing()
    }

    fn queued(&self, prompt_id: &str) -> bool {
        self.state.queued.contains(prompt_id)
    }

    /// An agent that takes prompts mid-turn keeps one waiting only while
    /// the user owes it an answer, or once the turn was asked to stop.
    /// Only the second is a wait for the turn.
    fn prompt_wait(&self, prompt_id: &str) -> Option<WaitsOn> {
        let turn = self.state.turn.as_ref()?;
        let ends_turn = self.state.meta.mid_turn_behavior != MidTurnBehavior::Split
            || turn.cancel_sent
            || turn.holds_rest;
        (ends_turn && self.state.queued.contains(prompt_id)).then_some(WaitsOn::TurnEnd)
    }

    /// ACP reports no reads. A prompt that opened its own turn needs no
    /// line, since that turn's output follows it. One sent into an open
    /// turn stays in doubt until [`Self::read_through`]'s evidence.
    fn unread_wait(&self, prompt_id: &str) -> Option<UnreadWait> {
        self.state
            .prompt_requests
            .iter()
            .any(|p| p.into_open_turn && p.prompt_id == prompt_id)
            .then_some(UnreadWait::Unreported)
    }

    /// A clear keeps one stop target across every setup step. Viewers
    /// hold prompts until the actual switch, even once the agent has
    /// named the new conversation (R-BWGME). A pre-20 writer may
    /// already have switched, in which case the setup RPC is the only
    /// target we have. In Ready a turn takes precedence over a setting.
    fn pending_change(&self, plan: &LaunchPlan) -> Option<PendingChange> {
        let newest = |of: fn(&Call) -> bool| {
            self.state
                .requests
                .iter()
                .filter(|request| of(&request.call))
                .map(|request| request.id)
                .max()
        };
        match self.state.phase {
            Phase::Clearing => newest(Call::is_clear_step).map(|id| PendingChange {
                id: self.state.clear.as_ref().map_or(id, |clear| clear.id),
                kind: PendingKind::Clear {
                    can_give_up: self.can_give_up_clear(plan),
                    named: self.state.clear.is_none(),
                },
            }),
            Phase::Ready if self.state.turn.is_none() => {
                newest(Call::is_user_setting).map(|id| PendingChange {
                    id,
                    kind: PendingKind::Settings,
                })
            }
            _ => None,
        }
    }

    fn view(&self) -> DriverView {
        DriverView {
            phase: self.phase(),
            turn: self.state.turn.as_ref().map(|turn| ActiveTurn {
                uncertain: turn.uncertain,
                turn: turn.turn,
                started_at_ms: turn.started_at_ms,
            }),
            pending_permissions: self
                .state
                .permissions
                .iter()
                .filter(|wait| wait.invalid_choices().is_none())
                .map(permission_request)
                .collect(),
            pending_questions: self
                .state
                .questions
                .iter()
                .map(QuestionWait::request)
                .collect(),
            meta: self.state.meta.clone(),
            plan: self.state.plan.clone(),
            subagents: Default::default(),
            yolo_latched: self.state.yolo && self.state.phase != Phase::Configuring,
            conversation: self
                .state
                .session_id
                .clone()
                .filter(|_| self.can_continue()),
            continues_no_conversation: self.state.continues_none,
        }
    }

    /// A supervisor restart may clear the latch, never set it (R-P951M,
    /// `CONTRACT.md` R-3CZP5): the mode the checkpoint records as current
    /// is the sample it reads, and the latch survives only when that mode
    /// is one of the agent's modes and unrestricted. With no current mode it
    /// can identify (none recorded, one the agent does not list, or the
    /// meta dropped as invalid) there is no definite sample, so the latch
    /// clears, as a TUI agent's does. A full configuration report can
    /// replenish a dropped menu. An unset latch stays unset whatever
    /// the recorded mode. The run latches only on a switch, never on the
    /// mode the agent opened in, so a failed Guarded start (whose agent sits
    /// in an unrestricted mode) or a launch still applying Guarded's switch
    /// must not come back latched.
    fn after_supervisor_restart(&mut self) -> bool {
        let latched = self.state.yolo && self.current_mode_is_unrestricted();
        let changed = latched != self.state.yolo;
        self.state.yolo = latched;
        changed
    }

    fn save(&self) -> Value {
        // Admission and restore both fit the exact list we persist here.
        // Removing a request can only reduce the sum (R-2G0T3).
        serde_json::to_value(&self.state).expect("the driver's state always encodes")
    }
}

// ---- Mapping ACP onto the stream ------------------------------------------------------

/// Take back a load whose answer the start is refused over: the arm that
/// reads the answer has marked the replay finished
/// ([`AcpDriver::on_response`]), but a start that fails puts the carried
/// transcript back instead, as [`AcpDriver::abandon_load`] does for a load
/// still out. Nothing changes for any other opening.
fn take_back_load(out: &mut Effects) {
    if out.rehydrate == Some(Rehydrate::Done) {
        out.rehydrate = Some(Rehydrate::Failed);
    }
}

/// Whether `id` is a conversation ID the driver sends back to the agent:
/// not empty, within [`MAX_SENT_CONVERSATION_ID`], and free of control
/// characters. An opening is refused one that fails (`opened`), and a run
/// an earlier build saved with one sends nothing that carries it
/// ([`AcpDriver::conversation_fits`]).
fn sendable_conversation(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_SENT_CONVERSATION_ID && !id.chars().any(char::is_control)
}

fn parse<T: DeserializeOwned + Default>(value: Value) -> T {
    serde_json::from_value(value).unwrap_or_default()
}

/// The protocol version an `initialize` answer names, as the agent wrote it,
/// when it is not the one this driver speaks ([`ACP_PROTOCOL_VERSION`]).
/// Text is not a version, so `"1"` counts as another one.
///
/// Read from the raw answer, so that another field nobody can read doesn't
/// hide it. An agent that names none, or `null`, is taken to speak ours
/// (R-A6JEC).
fn other_protocol_version(answer: &Value) -> Option<String> {
    let version = answer.get("protocolVersion").filter(|v| !v.is_null())?;
    (version.as_u64() != Some(ACP_PROTOCOL_VERSION)).then(|| version.to_string())
}

/// A resume or load can leave out the ID. Treating a bad ID as an
/// omission would let prompts go to a conversation Farhelm could not
/// identify. Only the menu can be ignored when unreadable.
fn session_result(mut value: Value) -> SessionResult {
    let session_id = match given(&mut value, "sessionId") {
        None => OpeningId::Omitted,
        Some(Value::String(id)) => OpeningId::Text(id),
        Some(_) => OpeningId::Unreadable,
    };
    let config_options = match given(&mut value, "configOptions") {
        Some(Value::Array(options)) => Some(options),
        _ => None,
    };
    SessionResult {
        session_id,
        config_options,
    }
}

/// Whether an identifier the agent chose may be kept and echoed back as it
/// is: the stream's identifier bound (`wire_id`'s, `DIRECT_AGENT_MAX_ID_BYTES`
/// and no control character), except that an empty one is allowed, since
/// keeping it costs nothing. What fails is refused rather than rewritten:
/// the agent must get its own identifier back.
fn fits_agent_id(id: &str) -> bool {
    id.len() <= DIRECT_AGENT_MAX_ID_BYTES && !id.chars().any(char::is_control)
}

/// Whether a request's JSON-RPC `id` may be kept and echoed in its answer:
/// a number (always small), or a string [`fits_agent_id`] accepts. JSON-RPC
/// allows nothing else that a client could answer by.
fn fits_rpc_id(id: &Value) -> bool {
    match id {
        Value::Number(_) => true,
        Value::String(text) => fits_agent_id(text),
        Value::Null | Value::Bool(_) | Value::Array(_) | Value::Object(_) => false,
    }
}

/// Driver fields required from checkpoint format 3 on.
const FORMAT_THREE_FIELDS: [&str; 3] = ["run_tag", "next_call", "calls"];

/// Driver fields checkpoint format 8 added.
const FORMAT_EIGHT_FIELDS: [&str; 3] = ["forms_offered", "next_question", "questions"];

/// Omit a counter or position still at its start from the frozen encoding.
fn is_zero(position: &u64) -> bool {
    *position == 0
}

/// Refuse driver state that the checkpoint format its header names cannot
/// hold (R-AE47K), so a header never claims a format its body breaks: a
/// format 3 field (a permission request's `details` included), or no
/// `open_tools`, under format 1 or 2, whose writers always wrote
/// `open_tools` and never the others; `open_tools`, or a
/// missing format 3 field, under format 3 or later; saved choices or their
/// position before format 4, or a position without choices in any format;
/// a permission request time before format 5, recordings before format 6,
/// a lost-tool-state guard or a waiting prompt's ID before format 7,
/// anything about form questions before format 8, a turn ID or a list
/// of unread prompt requests before format 10, live mode evidence before
/// format 14, a Restart's history recovery state before format 16, and
/// under format 1 what only format 2 can hold ([`state_in_format_one`]).
/// State that does not read at all is [`AcpDriver::restore`]'s to refuse.
pub(crate) fn state_fits_format(format: u16, saved: &Value) -> Result<(), String> {
    let has = |field: &str| saved.get(field).is_some();
    // Check presence before serde can turn an explicit null, zero or false
    // into the same state as an absent field. Serde accepts positional
    // structs too. Recordings are the third field of QueuedPrompt, its ID
    // the fourth, and the timestamp is the seventh field of PermissionWait.
    // AcpState itself needs no positional check: an array has none of the
    // named fields every format is required to hold below.
    // PendingRpc's second field is its call. Inspect both encodings
    // here, before a null optional field becomes an absent one.
    let calls = || {
        saved["requests"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|request| request.get("call").or_else(|| request.get(1)))
    };
    if format < FORMAT_V20
        && (has("clear")
            || saved["tool_state_lost"] == "clear_setup"
            || saved["tool_state_lost"].get("clear_setup").is_some())
    {
        return Err("background conversation setup requires format 20".into());
    }
    // An old checkpoint without a clear can be upgraded on restore.
    // Accepting the same omission from a current writer would conceal
    // an inconsistent stop target and setup state.
    if format >= FORMAT_V20
        && saved["clear"].is_null()
        && calls().any(|call| {
            call.get("t")
                .or_else(|| call.get(0))
                .and_then(Value::as_str)
                == Some("new_conversation")
        })
    {
        return Err("missing clear for pending conversation opening".into());
    }
    if format < FORMAT_V16
        && (has("replay_policy")
            || has("interrupted_load")
            || calls().any(|call| {
                // In a positional Call, resume used to be just a tag.
                call.get("after_load").is_some()
                    || (call.get(0).and_then(Value::as_str) == Some("resume_session")
                        && call.get(1).is_some())
            }))
    {
        return Err("Restart history recovery requires format 16".into());
    }
    // The sixth field of PromptRpc, in either encoding.
    if format < FORMAT_V18
        && saved["prompt_requests"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|request| request.get("into_open_turn").is_some() || request.get(5).is_some())
    {
        return Err("a prompt sent into an open turn requires format 18".into());
    }
    if format < FORMAT_V14 && has("live_modes") {
        return Err("live modes require format 14".into());
    }
    if format < FORMAT_V10
        && (has("prompt_requests")
            || saved
                .get("turn")
                .is_some_and(|turn| turn.get("prompt_id").is_some() || turn.get(5).is_some()))
    {
        return Err("a prompt request or turn prompt ID requires format 10".into());
    }
    if format < FORMAT_V8
        && let Some(field) = FORMAT_EIGHT_FIELDS.into_iter().find(|field| has(field))
    {
        return Err(format!("`{field}`, which requires format 8"));
    }
    if format < FORMAT_V7 && has("tool_state_lost") {
        return Err("a record of lost tool calls requires format 7".to_string());
    }
    if let Some(queue) = saved.get("queued").and_then(Value::as_array) {
        let holds = |field: &str, position: usize| {
            queue
                .iter()
                .any(|entry| entry.get(field).is_some() || entry.get(position).is_some())
        };
        if format < FORMAT_V7 && holds("prompt_id", 3) {
            return Err("a queued prompt's ID requires format 7".to_string());
        }
        // Only Claude carries agent attribution through the queue.
        if holds("synthetic", 6) {
            return Err("an ACP queue cannot hold a Claude prompt source".into());
        }
        // Only Codex steers. Even a null target is a field no ACP
        // checkpoint has ever written, including format 11.
        if holds("intent", 4) || holds("steer_turn", 5) {
            return Err("an ACP queue cannot hold a steering choice".into());
        }
        if format < FORMAT_V6 && holds("recordings", 2) {
            return Err("queued recordings require format 6".to_string());
        }
    }
    if format < FORMAT_V5
        && saved
            .get("permissions")
            .and_then(Value::as_array)
            .is_some_and(|permissions| {
                permissions
                    .iter()
                    .any(|wait| wait.get("requested_at_ms").is_some() || wait.get(6).is_some())
            })
    {
        return Err("a permission request time requires format 5".to_string());
    }
    if format < FORMAT_V4 {
        if has("persisted_overrides") || has("config_fallback") || has("accepted_at") {
            return Err("saved configuration requires format 4".to_string());
        }
        if calls().any(|call| {
            call.get("explicit_override").is_some() || call.get("effort_override").is_some()
        }) {
            return Err("a pending model or effort change requires format 4".to_string());
        }
    } else if let Some(pair) = saved.get("persisted_overrides")
        && (pair.get("model").is_none() || pair.get("effort").is_none())
    {
        return Err("incomplete saved configuration".to_string());
    } else if has("accepted_at") && !has("persisted_overrides") {
        return Err(
            "the checkpoint records when settings changed but omits the saved model and effort"
                .to_string(),
        );
    }
    if format < FORMAT_V3 {
        if let Some(field) = FORMAT_THREE_FIELDS.into_iter().find(|field| has(field)) {
            return Err(format!("`{field}`, which requires format 3 or later"));
        }
        if !has("open_tools") {
            return Err("no `open_tools`, which formats 1 and 2 always hold".to_string());
        }
        let permissions = saved.get("permissions").and_then(Value::as_array);
        if permissions.is_some_and(|permissions| {
            permissions
                .iter()
                .any(|permission| permission.get("details").is_some())
        }) {
            return Err(
                "a permission request with action details, which requires format 3 or later"
                    .to_string(),
            );
        }
    } else {
        if has("open_tools") {
            return Err(format!(
                "an older list of active tools, which format {format} does not use"
            ));
        }
        if let Some(field) = FORMAT_THREE_FIELDS.into_iter().find(|field| !has(field)) {
            return Err(format!("no `{field}`, which format {format} always holds"));
        }
    }
    if format == FORMAT_V1 {
        state_in_format_one(saved)?;
    }
    Ok(())
}

/// Refuse driver state that only checkpoint format 2 can hold, for a
/// checkpoint whose header says format 1 (R-AE47K): a clear's phase, its
/// pending `session/new`, or a setting it carries.
fn state_in_format_one(saved: &Value) -> Result<(), String> {
    let Ok(state) = serde_json::from_value::<AcpState>(saved.clone()) else {
        return Ok(());
    };
    if state.phase == Phase::Clearing {
        Err("a fresh conversation is being opened".to_string())
    } else if state
        .requests
        .iter()
        .any(|request| request.call == Call::NewConversation)
    {
        Err("a fresh conversation's request is pending".to_string())
    } else if state
        .startup
        .iter()
        .any(|step| matches!(step, StartupStep::Carry { .. }))
    {
        Err("a setting is carried to a fresh conversation".to_string())
    } else {
        Ok(())
    }
}

/// A request without a title still needs a heading. Repeating that
/// heading in the warning about unusable choices identifies no action.
const GENERIC_PERMISSION_TITLE: &str = "The agent asks for permission";

/// A choice must name what the user picks and identify it to the agent
/// (R-2G0T3). The stream's IDs are unique by construction, but if Allow
/// and Reject share an agent ID, both send the same answer. ACP decodes
/// missing and null fields as empty strings, which older builds saved.
fn invalid_permission_options<'a>(
    options: impl Iterator<Item = (&'a str, &'a str)>,
) -> Option<&'static str> {
    let mut ids = std::collections::HashSet::new();
    for (label, id) in options {
        if label.trim().is_empty() {
            return Some("with a choice that has no name");
        }
        if id.is_empty() {
            return Some("with a choice that has no answer to send back");
        }
        if !ids.insert(id) {
            return Some("with two choices that send the same answer");
        }
    }
    None
}

impl PermissionWait {
    /// Check every saved choice, even an Allow hidden because this request
    /// lost its action. Its ID could be the one a refusal would send.
    fn invalid_choices(&self) -> Option<&'static str> {
        invalid_permission_options(
            self.options
                .iter()
                .map(|o| (o.label.as_str(), o.acp_id.as_str())),
        )
    }
}

/// End a waiting permission request as cancelled: for the agent too when
/// `answer`, and for viewers.
fn withdraw_permission(wait: PermissionWait, answer: bool, out: &mut Effects) {
    if answer {
        out.send(
            OutboundKind::PermissionAnswer,
            &json!({ "jsonrpc": "2.0", "id": wait.rpc_id,
                     "result": { "outcome": { "outcome": "cancelled" } } }),
        );
    }
    out.event(DirectAgentOutput::PermissionResolved {
        resolved_at_ms: out.event_time,
        request_id: wait.request_id,
        outcome: PermissionOutcome::Cancelled,
    });
}

/// A candidate's cancellation has the same wire reply but delays
/// its notice until the switch.
fn send_permission_cancel(id: &Value, out: &mut Effects) {
    out.send(
        OutboundKind::PermissionAnswer,
        &json!({ "jsonrpc": "2.0", "id": id,
                 "result": { "outcome": { "outcome": "cancelled" } } }),
    );
}

/// Answer the agent's permission request `id` as cancelled, at once, and
/// say why in a warning notice: a request this driver will not hold, or
/// will not let be approved (`refusal` completes "the agent asked for
/// permission ...").
///
/// The title identifies the request without reconstructing an action from
/// paths or private tool inputs. Only suggest a remedy when the cause is known.
fn cancel_permission(
    id: Value,
    title: Option<&str>,
    refusal: &str,
    next_step: Option<&str>,
    out: &mut Effects,
) {
    send_permission_cancel(&id, out);
    let mut text = String::from("Farhelm refused a request");
    if let Some(title) = title.map(str::trim)
        && !matches!(title, "" | GENERIC_PERMISSION_TITLE)
    {
        text.push_str(&format!(" for \"{}\"", clamp_label(title)));
    }
    text.push_str(&format!(": the agent asked for permission {refusal}."));
    if let Some(step) = next_step {
        text.push(' ');
        text.push_str(step);
    }
    out.notice(NoticeKind::Warning, text);
}

/// Answer the agent's form `id` without its contents: `decline` or `cancel`,
/// ACP's two ways to say no. `kind` says whether the user chose it, which
/// decides whether losing it on the way is worth telling them.
fn refuse_form(id: &Value, action: &str, kind: OutboundKind, out: &mut Effects) {
    out.send(
        kind,
        &json!({ "jsonrpc": "2.0", "id": id, "result": { "action": action } }),
    );
}

/// Why a request from a format 1 or 2 checkpoint has no action
/// ([`refusal_only_notice`]).
const DETAILS_NOT_SAVED: &str = "An earlier version of Farhelm saved a waiting permission request \
                                 without the details of what it asks to do, so Farhelm cannot show \
                                 them";

/// Why a request from a format 3 to 8 checkpoint has its action dropped
/// ([`refusal_only_notice`]): the older build may have misread or shortened
/// it, or missed a later report about it. "May", since the checkpoint
/// cannot say whether any of that happened.
const DETAILS_OUTDATED: &str = "An earlier version of Farhelm saved a waiting permission request \
                                whose details may be incomplete or outdated, so Farhelm hid them";

/// What a restore tells viewers about `wait`, a pending request it leaves
/// without its action ([`PermissionWait::details`],
/// [`AcpDriver::on_restored`]): `why`, and what can still be done with it.
/// With a choice that refuses, it takes only a refusal; without one, any
/// answer cancels it.
fn refusal_only_notice(why: &str, wait: &PermissionWait) -> String {
    if wait.options.iter().any(|option| !approves(&option.kind)) {
        format!("{why}. You can only refuse this request.")
    } else {
        format!(
            "{why}. This request has no option to refuse, so choosing any option cancels it \
             instead of approving it."
        )
    }
}

/// Fit the pending list, including any candidate, without changing the
/// exact action or options (R-2G0T3). Count each snapshot object alone.
/// Even the array punctuation would strand a valid format 4 checkpoint
/// at the limit. Give the oldest requests first claim on spare space,
/// since the user can already be looking at the first one's wait.
///
/// On refusal leave all existing waits alone. On success the driver
/// saves the fitted list as-is, so re-checkpointing uses the same bound.
fn fit_permissions<'a>(waits: impl Iterator<Item = &'a mut PermissionWait>) -> Result<(), usize> {
    fit_permission_times(waits.map(|wait| (permission_request(wait), &mut wait.requested_at_ms)))
}

/// Charge both protocols for exactly what the snapshot carries. Each
/// driver keeps its own callback data, so the only field this can change
/// is the optional observation time paired with each request.
pub(crate) fn fit_permission_times<'a>(
    waits: impl Iterator<Item = (PermissionRequest, &'a mut Option<u64>)>,
) -> Result<(), usize> {
    let mut exact = 0usize;
    let mut times = Vec::new();
    for (mut request, time) in waits {
        let size = |request: &PermissionRequest| {
            serde_json::to_vec(request)
                .expect("permission request encodes")
                .len()
        };
        let bytes = size(&request);
        if request.requested_at_ms.take().is_some() {
            let without = size(&request);
            times.push((time, bytes - without));
            exact += without;
        } else {
            exact += bytes;
        }
    }
    if exact > MAX_PENDING_PERMISSION_BYTES {
        return Err(exact);
    }
    let mut spare = MAX_PENDING_PERMISSION_BYTES - exact;
    for (time, bytes) in times {
        if bytes <= spare {
            spare -= bytes;
        } else {
            *time = None;
        }
    }
    Ok(())
}

/// The request in viewer format. This serves the checkpoint size and
/// validity checks too. A caller actually offering the request must
/// first rule out [`PermissionWait::invalid_choices`].
///
/// A viewer gets the whole action, or, for one
/// without it (adopted from an older format, [`PermissionWait::details`]),
/// with the title alone and only the options that refuse. Such a request
/// takes no answer that approves (`RespondPermission`), so a viewer must
/// never offer one: a choice that can only fail would leave the ask bar
/// waiting on an answer that never comes. With no refusing option among
/// them, every option is listed, since a request with none cannot be shown,
/// and choosing any of them answers the request cancelled.
fn permission_request(wait: &PermissionWait) -> PermissionRequest {
    let details = wait.details.as_ref();
    let refusal_only =
        details.is_none() && wait.options.iter().any(|option| !approves(&option.kind));
    PermissionRequest {
        child: false,
        requested_at_ms: wait.requested_at_ms,
        request_id: wait.request_id.clone(),
        tool_call: wait.tool_call.clone(),
        title: wait.title.clone(),
        locations: details.map(Details::locations).unwrap_or_default(),
        body: details.map(Details::body).unwrap_or_default(),
        options: wait
            .options
            .iter()
            .filter(|option| !refusal_only || !approves(&option.kind))
            .map(|option| PermissionOption {
                id: option.id.clone(),
                label: option.label.clone(),
                kind: match option.kind.as_str() {
                    "allow_always" => PermissionOptionKind::AllowAlways,
                    "reject_once" => PermissionOptionKind::RejectOnce,
                    "reject_always" => PermissionOptionKind::RejectAlways,
                    // ACP's `allow_once`, and anything newer, which the
                    // viewer shows as a plain choice.
                    _ => PermissionOptionKind::AllowOnce,
                },
            })
            .collect(),
    }
}

/// Older checkpoints remember reply and thought omissions as unhandled
/// kinds. They never spent the compatibility notice for unknown updates.
fn unhandled_notice(kind: &str) -> Option<&'static str> {
    match kind {
        "agent_message_chunk content" | "agent_thought_chunk content" => None,
        "tool_call without a readable ID" | "tool_call_update without a readable ID" => {
            Some("The agent reported tool activity that Farhelm couldn't match to a tool call.")
        }
        "user_message_chunk content" => Some("Part of an earlier message can't be shown here."),
        _ => Some("The agent sent an update that this version of Farhelm doesn't show."),
    }
}

/// Only short protocol identifiers belong in the log. Both method and
/// update names come from the agent and can contain arbitrary text.
fn unhandled_log_label(kind: &str) -> &str {
    let label = match kind {
        "tool_call without a readable ID" => "tool_call_without_id",
        "tool_call_update without a readable ID" => "tool_call_update_without_id",
        "user_message_chunk content" => "user_message_chunk_content",
        _ => kind.strip_prefix("notification ").unwrap_or(kind),
    };
    if label.len() <= 64
        && label.split('/').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
    {
        label
    } else {
        "unknown"
    }
}

/// The text of a content block, when it is text.
fn content_text(content: &Value) -> Option<String> {
    (content.get("type").and_then(Value::as_str) == Some("text"))
        .then(|| content.get("text").and_then(Value::as_str))
        .flatten()
        .map(str::to_string)
}

fn tool_kind(kind: Option<&str>) -> ToolKind {
    match kind {
        Some("read") => ToolKind::Read,
        Some("edit") => ToolKind::Edit,
        Some("delete") => ToolKind::Delete,
        Some("move") => ToolKind::Move,
        Some("search") => ToolKind::Search,
        Some("execute") => ToolKind::Execute,
        Some("think") => ToolKind::Think,
        Some("fetch") => ToolKind::Fetch,
        _ => ToolKind::Other,
    }
}

fn tool_outcome(status: Option<&str>) -> Option<ToolOutcome> {
    match status {
        Some("completed") => Some(ToolOutcome::Completed),
        Some("failed") => Some(ToolOutcome::Failed),
        _ => None,
    }
}

fn tool_locations(locations: &[AcpLocation]) -> Vec<ToolLocation> {
    fit_locations(
        locations
            .iter()
            .map(|location| ToolLocation {
                path: location.path.clone(),
                line: location.line,
            })
            .collect(),
    )
}

/// Count the parts [`body_part`] couldn't read, even when ACP supplies only
/// an image. An unreadable diff also makes the edit totals unknowable.
/// Permission requests take their action from [`Supplied::of`], whole or not at all.
fn tool_body(content: &[Value], clean: bool) -> (Vec<ToolBody>, Option<ToolDiffTotals>, u32) {
    let mut parts = Vec::new();
    let mut omitted = 0u32;
    let mut unknown_diffs = false;
    for part in content {
        if let Some(body) = body_part(part) {
            parts.push(body);
        } else {
            omitted = omitted.saturating_add(1);
            unknown_diffs |= part.get("type").and_then(Value::as_str) == Some("diff");
        }
    }
    fit_drawer(parts, clean, omitted, unknown_diffs)
}

/// Fit the visible text. Otherwise a long series of overwritten progress
/// updates can crowd the final result out of the event entirely.
fn fit_drawer(
    mut parts: Vec<ToolBody>,
    clean: bool,
    omitted: u32,
    unknown_diffs: bool,
) -> (Vec<ToolBody>, Option<ToolDiffTotals>, u32) {
    if clean {
        clean_command_text(&mut parts);
    }
    fit_body_with_omitted(parts, omitted, unknown_diffs)
}

/// Only a supplied body replaces the drawer and its counts together (R-77XBE).
fn updated_body(
    content: Option<&[Value]>,
    clean: bool,
) -> (Option<Vec<ToolBody>>, Option<ToolDiffTotals>, u32) {
    let Some(content) = content else {
        return (None, None, 0);
    };
    let (body, totals, omitted) = tool_body(content, clean);
    (Some(body), totals, omitted)
}

/// One part of a call's ACP content as the stream shows it: a diff, or a
/// content block of text. `None` for anything else (an image, a terminal,
/// a kind newer than this driver), which the stream has no way to show.
///
/// Also `None` for a diff whose texts are not what ACP defines: `newText`
/// must be a string (an empty one is an empty file), and `oldText` a
/// string, or null or absent for a new file. Reading any other value as
/// empty or absent would show an edit the agent never described, and a user
/// could allow it (R-2G0T3).
fn body_part(part: &Value) -> Option<ToolBody> {
    match part.get("type").and_then(Value::as_str) {
        Some("diff") => Some(ToolBody::Diff {
            truncated: false,
            path: part.get("path")?.as_str()?.to_string(),
            old_text: match part.get("oldText") {
                None | Some(Value::Null) => None,
                Some(old_text) => Some(old_text.as_str()?.to_string()),
            },
            new_text: part.get("newText")?.as_str()?.to_string(),
        }),
        Some("content") => part
            .get("content")
            .and_then(content_text)
            .map(|text| ToolBody::Text { text }),
        _ => None,
    }
}

/// The fields of a call's action one agent message gave (a `tool_call`, a
/// `tool_call_update`, a permission request's `toolCall`), each exactly as
/// given. A field the message left out is `None`, which keeps what the
/// call had, where an empty list it gave replaces it (ACP's update rule).
/// Only the display fields ACP defines (`title`, `content`, `locations`)
/// count. `rawInput`, whose shape is the agent's own and cannot be shown
/// faithfully, and `_meta` never do.
struct Supplied {
    title: Option<String>,
    locations: Option<Vec<KeptLocation>>,
    body: Option<Vec<KeptPart>>,
}

impl Supplied {
    /// A message that gave none of the fields: what [`drawer_update`]
    /// compares against when there is no kept action to compare with.
    const NOTHING: Supplied = Supplied {
        title: None,
        locations: None,
        body: None,
    };

    /// What `fields` gives, or `None` when a field it gives cannot be held
    /// whole: one Farhelm cannot read ([`ToolCallFields::malformed`]), a
    /// path the stream cannot carry, a content part it cannot show, or
    /// more locations or parts than its list bound. Such a field
    /// is never kept in part, since a permission request would then show
    /// part of what the user approves. A diff is kept without the
    /// byte-identical lines around its change that a viewer does not draw
    /// ([`diff_as_drawn`], R-BGGMT): every line that differs in any byte
    /// stays, and the viewer draws it as it would the whole texts.
    fn of(fields: &ToolCallFields) -> Option<Self> {
        if fields.malformed {
            return None;
        }
        let locations = match &fields.locations {
            None => None,
            Some(locations) if locations.len() > DIRECT_AGENT_MAX_LIST => return None,
            Some(locations) => Some(
                locations
                    .iter()
                    .map(|location| {
                        Some(KeptLocation {
                            path: wire_path(&location.path)?,
                            line: location.line,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?,
            ),
        };
        let body = match &fields.content {
            None => None,
            Some(content) if content.len() > DIRECT_AGENT_MAX_LIST => return None,
            Some(content) => Some(
                content
                    .iter()
                    .map(|part| match body_part(part)? {
                        ToolBody::Diff {
                            path,
                            old_text,
                            new_text,
                            ..
                        } => {
                            // Agents commonly send a whole file on both
                            // sides. The viewer draws only the changed lines,
                            // so the identical lines around them are dropped:
                            // a one-line edit to a large file then fits the
                            // pending budget, and what the viewer draws is
                            // exactly what it would draw from the whole file
                            // (`diff_as_drawn`, R-BGGMT).
                            let (old_text, new_text) =
                                diff_as_drawn(old_text.as_deref(), &new_text);
                            Some(KeptPart::Diff {
                                path: wire_path(&path)?,
                                old_text,
                                new_text,
                            })
                        }
                        ToolBody::Text { text } => Some(KeptPart::Text { text }),
                        ToolBody::Patch { .. } => None,
                    })
                    .collect::<Option<Vec<_>>>()?,
            ),
        };
        Some(Supplied {
            title: fields.title.clone(),
            locations,
            body,
        })
    }
}

impl CallAction {
    /// `base` with each field `supplied` gives in its place. With no `base`
    /// (a call whose action is not known), only a message that gives every
    /// field makes one known: a field taken from nowhere would be shown as
    /// empty when the agent had reported something there.
    fn merged(base: Option<&CallAction>, supplied: &Supplied) -> Option<CallAction> {
        match base {
            Some(base) => Some(base.with(supplied)),
            None => Some(CallAction::of(
                Some(supplied.title.clone()?),
                supplied.locations.clone()?,
                supplied.body.clone()?,
            )),
        }
    }

    /// This action with each field `supplied` gives in its place: what a
    /// message about a call whose action is known makes of it.
    fn with(&self, supplied: &Supplied) -> CallAction {
        CallAction::of(
            supplied.title.clone().or_else(|| self.title.clone()),
            supplied
                .locations
                .clone()
                .unwrap_or_else(|| self.details.locations.clone()),
            supplied
                .body
                .clone()
                .unwrap_or_else(|| self.details.body.clone()),
        )
    }

    /// An action of these fields, measured.
    fn of(title: Option<String>, locations: Vec<KeptLocation>, body: Vec<KeptPart>) -> CallAction {
        let mut action = CallAction {
            title,
            details: Details { locations, body },
            bytes: 0,
        };
        action.measure();
        action
    }

    /// Record its encoded size ([`CallAction::bytes`]).
    fn measure(&mut self) {
        self.bytes = serde_json::to_vec(self).map_or(usize::MAX, |bytes| bytes.len());
    }
}

impl Details {
    /// The locations as the stream carries them.
    fn locations(&self) -> Vec<ToolLocation> {
        self.locations
            .iter()
            .map(|location| ToolLocation {
                path: location.path.clone(),
                line: location.line,
            })
            .collect()
    }

    /// The body as the stream carries it.
    fn body(&self) -> Vec<ToolBody> {
        self.body
            .iter()
            .map(|part| match part {
                KeptPart::Diff {
                    path,
                    old_text,
                    new_text,
                } => ToolBody::Diff {
                    truncated: false,
                    path: path.clone(),
                    old_text: old_text.clone(),
                    new_text: new_text.clone(),
                },
                KeptPart::Text { text } => ToolBody::Text { text: text.clone() },
            })
            .collect()
    }
}

/// The drawer's update for what an agent message gave about a running
/// call's title, paths and content, cut to the transcript's bounds as every
/// drawer is; `None` when it gave none of them. A field left out is left
/// out of the update too, which keeps what the drawer shows. With the
/// call's kept action as `base`, a field the message gave that equals it
/// as the driver keeps it (`supplied`, [`Supplied::of`] the same message)
/// is left out as well: a permission request repeating its call's title is
/// no news for the drawer. The driver keeps a diff without the identical
/// lines around its change ([`diff_as_drawn`], R-BGGMT), and the drawer's
/// copy is reduced the same way ([`fit_body_with_omitted`]). So a diff
/// whose whole texts changed only in lines nobody is shown counts as equal too.
///
/// A request repeating terminal output can still change the display.
/// Even after adoption we have the raw action but may have lost the
/// fact that the drawer showed a cleaned copy.
fn drawer_update(
    id: String,
    fields: &ToolCallFields,
    base: Option<&CallAction>,
    supplied: &Supplied,
    clean: bool,
) -> Option<DirectAgentOutput> {
    let unchanged = |same: bool| base.is_some() && same;
    let title = fields
        .title
        .as_deref()
        .filter(|_| {
            !unchanged(base.and_then(|base| base.title.as_ref()) == supplied.title.as_ref())
        })
        .map(clamp_label);
    let locations = fields
        .locations
        .as_ref()
        .filter(|_| {
            !unchanged(base.map(|base| &base.details.locations) == supplied.locations.as_ref())
        })
        .map(|locations| tool_locations(locations));
    let content = fields.content.as_deref().filter(|_| {
        !unchanged(base.map(|base| &base.details.body) == supplied.body.as_ref())
            || supplied.body.iter().flatten().any(
                |part| matches!(part, KeptPart::Text{text} if super::ansi::output(text) != *text),
            )
    });
    let (body, diff_totals, omitted_parts) = updated_body(content, clean);
    (title.is_some() || locations.is_some() || body.is_some()).then_some(
        DirectAgentOutput::ToolCallUpdated {
            diff_totals,
            omitted_parts,
            id,
            title,
            locations,
            body,
        },
    )
}

/// Whether answering with an option of ACP kind `kind` lets the agent go
/// ahead: every kind but the two that refuse, as [`permission_request`]
/// shows any kind it does not know as a plain allow.
fn approves(kind: &str) -> bool {
    !matches!(kind, "reject_once" | "reject_always")
}

fn plan_entries(entries: &[Value]) -> Vec<PlanEntry> {
    entries
        .iter()
        .take(MAX_KEPT_LIST)
        .filter_map(|entry| {
            Some(PlanEntry {
                content: clamp_label(entry.get("content")?.as_str()?),
                status: match entry.get("status").and_then(Value::as_str) {
                    Some("in_progress") => PlanStatus::InProgress,
                    Some("completed") => PlanStatus::Completed,
                    _ => PlanStatus::Pending,
                },
            })
        })
        .collect()
}

fn commands_of(commands: &[Value]) -> Vec<CommandInfo> {
    commands
        .iter()
        .filter_map(|command| {
            let name = command.get("name")?.as_str()?;
            (wire_id(name) == name).then(|| CommandInfo {
                name: name.to_string(),
                description: command
                    .get("description")
                    .and_then(Value::as_str)
                    .map(clamp_label),
            })
        })
        .take(MAX_KEPT_LIST)
        .collect()
}

/// ACP's session configuration options onto the stream's. An option whose
/// ID, or a value whose ID, the stream cannot carry is left out (ACP's IDs
/// are short machine names in practice), so every ID a viewer echoes back
/// is the agent's own. Grouped choices are flattened.
/// The mode has its own fields in SessionMeta. Keeping it here too
/// would let an optional category make it a model, or a missing
/// currentValue show the first choice as current.
fn config_options(options: &[Value], mode_id: Option<&str>) -> Vec<ConfigOption> {
    config_options_with_defaults(options, mode_id, &mut Vec::new(), None)
}

/// Record defaults after filtering so the positions match the actual
/// menu even if we skipped a malformed option or two IDs coincide.
/// Candidates also keep the controls and choices needed to settle
/// setup, even when the agent moves them past the displayed prefix.
fn config_options_with_defaults(
    options: &[Value],
    mode_id: Option<&str>,
    unstated: &mut Vec<usize>,
    targets: Option<&clear::MenuTargets>,
) -> Vec<ConfigOption> {
    unstated.clear();
    let parsed = options.iter().filter_map(|option| {
        let id = option.get("id")?.as_str()?;
        if Some(id) == mode_id || !fits_stream_id(id) {
            return None;
        }
        let category = match option.get("category").and_then(Value::as_str) {
            Some("model") => ConfigCategory::Model,
            Some("thought_level") => ConfigCategory::Effort,
            _ => ConfigCategory::Other,
        };
        // Match labels against the same ID the menu will use, even
        // when the agent sends a number as its current value.
        let reported = match option.get("currentValue") {
            Some(Value::String(value)) => Some(value.clone()),
            Some(other) if !other.is_null() => Some(other.to_string()),
            _ => None,
        };
        let choices = if let Some(targets) = targets
            && category != ConfigCategory::Other
        {
            targets.choices(category, option, reported.as_deref())
        } else {
            let mut choices = Vec::new();
            collect_choices(option.get("options"), &mut choices);
            choices
        };
        let defaulted = reported.is_none();
        let current = reported.or_else(|| choices.first().map(|choice| choice.id.clone()))?;
        if wire_id(&current) != current {
            return None;
        }
        Some((
            ConfigOption {
                id: id.to_string(),
                name: clamp_label(option.get("name").and_then(Value::as_str).unwrap_or(id)),
                category,
                current,
                pending: None,
                choices,
            },
            defaulted,
        ))
    });
    let kept = match targets {
        Some(targets) => targets.controls(parsed),
        None => parsed.take(MAX_KEPT_LIST).collect(),
    };
    kept.into_iter()
        .enumerate()
        .map(|(index, (option, defaulted))| {
            if defaulted {
                unstated.push(index);
            }
            option
        })
        .collect()
}

/// Take an agent at its word that a setting change went through when its
/// answer lists the option (`reported`, as the agent wrote it) with no
/// current value but still offers `value` among its choices: the value
/// asked for is filled in as the option's current one. Left alone, the
/// driver's reading of the answer ([`config_options`]) would fill in the
/// first choice, and the session would show a value neither the user
/// asked for nor the agent stated, unlike an answer that sends no
/// configuration, which keeps the value asked for. An option that does
/// not list `value` is left as it is, for [`Menu::setting_not_taken`]
/// to warn about.
fn fill_unstated_current(reported: &mut [Value], option_id: &str, value: &str) {
    let Some(option) = reported
        .iter_mut()
        .find(|option| option.get("id").and_then(Value::as_str) == Some(option_id))
    else {
        return;
    };
    if option
        .get("currentValue")
        .is_some_and(|current| !current.is_null())
    {
        return;
    }
    let mut choices = Vec::new();
    collect_choices(option.get("options"), &mut choices);
    if !choices.iter().any(|choice| choice.id == value) {
        return;
    }
    if let Some(fields) = option.as_object_mut() {
        fields.insert("currentValue".to_string(), Value::String(value.to_string()));
    }
}

/// Warnings and Guarded must agree on whether the agent stated a mode.
/// Other settings can stringify values or infer one from the choices.
fn reported_mode_id(option: &Value) -> Option<String> {
    option
        .get("currentValue")
        .and_then(Value::as_str)
        .filter(|value| fits_stream_id(value))
        .map(str::to_owned)
}

/// Keep one position per ID, giving a bypass label precedence wherever
/// it occurs. A later duplicate can disqualify an asking mode even after
/// the list fills, both live and on adoption (R-3CZP5).
fn keep_mode(modes: &mut Vec<ModeInfo>, choice: ModeInfo, adapter: &dyn AcpAdapter, limit: usize) {
    if let Some(prior) = modes.iter_mut().find(|mode| mode.id == choice.id) {
        if adapter.is_unrestricted_mode(&choice) {
            *prior = choice;
        }
    } else if modes.len() < limit {
        modes.push(choice);
    }
}

/// A mode can follow more settings than the generic menu keeps. Read
/// the original list, and accept only an explicit, usable current ID.
/// A duplicate must not hide a conflicting bypass label (R-3CZP5).
fn mode_from_config_options(
    options: &[Value],
    id: &str,
    adapter: &dyn AcpAdapter,
) -> Option<(Vec<ModeInfo>, Option<String>)> {
    let option = options
        .iter()
        .find(|option| option.get("id").and_then(Value::as_str) == Some(id))?;
    let current = reported_mode_id(option);
    let mut modes: Vec<ModeInfo> = Vec::new();
    for_each_select_option(option.get("options"), &mut |value, name, description| {
        let choice = ModeInfo {
            id: value.to_owned(),
            name: adapter.mode_label(name),
            description: description.map(clamp_label),
        };
        keep_mode(&mut modes, choice, adapter, MAX_KEPT_LIST);
        true
    });
    Some((modes, current))
}

/// Ordinary settings keep their first choices in wire order, including
/// duplicates. Only modes need a single entry per ID for snapshot trimming.
fn collect_choices(options: Option<&Value>, choices: &mut Vec<ConfigChoice>) {
    for_each_select_option(options, &mut |value, name, _| {
        choices.push(ConfigChoice {
            id: value.to_owned(),
            name: clamp_label(name),
        });
        choices.len() < MAX_KEPT_LIST
    });
}

/// Flatten ACP select groups, skipping IDs that could not be echoed
/// verbatim. Returning false stops the walk even inside a group.
/// Modes must scan the tail for duplicates. A clear may need a
/// late model or effort choice to interpret the agent's answer.
fn for_each_select_option(
    options: Option<&Value>,
    visit: &mut impl FnMut(&str, &str, Option<&str>) -> bool,
) -> bool {
    let Some(options) = options.and_then(Value::as_array) else {
        return true;
    };
    for option in options {
        if let Some(group) = option.get("options") {
            if !for_each_select_option(Some(group), visit) {
                return false;
            }
        } else if let Some(value) = option.get("value").and_then(Value::as_str)
            && fits_stream_id(value)
            && !visit(
                value,
                option.get("name").and_then(Value::as_str).unwrap_or(value),
                option.get("description").and_then(Value::as_str),
            )
        {
            return false;
        }
    }
    true
}

/// How a carried setting ([`StartupStep::Carry`]) applies to the
/// configuration the agent last reported.
enum CarriedChoice {
    /// An option of its category already has it as its current value.
    Current,
    /// The option with this ID is set to it: the option lists it, or, while
    /// the new conversation has reported no configuration, the old one
    /// reported it as that option's current value ([`carried_choice`]).
    /// Carry the resolved menu position too, so a bare success for
    /// one option cannot confirm another with the same ID.
    Set(String, String, Option<usize>),
    /// No option of its category offers it.
    NotOffered,
}

/// Why a saved state's phase, turn, startup steps and pending requests
/// cannot all be true at once, if they cannot (R-HADPJ). A run continued
/// from such a state would act on a contradiction, at once or after a
/// later input: an answer to an opening or setup request sends the launch
/// prompt into a turn the agent does not take prompts in (a panic in debug
/// builds, a superseded turn in release ones) or a second time, a failed
/// run comes back to life, or a clear's late answer replaces the
/// conversation under a turn.
///
/// Each check is a property every build that writes checkpoints keeps
/// (formats 1 to 15, R-AE47K), so no session a running host holds is
/// refused by it:
///
/// - A turn opens only in a ready session: the launch prompt moves the
///   phase to ready before it is sent, queued prompts go only to a ready
///   one, and a clear is refused while a turn runs. A run that failed
///   keeps whatever turn it had.
/// - The launch prompt is a step of the launch's own setup, added last and
///   once, and it exists only while that setup runs: the step that queues
///   it also enters the configuring phase, and sending it leaves that
///   phase. A clear's setup never has one. A failed run keeps the steps
///   `on_end` leaves when the agent ends during setup (it does not clear
///   them), which nothing ever sends.
/// - Each request that moves the run through its life (`initialize`, the
///   launch's opening, a clear's `session/new`, a setup step) is pending
///   only in the phase that sent it: the phase moves on only in the
///   handler of its answer, after the request is gone, and every way out
///   early removes it. They go out one at a time, each after the answer to
///   the one before.
/// - A failed run has no pending request: both ways a run fails clear
///   them, and a failed run takes no input that sends one.
/// - Only a refused saved choice can leave a fallback pending. Every
///   transition to Ready consumes or discards it. Failure can retain it.
/// - A form waits only in a ready session's open turn, asked for by a
///   connection that was offered forms ([`questions_inconsistent`]).
fn consistency_refusal(state: &AcpState) -> Option<String> {
    let failed = matches!(state.phase, Phase::Failed { .. });
    let answerable = state
        .turn
        .as_ref()
        .filter(|turn| state.phase == Phase::Ready && !turn.cancel_sent);
    if let Some(why) = questions_inconsistent(
        &state.questions,
        state.forms_offered,
        answerable.map(|turn| turn.turn),
        state.run_tag,
        state.next_question,
        state.permissions.iter().map(|wait| wait.rpc_id.clone()),
    ) {
        return Some(why);
    }
    // Only setup can owe a fallback update. A failed setup can still
    // hold the flag but never applies it. In Ready it would leak into
    // the next clear, possibly turning defaults into saved choices.
    if state.config_fallback
        && (state.persisted_overrides.is_none()
            || !(failed || matches!(state.phase, Phase::Configuring | Phase::Clearing)))
    {
        return Some(
            "a model or effort fallback recorded without saved choices or outside setup".into(),
        );
    }
    let starting = match &state.phase {
        Phase::Failed { .. } | Phase::Ready => None,
        Phase::Clearing => Some("a conversation clear is being set up"),
        Phase::NotStarted | Phase::Initializing | Phase::Opening | Phase::Configuring => {
            Some("the session is starting")
        }
    };
    if let Some(when) = starting
        && state.turn.is_some()
    {
        return Some(format!("a turn open while {when}"));
    }
    if !failed {
        let prompts = state
            .startup
            .iter()
            .filter(|step| matches!(step, StartupStep::Prompt { .. }))
            .count();
        if prompts > 1 {
            return Some(format!("{prompts} initial prompts"));
        }
        if prompts == 1 {
            if !matches!(state.startup.back(), Some(StartupStep::Prompt { .. })) {
                return Some("an initial prompt ahead of other setup steps".to_string());
            }
            // Checked against the phase rather than the turn: a clear's
            // setup has no turn open and a setup request legitimately
            // pending, and that request's answer would replay the launch
            // prompt into the new conversation. In a ready session the
            // request check below already refuses the setup request whose
            // answer would send it; this check refuses the stray prompt
            // there too, as defence in depth.
            if state.phase != Phase::Configuring {
                return Some("an initial prompt outside the launch's setup".to_string());
            }
        }
    }
    let mut lifecycle = 0;
    for request in &state.requests {
        // The phases a writer can leave each request pending in. A request
        // the user's own input sent (a prompt, a mode or setting change) is
        // not tied to one beyond the run being alive.
        let (what, pending_in): (&str, &[Phase]) = match &request.call {
            Call::Initialize => ("the protocol's initialize", &[Phase::Initializing]),
            Call::NewSession | Call::ResumeSession { .. } | Call::LoadSession { .. } => {
                ("the launch's opening", &[Phase::Opening])
            }
            Call::NewConversation => ("a conversation clear's request", &[Phase::Clearing]),
            Call::SetMode { startup: true, .. } | Call::SetConfig { startup: true, .. } => {
                ("a setup request", &[Phase::Configuring, Phase::Clearing])
            }
            Call::Prompt { .. }
            | Call::SetMode { startup: false, .. }
            | Call::SetConfig { startup: false, .. } => {
                if failed {
                    return Some("a request pending in a failed run".to_string());
                }
                continue;
            }
        };
        if !pending_in.contains(&state.phase) {
            return Some(format!("{what} pending outside its phase"));
        }
        lifecycle += 1;
    }
    if lifecycle > 1 {
        return Some(format!(
            "{lifecycle} startup or clear requests pending at once"
        ));
    }
    None
}

/// Where carried `value` stands among the options of `category`. Matched
/// by exact choice ID only: the value is the protocol ID the old
/// conversation reported, unlike a launch's selector ([`find_choice`]),
/// which a user typed and may name a choice by its label; a label match
/// here could pick a different choice that happens to be called the same.
/// A candidate skips only when the first established value matches.
/// An earlier control can offer the choice without reporting a value.
/// Setting it can make it active. A matching value further down the
/// menu can't override an earlier established one.
///
/// An active value needs nothing sent even when its choice list
/// does not hold it, unless `unknown` says the configuration
/// held is the old conversation's or predates the model change
/// ([`StartupStep::Carry`]). Then an option that has the value as its
/// current one is set to it whether or not it lists it: the old
/// conversation reported it there, and its choice list is no evidence of
/// what the agent offers now, so calling it not offered would warn
/// about a configuration the agent has not reported yet. When several
/// controls qualify, send the request to the first one in wire order.
///
/// A `currentValue` that was not a JSON string is held as its JSON text
/// ([`config_options`]). In that window it is sent back as that
/// text (the number `3` as the string
/// `"3"`). An agent that refuses it answers with an error, which shows a
/// warning as any refused setting change does.
fn carried_choice(
    settings: &ConversationSettings,
    category: ConfigCategory,
    value: &str,
    unknown: bool,
    setup: SetupKind,
) -> CarriedChoice {
    let mut options = settings
        .config_options
        .iter()
        .enumerate()
        .filter(|(_, option)| option.category == category);
    if !unknown
        && match setup {
            SetupKind::Candidate => settings
                .first_stated(category)
                .is_some_and(|index| settings.config_options[index].current == value),
            SetupKind::Launch | SetupKind::LegacyClear => {
                options.clone().any(|(_, option)| option.current == value)
            }
        }
    {
        return CarriedChoice::Current;
    }
    options
        .find(|(_, option)| {
            option.choices.iter().any(|choice| choice.id == value)
                || (unknown && option.current == value)
        })
        .map_or(CarriedChoice::NotOffered, |(index, option)| {
            CarriedChoice::Set(option.id.clone(), value.to_string(), Some(index))
        })
}

/// Where a launch's deferred `selector` stands (`opened`), matched as any
/// launch selector is ([`find_choice`]: by ID, then by label), unlike a
/// carried value. A choice that is current needs nothing sent unless
/// `unknown` says the configuration held predates the model change
/// ([`StartupStep::Carry`]).
fn launch_choice(
    options: &[ConfigOption],
    category: ConfigCategory,
    selector: &str,
    unknown: bool,
) -> CarriedChoice {
    match find_choice(options, category, selector) {
        Some((_, _, true)) if !unknown => CarriedChoice::Current,
        Some((option, choice, _)) => CarriedChoice::Set(option, choice, None),
        None => CarriedChoice::NotOffered,
    }
}

/// The option and choice that set `category` to `wanted`, a launch's
/// selector, and whether that choice is already the option's current value.
/// Options are tried in order, and within each a choice matches by ID first,
/// then by name ignoring ASCII case, since the selector is what a user typed
/// and may name a choice by its label. A carried value never comes through
/// here: [`carried_choice`] matches by ID only.
fn find_choice(
    options: &[ConfigOption],
    category: ConfigCategory,
    wanted: &str,
) -> Option<(String, String, bool)> {
    options
        .iter()
        .filter(|option| option.category == category)
        .find_map(|option| {
            let choice = option
                .choices
                .iter()
                .find(|choice| choice.id == wanted)
                .or_else(|| {
                    option
                        .choices
                        .iter()
                        .find(|choice| choice.name.eq_ignore_ascii_case(wanted))
                })?;
            Some((
                option.id.clone(),
                choice.id.clone(),
                option.current == choice.id,
            ))
        })
}

fn stop_reason(reason: Option<&str>) -> StopReason {
    match reason {
        Some("max_tokens") => StopReason::MaxTokens,
        Some("max_turn_requests") => StopReason::MaxTurnRequests,
        Some("refusal") => StopReason::Refusal,
        Some("cancelled") => StopReason::Cancelled,
        _ => StopReason::EndTurn,
    }
}

/// A `file://` URI for an absolute host path, percent-encoding every byte
/// outside RFC 3986's unreserved set and `/`.
fn file_uri(path: &str) -> String {
    let mut uri = String::from("file://");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

#[cfg(test)]
pub(crate) mod tests;
