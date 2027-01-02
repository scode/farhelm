//! The direct agent's checkpoint: the blob the runtime hands its agent host,
//! and reads back from it when it adopts the host again.
//!
//! **Every format this module ever writes is read by every later
//! supervisor** (`CONTRACT.md`, R-AE47K). An agent host outlives
//! supervisor upgrades and holds only the latest checkpoint (its initial
//! one included), so the blob a supervisor of one release wrote is the only
//! state a supervisor of any later release can adopt the session from. A
//! format is therefore frozen once it ships: a change is a new format
//! version beside it, never an edit of it, and each emitted format keeps a
//! golden blob under test (`tests/fixtures/direct-agent-checkpoint/`).
//!
//! ## Layout
//!
//! `FHDA`, then the format version as a big-endian u16, then the format's
//! body. Format 1's body is one JSON object ([`CheckpointV1Out`]): the
//! launch plan, the protocol driver's state, and the runtime's. The parts
//! the format owns are decoded strictly (`deny_unknown_fields`), so a blob
//! that does not match the format exactly is refused rather than half-read.
//!
//! Format 2 has format 1's body exactly, and adds only values its parts
//! may hold: a fresh conversation being opened mid-run (`/clear`) is a
//! driver phase and a pending request of kinds
//! format 1 never had, and its `session/new` and setup steps write-ahead
//! messages of new kinds ([`OutboundKind::NewConversation`],
//! [`OutboundKind::ClearSetup`]). Every format-1 reader
//! refuses those strictly, as it must, and a supervisor that read them as
//! format 1 would refuse the host as unusable rather than newer; the new
//! number makes such a supervisor say a newer Farhelm wrote the checkpoint
//! (`Unreadable::is_newer_format`) and leave the host alone. For the same
//! reason a body under format 1's header that holds one of those values
//! is refused as corrupt: no format-1 writer produced it. A build writes
//! its one format whatever the session is doing (a clear in flight or not),
//! so a checkpoint's format never depends on that.
//!
//! Format 3 has format 2's body, and changes
//! one part: the ACP driver's state gives every tool call instance a stream
//! ID of its own (R-5B6V2), so it holds the run's tag, its call count and
//! the calls it remembers (`calls`) in place of formats 1 and 2's list of
//! running calls (`open_tools`). A format 1 or 2 state is read by turning
//! each running call into a remembered one under the ID it was already
//! shown with, so its later updates still reach its drawer. As for format
//! 2, a body under an older header that holds format 3's fields is refused
//! as corrupt, and so is one under format 3's header that holds
//! `open_tools` (`super::acp::state_fits_format`).
//!
//! Format 4 adds the distinction between the launch's selectors and the
//! exact choice IDs a Restart carries. The driver also remembers accepted
//! switches and whether setup still owes an update after a fallback.
//! Even an explicit default for one of those fields under an earlier
//! header is corrupt. Check for the keys before applying serde defaults.
//!
//! Format 5 keeps the observation time of a pending permission request
//! even if its transcript row has scrolled out. It also distinguishes
//! observed turn finishes from older writers' possibly synthetic times.
//!
//! Format 6 keeps a prompt's recordings. In the queue they're frozen
//! driver state. In either transcript they're optional display data.
//! Losing them means showing the prompt in full.
//!
//! Format 7 keeps the driver's record that it lost track of the agent's
//! tool calls. Without it a supervisor restart after lost output would let
//! a request about an unseen call be approved again (R-2G0T3). It also
//! keeps the ID a waiting prompt was sent with, so the app that sent it
//! still recognizes it after a supervisor restart. In either transcript an
//! ID is an ordinary part of its event.
//!
//! Format 8 keeps the forms the agent asked the user to fill in: those still
//! waiting, whether this connection was offered them at all, and the user's
//! answer until the agent's host has taken it
//! ([`OutboundKind::QuestionResponse`]). An older checkpoint holds none of
//! it and is of a connection that was never offered forms, so it is read as
//! exactly that. A resolved question in either transcript is an ordinary
//! event.
//!
//! Format 9 has format 8's body, field for field. Its number is what tells
//! its permission requests apart from those of earlier builds, which could
//! misread, shorten or lose part of what a request or a tool call message
//! said. Nothing in an older state shows whether that happened, so a restore
//! from one trusts none of it: a waiting request can only be refused, and a
//! running call's kept action is forgotten
//! ([`super::driver::DirectAgentDriver::on_restored`]).
//!
//! All formats decode through the same reader. The
//! parts that hold the stream's own types (transcript events, the driver's
//! session meta and plan) are kept as JSON values and decoded tolerantly:
//! the stream's types change with the helm protocol, and an event a later
//! build cannot read costs that event (an omitted marker in its place), not
//! the session.
//!
//! Format 10 adds the prompt record, the list of undelivered prompts,
//! the number of successful clears, IDs on prompt intents and turns,
//! and evidence of which requests the agent has read. A pre-10
//! checkpoint gets its missing IDs from the run and position on restore.
//!
//! Format 11 adds the Codex protocol, its Guarded reviewer and a second
//! ID on each Codex prompt write. Only that second ID goes to Codex.
//! It also distinguishes a held steer from a prompt for a later turn.
//!
//! Format 12 keeps the Codex model check with the start that requested it.
//! Format 11 could record acceptance without ever issuing that read. After
//! journal replay the driver must settle such a switch without waiting for
//! a reply that cannot come.
//!
//! Format 13 adds optional context to Codex's frozen settings. Older
//! readers would refuse the entire session on seeing the new field.
//! An unusable reading in format 13 costs only that reading.
//!
//! Format 14 records the last permission command and run-long warnings.
//! The adapter owns the native request and its dispatch state. Neither
//! record grants a new viewer permission to repeat a command.
//!
//! Format 15 adds Claude and preserves the sender on launch, queued
//! and undelivered prompts. A prompt carries the SDK UUID alongside
//! the viewer's ID, reusing the field Codex introduced in format 11.
//!
//! Format 16 keeps the ACP Restart's choice of opening method, the ID
//! of a load in progress or interrupted, and the load error on a fallback
//! resume. A supervisor adopting an older run keeps its resume-first order.
//!
//! Format 17 adds a manual compaction to the write-ahead record. The
//! driver keeps the operation's identity and evidence across adoption.
//!
//! Format 18 keeps the steers Codex accepted but hasn't added to the
//! conversation, when the host took each prompt in the record, and
//! whether an ACP prompt was sent into an open turn. Older supervisors
//! recorded an accepted steer as read, and it stays so.
//!
//! Format 19 comes with the Claude adapter that reports the effort in use
//! and keeps its last report. An older supervisor would refuse that
//! adapter's messages and end the session, so it has to refuse the blob.
//!
//! Format 20 keeps an ACP clear beside the old conversation until the
//! new one is ready. An older checkpoint still waiting for `session/new`
//! can do the same. One already setting up the new conversation has lost
//! the old one. Even when saved again it stays in `Clearing` without a
//! separate clear, so adoption knows which conversation owns setup.
//! A candidate's menus can age like the run's own stream metadata.
//! If one no longer reads, the adopter keeps the old conversation and
//! drops the clear once it finishes replaying the journal (R-AE47K).
//!
//! Format 21 lets one message to the agent carry several prompts, since
//! everything that waited for a turn goes out as that turn. The
//! write-ahead record, the open turn and a driver's unanswered
//! submissions each name the later prompts in a list of their own,
//! `joined`. It is absent for a message with a single prompt, and no
//! writer ever leaves it empty ([`super::prompts::joined`]).
//!
//! ## Restored blobs are untrusted
//!
//! The blob comes back from a process on the same machine that the
//! supervisor did not write as itself, so a restore treats it like any
//! other input crossing a boundary (R-N3SAM, R-VTYRT, R-4QTDA): the size
//! is checked before parsing, every list the runtime keeps is bounded
//! again, every restored event is validated and fitted to the stream's
//! bounds, and a damaged event is replaced with a notice. A malformed
//! frozen field makes the whole blob unreadable, except for the optional
//! reading above. An unreadable blob leaves the host unavailable and intact:
//! never killed, never overwritten (`super::runtime`).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use farhelm_proto::direct_agent::{DirectAgentOutput, NoticeKind, validate_recordings};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::driver::{LaunchPlan, OutboundKind};
use super::prompts::{PromptRecord, UndeliveredList};
use super::transcript::{
    MAX_EVENT_BYTES, TRANSCRIPT_EVENTS, current_run_may_have_lost_output, cut_to_fit, encoded_len,
    fit_event, fits_stream_id, restore_part_count, tool_body_mut,
};

/// The blob's first four bytes.
pub(crate) const MAGIC: [u8; 4] = *b"FHDA";

/// Checkpoint format 1, which every later build reads (R-AE47K), and no
/// longer writes.
pub(crate) const FORMAT_V1: u16 = 1;

/// Checkpoint format 2, which every later build reads, and no longer
/// writes: format 1's body, whose parts may also hold the mid-run clear's
/// values (module docs).
pub(crate) const FORMAT_V2: u16 = 2;

/// Checkpoint format 3, format 2's body, whose
/// ACP driver state remembers tool call instances by minted stream IDs
/// (module docs).
pub(crate) const FORMAT_V3: u16 = 3;

/// Format 4 introduced saved model and effort choices.
pub(crate) const FORMAT_V4: u16 = 4;

/// From format 5 on, finish times in either transcript are observations.
pub(crate) const FORMAT_V5: u16 = 5;

/// Format 6 introduced a waiting prompt's recordings.
pub(crate) const FORMAT_V6: u16 = 6;

/// Format 7 introduced the lost-tool-state guard and waiting prompts' IDs.
pub(crate) const FORMAT_V7: u16 = 7;

/// Format 8 introduced the forms an agent asked the user to fill in.
pub(crate) const FORMAT_V8: u16 = 8;

/// Format 9 has format 8's fields. Its number says
/// that any details saved with a request were read whole by the build that
/// wrote them (module docs).
pub(crate) const FORMAT_V9: u16 = 9;

/// The first format that tracks each prompt independently of its turn.
pub(crate) const FORMAT_V10: u16 = 10;

/// The first format whose protocol may be Codex.
pub(crate) const FORMAT_V11: u16 = 11;

/// The first format with a Codex settings read and its retry state.
pub(crate) const FORMAT_V12: u16 = 12;

/// The first format that can resume a Codex context reading.
pub(crate) const FORMAT_V13: u16 = 13;

/// The first format to remember a live permission operation.
pub(crate) const FORMAT_V14: u16 = 14;

/// First format with Claude SDK query state and prompt UUIDs.
pub(crate) const FORMAT_V15: u16 = 15;

/// First format with ACP's choice of how to recover conversation history.
pub(crate) const FORMAT_V16: u16 = 16;

/// First format with manual compaction, independent of prompt delivery.
pub(crate) const FORMAT_V17: u16 = 17;

/// First format that says how long a prompt has waited, and for what.
pub(crate) const FORMAT_V18: u16 = 18;

/// First format with a Claude adapter that reports the effort in use.
pub(crate) const FORMAT_V19: u16 = 19;

/// First format that can resume ACP setup before switching conversations.
pub(crate) const FORMAT_V20: u16 = 20;

/// First format in which one message can carry several prompts.
pub(crate) const FORMAT_V21: u16 = 21;

/// First format with a Claude adapter that takes prompts during a turn.
pub(crate) const FORMAT_V22: u16 = 22;

/// The most a checkpoint this build writes may hold. Well under the agent
/// host's `MAX_CHECKPOINT` (16 MiB): the budgets below keep a checkpoint
/// far smaller in practice. An encoder that exceeds it sheds context,
/// then the oldest transcript, so checkpointing can continue.
pub(crate) const CHECKPOINT_BUDGET: usize = 12 * 1024 * 1024;

/// The most output-line bytes a checkpoint carries per pipe, and so the
/// longest stdout line the runtime reassembles: a longer one is dropped
/// with a notice (`super::runtime`). An ACP message this long is a tool
/// call carrying a very large diff; 4 MiB keeps those whole while leaving
/// the checkpoint inside its budget.
pub(crate) const MAX_PARTIAL: usize = 4 * 1024 * 1024;

/// The most outbound messages a checkpoint records as not yet written. The
/// runtime takes a step that can make messages (a viewer's input, a line of
/// the agent's output) only while the driver's worst case for one step
/// still fits below this and [`MAX_INTENT_BYTES`]; a viewer's input that
/// does not fit is refused and the agent's output waits (`super::runtime`,
/// "Deferring the agent's output"), so it never records more.
pub(crate) const MAX_INTENTS: usize = 4096;

/// The most bytes of outbound messages the runtime holds unwritten: past
/// it, the agent is not reading its input, and new input is refused and
/// the agent's output waits rather than the record growing without bound,
/// as for [`MAX_INTENTS`]. [`decode`] reads up to `MAX_INPUT` more, so
/// checkpoints a build wrote before every step was admitted against this
/// still read.
pub(crate) const MAX_INTENT_BYTES: usize = 2 * 1024 * 1024;

/// The most stderr lines kept for an error excerpt.
pub(crate) const MAX_STDERR_TAIL: usize = 5;

// ---- Formats 1 to 22 --------------------------------------------------------------
//
// Frozen: R-AE47K. Fields are never renamed, retyped or removed, and none
// is added without a new format. The outer body keeps format 1's shape.

/// The common body, as this build writes it (in format 22).
#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CheckpointV1Out {
    pub(crate) plan: LaunchPlan,
    pub(crate) protocol: String,
    pub(crate) driver: Value,
    pub(crate) runtime: RuntimeV1Out,
}

/// Keep the plan verbatim until we check which fields its header allows.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckpointV1In<'a> {
    #[serde(borrow)]
    plan: &'a serde_json::value::RawValue,
    protocol: String,
    driver: Value,
    #[serde(borrow)]
    runtime: RuntimeV1In<'a>,
}

/// Only negative evidence and correlation survive independently of the
/// native state. Even a perfectly intact record cannot establish that
/// the agent is restricted or that an operation should be dispatched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PermissionHistory {
    pub(crate) last_request: Option<[u8; 16]>,
    pub(crate) observed_unrestricted: bool,
    pub(crate) accepted_unrestricted: bool,
    pub(crate) possible_bypass: bool,
}

/// The runtime's part of the body, written. The transcript is written in
/// the stream's own encoding, the one [`RuntimeV1In`] reads back as values.
#[derive(Debug, Serialize)]
pub(crate) struct RuntimeV1Out {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) permission_history: Option<PermissionHistory>,
    pub(crate) transcript: Vec<DirectAgentOutput>,
    pub(crate) earlier_omitted: bool,
    pub(crate) set_aside: Option<Vec<DirectAgentOutput>>,
    pub(crate) stdout_partial: String,
    /// Replay starts at the incomplete stdout line. Interleaved stderr
    /// through this position is already in the checkpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) stderr_through: Option<u64>,
    pub(crate) stderr_partial: String,
    pub(crate) stdout_skipping: bool,
    /// Whether the runtime is discarding an overlong stderr line up to its
    /// newline. Written only when set, and read as unset when absent, so
    /// checkpoints written before it was added stay byte-identical and
    /// decode as before.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) stderr_skipping: bool,
    pub(crate) stderr_tail: Vec<String>,
    /// Reserved for older readers that counted startup notices.
    pub(crate) stderr_notices: u32,
    pub(crate) intents: Vec<IntentV1>,
    pub(crate) record: PromptRecord,
    pub(crate) undelivered: UndeliveredList,
    pub(crate) conversation: u64,
    pub(crate) exit: Option<ExitV1>,
    pub(crate) stdout_closed: bool,
    pub(crate) stderr_closed: bool,
    pub(crate) last_activity_ms: u64,
    pub(crate) error: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RuntimeV1In<'a> {
    #[serde(default, deserialize_with = "present")]
    permission_history: Option<PermissionHistory>,
    transcript: Vec<Value>,
    earlier_omitted: bool,
    set_aside: Option<Vec<Value>>,
    stdout_partial: String,
    stderr_through: Option<u64>,
    stderr_partial: String,
    stdout_skipping: bool,
    #[serde(default)]
    stderr_skipping: bool,
    stderr_tail: Vec<String>,
    // This reader rejects unknown fields. Keep accepting the counter
    // from existing checkpoints even though the transcript now bounds output.
    #[allow(dead_code)]
    stderr_notices: u32,
    intents: Vec<IntentV1>,
    #[serde(default, deserialize_with = "present")]
    record: Option<PromptRecord>,
    // As with the plan, an explicit false still counts as a new field.
    #[serde(borrow, default, deserialize_with = "present")]
    undelivered: Option<&'a serde_json::value::RawValue>,
    #[serde(default, deserialize_with = "present")]
    conversation: Option<u64>,
    exit: Option<ExitV1>,
    stdout_closed: bool,
    stderr_closed: bool,
    last_activity_ms: u64,
    error: Option<String>,
}

/// Older formats must omit new fields altogether. An explicit null is
/// an invalid value in every format.
fn present<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

/// An outbound message recorded before it is sent (the write-ahead
/// record): its bytes, what it is, and the input position its `Input`
/// starts at, once one is assigned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IntentV1 {
    /// The input position its bytes start at, or none when none was
    /// assigned yet (it was never sent).
    pub(crate) start: Option<u64>,
    /// The whole message, newline included, base64.
    pub(crate) bytes: String,
    pub(crate) kind: OutboundKind,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub(crate) prompt_id: Option<String>,
    /// Keep the ID Codex or Claude can echo alongside the submission
    /// ID so recovery needn't infer identity from the prompt's text.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub(crate) client_user_message_id: Option<String>,
    /// Format 21. The prompts after `prompt_id` in the same message.
    /// They were written, and can be lost, together.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "super::prompts::joined"
    )]
    pub(crate) joined: Vec<String>,
}

/// How the agent's process ended, as the host reported it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExitV1 {
    pub(crate) code: Option<i32>,
    pub(crate) signal: Option<i32>,
}

// ---- Decoded -------------------------------------------------------------------

/// A checkpoint as the runtime restores from it, whatever format it came
/// in: checked, bounded and fitted.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Restored {
    pub(crate) permission_history: Option<PermissionHistory>,
    /// The format the checkpoint was written in. The driver needs it because
    /// some of what older builds saved can't be trusted, and the state
    /// itself doesn't say which (R-AE47K).
    pub(crate) format: u16,
    pub(crate) plan: LaunchPlan,
    pub(crate) protocol: String,
    pub(crate) driver: Value,
    pub(crate) transcript: Vec<DirectAgentOutput>,
    pub(crate) earlier_omitted: bool,
    /// The run lost some of the agent's output, or may have, and its format
    /// had no way to record what that cost
    /// ([`current_run_may_have_lost_output`], R-AE47K). Never set from
    /// format 7 on: the driver's own state says it there.
    pub(crate) unrecorded_loss: bool,
    pub(crate) set_aside: Option<Vec<DirectAgentOutput>>,
    pub(crate) stdout_partial: Vec<u8>,
    pub(crate) stderr_through: Option<u64>,
    pub(crate) stderr_partial: Vec<u8>,
    pub(crate) stdout_skipping: bool,
    pub(crate) stderr_skipping: bool,
    pub(crate) stderr_tail: Vec<String>,
    pub(crate) intents: Vec<RestoredIntent>,
    pub(crate) record: PromptRecord,
    pub(crate) undelivered: UndeliveredList,
    pub(crate) conversation: u64,
    pub(crate) exit: Option<ExitV1>,
    pub(crate) stdout_closed: bool,
    pub(crate) stderr_closed: bool,
    pub(crate) last_activity_ms: u64,
    pub(crate) error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RestoredIntent {
    pub(crate) prompt_id: Option<String>,
    pub(crate) joined: Vec<String>,
    pub(crate) client_user_message_id: Option<String>,
    pub(crate) start: Option<u64>,
    pub(crate) bytes: Vec<u8>,
    pub(crate) kind: OutboundKind,
}

/// Supervisor diagnostic for a refused checkpoint. Never quote bytes,
/// field names or values from the blob. A failed decode can be the first
/// time we learn a private message was where a setting should have been.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Unreadable {
    #[error("the checkpoint is {0} bytes, too short for its header")]
    Short(usize),
    #[error("the checkpoint is {len} bytes, over the {max}-byte bound")]
    TooLarge { len: usize, max: usize },
    #[error("the checkpoint is not a direct agent's")]
    Magic,
    #[error("the checkpoint is in format {0}, which this build cannot read")]
    Format(u16),
    #[error("the checkpoint's body does not decode: {0}")]
    Body(String),
    #[error("the checkpoint breaks a bound: {0}")]
    Bound(String),
}

impl Unreadable {
    /// Whether a newer Farhelm wrote the checkpoint: its format is past
    /// every one this build knows. Updating Farhelm can then read it. The
    /// other causes are a corrupt or hostile blob, not a newer writer: a
    /// newer build that writes a format this one knows keeps its frozen
    /// fields as they were (R-AE47K), so this build still reads it.
    pub(crate) fn is_newer_format(&self) -> bool {
        matches!(self, Self::Format(format) if *format > FORMAT_V22)
    }
}

/// Encode a body as a checkpoint of the format this build writes,
/// [`FORMAT_V22`]. Over [`CHECKPOINT_BUDGET`], omit the optional context
/// reading, then the set-aside transcript of an interrupted history load,
/// then the oldest transcript events, marking the drop.
///
/// Runs on the blocking pool (`super::runtime`): the body can be megabytes.
pub(crate) fn encode(mut body: CheckpointV1Out) -> Vec<u8> {
    loop {
        let mut blob = Vec::with_capacity(64 * 1024);
        blob.extend_from_slice(&MAGIC);
        blob.extend_from_slice(&FORMAT_V22.to_be_bytes());
        serde_json::to_writer(&mut blob, &body).expect("a checkpoint body always encodes");
        if blob.len() <= CHECKPOINT_BUDGET {
            return blob;
        }
        // Only the serialized copy loses the reading. The running session
        // can still serve it to viewers and save it in a later checkpoint.
        if super::omit_driver_context(&body.protocol, &mut body.driver) {
            continue;
        }
        // A bug in a budget above: the checkpoint still goes out, smaller.
        tracing::error!(
            len = blob.len(),
            "a direct agent checkpoint met its budget; shedding the oldest transcript"
        );
        if body.runtime.set_aside.take().is_some() {
            continue;
        }
        let transcript = &mut body.runtime.transcript;
        if transcript.is_empty() {
            // Nothing left to shed but state the session cannot lose; the
            // budget is far under the host's bound, so this still fits it.
            return blob;
        }
        let keep = transcript.len() / 2;
        for event in transcript.drain(..transcript.len() - keep) {
            body.runtime.record.losing_echo(&event);
        }
        body.runtime.earlier_omitted = true;
    }
}

/// Decode a blob of any format this build reads.
///
/// Runs on the blocking pool (`super::runtime`).
pub(crate) fn decode(blob: &[u8]) -> Result<Restored, Unreadable> {
    let max = agent_host::protocol::MAX_CHECKPOINT;
    if blob.len() > max {
        return Err(Unreadable::TooLarge {
            len: blob.len(),
            max,
        });
    }
    if blob.len() < MAGIC.len() + 2 {
        return Err(Unreadable::Short(blob.len()));
    }
    if blob[..MAGIC.len()] != MAGIC {
        return Err(Unreadable::Magic);
    }
    let version = u16::from_be_bytes([blob[4], blob[5]]);
    match version {
        FORMAT_V1 => decode_body(version, &blob[6..])
            .and_then(only_format_one)
            .and_then(|restored| intents_fit(FORMAT_V1, restored))
            .and_then(|restored| driver_fits(FORMAT_V1, restored)),
        FORMAT_V2..=FORMAT_V22 => decode_body(version, &blob[6..])
            .and_then(|restored| intents_fit(version, restored))
            .and_then(|restored| driver_fits(version, restored)),
        other => Err(Unreadable::Format(other)),
    }
}

/// Refuse a body whose driver state the format its header names cannot
/// hold (R-AE47K, `super::driver_state_fits_format`): no writer of that
/// format produced it, so it is corrupt or forged.
fn driver_fits(format: u16, restored: Restored) -> Result<Restored, Unreadable> {
    super::driver_state_fits_format(format, &restored.protocol, &restored.driver).map_err(
        |detail| {
            Unreadable::Body(format!(
                "a format {format} checkpoint's driver state: {detail}"
            ))
        },
    )?;
    Ok(restored)
}

/// Refuse a body under format 1's header that holds a value only format 2
/// can (R-AE47K) in its write-ahead messages: a clear's. No format-1 writer
/// produced one, so such a blob is corrupt or forged, and reading it as
/// format 1 would let a header claim a format its body breaks. The
/// driver's state is [`driver_fits`]'s.
fn only_format_one(restored: Restored) -> Result<Restored, Unreadable> {
    if restored.intents.iter().any(|intent| {
        matches!(
            intent.kind,
            OutboundKind::NewConversation | OutboundKind::ClearSetup
        )
    }) {
        return Err(Unreadable::Body(
            "a format 1 checkpoint holds a clear's message, which only format 2 can".into(),
        ));
    }
    Ok(restored)
}

/// Refuse writes that the header's format cannot hold (R-AE47K).
/// Format 1's own limits are [`only_format_one`]'s. The driver tracks
/// one compact, so a second write could never be matched to a request.
fn intents_fit(format: u16, restored: Restored) -> Result<Restored, Unreadable> {
    if format < FORMAT_V21 && restored.intents.iter().any(|i| !i.joined.is_empty()) {
        return Err(Unreadable::Body(format!(
            "a format {format} checkpoint holds a message with several prompts, which requires format 21"
        )));
    }
    if format < FORMAT_V17
        && restored
            .intents
            .iter()
            .any(|intent| intent.kind == OutboundKind::Compact)
    {
        return Err(Unreadable::Body(format!(
            "a format {format} checkpoint holds a compaction request, which requires format 17"
        )));
    }
    if restored
        .intents
        .iter()
        .filter(|i| i.kind == OutboundKind::Compact)
        .count()
        > 1
    {
        return Err(Unreadable::Body(
            "more than one outstanding compact write".into(),
        ));
    }
    if format < FORMAT_V8
        && restored
            .intents
            .iter()
            .any(|intent| intent.kind == OutboundKind::QuestionResponse)
    {
        return Err(Unreadable::Body(format!(
            "a format {format} checkpoint holds an answer to a question, which requires format 8"
        )));
    }
    Ok(restored)
}

/// Serde can quote the input in its error. Positions are relative to
/// the JSON value being decoded (the launch plan has its own decoder).
fn json_failure(part: &str, error: serde_json::Error) -> Unreadable {
    Unreadable::Body(format!(
        "{part} JSON error ({:?}) at line {}, column {}",
        error.classify(),
        error.line(),
        error.column()
    ))
}

/// Check presence before applying defaults, even for a false flag. Decode
/// from the original bytes so duplicate fields still fail. Only exact
/// choices have the stream ID bound. A launch selector can be a label.
fn decode_plan(format: u16, raw: &str) -> Result<LaunchPlan, Unreadable> {
    let bad = |error| json_failure("launch plan", error);
    if !raw.starts_with('{') {
        return Err(Unreadable::Body(
            "the saved launch settings are not a JSON object".into(),
        ));
    }
    if format < FORMAT_V15 {
        let fields = serde_json::from_str::<Value>(raw).map_err(bad)?;
        if fields.get("synthetic_prompt").is_some() {
            return Err(Unreadable::Body(
                "a launch prompt source requires format 15".into(),
            ));
        }
        if format < FORMAT_V11 && fields.get("guarded_reviewer").is_some() {
            return Err(Unreadable::Body(format!(
                "a format {format} checkpoint contains a Guarded reviewer, which requires format 11"
            )));
        }
        if format < FORMAT_V4 && fields.get("exact_config_overrides").is_some() {
            return Err(Unreadable::Body(format!(
                "a format {format} checkpoint contains saved model and effort settings, which require format 4"
            )));
        }
    }
    let plan: LaunchPlan = serde_json::from_str(raw).map_err(bad)?;
    if plan.exact_config_overrides
        && plan
            .model
            .iter()
            .chain(&plan.effort)
            .any(|id| !fits_stream_id(id))
    {
        return Err(bound("invalid model or effort choice ID".into()));
    }
    Ok(plan)
}

/// Decode and check the common body, including the plan's format-specific fields.
fn decode_body(format: u16, body: &[u8]) -> Result<Restored, Unreadable> {
    // The body must be an object: serde reads a struct from an array too,
    // which no writer of this format produced.
    if body.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Unreadable::Body("the body is not a JSON object".into()));
    }
    let body: CheckpointV1In<'_> =
        serde_json::from_slice(body).map_err(|error| json_failure("checkpoint body", error))?;
    let plan = decode_plan(format, body.plan.get())?;
    if plan.synthetic_prompt
        && (body.protocol != super::PROTOCOL_CLAUDE || plan.initial_prompt.is_none())
    {
        return Err(Unreadable::Body(
            "agent attribution requires a Claude launch prompt".into(),
        ));
    }
    let codex = body.protocol == super::PROTOCOL_CODEX;
    let client_ids_required = (format >= FORMAT_V11 && codex)
        || (format >= FORMAT_V15 && body.protocol == super::PROTOCOL_CLAUDE);
    if let Some(reviewer) = plan.guarded_reviewer
        && !(codex && plan.guarded && reviewer == farhelm_proto::GuardedReviewer::AutoReview)
    {
        return Err(Unreadable::Body(
            "unsupported Guarded reviewer for this launch".into(),
        ));
    }
    let runtime = body.runtime;
    if format < FORMAT_V14 && runtime.permission_history.is_some() {
        return Err(Unreadable::Body(
            "permission history requires format 14".into(),
        ));
    }
    let (record, undelivered, conversation) =
        match (runtime.record, runtime.undelivered, runtime.conversation) {
            (Some(record), Some(raw), Some(number))
                if format >= FORMAT_V10 && number <= i64::MAX as u64 =>
            {
                let bad = |error| json_failure("undelivered prompts", error);
                let list: UndeliveredList = serde_json::from_str(raw.get()).map_err(bad)?;
                if format < FORMAT_V15 && !list.0.is_empty() {
                    let entries: Vec<Value> = serde_json::from_str(raw.get()).map_err(bad)?;
                    if entries
                        .iter()
                        .any(|entry| entry.get("synthetic").is_some() || entry.get(6).is_some())
                    {
                        return Err(Unreadable::Body(
                            "undelivered prompt source requires format 15".into(),
                        ));
                    }
                }
                record.validate().map_err(bound)?;
                if format < FORMAT_V11
                    && record
                        .entries
                        .iter()
                        .any(|p| p.state == super::prompts::PromptState::Refused)
                {
                    return Err(Unreadable::Body(
                        "a refused prompt requires format 11".into(),
                    ));
                }
                if format < FORMAT_V18 && record.entries.iter().any(|p| p.taken_at_ms.is_some()) {
                    return Err(Unreadable::Body(
                        "the time a prompt was taken requires format 18".into(),
                    ));
                }
                list.validate().map_err(bound)?;
                (record, list, number)
            }
            // The host supplies the actual ledger before restoring its driver.
            (None, None, None) if format < FORMAT_V10 => (
                PromptRecord::new("legacy".into()),
                UndeliveredList::default(),
                0,
            ),
            _ => {
                return Err(Unreadable::Body(format!(
                    "prompt record, list or conversation number inconsistent with format {format}"
                )));
            }
        };
    if runtime.transcript.len() > TRANSCRIPT_EVENTS {
        return Err(bound(format!(
            "{} transcript events, over {TRANSCRIPT_EVENTS}",
            runtime.transcript.len()
        )));
    }
    if runtime
        .set_aside
        .as_ref()
        .is_some_and(|events| events.len() > TRANSCRIPT_EVENTS)
    {
        return Err(bound("a set-aside transcript over its bound".into()));
    }
    if runtime.intents.len() > MAX_INTENTS {
        return Err(bound(format!(
            "{} unwritten messages, over {MAX_INTENTS}",
            runtime.intents.len()
        )));
    }
    if runtime.stderr_tail.len() > MAX_STDERR_TAIL {
        return Err(bound("a stderr excerpt over its bound".into()));
    }
    let stdout_partial = unbase64("stdout line", &runtime.stdout_partial)?;
    let stderr_partial = unbase64("stderr line", &runtime.stderr_partial)?;
    if stdout_partial.len() > MAX_PARTIAL || stderr_partial.len() > MAX_PARTIAL {
        return Err(bound("a partial output line over its bound".into()));
    }
    let mut intents = Vec::with_capacity(runtime.intents.len());
    let mut intent_bytes = 0usize;
    let mut ids = std::collections::HashSet::new();
    let mut client_ids = std::collections::HashSet::new();
    for intent in runtime.intents {
        if intent.client_user_message_id.is_some()
            != (client_ids_required && intent.kind == OutboundKind::Prompt)
            || intent.client_user_message_id.as_ref().is_some_and(|id| {
                !fits_stream_id(id)
                    || Some(id) == intent.prompt_id.as_ref()
                    || intent.joined.contains(id)
                    || !client_ids.insert(id.clone())
            })
        {
            return Err(Unreadable::Body(
                "invalid client message ID in write-ahead record".into(),
            ));
        }
        if intent.prompt_id.is_some()
            != (format >= FORMAT_V10 && intent.kind == OutboundKind::Prompt)
            || intent.prompt_id.is_none() && !intent.joined.is_empty()
            || intent.joined.len() > super::prompts::MAX_JOINED
            || intent
                .prompt_id
                .iter()
                .chain(&intent.joined)
                .any(|id| !fits_stream_id(id) || !ids.insert(id.clone()))
        {
            return Err(Unreadable::Body(
                "invalid prompt ID in write-ahead record".into(),
            ));
        }
        let bytes = unbase64("unwritten message", &intent.bytes)?;
        if bytes.is_empty() || bytes.len() > agent_host::protocol::MAX_INPUT {
            return Err(bound(
                "an unwritten message outside 1 to MAX_INPUT bytes".into(),
            ));
        }
        intent_bytes += bytes.len();
        intents.push(RestoredIntent {
            prompt_id: intent.prompt_id,
            joined: intent.joined,
            client_user_message_id: intent.client_user_message_id,
            start: intent.start,
            bytes,
            kind: intent.kind,
        });
    }
    if intent_bytes > MAX_INTENT_BYTES + agent_host::protocol::MAX_INPUT {
        return Err(bound("unwritten messages over their bound".into()));
    }
    // Positions of the messages that have one must run in order without
    // overlapping: they were assigned one after another from one space.
    let mut next: Option<u64> = None;
    for intent in &intents {
        if let Some(start) = intent.start {
            if next.is_some_and(|next| start < next) {
                return Err(bound("unwritten messages overlap".into()));
            }
            next = Some(
                start
                    .checked_add(intent.bytes.len() as u64)
                    .ok_or_else(|| bound("an input position overflows".into()))?,
            );
        }
    }
    let error = runtime
        .error
        .map(|text| super::transcript::clamp_label(&text));
    let stderr_tail = runtime
        .stderr_tail
        .iter()
        .map(|line| super::transcript::clamp_text(line, 512))
        .collect();
    // A load can keep both the carried conversation and a partial
    // replay. Give their old, unkeyed chunks disjoint numbers. Formats
    // 1 and 2 have the reserved run tag zero, as for tool calls.
    let run_tag = body
        .driver
        .get("run_tag")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let transcript = restore_events(format, runtime.transcript, run_tag, 0);
    Ok(Restored {
        permission_history: runtime.permission_history,
        record,
        undelivered,
        conversation,
        format,
        plan,
        protocol: body.protocol,
        driver: body.driver,
        unrecorded_loss: format < FORMAT_V7
            && current_run_may_have_lost_output(&transcript, runtime.earlier_omitted),
        transcript,
        earlier_omitted: runtime.earlier_omitted,
        set_aside: runtime
            .set_aside
            .map(|events| restore_events(format, events, run_tag, TRANSCRIPT_EVENTS)),
        stdout_partial,
        stderr_through: runtime.stderr_through,
        stderr_partial,
        stdout_skipping: runtime.stdout_skipping,
        stderr_skipping: runtime.stderr_skipping,
        stderr_tail,
        intents,
        exit: runtime.exit,
        stdout_closed: runtime.stdout_closed,
        stderr_closed: runtime.stderr_closed,
        last_activity_ms: runtime.last_activity_ms,
        error,
    })
}

fn bound(detail: String) -> Unreadable {
    Unreadable::Bound(detail)
}

/// Base64's error includes the offending byte. Keep only its position.
fn unbase64(what: &str, text: &str) -> Result<Vec<u8>, Unreadable> {
    use base64::DecodeError;
    BASE64.decode(text).map_err(|error| {
        let detail = match error {
            DecodeError::InvalidByte(at, _) => format!("invalid byte at offset {at}"),
            DecodeError::InvalidLastSymbol(at, _) => format!("invalid last symbol at offset {at}"),
            DecodeError::InvalidLength(len) => format!("invalid length {len}"),
            DecodeError::InvalidPadding => "invalid padding".into(),
        };
        Unreadable::Body(format!("the {what} is not base64: {detail}"))
    })
}

/// Base64 for a byte field of the body.
pub(crate) fn base64(bytes: &[u8]) -> String {
    BASE64.encode(bytes)
}

/// Give old text chunks their identities before fitting. A split must
/// consume revisions just as it does when the chunk arrives live.
///
/// Decode a prompt even if its recording list is unreadable. Only
/// format 6 and later identify generated instructions, and only a list
/// that fits the whole prompt can justify folding any part of it.
fn decode_event(
    format: u16,
    mut value: Value,
    run_tag: u64,
    number: usize,
    previous: Option<&DirectAgentOutput>,
) -> Option<DirectAgentOutput> {
    // Stream events evolve independently of the frozen driver fields.
    // Only a wholly unkeyed delta is old. A damaged keyed event still
    // gets the ordinary unreadable-event warning.
    if let Some(role @ ("assistant_text_delta" | "thought_delta")) =
        value.get("t").and_then(Value::as_str)
        && ["item_id", "revision", "replace"]
            .iter()
            .all(|field| value.get(field).is_none())
    {
        let thought = role == "thought_delta";
        let observed_at_ms = if thought {
            None
        } else {
            serde_json::from_value(value["observed_at_ms"].take()).ok()?
        };
        return Some(super::transcript::append_text(
            run_tag,
            number as u128,
            thought,
            serde_json::from_value(value["text"].take()).ok()?,
            observed_at_ms,
            previous.and_then(super::transcript::TextTail::of),
        ));
    }
    let saved = value.as_object_mut()?.remove("recordings");
    let mut event = serde_json::from_value(value).ok()?;
    if format >= FORMAT_V6
        && let DirectAgentOutput::UserPrompt {
            text,
            attachments,
            recordings,
            ..
        } = &mut event
        && let Some(saved) = saved
        && let Ok(list) = serde_json::from_value::<Vec<_>>(saved)
        && validate_recordings(text, attachments, &list).is_ok()
    {
        *recordings = list;
    }
    Some(event)
}

/// Restored events, each decoded, validated and fitted on its own: a run of
/// events that cannot be read becomes one notice saying so, and the rest
/// are kept.
///
/// Recover older part counts before fitting, even on a call small enough
/// to pass through untouched. An older writer could have dropped parts
/// silently, so fitting cannot supply totals the checkpoint lacked (R-PS4ZX).
///
/// An event still past [`MAX_EVENT_BYTES`] after fitting ([`cut_to_fit`]), or
/// that fitting made invalid on the stream, counts as one this build cannot
/// read: it gets the notice, never a silent gap, which for a tool call's
/// update would show the call as an earlier update left it (R-HADPJ). The
/// session's meta and plan, which earlier builds kept in the transcript
/// uncut, come back fitted too, and the core's transcript then leaves them
/// out (R-PS4ZX).
/// Validating the fitted event, not only the saved one, is what keeps a
/// mistake in fitting from writing an event into the snapshot that every
/// viewer's attach would then reject (R-77XBE).
fn restore_events(
    format: u16,
    values: Vec<Value>,
    run_tag: u64,
    first: usize,
) -> Vec<DirectAgentOutput> {
    let mut events = Vec::with_capacity(values.len());
    let mut unreadable = false;
    for (index, value) in values.into_iter().enumerate() {
        let parts = decode_event(format, value, run_tag, first + index, events.last())
            .filter(|event| {
                !matches!(
                    event,
                    DirectAgentOutput::Snapshot(_)
                        | DirectAgentOutput::TurnUncertain { .. }
                        | DirectAgentOutput::Prompts { .. }
                        | DirectAgentOutput::PromptsSaved { .. }
                )
            })
            .filter(|event| event.validate().is_ok())
            .map(|mut event| {
                // Older writers also dated finishes during replay. Nothing
                // tells those apart from live observations. Drop the time
                // before a new checkpoint can give it format 5's meaning,
                // even in history set aside in case session/load fails.
                if format < FORMAT_V5
                    && let DirectAgentOutput::TurnFinished { finished_at_ms, .. } = &mut event
                {
                    *finished_at_ms = None;
                }
                let unknown = tool_body_mut(&mut event).is_some_and(|(body, totals, omitted)| {
                    if totals.is_none() && *omitted == 0 {
                        *omitted = restore_part_count(body);
                    }
                    totals.is_none()
                });
                let mut fitted = fit_event(event);
                if unknown {
                    for part in &mut fitted {
                        if let Some((_, totals, _)) = tool_body_mut(part) {
                            *totals = None;
                        }
                    }
                }
                fitted
            })
            .filter(|parts| {
                parts.iter().all(|part| {
                    (!cut_to_fit(part) || encoded_len(part) <= MAX_EVENT_BYTES)
                        && part.validate().is_ok()
                })
            });
        match parts {
            Some(parts) => {
                unreadable = false;
                events.extend(parts);
            }
            None if !unreadable => {
                unreadable = true;
                events.push(DirectAgentOutput::Notice {
                    kind: NoticeKind::Warning,
                    text: "part of the earlier transcript could not be read and is not shown"
                        .to_string(),
                });
            }
            None => {}
        }
    }
    events
}

#[cfg(test)]
pub(crate) mod tests;
