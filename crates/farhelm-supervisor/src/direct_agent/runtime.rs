//! Layer 1: the direct agent's runtime. One per running direct agent,
//! owning the supervisor's one connection to its agent host, on a
//! supervisor-owned task that runs whether or not anyone watches (R-RRTQ6).
//!
//! The file has two halves:
//!
//! - [`Core`], the synchronous state machine: the protocol driver, the
//!   transcript, the line reassembly of the agent's stdout and stderr, the
//!   write-ahead record of outbound messages, and everything status reads.
//!   It does no I/O and reads no clock, so its tests drive it with scripted
//!   host records.
//! - [`DirectAgentHandle`] and the task behind it: connecting and adopting
//!   the host, feeding its records to the core, publishing checkpoints,
//!   sending input, serving viewers and status.
//!
//! ## Delivery of outbound messages (R-650Q4)
//!
//! Every message the driver writes to the agent's stdin is recorded before
//! it is sent, in the core's intents: its exact bytes, and the input
//! position its `Input` starts at. The task publishes a checkpoint holding
//! the new intents and waits for the host to accept it before it sends
//! them, one message per `Input` and one `Input` unacknowledged at a time
//! (`crate::hosts::agent_client` says why), and drops each intent once the
//! host says its bytes were written. Checkpoints go out in the order the
//! state changed, from the one task.
//!
//! So a supervisor that crashes at any point leaves a host whose stored
//! checkpoint says exactly what may have been sent and from where. The
//! next one adopts the host, asks its `Info`, and settles each intent
//! against `input_accepted` and `input_written` ([`Core::reconcile`]):
//! written ones are dropped, never-accepted ones are sent again (the host
//! never saw them, so this is no duplicate), accepted ones still being
//! written are watched until they are (one not begun yet still counts as
//! unsent to output lost before `Info`'s end, [`Delivery::Inherited`]), and
//! one lost to a broken stdin is shown to the user as a notice, and handed
//! to the driver to settle what waited for its answer (a clear, R-BWGME).
//! For the viewer to settle its copy (R-A70GF), publish `PromptsSaved` for the accepted sends.
//! Reconnecting viewers get the record as it stands, including prompts
//! the supervisor accepted while the checkpoint was in flight. A
//! take-back reaches them only after the removal is saved (below).
//!
//! ## Adoption
//!
//! Every agent host starts with an initial checkpoint holding the launch
//! plan (`super::initial_checkpoint`), so a fresh start and a re-adoption
//! take the same path: `Info`, then `Read` from the stored checkpoint's
//! offset, which the host answers with the checkpoint record, the gap if
//! output after it was trimmed, and the tail. The core is rebuilt from the
//! record on the blocking pool and the tail replayed through it before it
//! replaces anything; viewers attached to the core it replaces are then
//! ended and attach again, since the events they saw may be replayed. What
//! such a viewer still sends before it is gone is refused, or silently
//! dropped when it only takes a queued prompt back ([`CoreInstall`]). The
//! rebuilt core continues the run as the checkpoint saved it, the YOLO
//! latch included; only a starting
//! supervisor's runtime may clear that latch, on its adoptions until the
//! host stores a checkpoint that runtime took
//! (`RuntimeConfig::after_supervisor_start`, R-P951M), since a reconnect
//! within one supervisor is otherwise the same run. Until the tail is
//! replayed up to where the host's output stood at adoption (its exit
//! included, when `Info` reported one), the rebuilt core is older than
//! what the session already acted on: its conversation can be one a clear
//! already left, and a prompt or permission request the tail holds is not
//! in it yet. So the runtime stays connecting meanwhile, and the core is
//! published, attached to, sent input or begun only once it has caught up
//! (`Core::caught_up_with`, R-K32D7). The one exception is a core that
//! defers the tail's output (below, "Deferring the agent's output"): it is
//! published where it stopped, since only the live loop can send the
//! messages it waits on, and it begins only once caught up. A blob this build
//! cannot read leaves the host unavailable and intact (R-HADPJ): the task
//! never sends it anything that changes it, and never stops it.
//!
//! The agent host's journal has no clock (R-BEYC2). Publication alone therefore cannot tell us
//! when to start dating events. A deferred read can still be replaying
//! history, and the last record read before publication can already have
//! live lines. [`Core::output_effects`] checks each line against the end
//! reported by the host when we connected.
//!
//! ## Publishing a cleared conversation (R-BWGME)
//!
//! The core switches conversations in the step where the driver sets
//! [`Effects::fresh_transcript`]. On ACP the agent can name the candidate
//! several replies before that step. Until setup finishes the old
//! conversation is still the run's, including for Restart.
//!
//! A rebuilt core is only as new as the stored checkpoint. Suppose the
//! connection breaks before the host accepts a checkpoint holding the
//! switch. If the journal trims the agent's answer while nobody reads it
//! (agent host R-G7KCV), the rebuilt core meets a gap and can end the
//! clear in the old conversation. If the switch had already been published,
//! viewers would have been shown a fresh conversation, the session could
//! have captured it, and later prompts and Restart would quietly go back to
//! the one the user cleared.
//!
//! So the switch stays inside the core until the host accepts a checkpoint
//! holding it (`Core::opening_unsaved`), and the step asks for that
//! checkpoint at once. Until then viewers keep the old conversation and
//! their receivers, and a new attach is refused, to try again
//! (`sync_viewers`, `DirectAgentHandle::attach`). The status reports no
//! conversation, so nothing is captured, and Restart reads the run as in a
//! conversation not yet recorded, which it refuses to try again shortly
//! (`Core::carried_run`). Once the checkpoint is accepted, a rebuilt core
//! starts in the new conversation, whatever the journal lost after it. A
//! reconnect before then can still end the clear in the old conversation,
//! with the warning that it was not cleared, but nobody was shown otherwise.
//! A host that ends before then takes the clear with it, with no core left
//! to warn: Restart then goes on from the recorded conversation, carrying
//! no transcript (`DirectAgentHandle::carried_run`), and an attach is told
//! why the host cannot be served rather than to try again. Writing the
//! checkpoint sooner without the wait would not do: the connection can be
//! lost before any checkpoint is accepted.
//!
//! A new root that needs confirmation has a second commit point. Its
//! checkpoint knows the new ID, but Restart must know neither ID. Before
//! the opening reaches viewers, withdraw the old capture from supervisor.db.
//! An adoption of that checkpoint repeats the withdrawal in case the
//! supervisor stopped between the two writes. Confirmation waits for its
//! own checkpoint, so a reconnect can't roll it back after capture.
//! A candidate still awaiting validation is just a pending clear.
//! Restart reads the old root then, and settles a copy of its queue
//! as undelivered. When the driver accepts the candidate it can
//! release that queue and retire the old subscription in one step.
//! Neither write can go out before the opening is published.
//!
//! ## Publishing a removal from the queue (R-650Q4)
//!
//! Both kinds of stop that take a prompt back remove it from the queue
//! and send the agent nothing. A core rebuilt
//! from a checkpoint taken before the removal still holds that prompt and
//! will send it in turn. So a removal is held back the same way a cleared conversation is: the step
//! asks for a checkpoint at once, and its events, and every later step's,
//! reach no viewer until the host accepts one holding it
//! (`Core::queue_change_unsaved`); a new attach is refused meanwhile, since
//! its snapshot would already show the removal. Once accepted, a rebuilt
//! core holds the queue as the user left it. A connection lost first
//! takes the withheld events with the core. The next snapshot shows
//! the stored queue and record, so a viewer can ask for the prompt
//! back again if it still waits.
//!
//! The same barrier covers a manual compact. Its first metadata
//! update lets the viewer discard the command. Waiting for the host
//! means a reconnect can still show what happened to the operation.
//!
//! ## Deferring the agent's output (R-PS4ZX)
//!
//! A checkpoint holds every unwritten message, and one holding more than
//! [`MAX_INTENTS`] messages or [`MAX_INTENT_BYTES`] of them is one the
//! next runtime cannot read. An agent that writes requests faster than it
//! reads its stdin would otherwise get there with the driver's own
//! replies. So every step that can make messages (a line of stdout, one
//! dropped as overlong, an output gap, the last line when stdout closes,
//! the protocol's start and settlement of saved requests, a viewer's input)
//! is admitted only while room for
//! the driver's whole declared worst case is left ([`Core::step_room`],
//! `DirectAgentDriver::step_bound`). A viewer's input without room is
//! refused, as before; agent output without room is *deferred*: the core
//! stops at the exact byte it processed up to (the start of the piece it
//! could not take, a line's rest or the part of one that crosses the
//! length bound, its line assembly as it was) and ignores the rest of
//! the host's stream (output, gaps, exit, stream closings), which the
//! host's journal keeps. It still settles acknowledgements and checkpoint
//! replies, and the task keeps sending the unwritten messages in order, so
//! the record drains as the agent reads.
//!
//! Once the unwritten messages are down to half the room a step leaves
//! under each bound ([`Core::deferral_can_end`], so a busy agent does not
//! cost a reconnect per message), the task stores a
//! checkpoint at the deferred offset or the start of a partial private
//! reply ([`Core::checkpoint_offset`]) and reads the stream again from there
//! on a new connection, keeping this core (`resume_deferred_output`): the
//! host replays everything after a checkpoint's offset to a reader that
//! starts there, the repeated exit and stream closings included, and a
//! real gap if its journal trimmed output meanwhile. Nothing new is
//! needed from the host, and nothing deferred is held here. Keeping the
//! core, rather than adopting the host again from that checkpoint, keeps
//! the viewers attached, the conversation reported, and the state no
//! checkpoint carries; anything unexpected on the new connection falls
//! back to an ordinary re-adoption, which reaches the same state from the
//! stored checkpoint. That new connection is a contact like any other: the
//! socket directory is checked first (R-9K9QQ), and a refusal ends the
//! connection the way `run` handles one, leaving the link unavailable
//! until the directory passes and the host is adopted again from the
//! checkpoint just stored. A runtime already closed when that checkpoint
//! is stored starts no new connection, so it does not take the host over
//! from the connection a Stop, Restart or Delete is ending it on
//! (R-K6QFQ). A close that lands while the connection is being made is not
//! caught here; the reconnect loop in `run` has the same window.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::prompts::{
    After, ListUpdate, LossWarnings, MAX_UNREAD, PromptRecord, PromptState, Undelivered,
    UndeliveredList,
};
use agent_host::protocol::{ChildExit, Info, InputOutcome, StdinState, Stream};
use farhelm_proto::direct_agent::permissions::{
    PermissionBinding, PermissionChange, PermissionOffer, PermissionSummary,
};
use farhelm_proto::direct_agent::{
    ActiveTurn, DIRECT_AGENT_MAX_PROMPT_MESSAGE, DIRECT_AGENT_MAX_UNREAD_PROMPTS, DirectAgentInput,
    DirectAgentOutput, DirectAgentPhase, DirectAgentSnapshot, IfWaiting, NoticeKind, PendingChange,
    PendingKind, PromptWait, QueuedPrompt, StopTarget, UnreadPrompt, WaitsOn,
};
use farhelm_proto::{FailedRun, SessionStatus};
use tokio::sync::{Notify, broadcast, mpsc, watch};

use super::checkpoint::{
    self, CheckpointV1Out, ExitV1, IntentV1, MAX_INTENT_BYTES, MAX_INTENTS, MAX_PARTIAL,
    MAX_STDERR_TAIL, Restored, RuntimeV1Out, Unreadable,
};
use super::driver::{
    CompactActivity, DirectAgentDriver, DriverPhase, Effects, LaunchPlan, OpenWork, OutboundKind,
    Rehydrate, SessionEnd, UnreadWait,
};
use super::transcript::{
    Transcript, clamp_text, current_run_checkout_notices, current_run_warnings, fit_event,
    open_call_endings, snapshot, without_current_run_warnings,
};
use crate::hosts::HostProcess;
use crate::hosts::agent_client::{AgentConnection, AgentEvent, CheckpointReply};
use crate::hosts::client::{ClientDeadlines, ClientError, ConnectError, Unavailable};
use crate::hosts::tag::{HostRole, HostTag, TAG_VERSION, UnreadableTag};
use crate::hosts::terminal::{Child, ProcessRoot, pin_child};
use crate::store::DirectConfigOverrides;

/// The not-a-reading-agent refusal a viewer or another agent gets while
/// [`Core::step_room`] lacks or the agent's output is deferred (R-PS4ZX).
const NOT_READING_INPUT: &str = "the agent is not reading its input";

/// The longest stderr line kept whole, for a notice. Of a longer one its
/// beginning is kept, marked with [`STDERR_CUT`]. The error excerpt keeps
/// less of a line ([`EXCERPT_BYTES`]).
const MAX_STDERR_LINE: usize = 4 * 1024;

/// Ends a stderr line that ran past [`MAX_STDERR_LINE`]. It names no length:
/// the line was dropped as it came in, so nothing counted it.
const STDERR_CUT: &str = " … [cut]";

/// How long a stderr line cut for the error excerpt is, its mark included:
/// one past [`MAX_STDERR_LINE`], or a shorter one that is still too long for
/// the excerpt. Less than the whole excerpt ([`EXCERPT_BYTES`]), so that a few
/// short lines printed after it (a hint, an exit status) don't push it out of
/// the error.
const CUT_STDERR_LINE: usize = EXCERPT_BYTES - 100;

/// The error excerpt's bound, in bytes (R-XSS0B).
const EXCERPT_BYTES: usize = 500;

/// How often the task checkpoints a changed core without an outbound
/// message forcing it: every production runtime's
/// [`RuntimeConfig::checkpoint_interval`] (R-QNCX4).
pub(crate) const CHECKPOINT_INTERVAL: Duration = Duration::from_secs(2);

/// Output processed since the last checkpoint that forces the next one
/// early: a quarter of the host's journal, so the stored checkpoint stays
/// well within what the host retains after it and a re-adoption replays
/// little and loses nothing to trimming.
const CHECKPOINT_OUTPUT: u64 = crate::hosts::DEFAULT_AGENT_JOURNAL_CAP / 4;

/// How often the task asks `Info` while input is pending that this
/// connection cannot see resolved by an acknowledgement: an adopted host's
/// still-unwritten input, inherited from an earlier connection, and,
/// before the connection may send anything, whether the host's earlier
/// input is all written (R-2EFTN's recipe, `hosts::agent_client`).
const INHERITED_POLL: Duration = Duration::from_millis(250);

/// The failure report of a run whose agent ended before its protocol session
/// opened: an agent dying during startup gives it, and so does a user's Stop
/// during startup, which the runtime cannot see. The session status lets a
/// recorded Stop win over this report, and over no other, through
/// [`CoreStatus::ended_before_opening`] (`service::status::session_status`,
/// R-BDDCN, R-158VX).
pub(crate) const ENDED_BEFORE_OPENING: &str = "The agent quit while starting";

/// Earlier checkpoints saved this wording as the reason. An adoption must
/// still let a recorded Stop win over that failure (R-AE47K, R-BDDCN).
const LEGACY_ENDED_BEFORE_OPENING: &str = "the agent ended before its session opened";

/// Once the grace expires the agent is still alive but cannot reply.
pub(crate) const CLOSED_OUTPUT_RUNNING: &str =
    "The agent stopped communicating while still running";

/// How long after the agent's stdout closes its exit may still arrive
/// before the closed stream is an error (R-8SQ2T).
///
/// A process that ends closes its stdout on the way out, and the host sees
/// that end of output before it reaps the process, so an ordinary exit
/// (a Stop's signal included) always closes the stream first. Only a stream
/// closed by a process that then keeps running is the error. Five seconds
/// covers an agent that tidies up for a while after a stop's signal; a
/// broken agent shows its error that much later.
const CLOSED_OUTPUT_GRACE_MS: u64 = 5_000;

/// The failure report of a run whose agent stopped reading its input while
/// its session was still opening, and stayed alive past
/// [`CLOSED_OUTPUT_GRACE_MS`] (`CONTRACT.md`, R-650Q4, R-N0Z5E). Once the
/// host discards one write it discards every later one (agent host
/// R-2EFTN), so the handshake can never finish; without this the session
/// read Starting for good and queued prompts nothing could send.
///
/// The grace is the same one a closed stdout gets, for the same reason: a
/// process that is ending (a user's Stop during startup among them) breaks
/// its stdin on the way out, and the host can discard a write before it
/// reaps the process. An exit within the grace makes the run's report
/// [`ENDED_BEFORE_OPENING`] instead, which a recorded Stop wins over; this
/// report is final, so a Stop after it keeps the Error (R-N0Z5E).
pub(crate) const INPUT_CLOSED_BEFORE_OPENING: &str =
    "The agent stopped taking input while starting";

/// Startup output already has its own rows in the transcript. After the
/// handshake, a failure notice is the only place there to show it.
enum ErrorExcerpt {
    None,
    StatusLine,
    TranscriptBlock,
}

/// Reconnect backoff bounds. A connection that lasted at least the longest
/// delay brings the next one back to the first ([`run`]).
const RECONNECT_FIRST: Duration = Duration::from_millis(200);
const RECONNECT_MAX: Duration = Duration::from_secs(10);

/// Live batches a viewer may fall behind by before it is ended (and
/// attaches again from a fresh snapshot). A batch holds one or more whole
/// steps' events ([`DirectEventBatch`]), so this bounds publishes, not
/// events: a viewer that still reads, slowly, can hold back more events
/// than this before it is ended when the batches are large. A viewer that
/// stopped reading is still ended after this many publishes, and what it
/// holds back is still bounded, by publishes times their size.
const VIEWER_BACKLOG: usize = 4096;

/// The events of one or more whole synchronous runtime steps, as viewers
/// receive them: together, in order, and shared rather than copied per
/// viewer. Every step runs under the state lock and is published from it
/// later, so a batch can hold several steps that ran before one publish,
/// but never part of one.
///
/// A step's events form one unit on the viewer stream. ACP keeps
/// its prompt and turn start together. Both drivers keep the startup
/// step's events ahead of the deferred phase change (R-6A50T). Sent
/// one at a time, a viewer's own refusal could land between them
/// (`service::direct_stream`), and the desktop app would then read a
/// startup prompt's turn as not started yet, which decides whether an early
/// Escape may interrupt it. A batch lets the sender write a whole
/// step before it looks at anything else. It changes nothing on the wire:
/// each event is still its own data frame.
pub(crate) type DirectEventBatch = Arc<[DirectAgentOutput]>;

/// A viewer gets the snapshot and all its prompt
/// messages before the first batch from the receiver. Its inputs name the
/// installation both were taken from.
type Attachment = (
    DirectAgentOutput,
    broadcast::Receiver<DirectEventBatch>,
    CoreInstall,
    Vec<DirectAgentOutput>,
);

/// A private return path that dies with the input side of the attachment.
/// No new viewer, including a reconnect by the same app, inherits it.
type RefusalRoute = mpsc::WeakSender<DirectAgentOutput>;

// ---- The core ------------------------------------------------------------------

/// What this connection knows about one message. Only its input position
/// survives in a checkpoint. A new connection learns the rest from `Info`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Delivery {
    /// Needs a position and a checkpoint before it can go out.
    Unassigned,
    /// Has a position. Sending still waits for the checkpoint and a free
    /// input slot. On restore, reconcile this position before using it.
    Assigned { start: u64 },
    /// The connection owns the bytes. Restart must assume they can go
    /// out, but events it drains while writing still predate the frame.
    Handing { start: u64 },
    /// The connection finished writing the frame. Awaiting its acknowledgement.
    Sent { start: u64 },
    /// The host accepted this on an earlier connection. Only `Info` can
    /// tell us when the host finishes writing it.
    Inherited {
        start: u64,
        /// Output known to predate this message ends at this offset. The
        /// host samples both positions together (`crates/agent-host/CONTRACT.md`,
        /// R-BEYC2). If `input_written <= start`, none of the bytes before
        /// `Info::end` can answer it. That tells the driver which requests
        /// a gap or an overlong line cannot have answered. Unsolicited
        /// updates can still be lost (R-2G0T3).
        ///
        /// The line's start matters because the agent writes one message
        /// per line. It may cross the length limit much later. Interleaved
        /// stderr can put our estimate of the start too late, so this
        /// evidence can be missing even when the line predates the request.
        ///
        /// Each reconciliation, including a deferred read on the same
        /// core, uses its own `Info`. Once any byte has reached stdin that
        /// sample gives no such proof. Later polls settle delivery without
        /// revising the evidence from reconciliation.
        unwritten_through: Option<u64>,
    },
}

impl Delivery {
    /// The host-lifetime input position, including while we wait for
    /// evidence of delivery. Those bytes still occupy their range.
    fn start(self) -> Option<u64> {
        match self {
            Self::Unassigned => None,
            Self::Assigned { start }
            | Self::Handing { start }
            | Self::Sent { start }
            | Self::Inherited { start, .. } => Some(start),
        }
    }

    /// A candidate for [`flush`] needs a position and must still be
    /// waiting to go out on this connection.
    fn candidate_start(self) -> Option<u64> {
        match self {
            Self::Assigned { start } => Some(start),
            Self::Unassigned
            | Self::Handing { .. }
            | Self::Sent { .. }
            | Self::Inherited { .. } => None,
        }
    }

    /// Includes new messages that still need a position from [`Core::assign`].
    fn waits_to_send(self) -> bool {
        matches!(self, Self::Unassigned | Self::Assigned { .. })
    }
}

/// One outbound message in the write-ahead record. An accepted checkpoint
/// can hold a message that still needs a position on this connection.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Intent {
    delivery: Delivery,
    prompt_id: Option<String>,
    /// The prompts after that one in the same message.
    joined: Vec<String>,
    client_user_message_id: Option<String>,
    bytes: Vec<u8>,
    kind: OutboundKind,
    /// A user's mode or setting change goes out as protocol bookkeeping
    /// just like a startup setting. Only a loss before the checkpoint
    /// needs this distinction, so it never goes into the checkpoint.
    user_setting: bool,
    /// In a checkpoint the host accepted, so a runtime that replaces this
    /// core still has it. A re-adoption warns about messages that never
    /// made it into one ([`Core::recorded_through`]). This says nothing
    /// about whether the checkpoint holds the current position.
    recorded: bool,
    /// The order intents were made in, for [`Core::recorded_through`]: a
    /// checkpoint covers exactly the intents made before its body was taken.
    seq: u64,
}

impl Intent {
    /// Every prompt the message carries. One acknowledgement, discard or
    /// refusal of the message settles them all.
    fn prompts(&self) -> impl Iterator<Item = &String> {
        self.prompt_id.iter().chain(&self.joined)
    }

    /// Forget a position only when the host cannot own the bytes.
    /// The driver's independent compact evidence has to agree with
    /// the write-ahead record even in a checkpoint before reassignment.
    fn unassign(&mut self, driver: &mut dyn DirectAgentDriver) {
        if self.kind == OutboundKind::Compact {
            driver.compact_assigned(None);
        }
        self.delivery = Delivery::Unassigned;
    }

    /// First position after this message, for assignment and settlement.
    fn end(&self) -> Option<u64> {
        self.delivery
            .start()
            .map(|start| start + self.bytes.len() as u64)
    }

    /// Whether the agent cannot have seen this message before output
    /// position `through`: this connection has yet to finish the frame, or it
    /// is an inherited one proved unwritten that far
    /// ([`Delivery::Inherited`]).
    fn unsent_through(&self, through: u64) -> bool {
        match self.delivery {
            Delivery::Unassigned | Delivery::Assigned { .. } | Delivery::Handing { .. } => true,
            Delivery::Sent { .. } => false,
            Delivery::Inherited {
                unwritten_through, ..
            } => unwritten_through.is_some_and(|unwritten| through <= unwritten),
        }
    }
}

/// How much of a line dropped for its length is still handed on. For stdout
/// the driver sees it ([`DirectAgentDriver::on_dropped`]): enough for a
/// protocol's envelope, which comes ahead of its payload in practice; not
/// the payload itself, which is what made the line too long. For stderr it
/// stands in for the line ([`Core::on_cut_stderr_line`]), and is more than
/// the error excerpt can quote ([`EXCERPT_BYTES`]).
const DROPPED_HEAD: usize = 512;

/// Reassembly of one output pipe into lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Lines {
    partial: Vec<u8>,
    /// The current line ran past the bound (or began before a gap) and is
    /// being dropped up to its newline. With `whole_json`, `partial` still
    /// holds what of it fits the bound, to tell at its newline whether it
    /// was whole after all.
    skipping: bool,
}

/// Whether `line` is one whole JSON object: on a stream whose every line
/// is one, a line the agent wrote in full. No proper suffix of such a line
/// is one (it would end in the outer object's closing brace with that
/// object's opening one cut off, and a string's quotes inside it are
/// escaped), so a line a gap or the bound cut never passes. A non-JSON line
/// ending in an object could, but that is not protocol output, and the
/// driver treats what it cannot place as it treats any stray message.
fn is_whole_json_object(line: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(line).is_ok_and(|value| value.is_object())
}

impl Lines {
    /// Split `data` into the complete lines it ends, keeping the rest.
    /// Lines longer than `max` are dropped whole; `dropped` gets the first
    /// [`DROPPED_HEAD`] bytes of each, for the driver to tell what it was
    /// ([`Core::dropped_line`]) or, on stderr, to show in its place. The
    /// two results do not say how lines and drops followed each other; a
    /// caller that needs the order feeds one newline-terminated piece at a
    /// time, which gives a line or a drop, never both.
    ///
    /// The line a gap cut is dropped up to its newline, but a gap need not
    /// cut a line: one can end between two lines, or cover only the other
    /// pipe (the host's offsets span both). With `whole_json` (the agent's
    /// protocol stream, one JSON object per line), the first line after a
    /// gap is kept when it is one whole JSON object
    /// ([`is_whole_json_object`]). Only the driver knows which messages
    /// still matter after the gap (R-2G0T3).
    fn feed(
        &mut self,
        data: &[u8],
        max: usize,
        dropped: &mut Vec<Vec<u8>>,
        whole_json: bool,
    ) -> Vec<Vec<u8>> {
        let mut lines = Vec::new();
        let mut rest = data;
        while let Some(at) = rest.iter().position(|b| *b == b'\n') {
            let (head, tail) = rest.split_at(at);
            if self.skipping {
                self.skipping = false;
                let mut line = std::mem::take(&mut self.partial);
                if whole_json && line.len() + head.len() <= max {
                    line.extend_from_slice(head);
                    if line.last() == Some(&b'\r') {
                        line.pop();
                    }
                    if is_whole_json_object(&line) {
                        lines.push(line);
                    }
                }
            } else if self.partial.len() + head.len() > max {
                dropped.push(self.dropped_head(head));
                self.partial.clear();
            } else {
                let mut line = std::mem::take(&mut self.partial);
                line.extend_from_slice(head);
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                lines.push(line);
            }
            rest = &tail[1..];
        }
        if !self.skipping {
            if self.partial.len() + rest.len() > max {
                dropped.push(self.dropped_head(rest));
                self.partial.clear();
                self.skipping = true;
            } else {
                self.partial.extend_from_slice(rest);
            }
        } else if whole_json && self.partial.len() + rest.len() <= max {
            self.partial.extend_from_slice(rest);
        } else {
            self.partial.clear();
        }
        lines
    }

    /// The first [`DROPPED_HEAD`] bytes of the line being dropped: what is
    /// assembled of it, then `more` of the bytes fed now.
    fn dropped_head(&self, more: &[u8]) -> Vec<u8> {
        self.partial
            .iter()
            .chain(more)
            .take(DROPPED_HEAD)
            .copied()
            .collect()
    }

    /// Whether feeding `len` more bytes with no newline among them would
    /// run the current line past `max` (so [`Self::feed`] drops it). On the
    /// agent's stdout a dropped line is a driver step ([`Core::on_stdout`]).
    fn overflows(&self, len: usize, max: usize) -> bool {
        !self.skipping && self.partial.len() + len > max
    }

    /// Whether [`Self::finish`] would give a last line: one more step for
    /// the driver when the pipe ends.
    fn has_last_line(&self) -> bool {
        !self.skipping && !self.partial.is_empty()
    }

    /// The pipe ended: what remains is its last line.
    fn finish(&mut self) -> Option<Vec<u8>> {
        let skipping = std::mem::take(&mut self.skipping);
        let line = std::mem::take(&mut self.partial);
        (!skipping && !line.is_empty()).then_some(line)
    }
}

/// The two sides of a direct agent's protocol as seen by its runtime.
#[cfg(any(test, feature = "test-seams"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectWireDirection {
    /// The runtime is handing this message to the host. Delivery can still fail.
    ToAgent,
    /// A line of stdout about to reach the driver, even if it ignores it.
    FromAgent,
}

/// Observe a line without its newline. The driver can synthesize the same
/// viewer event a reply would produce, so a drift test needs the reply itself.
/// Reconnecting can repeat observations as the runtime replays the journal.
/// The callback runs under the core lock. Keep it short, never call back
/// into the supervisor and keep raw agent traffic out of logs.
#[cfg(any(test, feature = "test-seams"))]
pub type DirectWireTap = Arc<dyn Fn(DirectWireDirection, &[u8]) + Send + Sync>;

/// The runtime's whole state, as one agent run sees it.
pub(crate) struct Core {
    #[cfg(any(test, feature = "test-seams"))]
    wire_tap: Option<DirectWireTap>,
    /// Derived from the tag the host supplied on adoption. The checkpoint
    /// can describe the run without ever having seen its host (the initial
    /// checkpoint is one such), so the identity stays out of it.
    run_id: Option<FailedRun>,
    /// The viewer, revision and offer do not survive adoption. A snapshot shown to another
    /// attachment must not authorize an action from the preceding viewer.
    permission_viewer: Option<[u8; 16]>,
    permission_revision: u64,
    last_offer: Option<Box<PermissionOffer>>,
    /// Only adverse evidence and the last request identity survive adoption.
    permission_history: Option<checkpoint::PermissionHistory>,
    /// The receipt belongs to a particular input mark. An earlier save
    /// already in flight cannot acknowledge this change.
    saving_permission: Option<(u64, tokio::sync::oneshot::Sender<()>)>,
    plan: LaunchPlan,
    protocol: &'static str,
    driver: Box<dyn DirectAgentDriver>,
    transcript: Transcript,
    pub(crate) record: PromptRecord,
    pub(crate) undelivered: UndeliveredList,
    /// The checkpoint and any new losses belong to the new
    /// conversation. Restart can still need the old list until the
    /// checkpoint containing the opening has been accepted.
    before_clear_list: Option<UndeliveredList>,
    unsaved_losses: std::collections::HashMap<String, u64>,
    /// Only open prompts have a return path. The attachment owns the
    /// outbox copy, so neither an adoption nor a takeover inherits it.
    prompt_senders: std::collections::HashMap<String, RefusalRoute>,
    /// A prompt can be refused while still queued. Wait for the same
    /// checkpoint as a take-back before returning it to the editor.
    pending_refusals: Vec<(RefusalRoute, String)>,
    /// A Restart reading an old host takes the warnings below its
    /// separator, where replay of the previous history cannot drop them.
    prompt_warnings: Option<LossWarnings>,
    conversation: u64,
    /// The carried transcript, set aside while `session/load` replays the
    /// conversation's history into `transcript`, which starts with this
    /// run's checkout notices. A replay that finishes takes this run's
    /// warnings from it, issued before the replay began (`apply`). A Restart
    /// that interrupts the replay carries it on ([`Core::carried_run`]).
    set_aside: Option<Transcript>,
    stdout: Lines,
    /// Journal offsets include stderr, so the length of a partial stdout
    /// line alone cannot locate its first byte after a takeover.
    stdout_start: u64,
    stderr_through: u64,
    stderr: Lines,
    stderr_tail: VecDeque<String>,
    intents: VecDeque<Intent>,
    exit: Option<ExitV1>,
    stdout_closed: bool,
    /// When this process saw the stdout close with no exit yet, for
    /// [`CLOSED_OUTPUT_GRACE_MS`]. Not checkpointed: a restored core whose
    /// stream had closed starts its grace when it is next settled.
    output_closed_at: Option<u64>,
    /// When the runtime first settled a write the host discarded while the
    /// run was still starting, with no exit yet, for
    /// [`INPUT_CLOSED_BEFORE_OPENING`]'s grace. Not checkpointed, like
    /// [`Self::output_closed_at`]: a supervisor that takes over starts the
    /// grace again when it first settles it.
    input_lost_at: Option<u64>,
    /// Whether the host discarded a write while the run was still starting
    /// ([`Self::settle_lost_input`]). Not checkpointed either: an adoption
    /// learns it again from the host's closed stdin ([`Self::reconcile`]).
    input_lost: bool,
    stderr_closed: bool,
    /// Last turn start or output that counted as work, in Unix
    /// milliseconds ([`Self::on_input`], [`line_dates_activity`], R-R1Z4Y).
    last_activity_ms: u64,
    /// Why the run failed, without its excerpt ([`Core::status`] adds the
    /// agent's last stderr lines when read).
    error: Option<String>,
    /// The output offset processed through: where a checkpoint taken now
    /// stands.
    offset: u64,
    /// Events produced since the task last took them, for viewers.
    fresh: Vec<DirectAgentOutput>,
    /// The phase viewers were last told, by a snapshot or a `PhaseChanged`
    /// ([`Self::note_phase`]). Not checkpointed: the phase is derived from
    /// the driver and `error`, which are, and every core a checkpoint
    /// rebuilds starts its viewers over from a snapshot.
    told_phase: DirectAgentPhase,
    /// What viewers were last told the driver waits for between turns, by a
    /// snapshot or a `PendingChanged` ([`Self::note_pending`]). Not
    /// checkpointed, for the reason `told_phase` is not.
    told_pending: Option<PendingChange>,
    /// The listed prompts viewers know of, each with what they were told it
    /// waits for ([`Self::note_waits`]). Not checkpointed, as above.
    told_waits: Vec<(String, Option<WaitsOn>)>,
    /// The unread list viewers last got. Not checkpointed, as above.
    told_unread: Vec<UnreadPrompt>,
    /// Something a checkpoint carries changed since the last one.
    dirty: bool,
    /// The next flush should checkpoint at once, even when the input
    /// changed only the queue (adding a prompt or retracting one).
    urgent: bool,
    /// The transcript was replaced since viewers last caught up, which no
    /// live event can take back, so they need a new snapshot
    /// (`sync_viewers`). A removal from the queue never sets this: its live
    /// queue update is all a viewer needs (`CONTRACT.md`, R-ZE9PQ).
    reset_viewers: bool,
    /// Local order for checkpoint acceptance ([`Self::recorded_through`]).
    /// The publication barriers share this order with intents but take
    /// no position in the host's input stream.
    next_input_seq: u64,
    /// Last input accepted from a viewer or another agent that still
    /// needs saving on an orderly stop. A setting change or a stop can
    /// change state without producing a prompt or even an outbound message.
    /// A checkpoint already in progress covers only inputs before its mark.
    unsaved_input: Option<u64>,
    /// Sequence of the latest retraction, prompt return or compact admission
    /// that no checkpoint the host accepted holds yet. Its checkpoint
    /// covers all earlier ones too. Until then nothing reaches viewers and
    /// an attach is refused (module docs, "Publishing a removal from the
    /// queue"). The restored queue and operation say which changes stuck.
    unsaved_queue_change: Option<u64>,
    /// Detach can race a save already in progress. Acknowledging the
    /// choice does not cover the later withdrawal of its authority.
    unsaved_expiry: Option<u64>,
    /// The recovery warnings this core was given when it replaced a live
    /// one ([`Self::warn_about_lost_input`], R-650Q4) for each lost
    /// message and each queued prompt the stored checkpoint missed.
    /// They went into the restored transcript. If an inherited clear
    /// replaces that transcript (its answer replayed from the journal, or
    /// still to come), each is issued again in the new one, or no viewer
    /// would ever see it (`CONTRACT.md`, R-BWGME). A new opening here ends
    /// that possibility. Not checkpointed: they are this adoption's.
    repeat_recovery_warnings: Vec<DirectAgentOutput>,
    /// Sequence of the latest conversation switch or change in root
    /// confirmation still waiting for the host's checkpoint receipt
    /// ([`Self::recorded_through`]). Withhold it from viewers, capture and
    /// Restart until a reconnect can recover it (R-BWGME, module docs
    /// under "Publishing a cleared conversation"). A restored core
    /// starts with that receipt implicit in the checkpoint itself.
    unsaved_opening: Option<u64>,
    /// Track both edges of confirmation. Until the host has accepted
    /// the promotion, adoption can still restore an unconfirmed root.
    unconfirmed: bool,
    /// The host and supervisor.db have independent commit points. A
    /// restored unconfirmed checkpoint still owes this write, even if
    /// replay already contains proof of the first turn.
    withdraw_capture: bool,
    /// A switch may have settled just before the clear, between ticks.
    /// Keep it available even if setup fails or replaces it with a
    /// fallback before the opening's checkpoint is acknowledged.
    before_clear: Option<DirectConfigOverrides>,
    /// The agent's output is deferred at `offset` (module docs, "Deferring
    /// the agent's output"): the host's output, gap, exit and stream-closed
    /// records are ignored until [`Self::resume_output`], and viewers'
    /// input is refused. Not checkpointed: a core rebuilt from a checkpoint
    /// taken meanwhile replays any unfinished private reply and defers
    /// again on the same line if it still has no room.
    deferred: bool,
    /// Bytes through this offset were already in the journal at the last
    /// Read. A new connection supplies its own boundary, including when
    /// this core survives a deferral. Neither observation is checkpointed.
    replay_end: u64,
    /// An input poll can report output ahead of the stream (R-BEYC2).
    /// Remember how far we still need to read without moving the boundary
    /// that dates live output ([`Self::reads_live`]). A restored core gets
    /// the current end from the host, so this needs no checkpoint field.
    known_end: u64,
    /// Exit consumes no output bytes and can follow the last byte later.
    /// Only Info can tell us the child had already exited at adoption.
    replay_exit: bool,
}

impl std::fmt::Debug for Core {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Core")
            .field("protocol", &self.protocol)
            .field("offset", &self.offset)
            .field("intents", &self.intents.len())
            .field("exit", &self.exit)
            .finish_non_exhaustive()
    }
}

/// What status reads from a core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CoreStatus {
    /// Published with the failure so a reconnect cannot pair one host's
    /// error with another host's identity.
    pub(crate) run_id: Option<FailedRun>,
    pub(crate) phase: DriverPhase,
    pub(crate) turn: Option<ActiveTurn>,
    pub(crate) waiting: bool,
    pub(crate) exit: Option<ExitV1>,
    pub(crate) error: Option<String>,
    pub(crate) last_activity_ms: u64,
    pub(crate) conversation: Option<String>,
    pub(crate) yolo_latched: bool,
    /// The list never needs an actionable offer or native identifiers.
    pub(crate) permission_summary: Option<PermissionSummary>,
    /// Whether `error` is the report of an agent that ended before its
    /// session opened ([`ENDED_BEFORE_OPENING`]). Read from the run's own
    /// recorded reason, not from `error`, which carries the agent's last
    /// stderr lines after it: the one report a user's Stop can also cause
    /// must be recognized whatever the agent printed on its way out.
    pub(crate) ended_before_opening: bool,
    /// Derived from the checkpointed launch and driver state. The
    /// connection still has to vouch for it (R-54KKX).
    pub(crate) restart_settling: bool,
    /// The parent can wait for an answer while children or commands run.
    pub(crate) has_background_work: bool,
    /// A gap in coverage can coexist with known work. Suspend needs to
    /// know about the gap even after the last known child finishes.
    pub(crate) background_work_unknown: bool,
    /// Manual compaction can run without a prompt or a numbered turn.
    pub(crate) compacting: bool,
}

impl Core {
    /// A core for a run that has processed nothing: what the host's initial
    /// checkpoint holds.
    pub(crate) fn fresh(
        plan: LaunchPlan,
        protocol: &'static str,
        driver: Box<dyn DirectAgentDriver>,
        carried: Vec<DirectAgentOutput>,
    ) -> Self {
        let mut record = PromptRecord::new(driver.prompt_ledger());
        if plan.initial_prompt.is_some() {
            record.accept(record.initial_id(), 0);
        }
        let mut core = Core {
            next_input_seq: record.accepted,
            record,
            undelivered: UndeliveredList::default(),
            before_clear_list: None,
            unsaved_losses: Default::default(),
            prompt_senders: Default::default(),
            pending_refusals: Vec::new(),
            prompt_warnings: None,
            conversation: 0,
            unconfirmed: false,
            withdraw_capture: false,
            #[cfg(any(test, feature = "test-seams"))]
            wire_tap: None,
            run_id: None,
            permission_viewer: None,
            permission_revision: 0,
            last_offer: None,
            saving_permission: None,
            permission_history: None,
            plan,
            protocol,
            driver,
            transcript: Transcript::from_events(carried, false),
            set_aside: None,
            stdout: Lines::default(),
            stdout_start: 0,
            stderr_through: 0,
            stderr: Lines::default(),
            stderr_tail: VecDeque::new(),
            intents: VecDeque::new(),
            exit: None,
            stdout_closed: false,
            output_closed_at: None,
            input_lost_at: None,
            input_lost: false,
            stderr_closed: false,
            last_activity_ms: 0,
            error: None,
            offset: 0,
            fresh: Vec::new(),
            told_phase: DirectAgentPhase::Starting,
            told_pending: None,
            told_waits: Vec::new(),
            told_unread: Vec::new(),
            dirty: false,
            urgent: false,
            unsaved_input: None,
            reset_viewers: false,
            unsaved_queue_change: None,
            unsaved_expiry: None,
            repeat_recovery_warnings: Vec::new(),
            unsaved_opening: None,
            before_clear: None,
            deferred: false,
            replay_end: 0,
            known_end: 0,
            replay_exit: false,
        };
        core.told_phase = core.direct_agent_phase();
        core
    }

    /// A core rebuilt from a decoded checkpoint at output `offset`, with
    /// what its driver settles on being restored
    /// (`DirectAgentDriver::on_restored`) already applied. Reconcile with
    /// the host before replay or delivery. A saved position alone cannot
    /// tell us whether the host accepted the message.
    pub(crate) fn restore(
        mut restored: Restored,
        offset: u64,
        mut driver: Box<dyn DirectAgentDriver>,
        protocol: &'static str,
    ) -> Result<Self, Unreadable> {
        driver
            .restore_prompts(&mut restored)
            .map_err(Unreadable::Body)?;
        let intents: VecDeque<Intent> = restored
            .intents
            .into_iter()
            .zip(0..)
            .map(|(intent, seq)| Intent {
                delivery: intent
                    .start
                    .map_or(Delivery::Unassigned, |start| Delivery::Assigned { start }),
                bytes: intent.bytes,
                prompt_id: intent.prompt_id,
                joined: intent.joined,
                client_user_message_id: intent.client_user_message_id,
                kind: intent.kind,
                user_setting: false,
                recorded: true,
                seq,
            })
            .collect();
        let next_input_seq = intents.len() as u64;
        let mut core = Core {
            #[cfg(any(test, feature = "test-seams"))]
            wire_tap: None,
            run_id: None,
            permission_viewer: None,
            permission_revision: 0,
            last_offer: None,
            saving_permission: None,
            permission_history: restored.permission_history,
            plan: restored.plan,
            record: restored.record,
            undelivered: restored.undelivered,
            before_clear_list: None,
            unsaved_losses: Default::default(),
            prompt_senders: Default::default(),
            pending_refusals: Vec::new(),
            prompt_warnings: None,
            conversation: restored.conversation,
            protocol,
            before_clear: driver.prior_choices(),
            unconfirmed: driver.unconfirmed_conversation().is_some(),
            withdraw_capture: driver.unconfirmed_conversation().is_some(),
            driver,
            transcript: Transcript::from_events(restored.transcript, restored.earlier_omitted),
            set_aside: restored
                .set_aside
                .map(|events| Transcript::from_events(events, false)),
            stdout: Lines {
                partial: restored.stdout_partial,
                skipping: restored.stdout_skipping,
            },
            stdout_start: offset,
            stderr_through: restored.stderr_through.unwrap_or(0),
            stderr: Lines {
                partial: restored.stderr_partial,
                skipping: restored.stderr_skipping,
            },
            stderr_tail: restored.stderr_tail.into(),
            intents,
            exit: restored.exit,
            stdout_closed: restored.stdout_closed,
            output_closed_at: None,
            input_lost_at: None,
            input_lost: false,
            stderr_closed: restored.stderr_closed,
            last_activity_ms: restored.last_activity_ms,
            error: restored.error,
            offset,
            fresh: Vec::new(),
            told_phase: DirectAgentPhase::Starting,
            told_pending: None,
            told_waits: Vec::new(),
            told_unread: Vec::new(),
            dirty: false,
            urgent: false,
            unsaved_input: None,
            reset_viewers: false,
            next_input_seq,
            unsaved_queue_change: None,
            unsaved_expiry: None,
            repeat_recovery_warnings: Vec::new(),
            unsaved_opening: None,
            deferred: false,
            replay_end: offset,
            known_end: offset,
            replay_exit: false,
        };
        // Seeding the phase before restore effects keeps a reconnected
        // ready run from losing its post-handshake diagnostics.
        core.told_phase = core.direct_agent_phase();
        core.told_pending = core.driver.pending_change(&core.plan);
        let mut out = Effects::default();
        let ended = core.ended();
        // A restored core has no viewer. Expire staged authority before
        // replay or a remote prompt can use it, even if nobody attaches.
        // A legacy driver can already have evidence that its next event
        // replaces. Capture it before reconciliation, even without a viewer.
        core.remember_warnings(core.live_offer().as_deref());
        core.expire_viewer();
        core.driver
            .on_restored(restored.format, restored.unrecorded_loss, ended, &mut out);
        if !out.is_empty() {
            debug_assert!(out.outbound.is_empty(), "a restore sends nothing");
            // Saved positions can still belong to the host. Wait for
            // reconcile before withdrawing any finished compact.
            core.apply_effects(out, 0);
        }
        core.told_phase = core.direct_agent_phase();
        core.told_pending = core.driver.pending_change(&core.plan);
        core.told_waits = core
            .listed_prompts()
            .into_iter()
            .map(|p| (p.prompt_id, p.wait.map(|wait| wait.on)))
            .collect();
        core.told_unread = core.unread_prompts();
        // A viewer attaches with the restored offer in its snapshot.
        // As with phase and pending above, reading the next batch must
        // not invent an update, especially after a recorded exit.
        let baseline = core.live_offer();
        core.remember_warnings(baseline.as_deref());
        core.last_offer = baseline;
        Ok(core)
    }

    /// The output offset processed through.
    pub(crate) fn offset(&self) -> u64 {
        self.offset
    }

    /// Leave an unfinished private reply in the host journal. Its first
    /// byte is after the last driver step, so replay cannot apply a step
    /// twice. If the host drops the prefix, ordinary gap handling applies.
    fn checkpoint_offset(&self) -> u64 {
        if self.driver.replay_partial_stdout() && !self.stdout.partial.is_empty() {
            self.stdout_start
        } else {
            self.offset
        }
    }

    /// Whether this core, restored on a host whose adoption `Info` is
    /// `info`, has caught up with what the host held then: it processed
    /// the output through `info.end`, and the exit too when `info` reported
    /// one. Until then it is the stored checkpoint's state replaying output
    /// its predecessor may already have acted on, and its conversation can
    /// be one a clear since left (R-BWGME), so `serve` keeps it to itself
    /// (`INTERNALS.md`, R-K32D7).
    ///
    /// The exit is waited for on its own because the host can report its
    /// child reaped before the `Exited` record reaches the stream, with no
    /// output at all (`crates/agent-host/CONTRACT.md`, R-BEYC2): the
    /// offset is caught up at once, and the protocol would otherwise begin
    /// on a dead agent. The record always comes in the stream, past the
    /// checkpoint's offset included (R-00SKY), so it is waited for there
    /// rather than by asking `Info` again (R-KMFRF). `serve` passes the
    /// newest `Info` it asked before reading, so a reap its child pin saw
    /// counts too.
    pub(crate) fn caught_up_with(&self, info: &Info) -> bool {
        self.offset >= info.end && (info.child_exit.is_none() || self.exit.is_some())
    }

    /// Whether the host holds output this core knows of and has not read:
    /// what waits for room (R-PS4ZX), or what remains up to the end the
    /// host reported at adoption or in a later input poll. The agent may
    /// have named a conversation there (`SharedState::unread`).
    fn leaves_unread(&self) -> bool {
        self.deferred || self.offset < self.replay_end.max(self.known_end)
    }

    /// The agent can no longer be told anything: its process ended, or its
    /// protocol stream did.
    fn ended(&self) -> bool {
        self.exit.is_some() || self.stdout_closed
    }

    /// Whether what the agent still writes to stdout is passed over: it
    /// exited, or its protocol was given up on while it runs
    /// ([`Self::break_protocol`]). A stream that closed and had the run read
    /// Error for it counts too. It has no output left, but what is lost of
    /// stderr would otherwise show as a gap in a run that is already over
    /// (R-ZE9PQ).
    fn output_is_over(&self) -> bool {
        self.exit.is_some() || (self.stdout_closed && self.error.is_some())
    }

    /// Start the protocol if needed and settle outstanding work from older
    /// checkpoints. Wait for catch-up because a withdrawal, a settings
    /// report or an exit can settle it first. Retry once a whole step fits.
    pub(crate) fn begin(&mut self, now_ms: u64) -> bool {
        let start = self.driver.phase() == DriverPhase::NotStarted;
        let settle = self.driver.has_unsettled_restored();
        if self.ended() || (!start && !settle) {
            return true;
        }
        if self.deferred || !self.step_room() {
            return false;
        }
        let previous_turn = self.driver.open_work().turn;
        // Both starting a handshake and withdrawing a saved request
        // are live actions, even after replay of undated history.
        let mut out = Effects::observed(now_ms);
        if start {
            // The launch prompt is in the record before there is a clock
            // to date it with. The agent starts only once.
            if let Some(launch) = self.record.entries.last_mut()
                && launch.state == PromptState::Waiting
            {
                launch.taken_at_ms.get_or_insert(now_ms);
            }
            self.driver.begin(&self.plan, &mut out);
        }
        if settle {
            self.driver.settle_restored(now_ms, &mut out);
        }
        self.apply(out, now_ms);
        // Withdrawing the request can send the queued prompts.
        self.date_turn_start(previous_turn, now_ms);
        true
    }

    /// A reply or the agent's exit may already be in the journal. Wait
    /// for replay and any output an input poll reported ahead of the
    /// stream. A broken pipe during startup has its own grace so Stop
    /// can still win (R-650Q4).
    pub(super) fn driver_deadline_ms(&self) -> Option<u64> {
        let deadline = self.driver.next_deadline_ms()?;
        if self.ended()
            || self.error.is_some()
            || self.input_lost_pending()
            || self.leaves_unread()
            || self.replay_exit
            || !self.step_room()
        {
            return None;
        }
        Some(deadline)
    }

    /// Recheck under the same lock as input. A wake can be stale because
    /// a viewer cancelled the request or a reply arrived during a flush.
    pub(super) fn settle_driver_deadline(&mut self, now_ms: u64) {
        if self.driver_deadline_ms().is_none_or(|at| at > now_ms) {
            return;
        }
        let previous_turn = self.driver.open_work().turn;
        let mut out = Effects::observed(now_ms);
        self.driver.on_deadline(now_ms, &mut out);
        self.apply(out, now_ms);
        self.date_turn_start(previous_turn, now_ms);
        self.urgent = true;
    }

    /// Wake a quiet connection for the first decision that needs a
    /// clock. During adoption even an overdue request waits for the
    /// start step, which can itself settle saved requests.
    fn wake_after(&self, now_ms: u64, began: bool) -> Option<Duration> {
        let grace = self.closed_output_grace_left(now_ms);
        if !began {
            return grace;
        }
        let request = self
            .driver_deadline_ms()
            .map(|at| Duration::from_millis(at.saturating_sub(now_ms)));
        grace.into_iter().chain(request).min()
    }

    // ---- Deferral (R-PS4ZX) ------------------------------------------------
    //
    // Module docs, "Deferring the agent's output", say why and how.

    /// Whether one more driver step fits: the driver's declared worst case
    /// (`DirectAgentDriver::step_bound`) added to the unwritten messages
    /// stays within [`MAX_INTENTS`] and [`MAX_INTENT_BYTES`]. Checked before
    /// every step that can make messages, so no checkpoint ever records
    /// more than those bounds, which a later runtime reads (R-HADPJ).
    fn step_room(&self) -> bool {
        let bound = self.driver.step_bound();
        self.intents.len() + bound.messages <= MAX_INTENTS
            && self.intent_bytes() + bound.bytes <= MAX_INTENT_BYTES
    }

    /// Defer the agent's output at `at`, the first byte not processed.
    fn defer_at(&mut self, at: u64) {
        if self.offset != at {
            self.offset = at;
            self.dirty = true;
        }
        self.deferred = true;
    }

    /// Whether the agent's output is deferred. For tests: the task asks
    /// [`Self::deferral_can_end`], and deferral shows nowhere else.
    #[cfg(test)]
    pub(crate) fn deferred(&self) -> bool {
        self.deferred
    }

    /// Whether deferred output may be read again: the unwritten messages
    /// are down to half of the room a step leaves under each bound
    /// ([`MAX_INTENTS`] and [`MAX_INTENT_BYTES`] less the driver's
    /// `step_bound`), and room for a step. The room is implied by that
    /// threshold whenever a step fits within the bounds at all (ACP's does,
    /// `no_step_sends_more_than_the_declared_bound`); checking it as well
    /// keeps a driver whose step bound did not fit from resuming on an
    /// empty record and deferring again at once, a reconnect loop. The
    /// margin keeps an
    /// agent that keeps sending requests from costing a reconnect (and a
    /// take-over of the host) for every message the agent reads.
    ///
    /// Measured below the step's room, not below the bounds themselves: a
    /// step's byte bound can be more than half of [`MAX_INTENT_BYTES`]
    /// (ACP's is), and then half the bound would be no margin at all, the
    /// output resuming the moment one step fits and deferring again on the
    /// next line.
    pub(crate) fn deferral_can_end(&self) -> bool {
        let bound = self.driver.step_bound();
        self.deferred
            && self.step_room()
            && self.intents.len() <= MAX_INTENTS.saturating_sub(bound.messages) / 2
            && self.intent_bytes() <= MAX_INTENT_BYTES.saturating_sub(bound.bytes) / 2
    }

    /// Take the host's records again: the task reads the stream anew from
    /// [`Self::checkpoint_offset`], ignoring any prefix still in memory.
    pub(crate) fn resume_output(&mut self) {
        self.deferred = false;
    }

    // ---- Host records ------------------------------------------------------

    /// Output from one pipe at `offset`. Ignored while deferred; stdout is
    /// processed piece by piece, each one that completes a line or crosses
    /// the line bound admitted on its own ([`Self::step_room`]), and
    /// deferred at its first byte when it does not fit
    /// ([`Self::on_stdout`]).
    pub(crate) fn on_output(&mut self, offset: u64, stream: Stream, data: &[u8], now_ms: u64) {
        if self.deferred {
            return;
        }
        let end = offset + data.len() as u64;
        if end <= self.offset {
            return;
        }
        // A record that starts before what was processed repeats its front:
        // a stream read again from a checkpoint taken mid-record, the
        // deferral's included, starts with that record whole.
        let start = self.offset.max(offset);
        let data = &data[(start - offset) as usize..];
        self.dirty = true;
        match stream {
            // After the exit, stdout is what a descendant that kept the pipe
            // writes (agent host R-W8GJX), or at most the agent's own last
            // output past what the host drains before journaling the exit.
            // Neither is a conversation anyone can still answer, so it is
            // passed over: no activity, no driver step, and `Exited` stays
            // the run's last stdout event (R-ZE9PQ). An agent whose protocol
            // was given up on is not heard any more either.
            Stream::Stdout if self.output_is_over() => self.offset = end,
            Stream::Stdout => self.on_stdout(start, data, now_ms),
            Stream::Stderr => {
                self.offset = end;
                // The driver hasn't seen the partial stdout line yet, but
                // stderr notices and the excerpt survive adoption intact.
                let skip = self.stderr_through.saturating_sub(start).min(end - start);
                let data = &data[skip as usize..];
                // Piece by piece, so that a line cut for its length keeps
                // its place among the others (`Lines::feed`): the excerpt
                // quotes the newest lines.
                for piece in data.split_inclusive(|byte| *byte == b'\n') {
                    let mut dropped = Vec::new();
                    let lines = self
                        .stderr
                        .feed(piece, MAX_STDERR_LINE, &mut dropped, false);
                    for head in &dropped {
                        self.on_cut_stderr_line(head);
                    }
                    for line in &lines {
                        self.on_stderr_line(line);
                    }
                }
            }
        }
    }

    /// Stdout from output offset `start`, fed to the line assembly one
    /// newline-terminated piece at a time: each piece completes a line,
    /// which is one driver step, so each is admitted before it is fed, and
    /// one that does not fit defers the output at its first byte with the
    /// assembly holding exactly what came before it. Feeding at newlines
    /// gives the same lines as feeding the record whole ([`Lines::feed`]
    /// carries everything else over). A piece is admitted even when its
    /// line turns out blank, overlong or skipped: it only waits.
    ///
    /// A line dropped for running past [`MAX_PARTIAL`] may be the answer the
    /// driver waits on (a clear's `session/new` or setup step, a startup
    /// reply), which would otherwise never come and leave it waiting for
    /// good, or something nobody waits on (a large update, which the agent
    /// can send at any time, a `session/load` replay included). Only the
    /// driver can tell the two apart, so the drop is a driver step at that
    /// point in the stream, given the line's start ([`Self::dropped_line`],
    /// R-2G0T3), and the driver decides whether to run its lost-output
    /// recovery. The transcript gets no `OutputGap`: the warning that a
    /// message was ignored already says what was lost. The bound can be
    /// crossed before the line's newline, so a piece that crosses it is a
    /// driver step too and is admitted like one. A piece completes at most
    /// one line or crosses the bound once, never both, so the step and the
    /// lines keep stream order.
    fn on_stdout(&mut self, start: u64, data: &[u8], now_ms: u64) {
        let mut at = start;
        let mut rest = data;
        while !rest.is_empty() {
            // An earlier line of this record can have ended the protocol.
            if self.output_is_over() {
                self.offset = at + rest.len() as u64;
                return;
            }
            let len = rest
                .iter()
                .position(|b| *b == b'\n')
                .map_or(rest.len(), |newline| newline + 1);
            let (piece, tail) = rest.split_at(len);
            let step = piece.ends_with(b"\n") || self.stdout.overflows(piece.len(), MAX_PARTIAL);
            if step && !self.step_room() {
                self.defer_at(at);
                return;
            }
            // Where the current line began, or a little after: what is
            // assembled of it came before this piece, but output positions
            // count stderr too, so stderr written while the line was coming
            // puts its real start earlier than this. That can only narrow
            // the set of provably unsent requests (`Delivery::Inherited`).
            // Only read for a line this piece drops or completes, which is
            // never one being skipped.
            let line_start = at.saturating_sub(self.stdout.partial.len() as u64);
            if self.stdout.partial.is_empty() {
                self.stdout_start = at;
            }
            at += len as u64;
            self.offset = at;
            rest = tail;
            let mut dropped = Vec::new();
            let lines = self.stdout.feed(piece, MAX_PARTIAL, &mut dropped, true);
            for head in &dropped {
                self.notice(
                    NoticeKind::Warning,
                    format!(
                        "ignored a message from the agent longer than {} MiB",
                        MAX_PARTIAL / (1024 * 1024)
                    ),
                );
                self.dropped_line(head, line_start, now_ms);
            }
            for line in lines {
                self.on_stdout_line(&line, Some(line_start), now_ms);
            }
        }
    }

    /// Whether the output just read is live rather than what the host had
    /// journaled before this connection. One Output can straddle Info.end,
    /// even inside a line (agent host R-00SKY). Like caught_up_with, wait for
    /// a previously reported exit too.
    fn reads_live(&self) -> bool {
        self.offset > self.replay_end && !self.replay_exit
    }

    /// Date a message when it becomes observable as a whole.
    fn output_effects(&self, now_ms: u64) -> Effects {
        if self.reads_live() {
            Effects::observed(now_ms)
        } else {
            Effects::default()
        }
    }

    /// What the agent was doing at one side of a line, for
    /// [`line_dates_activity`].
    fn doing(&self) -> Doing {
        Doing {
            starting: !self.plan.restart
                && matches!(
                    self.driver.phase(),
                    DriverPhase::NotStarted | DriverPhase::Starting
                ),
            open: self.driver.open_work(),
        }
    }

    /// Hand the driver one line of stdout, unless it is blank.
    ///
    /// `start` is the output position it began at, as near as
    /// [`Self::on_stdout`] can place it. Should the line be a damaged
    /// message, that says which of the driver's requests it cannot have
    /// answered ([`Self::unsent_through`]). `None` marks the unfinished last
    /// line of a stdout that closed, which never counts as lost output
    /// ([`DirectAgentDriver::on_line`]).
    fn on_stdout_line(&mut self, line: &[u8], start: Option<u64>, now_ms: u64) {
        if line.iter().all(u8::is_ascii_whitespace) {
            return;
        }
        #[cfg(any(test, feature = "test-seams"))]
        if let Some(tap) = &self.wire_tap {
            tap(DirectWireDirection::FromAgent, line);
        }
        let before = self.doing();
        let mut out = self.output_effects(now_ms);
        // A single host record can contain several replies. Each needs
        // its own position, stable even if replay splits the record.
        let unsent = start.map(|start| self.unsent_through(start));
        out.compact_withdrawable = self.withdrawable_compact().is_some();
        out.previous_text = self
            .transcript
            .events()
            .next_back()
            .and_then(super::transcript::TextTail::of);
        self.driver.on_line(
            line,
            unsent.as_deref(),
            &self.plan,
            now_ms,
            &mut out,
            self.offset,
        );
        self.apply_output(before, out, now_ms);
    }

    /// Move the activity time if a step of our own opened a new turn since
    /// `previous`, the turn [`DirectAgentDriver::open_work`] named before
    /// it. Compared by turn because a prompt can split one without a change
    /// of status. Only the opening counts, however long the prompt waited
    /// (R-R1Z4Y). Call it after the step's effects.
    fn date_turn_start(&mut self, previous: Option<u64>, now_ms: u64) {
        let turn = self.driver.open_work().turn;
        if turn.is_some() && turn != previous {
            self.last_activity_ms = self.last_activity_ms.max(now_ms);
        }
    }

    /// Sample activity after applying output. A protocol break only
    /// ends the turn in `apply`, and lost output can release a prompt.
    fn apply_output(&mut self, before: Doing, out: Effects, now_ms: u64) {
        let live = self.reads_live();
        let compact = out.compact_activity;
        self.apply(out, now_ms);
        // Stdout closes before we parse its unterminated final line.
        // A valid turn result there still counts. Only an exit or a
        // failed protocol proves the run cut the turn short (R-R1Z4Y).
        if line_dates_activity(live, before, self.doing(), self.output_is_over(), compact) {
            self.last_activity_ms = self.last_activity_ms.max(now_ms);
        }
    }

    /// A stderr line ran past [`MAX_STDERR_LINE`], and `head` is its
    /// beginning: that stands in for the line, marked as cut, because the
    /// one long line can be the agent's whole reason for failing (R-8SQ2T).
    ///
    /// It is shortened here to what the error excerpt can quote with the
    /// mark ([`CUT_STDERR_LINE`]). The excerpt would otherwise cut it a
    /// second time, and count only what that cut took from this beginning,
    /// as if nothing else of the line were missing.
    ///
    /// A line that begins blank is skipped like a blank one: there is nothing
    /// of it to show, and the mark alone would push a real reason out.
    fn on_cut_stderr_line(&mut self, head: &[u8]) {
        let head = super::ansi::output(&String::from_utf8_lossy(head));
        if head.trim().is_empty() {
            return;
        }
        let mut end = head.len().min(CUT_STDERR_LINE - STDERR_CUT.len());
        while !head.is_char_boundary(end) {
            end -= 1;
        }
        let cut = format!("{}{STDERR_CUT}", &head[..end]);
        self.keep_stderr_line(&cut);
    }

    /// One whole stderr line, or the marked beginning of one that was too
    /// long ([`Self::on_cut_stderr_line`]): a notice while the agent starts,
    /// and always one of the last lines an error quotes.
    fn on_stderr_line(&mut self, line: &[u8]) {
        self.keep_stderr_line(&super::ansi::output(&String::from_utf8_lossy(line)));
    }

    /// A marked cut has already been cleaned before adding the marker.
    /// Treating it as terminal output again could erase the retained head.
    fn keep_stderr_line(&mut self, text: &str) {
        // Keep trailing controls on nonblank lines for the viewer to escape.
        let text = text.trim_end_matches(' ');
        if text.trim().is_empty() {
            return;
        }
        // Before the agent answers its handshake, stderr is what the launch
        // prints (a managed checkout's progress, a login shell's banner),
        // and the user sees it; after, it is the agent's own logging, kept
        // only for an error excerpt.
        let starting = matches!(
            self.driver.phase(),
            DriverPhase::NotStarted | DriverPhase::Starting
        );
        if starting {
            self.notice(NoticeKind::CheckoutPrep, clamp_text(text, MAX_STDERR_LINE));
        }
        if self.stderr_tail.len() >= MAX_STDERR_TAIL {
            self.stderr_tail.pop_front();
        }
        // A line the excerpt can't quote whole is cut here, once, to a length
        // that leaves room for short lines after it. It is cut from the line
        // and not from the notice's text, so that the marker counts all that
        // is missing: bytes that aren't UTF-8 grow when they are decoded, and
        // can take a line past the notice's bound too.
        let kept = if text.len() > EXCERPT_BYTES {
            CUT_STDERR_LINE
        } else {
            EXCERPT_BYTES
        };
        self.stderr_tail.push_back(clamp_text(text, kept));
    }

    /// Output from `_from` to `to` is gone. Only where it ends matters: the
    /// core resumes there, whatever it had processed before.
    ///
    /// A gap is a driver step (the driver withdraws what it waited on and
    /// may let held prompts go), so without room it defers the output
    /// where it stands: a stream read again from there meets the same gap,
    /// or a longer one.
    pub(crate) fn on_gap(&mut self, _from: u64, to: u64, now_ms: u64) {
        if self.deferred || to <= self.offset {
            return;
        }
        // Output lost after the exit is a descendant's (`on_output`): the
        // agent is gone, so there is nothing to tell viewers or the driver.
        // The same goes for an agent whose protocol was given up on.
        if self.output_is_over() {
            self.offset = to;
            self.dirty = true;
            self.stdout = Lines {
                partial: Vec::new(),
                skipping: true,
            };
            self.stderr = Lines {
                partial: Vec::new(),
                skipping: true,
            };
            return;
        }
        if !self.step_room() {
            self.defer_at(self.offset);
            return;
        }
        self.offset = to;
        self.dirty = true;
        // Whatever line was being read continues past bytes that are gone.
        self.stdout = Lines {
            partial: Vec::new(),
            skipping: true,
        };
        self.stderr = Lines {
            partial: Vec::new(),
            skipping: true,
        };
        self.emit(DirectAgentOutput::OutputGap { omitted: None });
        let before = self.doing();
        let unsent = self.unsent_through(to);
        let mut out = self.output_effects(now_ms);
        self.driver.on_gap(&unsent, &self.plan, now_ms, &mut out);
        self.apply_output(before, out, now_ms);
    }

    /// A stdout line from output position `start` was dropped for running
    /// past [`MAX_PARTIAL`] ([`Self::on_stdout`]); `head` is its first
    /// [`DROPPED_HEAD`] bytes. The driver decides from them whether it may
    /// have been something it waits on, and if so runs its lost-output
    /// recovery (`DirectAgentDriver::on_dropped`, R-2G0T3). The caller has
    /// already admitted the step ([`Self::step_room`]) and warned viewers.
    fn dropped_line(&mut self, head: &[u8], start: u64, now_ms: u64) {
        let before = self.doing();
        let unsent = self.unsent_through(start);
        let mut out = self.output_effects(now_ms);
        self.driver
            .on_dropped(head, &unsent, &self.plan, now_ms, &mut out);
        self.apply_output(before, out, now_ms);
    }

    /// The kinds of the messages the agent cannot have seen before output
    /// position `through`, oldest first ([`Intent::unsent_through`]): this
    /// connection has yet to finish their frames, or they are inherited ones an
    /// `Info` proved unwritten that far. No answer to them can be in output
    /// lost before `through`. The driver decides what else the loss costs.
    /// ACP drops a candidate even if its request is here (R-BWGME).
    fn unsent_through(&self, through: u64) -> Vec<OutboundKind> {
        self.intents
            .iter()
            .filter(|intent| intent.unsent_through(through))
            .map(|intent| intent.kind)
            .collect()
    }

    /// The agent's process ended. Ignored while the output is deferred:
    /// the exit comes after output not yet processed, and the host repeats
    /// it on every read, so the stream read again on resuming brings it
    /// back in its place. Its step makes no messages (the driver's end
    /// drops every unwritten one), so it needs no room of its own.
    pub(crate) fn on_exited(&mut self, exit: ChildExit, now_ms: u64, user_ended: bool) {
        if self.deferred || self.exit.is_some() {
            // Exit records are replayed on every read.
            return;
        }
        let exit = ExitV1::from(exit);
        self.exit = Some(exit);
        self.dirty = true;
        // The phase the run had reached when its agent ended decides the
        // listed error, so it is read before `end_driver` moves an unopened
        // session to `Failed` itself. A run that already failed keeps its own
        // error: a failed Restart's names the conversation it could not
        // continue (R-A6JEC), and the user stopping that session, or the
        // agent dying later, must not replace it with a claim that the
        // session merely never opened.
        let ended_before_opening = match self.driver.phase() {
            DriverPhase::NotStarted | DriverPhase::Starting => true,
            DriverPhase::Ready | DriverPhase::Failed(_) => false,
        };
        // Ending the driver can itself change phase or supply a failure.
        // Only an unexplained exit from a usable conversation needs a hint.
        let show_tail = !user_ended
            && self.error.is_none()
            && matches!(self.driver.phase(), DriverPhase::Ready)
            && (exit.signal.is_some() || exit.code.is_some_and(|code| code != 0))
            && !self.stderr_tail.is_empty();
        let out = if self.replay_exit {
            Effects::default()
        } else {
            Effects::observed(now_ms)
        };
        self.end_driver(SessionEnd::AgentEnded, now_ms, out);
        if ended_before_opening && self.error.is_none() {
            self.error = Some(ENDED_BEFORE_OPENING.to_string());
        }
        if show_tail {
            self.notice(
                NoticeKind::Error,
                self.excerpt("Last output before the agent ended"),
            );
        }
        self.emit(DirectAgentOutput::Exited {
            code: exit.code,
            signal: exit.signal,
        });
    }

    /// The host will deliver nothing more on `stream`. Ignored while the
    /// output is deferred, like an exit ([`Self::on_exited`]), and repeated
    /// by the host on every read in the same way. Stdout's closing hands
    /// the driver its last, unterminated line once the session has opened,
    /// which is a step: without room for it the output is deferred here,
    /// and the closing comes again once it is read anew. Before the session
    /// opens, that line goes unread (see below), so nothing defers.
    pub(crate) fn on_stream_closed(&mut self, stream: Stream, now_ms: u64) {
        if self.deferred {
            return;
        }
        match stream {
            Stream::Stdout => {
                if self.stdout_closed {
                    return;
                }
                if self.exit.is_some() {
                    // An unfinished last line is passed over like all stdout
                    // after the exit (`on_output`). This build's agent host
                    // reads both pipes when it reaps the agent, so when the
                    // agent alone held the pipe its closing is normally
                    // journaled before the exit and its last line went the
                    // ordinary way below; a closing after the exit means a
                    // descendant held the pipe or the host's bounded exit
                    // drain (agent host R-W8GJX) ran out first. The
                    // assembly is emptied, as `finish` would, so no
                    // checkpoint keeps the stale piece.
                    self.stdout_closed = true;
                    self.dirty = true;
                    self.stdout = Lines {
                        partial: Vec::new(),
                        skipping: false,
                    };
                    return;
                }
                let opened = !matches!(
                    self.driver.phase(),
                    DriverPhase::NotStarted | DriverPhase::Starting
                );
                if opened && self.stdout.has_last_line() && !self.step_room() {
                    self.defer_at(self.offset);
                    return;
                }
                self.stdout_closed = true;
                self.dirty = true;
                // An unterminated last line is read only once the run is
                // past starting (the handshake done, the session open and
                // the launch's settings applied). Before that, it could
                // finish starting and make the run ready with no stream left
                // to take a prompt: viewers would see ready and send what
                // they queued into a refusal, and the driver would send the
                // launch prompt and held prompts to an agent that cannot
                // answer. So it goes unread, and the run stays starting until
                // its exit or the grace fails it (R-ZE9PQ, with what that
                // knowingly loses as its accepted gap). A run past starting
                // reads the line and keeps its grace (R-8SQ2T).
                let last = self.stdout.finish();
                if let Some(line) = last
                    && opened
                {
                    self.on_stdout_line(&line, None, now_ms);
                }
                // Whether the agent still lives is known only once its exit
                // arrives or the grace runs out ([`Self::settle_closed_output`]).
                self.output_closed_at = Some(now_ms);
                self.settle_closed_output(now_ms);
            }
            Stream::Stderr => {
                if self.stderr_closed {
                    return;
                }
                self.stderr_closed = true;
                self.dirty = true;
                if let Some(line) = self.stderr.finish() {
                    self.on_stderr_line(&line);
                }
            }
        }
    }

    /// Make a closed stdout an error once [`CLOSED_OUTPUT_GRACE_MS`] has
    /// passed with no exit (R-8SQ2T): a live agent that closed its protocol
    /// stream can never be spoken to again. Nothing happens once the exit
    /// arrived or the run failed otherwise, or while the grace runs.
    pub(crate) fn settle_closed_output(&mut self, now_ms: u64) {
        if !self.closed_output_pending() {
            return;
        }
        let closed_at = *self.output_closed_at.get_or_insert(now_ms);
        if now_ms.saturating_sub(closed_at) < CLOSED_OUTPUT_GRACE_MS {
            return;
        }
        // Ending the driver can change its phase. Decide while it still
        // tells us whether these lines were shown as startup output.
        let excerpt = if matches!(self.driver.phase(), DriverPhase::Ready) {
            ErrorExcerpt::TranscriptBlock
        } else {
            ErrorExcerpt::None
        };
        self.error = Some(CLOSED_OUTPUT_RUNNING.to_string());
        self.dirty = true;
        self.end_driver(SessionEnd::AgentEnded, now_ms, Effects::default());
        self.notice(
            NoticeKind::Error,
            self.runtime_error_detail(CLOSED_OUTPUT_RUNNING, excerpt),
        );
    }

    /// How long until [`Self::settle_closed_output`] or
    /// [`Self::settle_lost_input`] would decide, while either grace runs;
    /// `None` when nothing is pending.
    fn closed_output_grace_left(&self, now_ms: u64) -> Option<Duration> {
        let left = |since: u64| {
            Duration::from_millis((since + CLOSED_OUTPUT_GRACE_MS).saturating_sub(now_ms))
        };
        let output = self
            .closed_output_pending()
            .then(|| left(self.output_closed_at.unwrap_or(now_ms)));
        let input = self
            .input_lost_pending()
            .then(|| left(self.input_lost_at.unwrap_or(now_ms)));
        match (output, input) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Whether a closed stdout still waits on its grace: no exit, and no
    /// failure recorded by the runtime or the driver. A run whose start
    /// already failed (a Restart that could not continue its conversation,
    /// a Guarded start refused) keeps that failure, which names the way
    /// out, rather than have it replaced by the closed stream (R-N0Z5E).
    fn closed_output_pending(&self) -> bool {
        self.stdout_closed
            && self.exit.is_none()
            && self.error.is_none()
            && !matches!(self.driver.phase(), DriverPhase::Failed(_))
    }

    /// Whether a write the host discarded during startup still waits on
    /// its grace: the run has not ended, failed or opened its session
    /// since ([`Self::settle_lost_input`]). The grace runs on while output
    /// is deferred, unlike the exit it waits for: with the input broken,
    /// every write is refused at once, so a deferral that holds an ending
    /// agent's exit back for long is not expected.
    fn input_lost_pending(&self) -> bool {
        self.input_lost
            && self.exit.is_none()
            && self.error.is_none()
            && matches!(
                self.driver.phase(),
                DriverPhase::NotStarted | DriverPhase::Starting
            )
    }

    /// Fail a start whose input broke once [`CLOSED_OUTPUT_GRACE_MS`] has
    /// passed with the agent still alive ([`INPUT_CLOSED_BEFORE_OPENING`]).
    /// The driver ends as it does for a closed stdout: nothing it asked
    /// can be answered, and the prompts it holds can never be sent.
    pub(crate) fn settle_lost_input(&mut self, now_ms: u64) {
        if !self.input_lost_pending() {
            return;
        }
        let lost_at = *self.input_lost_at.get_or_insert(now_ms);
        if now_ms.saturating_sub(lost_at) < CLOSED_OUTPUT_GRACE_MS {
            return;
        }
        self.error = Some(INPUT_CLOSED_BEFORE_OPENING.to_string());
        self.dirty = true;
        self.end_driver(SessionEnd::AgentEnded, now_ms, Effects::default());
        self.notice(
            NoticeKind::Error,
            self.runtime_error_detail(INPUT_CLOSED_BEFORE_OPENING, ErrorExcerpt::None),
        );
    }

    /// Give up on a protocol the agent broke ([`Effects::protocol_broken`]),
    /// with the state a closed stdout leaves once its grace has run out
    /// ([`Self::settle_closed_output`]): the session has failed, nothing
    /// unwritten goes out and no input is taken. There is no grace, since
    /// the agent's exit would not explain this away.
    fn break_protocol(&mut self, reason: String, now_ms: u64) {
        if self.exit.is_some() || self.error.is_some() {
            return;
        }
        self.stdout_closed = true;
        self.stdout = Lines {
            partial: Vec::new(),
            skipping: false,
        };
        self.error = Some(reason.clone());
        self.dirty = true;
        self.end_driver(SessionEnd::ProtocolBroken, now_ms, Effects::default());
        self.notice(NoticeKind::Error, reason);
    }

    /// Grace expiry closes the session locally, so only a live child
    /// exit supplies an observed endpoint for unfinished work.
    ///
    /// The end itself never dates activity. Finding a dead agent at
    /// adoption says nothing about when it last worked, and a live exit
    /// can be the user's own Stop (R-R1Z4Y).
    fn end_driver(&mut self, why: SessionEnd, now_ms: u64, mut out: Effects) {
        self.driver.on_end(why, now_ms, &mut out);
        self.apply(out, now_ms);
        self.settle_prompts();
        // Nothing unwritten can reach the agent any more.
        for intent in std::mem::take(&mut self.intents) {
            if intent.kind.is_users() && intent.kind != OutboundKind::Prompt {
                self.notice(
                    NoticeKind::Warning,
                    format!(
                        "{} was not delivered: {}",
                        capitalized(intent.kind.noun()),
                        why.words()
                    ),
                );
            }
        }
    }

    /// Recover text before losing the queue, transcript or evidence of
    /// handoff. A driver that waits for acceptance before echoing a
    /// prompt may still have the only copy, even after a write. A
    /// pre-10 row may have no usable ID, but the following turn still
    /// identifies it within this run. Never borrow from a previous run.
    /// The driver has let go of `abandoned` prompts too, but the agent had
    /// accepted those, so delivery stays uncertain. `only` names the prompts
    /// of a message that certainly never reached the agent.
    fn prompt_losses(
        &self,
        dropped: &[(QueuedPrompt, String)],
        abandoned: &[QueuedPrompt],
        only: &[String],
        ending: bool,
    ) -> Vec<Undelivered> {
        use std::collections::{HashMap, HashSet};
        let wanted = |id: &str| {
            ending
                || only.iter().any(|p| p == id)
                || dropped.iter().any(|(p, _)| p.prompt_id == id)
                || abandoned.iter().any(|p| p.prompt_id == id)
        };
        let mut entries = self
            .record
            .entries
            .iter()
            .filter(|p| p.open() && wanted(&p.prompt_id))
            .peekable();
        if entries.peek().is_none() {
            return Vec::new();
        }
        let held = self.driver.queued_prompts();
        let unsent: HashSet<_> = self
            .intents
            .iter()
            .filter(|i| i.delivery.waits_to_send())
            .flat_map(Intent::prompts)
            .map(String::as_str)
            .collect();
        let mut after = After::First;
        let mut echoes = HashMap::new();
        let mut turns = HashMap::new();
        let mut previous = None;
        for event in self.transcript.events() {
            match event {
                DirectAgentOutput::UserPrompt {
                    prompt_id,
                    text,
                    attachments,
                    synthetic,
                    ..
                } => {
                    after = prompt_id
                        .clone()
                        .map_or(After::LastWithoutId, After::Prompt);
                    if let Some(id) = prompt_id {
                        echoes.insert(id, (text, attachments, *synthetic));
                    }
                    previous = Some((text, attachments, *synthetic));
                }
                DirectAgentOutput::TurnStarted { turn, .. } => {
                    if let Some(prompt) = previous.take() {
                        turns.insert(*turn, prompt);
                    }
                }
                DirectAgentOutput::Notice { text, .. }
                    if text == farhelm_proto::direct_agent::RESTART_SEPARATOR =>
                {
                    turns.clear();
                    echoes.clear();
                    previous = None;
                }
                _ => previous = None,
            }
        }
        entries
            .map(|entry| {
                let id = &entry.prompt_id;
                // A steer has no echo until the agent adds it. A driver that
                // supplied a dropped or abandoned prompt has let it go.
                let (text, attachments, synthetic) = if let Some(q) = held
                    .iter()
                    .chain(dropped.iter().map(|(p, _)| p))
                    .chain(abandoned)
                    .find(|p| &p.prompt_id == id)
                {
                    (Some(q.text.clone()), q.attachments.clone(), q.synthetic)
                } else if let Some(q) = self.driver.pending_prompt(id) {
                    (Some(q.text), q.attachments, q.synthetic)
                } else if entry.state == PromptState::Waiting {
                    // The launch's initial prompt is the only waiting
                    // prompt kept outside the queue.
                    (
                        self.plan.initial_prompt.clone(),
                        Vec::new(),
                        self.plan.synthetic_prompt,
                    )
                } else if let Some(&(text, attachments, synthetic)) = match entry.legacy_turn {
                    Some(turn) => turns.get(&turn),
                    None => echoes.get(id),
                } {
                    (Some(text.clone()), attachments.clone(), synthetic)
                } else {
                    (None, Vec::new(), false)
                };
                Undelivered {
                    prompt_id: id.clone(),
                    missing_files: if text.is_none() {
                        entry.missing_files
                    } else {
                        0
                    },
                    synthetic,
                    text,
                    attachments,
                    uncertain: only.is_empty()
                        && !dropped.iter().any(|(p, _)| &p.prompt_id == id)
                        && entry.state == PromptState::Sent
                        && !unsent.contains(id.as_str()),
                    after: after.clone(),
                }
                .fit()
            })
            .collect()
    }

    /// Only unsaved acceptances are candidates for rollback. A stored
    /// take-back is final, and an unsaved one can be undone by adoption.
    /// Neither warrants inventing an undelivered prompt.
    fn unsaved_prompts(&self) -> Vec<Undelivered> {
        let mut missing = self.prompt_losses(&[], &[], &[], true);
        missing.retain(|p| {
            self.record
                .get(&p.prompt_id)
                .is_some_and(|entry| !entry.saved)
        });
        missing.extend(
            self.undelivered
                .0
                .iter()
                .filter(|p| self.unsaved_losses.contains_key(&p.prompt_id))
                .cloned(),
        );
        missing
    }

    /// When the host lost an opening it can also have lost a prompt
    /// settled just before it. Recover those only in the previous
    /// conversation. The checkpoint with the opening clears them.
    fn before_clear_unsaved_prompts(&self) -> Vec<Undelivered> {
        self.before_clear_list
            .iter()
            .flat_map(|list| &list.0)
            .filter(|p| self.unsaved_losses.contains_key(&p.prompt_id))
            .cloned()
            .collect()
    }

    /// Settle only a copy for Restart or an in-place Replace. A failed
    /// start can leave the old host owning every prompt in its queue.
    fn settled_copy(&self) -> (PromptRecord, UndeliveredList, ListUpdate) {
        let mut record = self.record.clone();
        let mut list = self.undelivered.clone();
        let mut update = ListUpdate::default();
        if let Some(before) = &self.before_clear_list {
            // A host lost before accepting the opening leaves Restart
            // in the previous conversation, with its list. Any losses
            // since the opening are still losses.
            let mut combined = before.clone();
            if let Some(warning) = combined.append(&list.0) {
                update.evicted = true;
                update.warnings.push(warning);
            }
            list = combined;
        }
        let losses = self.prompt_losses(&[], &[], &[], true);
        record.finish(&losses, self.next_input_seq);
        let added = list.add(&losses, &[]);
        update.evicted |= added.evicted;
        update.warnings.extend(added.warnings);
        (record, list, update)
    }

    /// Restart continues the ledger and acceptance count. Replace supplies
    /// an empty record whose ledger also identifies its first prompt, as
    /// on Create. Neither operation queues anything from the list.
    pub(crate) fn carry_prompts(&mut self, mut record: PromptRecord, list: UndeliveredList) {
        record.recorded_through(u64::MAX);
        if self.plan.initial_prompt.is_some() {
            let mut id = if self.plan.restart {
                self.record.initial_id()
            } else {
                record.initial_id()
            };
            while record.get(&id).is_some() || list.contains(&id) {
                id.push('-');
            }
            self.driver.set_initial_id(id.clone());
            record.accept(id, self.next_input_seq);
            self.next_input_seq += 1;
        }
        self.record = record;
        self.undelivered = list;
    }

    /// Recovery happens before the new core has viewers. Keep the
    /// warnings with those for other input, to repeat after a replay.
    fn recover_prompts(&mut self, mut missing: Vec<Undelivered>) -> Vec<DirectAgentOutput> {
        missing.retain(|p| {
            self.record.get(&p.prompt_id).is_none() && !self.undelivered.contains(&p.prompt_id)
        });
        if missing.is_empty() {
            return Vec::new();
        }
        let update =
            self.record
                .recover(&mut self.undelivered, missing.clone(), self.next_input_seq);
        self.mark_losses(&missing);
        update.warnings
    }

    /// A single exit can settle 80 prompts. Track acknowledgements
    /// through the list even for entries trimmed from the 64 settled
    /// slots before the checkpoint was taken.
    fn mark_losses(&mut self, losses: &[Undelivered]) {
        for p in losses {
            self.unsaved_losses
                .insert(p.prompt_id.clone(), self.next_input_seq);
        }
        self.unsaved_losses.retain(|id, _| {
            self.undelivered.contains(id)
                || self
                    .before_clear_list
                    .as_ref()
                    .is_some_and(|list| list.contains(id))
        });
        self.next_input_seq += 1;
        self.urgent = true;
        self.dirty = true;
    }

    /// A disposition can still need a final save after the input
    /// itself was saved and its entry aged out of the record.
    fn list_unsaved(&self) -> bool {
        !self.unsaved_losses.is_empty() || self.opening_unsaved()
    }

    /// A live discard, a queue the driver cannot release and the end
    /// of a run all use the same list and produce the same warnings.
    /// Restart reads warnings separately to place them below its separator.
    fn report_losses(
        &mut self,
        dropped: &[(QueuedPrompt, String)],
        abandoned: &[QueuedPrompt],
        only: &[String],
        ending: bool,
    ) {
        let losses = self.prompt_losses(dropped, abandoned, only, ending);
        self.publish_losses(losses, dropped);
    }

    /// A reset can move the recovery list to a different transcript
    /// from the one that held the prompt text.
    fn publish_losses(&mut self, losses: Vec<Undelivered>, dropped: &[(QueuedPrompt, String)]) {
        if losses.is_empty() {
            return;
        }
        self.record.finish(&losses, self.next_input_seq);
        for loss in &losses {
            self.prompt_senders.remove(&loss.prompt_id);
        }
        if let Some(held) = &mut self.prompt_warnings {
            held.record(&losses, dropped);
            held.eviction(self.undelivered.append(&losses));
            self.mark_losses(&losses);
            return;
        }
        let update = self.undelivered.add(&losses, dropped);
        self.mark_losses(&losses);
        for warning in update.warnings {
            self.emit(warning);
        }
        // A batch can itself evict older entries. Viewers need the
        // entire batch to make the same evictions in the same order.
        match farhelm_proto::direct_agent::prompt_additions(
            &self.record.ledger,
            self.record.accepted,
            losses.iter().map(Into::into).collect(),
        ) {
            Ok(parts) => self.fresh.extend(parts),
            Err(_) => self.reset_viewers = true,
        }
    }

    /// Final pass for a run ending without a queue update. The queue
    /// path may already have settled everything in this same step.
    fn settle_prompts(&mut self) {
        self.report_losses(&[], &[], &[], true);
    }

    /// The last lines the agent wrote, newest last. Separators count toward
    /// [`EXCERPT_BYTES`] (R-J2H06). Keep the newest line even if it has to
    /// be cut to fit, since it's usually the error itself.
    fn stderr_excerpt(&self, separator: &str) -> Option<String> {
        let mut excerpt = String::new();
        for line in self.stderr_tail.iter().rev() {
            if excerpt.is_empty() {
                // The newest line gets no separator: it fits whole up to
                // the bound itself, and is cut to it beyond.
                if line.len() >= EXCERPT_BYTES {
                    excerpt = clamp_text(line, EXCERPT_BYTES);
                    break;
                }
            } else if excerpt.len() + line.len() + separator.len() > EXCERPT_BYTES {
                break;
            }
            excerpt = if excerpt.is_empty() {
                line.clone()
            } else {
                format!("{line}{separator}{excerpt}")
            };
        }
        (!excerpt.is_empty()).then_some(excerpt)
    }

    /// Keep the original format for driver errors and crash notices.
    fn excerpt(&self, detail: &str) -> String {
        match self.stderr_excerpt("\n") {
            Some(output) => format!("{detail}: {output}"),
            None => detail.to_string(),
        }
    }

    /// Put Farhelm's advice ahead of any text the agent supplied. The launch
    /// plan says what the user asked to continue, but only the session list
    /// knows whether Restart is available now (R-46TP5).
    fn runtime_error_detail(&self, reason: &str, excerpt: ErrorExcerpt) -> String {
        if !matches!(
            reason,
            ENDED_BEFORE_OPENING | INPUT_CLOSED_BEFORE_OPENING | CLOSED_OUTPUT_RUNNING
        ) {
            return self.excerpt(reason);
        }
        let detail = format!("{reason}. Use Restart if it's available, or Replace to start over.");
        let (prefix, separator) = match excerpt {
            ErrorExcerpt::None => return detail,
            ErrorExcerpt::StatusLine => (" Last error output: ", " | "),
            ErrorExcerpt::TranscriptBlock => ("\n", "\n"),
        };
        match self.stderr_excerpt(separator) {
            Some(output) => format!("{detail}{prefix}{output}"),
            None => detail,
        }
    }

    // ---- Input -------------------------------------------------------------

    /// Check the viewer's target and idle state under the delivery lock.
    /// A viewer can miss an intervening prompt or an optional form, neither
    /// of which necessarily changes the session list from Idle. The driver
    /// still has to check its own agent's capability and root identity.
    fn check_compact(
        &self,
        request_id: &str,
        run: FailedRun,
        conversation: u64,
        view: &super::driver::DriverView,
    ) -> Result<(), String> {
        use farhelm_proto::direct_agent::SelectionPhase;
        if run.check(self.run_id).is_err() || self.conversation != conversation {
            return Err(
                "The conversation changed. Check it before choosing /compact again.".into(),
            );
        }
        if view
            .meta
            .compact
            .as_ref()
            .is_some_and(|op| op.request_id == request_id)
        {
            return Err("Farhelm already received this compaction request.".into());
        }
        if !view.meta.compact_supported {
            return Err("/compact is unavailable in this session.".into());
        }
        if view.phase != DriverPhase::Ready
            || view.turn.is_some()
            || self.unconfirmed
            || self.opening_unsaved()
            || self.queue_change_unsaved()
            || self.record.entries.iter().any(|entry| entry.open())
            || !self.driver.queued_prompts().is_empty()
            || self
                .intents
                .iter()
                .any(|i| matches!(i.kind, OutboundKind::Compact | OutboundKind::Prompt))
            || view.subagents.background_count > 0
            || view.subagents.incomplete
        {
            return Err(
                "Wait for the agent and any background work to finish before compacting.".into(),
            );
        }
        if !view.pending_permissions.is_empty() || !view.pending_questions.is_empty() {
            return Err("Answer the outstanding requests before compacting.".into());
        }
        let permission = self
            .driver
            .permission_offer(&self.plan)
            .and_then(|offer| offer.pending);
        if view.meta.selection_phase == Some(SelectionPhase::NextStart)
            || permission
                .as_ref()
                .is_some_and(|pending| !pending.dispatched)
        {
            return Err(
                "Send a message in a new turn to apply the pending settings before compacting."
                    .into(),
            );
        }
        if permission.is_some()
            || self.driver.pending_change(&self.plan).is_some()
            || view.meta.selection_phase.is_some()
            || view
                .meta
                .config_options
                .iter()
                .any(|option| option.pending.is_some())
        {
            return Err("Wait for the agent to confirm the change before compacting.".into());
        }
        if view.meta.unverified.is_some() {
            return Err("The model settings couldn’t be confirmed. Choose the model again and start a new turn before compacting.".into());
        }
        Ok(())
    }

    /// A retraction that cannot reach the agent is safe even while Stop
    /// holds input back (R-HCKBW, R-MG4R6). Judge the queue under the same
    /// lock as delivery. A waiting prompt can become a turn after the keypress.
    fn is_queue_only_stop(&self, input: &DirectAgentInput) -> bool {
        match input {
            DirectAgentInput::Stop {
                target: StopTarget::Queued { .. },
            } => true,
            DirectAgentInput::Stop {
                target:
                    StopTarget::Prompt {
                        prompt_id,
                        if_waiting: None | Some(IfWaiting::TakeBack),
                    },
            } => self.driver.queued(prompt_id),
            _ => false,
        }
    }

    /// What a viewer (or a prompt delivered for another agent) asks of the
    /// agent. An `Err` is a refusal with nothing sent or changed.
    ///
    /// A retraction is taken whatever else holds input back: it sends the
    /// agent nothing, so it cannot grow the write-ahead record that
    /// backpressure protects (R-PS4ZX), as with
    /// `DirectAgentDriver::on_undelivered`. An ended run has normally
    /// dropped its queue, which makes a retraction the no-op it is for any
    /// prompt already gone (R-HCKBW); the exception is the grace after the
    /// agent closes its output, when the queue is not dropped yet and taking
    /// a prompt back is still a real removal. Only a retraction that removed
    /// something asks for a checkpoint, through `apply`.
    pub(crate) fn on_input(&mut self, input: DirectAgentInput, now_ms: u64) -> Result<(), String> {
        if self.is_queue_only_stop(&input) {
            let mut out = Effects::observed(now_ms);
            self.driver.on_input(input, &self.plan, now_ms, &mut out)?;
            debug_assert!(
                out.outbound.is_empty(),
                "a retraction sent the agent something"
            );
            if !out.is_empty() {
                self.apply(out, now_ms);
            }
            return Ok(());
        }
        if self.ended() {
            // A lost session's agent can still be at work, perhaps on a
            // command the user approved, so its refusal must not say the
            // agent stopped (R-FW5K0).
            let why = if self.exit.is_none() && self.error.is_some() {
                SessionEnd::ProtocolBroken.words()
            } else {
                "the agent is no longer running"
            };
            return Err(why.to_string());
        }
        // Refused rather than deferred: the viewer, or the agent that
        // delivered a prompt, hears why and can send it again later. While
        // the agent's output is deferred it goes first, so a busy viewer
        // cannot keep the record from draining enough to resume it.
        // Resuming a deferred read releases the lock before the loop
        // retries begin. Even with room, input must wait for settlement
        // of hidden requests and switches awaiting a replayed report (R-PS4ZX).
        if self.deferred || !self.step_room() || self.driver.has_unsettled_restored() {
            return Err(NOT_READING_INPUT.to_string());
        }
        if self.permission_unsaved() && !matches!(input, DirectAgentInput::Stop { .. }) {
            return Err("Wait for Farhelm to save the permission change.".into());
        }
        // A stale turn Stop mustn't interrupt a new compact or vice versa.
        // Real questions and permission requests still need answers.
        let view = self.driver.view();
        let mut cancel_before_handoff = false;
        match &input {
            DirectAgentInput::Stop {
                target: StopTarget::Compact { request_id },
            } => {
                input.validate().map_err(|e| e.to_string())?;
                if !view.meta.compacting()
                    || view
                        .meta
                        .compact
                        .as_ref()
                        .is_none_or(|op| &op.request_id != request_id)
                {
                    return Ok(());
                }
                // Only the runtime knows which side of take_input owns
                // these bytes. An assigned position alone proves neither.
                cancel_before_handoff = self.withdrawable_compact().is_some();
            }
            DirectAgentInput::Stop {
                target: StopTarget::Request { .. },
            }
            | DirectAgentInput::RespondPermission { .. }
            | DirectAgentInput::RespondQuestion { .. } => {}
            // The view hides a turn the compaction owns, so a number that
            // matches is other work the viewer saw begin (R-HCKBW). Only
            // Codex shows both, and its interrupt names the turn, so it
            // can't hit the compaction.
            DirectAgentInput::Stop {
                target: StopTarget::Turn { turn },
            } if view.turn.as_ref().is_some_and(|open| open.turn == *turn) => {}
            DirectAgentInput::Stop { .. } if view.meta.compacting() => return Ok(()),
            _ if view.meta.compacting() => return Err("Wait for compaction to finish.".into()),
            DirectAgentInput::Compact {
                request_id,
                run,
                conversation,
            } => {
                input.validate().map_err(|e| e.to_string())?;
                self.check_compact(request_id, *run, *conversation, &view)?;
            }
            _ => {}
        }
        let mut accepted = None;
        if let DirectAgentInput::SendPrompt { prompt_id, .. } = &input {
            if self.record.get(prompt_id).is_some()
                || self.undelivered.contains(prompt_id)
                || self
                    .before_clear_list
                    .as_ref()
                    .is_some_and(|l| l.contains(prompt_id))
            {
                return Err("This prompt ID has already been used.".into());
            }
            if self.record.unread() >= MAX_UNREAD {
                return Err(NOT_READING_INPUT.to_string());
            }
            accepted = Some(prompt_id.clone());
            let len = serde_json::to_vec(&input).map_or(usize::MAX, |bytes| bytes.len());
            if len > DIRECT_AGENT_MAX_PROMPT_MESSAGE {
                return Err("the prompt is too large".to_string());
            }
        }
        // A second clear while the first is pending must not replace
        // the last publishable pair with provisional settings.
        if matches!(input, DirectAgentInput::NewConversation)
            && let Some(pair) = self.settled_config_overrides()
        {
            self.before_clear = Some(pair);
        }
        let setting = matches!(
            input,
            DirectAgentInput::SetMode { .. } | DirectAgentInput::SetConfigOption { .. }
        );
        let before = self.intents.len();
        let previous_turn = self.driver.open_work().turn;
        let mut out = Effects::observed(now_ms);
        if cancel_before_handoff {
            self.driver.on_compact_cancelled_before_handoff(&mut out);
            debug_assert!(out.outbound.is_empty() && !self.driver.view().meta.compacting());
            // A saved assignment can still be replayed until the host
            // records the withdrawal. Don't show Stopped before then.
            self.unsaved_queue_change = Some(self.next_input_seq);
        } else {
            self.driver.on_input(input, &self.plan, now_ms, &mut out)?;
        }
        self.unsaved_input = Some(self.next_input_seq);
        if let Some(id) = accepted {
            self.record.accept(id, self.next_input_seq).taken_at_ms = Some(now_ms);
        }
        self.next_input_seq += 1;
        self.apply(out, now_ms);
        // An answer can dispatch a queued prompt too.
        self.date_turn_start(previous_turn, now_ms);
        if setting {
            for intent in self.intents.iter_mut().skip(before) {
                intent.user_setting = true;
            }
        }
        self.urgent = true;
        Ok(())
    }

    /// The last of a group of prompts is in the queue
    /// ([`DirectAgentHandle::viewer_prompts`]). [`Self::on_input`] already
    /// recorded each and asked for the checkpoint.
    fn release_prompts(&mut self, now_ms: u64) {
        let previous_turn = self.driver.open_work().turn;
        let mut out = Effects::observed(now_ms);
        self.driver.release_prompts(now_ms, &mut out);
        if !out.is_empty() {
            self.apply(out, now_ms);
            self.date_turn_start(previous_turn, now_ms);
        }
    }

    /// A group of prompts as [`DirectAgentHandle::viewer_prompts`] hands it
    /// over, for tests of a core without a runtime around it.
    #[cfg(test)]
    pub(super) fn take_group(
        &mut self,
        prompts: impl IntoIterator<Item = DirectAgentInput>,
        now_ms: u64,
    ) {
        self.driver.gather_prompts(true);
        for prompt in prompts {
            self.on_input(prompt, now_ms).expect("the queue has room");
        }
        self.driver.gather_prompts(false);
        self.release_prompts(now_ms);
    }

    /// Only the runtime can bind an adapter's projection to a viewer.
    /// Bounded history can repeat a name or a native ID across clears.
    fn live_offer(&self) -> Option<Box<PermissionOffer>> {
        let mut offer = self.driver.permission_offer(&self.plan)?;
        // The first projection must already match the one read back
        // after saving the warning. Otherwise this very offer fails
        // the equality check when the viewer acts on it.
        offer.summary.possible_bypass |= offer.summary.launch_bypass;
        if let Some(history) = self.permission_history {
            offer.summary.observed_unrestricted |= history.observed_unrestricted;
            offer.summary.accepted_unrestricted |= history.accepted_unrestricted;
            offer.summary.possible_bypass |= history.possible_bypass;
        }
        offer.binding = match (self.permission_viewer, self.run_id) {
            (Some(viewer), Some(FailedRun::Id(run))) if !self.ended() && offer.actionable() => {
                Some(PermissionBinding {
                    viewer,
                    run,
                    conversation: self.conversation,
                    revision: self.permission_revision,
                })
            }
            _ => None,
        };
        // A bad list disables consent, but it cannot retract a risk
        // report. Drop every unbounded field before publishing the warning.
        if offer.validate().is_err() {
            offer.binding = None;
            offer.choices.clear();
            offer.summary.risk = Default::default();
            offer.summary.source = Default::default();
            offer.current = None;
            offer.pending = None;
            offer.restore_on_clear = None;
            offer.clear_unavailable = None;
            offer.unavailable = Some("The agent sent invalid permission choices.".into());
        }
        Some(offer)
    }

    /// A snapshot can be the only evidence of past access, particularly
    /// when the previous supervisor did not store a separate risk history.
    /// Record it even when there is no metadata update to publish.
    fn remember_warnings(&mut self, offer: Option<&PermissionOffer>) {
        let Some(offer) = offer else { return };
        let summary = offer.summary;
        let mut history = self.permission_history.unwrap_or_default();
        history.observed_unrestricted |= summary.observed_unrestricted;
        history.accepted_unrestricted |= summary.accepted_unrestricted;
        history.possible_bypass |= summary.possible_bypass;
        if history != self.permission_history.unwrap_or_default() {
            self.permission_history = Some(history);
            self.dirty = true;
        }
    }

    /// Compare after every step, including two changes in the same
    /// publication batch. Returning to identical labels is a new offer.
    fn note_offer(&mut self) {
        self.publish_offer(false);
    }

    /// A write consumes even an unchanged offer. Publish the new
    /// revision before stamping any metadata from that write.
    fn publish_offer(&mut self, consumed: bool) {
        let mut offer = self.live_offer();
        if !consumed && offer == self.last_offer {
            return;
        }
        self.permission_revision += 1;
        if let Some(binding) = offer.as_mut().and_then(|o| o.binding.as_mut()) {
            binding.revision = self.permission_revision;
        }
        self.remember_warnings(offer.as_deref());
        self.last_offer = offer.clone();
        let mut meta = self.driver.view().meta;
        meta.permissions = offer;
        self.fresh
            .extend(fit_event(DirectAgentOutput::SessionMetaUpdated(meta)));
    }

    /// End authority synchronously with removal from the attachment map.
    /// A staged pick is never restored, even if the host loses the expiry
    /// checkpoint. A new viewer must see that it expired.
    fn expire_viewer(&mut self) -> bool {
        self.permission_viewer = None;
        self.last_offer = None;
        self.expire_staged_permission()
    }

    /// A takeover can stall while we save the withdrawal. The original
    /// viewer still owns the session until a replacement actually attaches.
    fn expire_staged_permission(&mut self) -> bool {
        if !self.driver.expire_permission() {
            return false;
        }
        // The same checkpoint carries both the withdrawal and its explanation
        // to the next viewer, even if the command was already acknowledged.
        self.notice(
            NoticeKind::Warning,
            "The permission change expired before it took effect. Check Permissions and choose again.".into(),
        );
        self.unsaved_expiry = Some(self.next_input_seq);
        self.next_input_seq += 1;
        self.urgent = true;
        self.dirty = true;
        true
    }

    /// A prompt typed for a new conversation must never reach the
    /// previous one if the clear fails. Another agent's prompt goes
    /// through [`Self::on_input`] directly and waits for either outcome.
    pub(super) fn on_viewer_input(
        &mut self,
        input: DirectAgentInput,
        now_ms: u64,
    ) -> Result<(), String> {
        match &input {
            DirectAgentInput::SetMode { .. } => {
                return Err("Use Permissions to change this setting.".into());
            }
            DirectAgentInput::SetConfigOption { option_id, .. } => {
                use farhelm_proto::direct_agent::ConfigCategory;
                let meta = self.driver.view().meta;
                if !meta.config_options.iter().any(|option| {
                    option.id == *option_id
                        && matches!(
                            option.category,
                            ConfigCategory::Model | ConfigCategory::Effort
                        )
                }) {
                    return Err("Use the setting's own menu to change it.".into());
                }
            }
            DirectAgentInput::NewConversation
                if self
                    .driver
                    .permission_offer(&self.plan)
                    .is_some_and(|o| o.restore_on_clear.is_some()) =>
            {
                // The raw restore requirement survives a malformed list.
                // Never invite a review the viewer cannot complete.
                return Err(match self.live_offer() {
                    Some(offer) if offer.restore_on_clear.is_none() =>
                        "The agent sent invalid permission choices. Start a new session instead of clearing.".into(),
                    Some(offer) if offer.binding.is_some() =>
                        "Type /clear to review the permissions for the new conversation.".into(),
                    _ => "Permissions can't be changed right now. Try clearing later or start a new session.".into(),
                });
            }
            _ => {}
        }
        if matches!(input, DirectAgentInput::SendPrompt { .. })
            && matches!(
                self.driver.pending_change(&self.plan),
                Some(PendingChange {
                    kind: PendingKind::Clear { named: false, .. },
                    ..
                })
            )
        {
            return Err("The agent has not opened the new conversation yet.".to_string());
        }
        self.on_input(input, now_ms)
    }

    /// Whether a checkpoint must go out now, clearing the request.
    pub(crate) fn take_urgent(&mut self) -> bool {
        std::mem::take(&mut self.urgent)
    }

    /// Whether a checkpoint must go out now, leaving the request for
    /// [`Self::take_urgent`]. Output read inside a host request can make one
    /// urgent (a conversation switch, [`Self::opening_unsaved`]), and `serve`
    /// goes round at once for it rather than waiting for the next event.
    pub(crate) fn wants_checkpoint_now(&self) -> bool {
        self.urgent
    }

    /// Outbound messages accepted from the user that no accepted checkpoint
    /// holds: lost if this core is replaced now, since its replacement is
    /// rebuilt from the stored checkpoint, so the replacement says so. One
    /// whose checkpoint the host accepted but whose acceptance never
    /// arrived is counted too, which the warning's "may" allows.
    fn unrecorded_user_messages(&self) -> Vec<OutboundKind> {
        self.intents
            .iter()
            .filter(|intent| !intent.recorded && intent.kind.is_users())
            .map(|intent| intent.kind)
            .collect()
    }

    /// A reconnect can compare against the displaced core. A runtime
    /// reopened after Delete or Restart has only this part of it left.
    fn unsaved_input(&self) -> UnsavedInput {
        UnsavedInput {
            prompts: self.unsaved_prompts(),
            conversation: self.conversation,
            before_clear: self.before_clear_unsaved_prompts(),
            messages: self
                .unrecorded_user_messages()
                .into_iter()
                .filter(|kind| *kind != OutboundKind::Prompt)
                .collect(),
            settings: self
                .intents
                .iter()
                .filter(|i| i.user_setting && !i.recorded)
                .count(),
        }
    }

    /// Warn from the live core we replaced (R-650Q4). Even if the host
    /// stored the checkpoint, its reply may have been lost. In particular
    /// a lost `/clear` may have run, and another would leave the
    /// conversation it opened.
    ///
    /// Each warning is a separate notice, one per lost message or prompt,
    /// and each is kept for [`Self::repeat_recovery_warnings`]: an inherited
    /// `/clear` that then finishes, its answer replayed or arriving live,
    /// starts a fresh transcript, which must carry them too (`CONTRACT.md`,
    /// R-BWGME). Nothing lost is sent again; the user decides, from the
    /// warning, whether to resend.
    ///
    /// Like the warnings themselves, which are transcript events, the kept
    /// copies live only in this core: a second lost connection, or a
    /// supervisor restart, before a checkpoint holding them is accepted can
    /// lose them, as it loses any other unsaved notice.
    fn warn_about_lost_input(&mut self, old: &Core) {
        self.recover_input(old.unsaved_input());
    }

    /// Compare IDs before replay. A prompt already saved may have
    /// moved from the queue to the write-ahead record or vice versa.
    fn recover_input(&mut self, lost: UnsavedInput) {
        let mut warnings = self.recover_prompts(lost.missing_since(self.conversation));
        for kind in lost.messages {
            let advice = if kind == OutboundKind::NewConversation {
                "Check the conversation before using /clear again."
            } else if kind == OutboundKind::Compact {
                "Check the conversation before using /compact again."
            } else {
                "Send it again if the agent did not act on it."
            };
            warnings.push(DirectAgentOutput::Notice { kind: NoticeKind::Warning, text: format!(
                "{} may not have been delivered. The connection to the agent was lost. {advice}",
                capitalized(kind.noun())
            ) });
        }
        for _ in 0..lost.settings {
            warnings.push(DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text: "A setting change may not have been delivered. The connection to the agent was lost. Check the setting before changing it again.".into(),
            });
        }
        for warning in &warnings {
            self.emit(warning.clone());
        }
        self.repeat_recovery_warnings = warnings;
    }

    /// Both saved prompts and newly saved losses release a viewer's
    /// pending copy. An older loss may be in the list alone by now.
    fn prompt_acknowledgement(&self) -> Option<DirectAgentOutput> {
        let mut saved = self.record.acknowledgement();
        for loss in &self.undelivered.0 {
            if self.unsaved_losses.contains_key(&loss.prompt_id)
                && self.record.get(&loss.prompt_id).is_none()
                && let DirectAgentOutput::PromptsSaved { prompt_ids, .. } = saved
                    .get_or_insert_with(|| DirectAgentOutput::PromptsSaved {
                        prompt_ids: Vec::new(),
                        accepted: self.record.accepted,
                    })
            {
                prompt_ids.push(loss.prompt_id.clone());
            }
        }
        saved
    }

    /// A live acceptance reaches viewers under the same lock as the
    /// checkpoint mark. A new attach can then see either the saved
    /// entries in its record or the notification on its receiver.
    fn checkpoint_accepted(&mut self, mark: u64, saved: Option<DirectAgentOutput>) {
        self.recorded_through(mark);
        if let Some(saved) = saved {
            self.fresh.push(saved);
        }
    }

    /// The host accepted the checkpoint taken at [`Self::input_mark`].
    /// Input can arrive while it is being encoded or sent, so neither an
    /// intent nor a retraction at or after `mark` is covered.
    pub(crate) fn recorded_through(&mut self, mark: u64) {
        self.record.recorded_through(mark);
        if let Some((_, receipt)) = self.saving_permission.take_if(|(seq, _)| *seq < mark) {
            let _ = receipt.send(());
        }
        self.unsaved_losses.retain(|_, seq| *seq >= mark);
        if self.unsaved_input.is_some_and(|seq| seq < mark) {
            self.unsaved_input = None;
        }
        for intent in &mut self.intents {
            if intent.seq < mark {
                intent.recorded = true;
            }
        }
        if self.unsaved_queue_change.is_some_and(|seq| seq < mark) {
            self.unsaved_queue_change = None;
        }
        if self.unsaved_expiry.is_some_and(|seq| seq < mark) {
            self.unsaved_expiry = None;
        }
        if self.unsaved_opening.is_some_and(|seq| seq < mark) {
            self.unsaved_opening = None;
            self.before_clear_list = None;
            // Another clear can begin before this acknowledgement.
            // Its prior pair now includes any fallback from the first
            // clear. In Ready the ordinary accessor takes over instead.
            self.before_clear = self.driver.prior_choices();
        }
    }

    /// Whether a new conversation or a change in its confirmation
    /// still waits for the host checkpoint and any capture withdrawal.
    pub(crate) fn opening_unsaved(&self) -> bool {
        self.unsaved_opening.is_some()
    }

    /// A clear can settle on different settings in the same step that
    /// opens the conversation. Until the host saves that step, a reconnect
    /// can still put us back in the old conversation with its old settings.
    fn settled_config_overrides(&self) -> Option<DirectConfigOverrides> {
        if self.opening_unsaved() {
            return None;
        }
        self.driver.settled_config_overrides()
    }

    /// What this core offers for saving: its settled pair, or, while a clear
    /// has none, the pair from before the clear ([`Self::before_clear`]).
    fn offered_config_overrides(&self) -> Option<DirectConfigOverrides> {
        self.settled_config_overrides()
            .or_else(|| self.before_clear.clone())
    }

    /// The last lines the agent wrote to stderr, oldest first and joined
    /// with newlines ([`DirectAgentHandle::stderr_tail_text`]).
    fn stderr_tail_text(&self) -> String {
        self.stderr_tail
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A queue removal, permission change or compact admission can cost
    /// the viewer its only copy of a choice. Hold back that step and
    /// later events, including a fresh attach, until the host saves it.
    pub(crate) fn queue_change_unsaved(&self) -> bool {
        self.unsaved_queue_change.is_some() || self.permission_unsaved()
    }

    /// Taking back a prompt delays queue publication but changes no
    /// permission evidence, so the shield has a narrower save barrier.
    fn permission_unsaved(&self) -> bool {
        self.unsaved_expiry.is_some() || self.saving_permission.is_some()
    }

    /// The host can replay output on its own. What it cannot replay
    /// is a viewer's input (including a take-back), the expiry of a
    /// staged choice, another agent's prompt or an undelivered list change.
    fn needs_stop_checkpoint(&self) -> bool {
        self.unsaved_input.is_some() || self.queue_change_unsaved() || self.list_unsaved()
    }

    /// The first sequence number outside a checkpoint taken now. Take it
    /// under the same lock as the body for [`Self::recorded_through`].
    pub(crate) fn input_mark(&self) -> u64 {
        self.next_input_seq
    }

    /// The runtime refused the intent at `start` locally (a file went
    /// missing, or the host's client refused the message). It
    /// can never be sent, so it is dropped with a notice, and the intents
    /// after it, none of them sent yet, lose their positions: they are given
    /// new ones, and checkpointed again, before anything else is sent.
    pub(crate) fn refused_input(&mut self, start: u64, now_ms: u64) {
        let Some(index) = self
            .intents
            .iter()
            .position(|i| i.delivery.start() == Some(start))
        else {
            return;
        };
        let intent = self.intents.remove(index).expect("just found");
        let ids: Vec<_> = intent.prompts().cloned().collect();
        if !ids.is_empty() {
            // Recover text and files while the driver still has them. A
            // pending steer, for example, has no transcript row to copy.
            // Report the whole message first, since the driver lets go of
            // all its prompts with the first one named.
            self.report_losses(&[], &[], &ids, false);
            let mut out = Effects::observed(now_ms);
            for id in &ids {
                self.driver.on_prompt_lost(id, now_ms, &mut out);
            }
            debug_assert!(out.outbound.is_empty());
            if !out.is_empty() {
                self.apply(out, now_ms);
            }
        }
        for later in &mut self.intents {
            if later.delivery.waits_to_send() {
                later.unassign(self.driver.as_mut());
            }
        }
        self.dirty = true;
        self.urgent = true;
        if intent.kind == OutboundKind::Compact {
            let mut out = Effects::observed(now_ms);
            self.driver.compact_assigned(None);
            self.driver
                .on_undelivered(intent.kind, &self.plan, &mut out);
            debug_assert!(out.outbound.is_empty());
            self.apply(out, now_ms);
        }
        if intent.kind != OutboundKind::Prompt {
            self.notice(
                NoticeKind::Warning,
                format!(
                    "{} was not delivered: Farhelm could not send it to the agent process",
                    capitalized(intent.kind.noun())
                ),
            );
        }
    }

    /// Settle what a supervisor restart clears, on a starting supervisor's
    /// runtime's adoptions ([`RuntimeConfig::after_supervisor_start`]) until
    /// the host stores a checkpoint that runtime took. A change is
    /// checkpointed like any other, at the next due checkpoint, and a
    /// reconnect before that checkpoint is stored settles it again (`serve`),
    /// so a later reconnect never restores the latch the restart cleared.
    pub(crate) fn after_supervisor_restart(&mut self) {
        if self.driver.after_supervisor_restart() {
            self.dirty = true;
        }
    }

    /// Whether the agent is known to continue no conversation
    /// ([`super::driver::DriverView::continues_no_conversation`]).
    pub(crate) fn continues_no_conversation(&self) -> bool {
        self.driver.view().continues_no_conversation
    }

    /// Whether viewers must attach again (`reset_viewers`), clearing it.
    fn take_reset_viewers(&mut self) -> bool {
        std::mem::take(&mut self.reset_viewers)
    }

    fn intent_bytes(&self) -> usize {
        self.intents.iter().map(|intent| intent.bytes.len()).sum()
    }

    // ---- Effects -----------------------------------------------------------

    /// A permission change can overtake a checkpoint or arrive in the
    /// same host frame that released a prompt. Keep the entire handed-off
    /// prefix. The host may already own those bytes. Only cancels in the
    /// waiting suffix can still go out, at new positions once checkpointed.
    ///
    /// Settle prompts before removing the suffix. Their loss reports use
    /// the intents to tell certain non-delivery from a possible write.
    fn withdraw_unsent(&mut self) {
        self.settle_prompts();
        for mut intent in std::mem::take(&mut self.intents) {
            if !intent.delivery.waits_to_send() {
                self.intents.push_back(intent);
            } else if intent.kind == OutboundKind::Cancel {
                intent.delivery = Delivery::Unassigned;
                self.intents.push_back(intent);
            } else if intent.kind.is_users() && intent.kind != OutboundKind::Prompt {
                if intent.kind == OutboundKind::Compact {
                    self.driver.compact_assigned(None);
                }
                self.notice(
                    NoticeKind::Warning,
                    format!(
                        "{} was not delivered because the session failed",
                        capitalized(intent.kind.noun())
                    ),
                );
            }
        }
        self.urgent = true;
    }

    /// A line from before delivery doesn't establish ownership of the
    /// write. Stop and a change of admission must use the same cutoff.
    fn withdrawable_compact(&self) -> Option<usize> {
        self.intents.iter().position(|intent| {
            intent.kind == OutboundKind::Compact && intent.delivery.waits_to_send()
        })
    }

    /// A stop or a deadline can settle a compact while it still waits
    /// for its checkpoint. Drop only a write the host cannot own and
    /// reassign the suffix before handoff. A later permission answer
    /// in that suffix still has to reach the agent.
    fn withdraw_finished_compact(&mut self) {
        let Some(index) = self.withdrawable_compact() else {
            return;
        };
        if self.driver.view().meta.compacting() {
            return;
        }
        self.intents.remove(index);
        self.driver.compact_assigned(None);
        for later in self.intents.iter_mut().skip(index) {
            if later.delivery.waits_to_send() {
                later.unassign(self.driver.as_mut());
            }
        }
        self.dirty = true;
        self.urgent = true;
    }

    /// The driver has already advanced. A compact it just retired
    /// cannot be handed off while waiting for the next checkpoint.
    fn apply(&mut self, out: Effects, now_ms: u64) {
        self.withdraw_finished_compact();
        self.apply_effects(out, now_ms);
    }

    /// Record one driver step. Restore uses this directly until the
    /// host has established who owns each pending write.
    fn apply_effects(&mut self, out: Effects, now_ms: u64) {
        let Effects {
            compact_activity: _,
            compact_withdrawable: _,
            event_time: _,
            previous_text: _,
            outbound,
            withdraw_unsent,
            events,
            first_append,
            rehydrate,
            fresh_transcript,
            queue_removed,
            read_prompts,
            refused_prompts,
            taken_back,
            dropped_prompts,
            abandoned_prompts,
            protocol_broken,
        } = out;
        for id in read_prompts {
            self.prompt_senders.remove(&id);
            self.record.read(&id);
        }
        if let Some(id) = taken_back {
            self.prompt_senders.remove(&id);
            self.record
                .change(&id, PromptState::TakenBack, self.next_input_seq);
        }
        let mut dropped_prompts = dropped_prompts;
        let mut returning = false;
        for prompt in refused_prompts {
            let id = &prompt.prompt_id;
            if !self.record.get(id).is_some_and(|entry| entry.open()) {
                continue;
            }
            if let Some(route) = self.prompt_senders.remove(id)
                && route.upgrade().is_some_and(|sender| !sender.is_closed())
            {
                self.record
                    .change(id, PromptState::Refused, self.next_input_seq);
                self.pending_refusals.push((route, prompt.prompt_id));
                returning = true;
            } else {
                // A different viewer has no outbox copy to give back.
                dropped_prompts.push((prompt, "the agent didn't take the message".into()));
            }
        }
        // A removal at the user's request waits for a checkpoint before any
        // viewer sees it (module docs, "Publishing a removal from the
        // queue"), so the step asks for one at once.
        // The first Running update also consumes the viewer's draft.
        // Hold it until the host can recover both the operation and its
        // write. A viewer reconnect waits behind the same barrier.
        if queue_removed || returning || outbound.iter().any(|m| m.kind == OutboundKind::Compact) {
            self.unsaved_queue_change = Some(self.next_input_seq);
            self.next_input_seq += 1;
            self.urgent = true;
        }
        // A cleared conversation starts an empty transcript, with no mark
        // of earlier events omitted, before this step's events: they are
        // the new conversation's first. What viewers hold is the old
        // conversation, which no live event can take back, so they attach
        // again (R-05KGH), getting a snapshot of the new one alone.
        //
        // That attach, and every other sign of the switch, waits for the host
        // to accept a checkpoint holding this step (module docs, "Publishing
        // a cleared conversation"), so the step asks for one at once rather
        // than at the next due checkpoint.
        let unconfirmed = self.driver.unconfirmed_conversation().is_some();
        if fresh_transcript || self.unconfirmed != unconfirmed {
            self.unconfirmed = unconfirmed;
            self.withdraw_capture |= unconfirmed;
            self.unsaved_opening = Some(self.next_input_seq);
            self.next_input_seq += 1;
            self.urgent = true;
        }
        if fresh_transcript {
            // An unsolicited reset can race a prompt handoff. Collect
            // the echoes while we still have them, but put the warnings
            // where the viewer can see them after attaching again.
            let mut losses = if withdraw_unsent {
                self.prompt_losses(&dropped_prompts, &abandoned_prompts, &[], true)
            } else {
                Vec::new()
            };
            for loss in &mut losses {
                loss.after = After::First;
            }
            self.conversation += 1;
            let prior = std::mem::take(&mut self.undelivered);
            self.before_clear_list.get_or_insert(prior);
            // Keep the prior list's outstanding save marks too. A
            // rollback to an older checkpoint still needs those IDs.
            for entry in &mut self.record.entries {
                entry.legacy_clear = false;
            }
            self.transcript = Transcript::default();
            self.set_aside = None;
            self.reset_viewers = true;
            self.publish_losses(losses, &dropped_prompts);
            // The warnings an adoption gave about lost input went into the
            // transcript just dropped; the new one carries them again.
            for warning in std::mem::take(&mut self.repeat_recovery_warnings) {
                self.emit(warning);
            }
        }
        let mut replaced_warnings = Vec::new();
        // Only a replay's start and a failed replay replace what viewers
        // hold; one that finishes keeps the transcript viewers re-attached
        // to at its start, and only drops what was set aside, which no
        // snapshot shows.
        if matches!(rehydrate, Some(Rehydrate::Begin | Rehydrate::Failed)) {
            self.reset_viewers = true;
        }
        match rehydrate {
            Some(Rehydrate::Begin) => {
                // The replay takes the transcript's place, but this run's
                // checkout notices are no part of the conversation it
                // replays: they say how this start is going, and a viewer
                // shows them until the agent is ready, or for good if the
                // start fails (R-20EX4). So they open the replacement, ahead
                // of the replay. The set-aside transcript keeps them too, so
                // a failed load loses none of them.
                let carried = std::mem::take(&mut self.transcript);
                for notice in current_run_checkout_notices(&carried) {
                    self.transcript.push(notice);
                }
                self.set_aside = Some(carried);
            }
            Some(Rehydrate::Done | Rehydrate::History(_)) => {
                // The replay took the carried transcript's place, and with it
                // the warnings this run gave before the replay began: above
                // all a Restart's, naming each prompt the old run still held
                // (R-ACCKR), which no viewer would see again. They go out
                // again after the replay, as the newest events, which no trim
                // reaches soon; ahead of a long replay they would be the
                // first to go. A failed replay instead puts
                // the carried transcript back, warnings and all.
                //
                // They go ahead of this step's own events: the step that
                // ends the load can also send the first prompt held while
                // the agent started, and warnings after its `UserPrompt`
                // would land inside the new run's first turn.
                if let Some(carried) = self.set_aside.take() {
                    replaced_warnings = current_run_warnings(&carried);
                }
                // This step may also dispatch a held prompt. Inspect only
                // the agent's replay before that prompt or our warnings
                // can be mistaken for earlier messages.
                if let Some(Rehydrate::History(agent)) = rehydrate
                    && !self
                        .transcript
                        .events()
                        .any(super::transcript::is_conversation)
                {
                    // Delivery warnings come first, even on empty replay.
                    replaced_warnings.push(DirectAgentOutput::Notice {
                        kind: NoticeKind::Info,
                        text: format!("{agent} returned no earlier messages."),
                    });
                }
            }
            Some(Rehydrate::Failed) => {
                if let Some(mut kept) = self.set_aside.take() {
                    replaced_warnings = self.replay_warnings();
                    // Keep a run-wide compatibility notice with the
                    // warnings. The driver won't issue it a second time.
                    replaced_warnings.extend(self.transcript.events().filter(|event| {
                        matches!(event, DirectAgentOutput::Notice {kind: NoticeKind::Info, text}
                            if self.driver.keep_replay_notice(text))
                    }).cloned());
                    // A call the agent started while a `session/resume` was
                    // out is still open in it: the driver forgot that call
                    // when it went on to the load. Even if startup continues,
                    // nothing else would end its drawer (R-MG4R6).
                    let endings = open_call_endings(kept.events());
                    for ending in endings {
                        kept.push(ending);
                    }
                    self.transcript = kept;
                }
            }
            None => {}
        }
        for warning in replaced_warnings {
            self.emit(warning);
        }
        let mut lost = Some((dropped_prompts, abandoned_prompts))
            .filter(|(dropped, abandoned)| !dropped.is_empty() || !abandoned.is_empty());
        for (index, event) in events.into_iter().enumerate() {
            // The warnings precede the update that leaves a lost prompt out,
            // and the end of the turn that left it unread. An earlier update
            // can still list them all, when recovery finds that the agent
            // read another prompt first. That one's row goes above them.
            let settles = match &event {
                DirectAgentOutput::QueueUpdated { prompts, .. } => {
                    lost.as_ref().is_some_and(|(dropped, abandoned)| {
                        dropped
                            .iter()
                            .map(|(prompt, _)| prompt)
                            .chain(abandoned)
                            .any(|lost| !prompts.iter().any(|p| p.prompt_id == lost.prompt_id))
                    })
                }
                DirectAgentOutput::TurnFinished { .. } => true,
                _ => false,
            };
            if settles && let Some((dropped, abandoned)) = lost.take() {
                let ending =
                    self.output_is_over() || matches!(self.driver.phase(), DriverPhase::Failed(_));
                self.report_losses(&dropped, &abandoned, &[], ending);
            }
            self.emit_with_boundary(event, first_append == Some(index));
        }
        // A submission rejected after it went out no longer occupies
        // a queue slot. Its reply needn't change the queue at all.
        if let Some((dropped, abandoned)) = lost {
            self.report_losses(&dropped, &abandoned, &[], false);
        }
        if withdraw_unsent {
            self.withdraw_unsent();
            if fresh_transcript {
                // Only writes the host could own survive withdrawal.
                // Unassigned commands must never inherit an old target.
                let position = self.intents.iter().find_map(|intent| {
                    matches!(
                        intent.kind,
                        OutboundKind::Prompt
                            | OutboundKind::NewConversation
                            | OutboundKind::Compact
                    )
                    .then(|| intent.delivery.start())
                    .flatten()
                });
                self.driver.retain_reset_write(position);
            }
        }
        for message in outbound {
            // Only one opening can be in flight (R-BWGME). Issuing
            // our own means any inherited one is over.
            if message.kind == OutboundKind::NewConversation {
                self.repeat_recovery_warnings.clear();
            }
            for id in message.prompt_id.iter().chain(&message.joined) {
                self.record
                    .change(id, PromptState::Sent, self.next_input_seq);
            }
            self.intents.push_back(Intent {
                prompt_id: message.prompt_id,
                joined: message.joined,
                client_user_message_id: message.client_user_message_id,
                delivery: Delivery::Unassigned,
                bytes: message.bytes,
                kind: message.kind,
                user_setting: false,
                recorded: false,
                seq: self.next_input_seq,
            });
            self.next_input_seq += 1;
        }
        // A failed setup can leave the agent process alive indefinitely.
        // Don't wait for an exit to settle its launch prompt.
        if matches!(self.driver.phase(), DriverPhase::Failed(_))
            && self.record.entries.iter().any(|p| p.open())
        {
            self.settle_prompts();
        }
        // The move to ready is told after the events of the step that made
        // it ([`Self::emit`]); every later step's events follow it.
        self.note_phase();
        self.note_waits();
        self.note_pending();
        self.dirty = true;
        if let Some(reason) = protocol_broken {
            self.break_protocol(reason, now_ms);
        }
    }

    fn emit(&mut self, event: DirectAgentOutput) {
        self.emit_with_boundary(event, false);
    }

    /// Fit the live append first. Only its first piece starts the retained
    /// item, even when the agent sent several frames' worth of text at once.
    fn emit_with_boundary(&mut self, mut event: DirectAgentOutput, first_append: bool) {
        // Stamp the update before fitting it. A later step in this batch
        // may have a different offer, even a different conversation.
        // note_offer publishes a replacement if this step changed it.
        if let DirectAgentOutput::SessionMetaUpdated(meta) = &mut event {
            meta.permissions = self.last_offer.clone();
        }
        // The driver lists the prompts. The record knows how long they
        // have waited, and the driver's state after the step says for what.
        if let DirectAgentOutput::QueueUpdated { prompts, .. } = &mut event {
            self.fill_waits(prompts);
            self.told_waits = prompts
                .iter()
                .map(|p| (p.prompt_id.clone(), p.wait.map(|wait| wait.on)))
                .collect();
        }
        // A phase change comes before the events of the step that made it,
        // except the move to ready, which comes after them (R-ZE9PQ). The
        // step that opens the session can also send a prompt (the launch's,
        // or one held while the agent started), and every viewer must have
        // the turn's Stop target by the time it reads
        // `Ready` (R-6A50T). Sending `Ready` first would briefly make a busy
        // agent look idle to the viewer (R-0STE1, R-DBDAA). A failure or a
        // lost session still comes first, ahead of the notice saying why.
        // [`Self::apply`] tells a deferred `Ready` once its events are out,
        // so a prompt of any later step follows it.
        if self.direct_agent_phase() != DirectAgentPhase::Ready {
            self.note_phase();
        }
        // Compare before fitting. Cutting the completion first would
        // replace an unchanged long answer with a short excerpt.
        if self.transcript.confirms_text(&event) {
            return;
        }
        // A permission request goes to viewers whole, with the action it asks
        // about, even past the event bound the transcript keeps its copy to
        // (`fit_event`): the ask bar shows what the user approves from the
        // request alone (R-2G0T3), and the pending budget already keeps it
        // within the stream's bound. Every other event goes live as kept.
        let whole =
            matches!(event, DirectAgentOutput::PermissionRequested(_)).then(|| event.clone());
        for (index, part) in fit_event(event).into_iter().enumerate() {
            let mut kept = part.clone();
            if first_append && index == 0 {
                self.transcript.mark_start(&mut kept);
            }
            self.transcript
                .push_observing_trim(kept, |event| self.record.losing_echo(event));
            if whole.is_none() {
                self.fresh.push(part);
            }
        }
        if let Some(whole) = whole {
            self.fresh.push(whole);
        }
        self.dirty = true;
    }

    /// Tell viewers the phase changed, when it has since they were last
    /// told: a `PhaseChanged` for the live channel alone, never in the
    /// transcript (R-ZE9PQ). The transcript is the conversation, and a
    /// checkpoint, a Restart's carried transcript and every snapshot are
    /// built from it; a phase replayed from there would be a stale one,
    /// where the snapshot carries the current phase instead.
    ///
    /// Called before every event but those of a step that made the agent
    /// ready ([`Self::emit`]), at the end of every driver step, and before
    /// the fresh events are taken: no change is published later than the
    /// events of a step after it, and none is missed by a step that emits
    /// nothing (a closed stdout settled by a later timer, say).
    fn note_phase(&mut self) {
        let phase = self.direct_agent_phase();
        if phase != self.told_phase {
            // A later crash should never quote the checkout or shell banner.
            if phase == DirectAgentPhase::Ready {
                self.stderr_tail.clear();
                // A startup line can still be waiting for its newline.
                // Keep skipping a lost or oversized line through its end,
                // but never join its buffered startup bytes to a crash.
                self.stderr.partial.clear();
            }
            self.told_phase = phase;
            self.fresh.push(DirectAgentOutput::PhaseChanged { phase });
        }
    }

    /// Say what each listed prompt waits for and since when. A driver that
    /// already said what in its listing knew better than its state after the
    /// whole step does.
    fn fill_waits(&self, prompts: &mut [QueuedPrompt]) {
        for prompt in prompts {
            prompt.wait = prompt
                .wait
                .map(|wait| wait.on)
                .or_else(|| self.driver.prompt_wait(&prompt.prompt_id))
                .map(|on| PromptWait {
                    on,
                    since_ms: self
                        .record
                        .get(&prompt.prompt_id)
                        .and_then(|entry| entry.taken_at_ms),
                });
        }
    }

    /// The driver's listing as viewers get it.
    fn listed_prompts(&self) -> Vec<QueuedPrompt> {
        let mut prompts = self.driver.queued_prompts();
        self.fill_waits(&mut prompts);
        prompts
    }

    /// The sent prompts a viewer should still say something about. The
    /// record decides what is unread, and the driver whether that is worth
    /// a line. Keep the newest if an old checkpoint has more than fit.
    fn unread_prompts(&self) -> Vec<UnreadPrompt> {
        let mut unread: Vec<_> = self
            .record
            .entries
            .iter()
            .filter(|entry| entry.state == PromptState::Sent && !entry.read)
            .filter_map(|entry| {
                let (since_ms, reports_reads) = match self.driver.unread_wait(&entry.prompt_id)? {
                    UnreadWait::SinceTurn(started) => (started, true),
                    UnreadWait::Unreported => (entry.taken_at_ms, false),
                };
                Some(UnreadPrompt {
                    prompt_id: entry.prompt_id.clone(),
                    since_ms,
                    reports_reads,
                })
            })
            .collect();
        let excess = unread.len().saturating_sub(DIRECT_AGENT_MAX_UNREAD_PROMPTS);
        unread.drain(..excess);
        unread
    }

    /// Tell viewers when a wait or the unread list changed. Live only,
    /// like the phase. A turn that begins or ends changes what a queued
    /// prompt waits for without touching the queue, so compare after every
    /// step. Ask only about the prompts viewers know of, since building the
    /// listing copies every waiting text.
    fn note_waits(&mut self) {
        if self
            .told_waits
            .iter()
            .any(|(id, on)| self.driver.prompt_wait(id) != *on)
        {
            self.emit(DirectAgentOutput::QueueUpdated {
                prompts: self.driver.queued_prompts(),
                retracted: None,
            });
        }
        let unread = self.unread_prompts();
        if unread != self.told_unread {
            self.told_unread.clone_from(&unread);
            self.fresh
                .push(DirectAgentOutput::UnreadUpdated { prompts: unread });
        }
    }

    /// Tell viewers what the driver waits for between turns, when it
    /// changed since they were last told (R-ZE9PQ). Live only, like the
    /// phase, and for the same reason.
    ///
    /// Compared after every step instead of being reported by the steps
    /// that send a change or read its answer: a turn's end, a gap, a clear
    /// moving on and the agent's own end change it too. It comes after the
    /// step's events, so the turn that hid a change is over by then.
    fn note_pending(&mut self) {
        self.note_offer();
        let pending = self.driver.pending_change(&self.plan);
        if pending != self.told_pending {
            self.told_pending = pending.clone();
            self.fresh
                .push(DirectAgentOutput::PendingChanged { pending });
        }
    }

    fn notice(&mut self, kind: NoticeKind, text: String) {
        let event = DirectAgentOutput::Notice { kind, text };
        // A checkout notice that comes while a `session/load` replays is this
        // run's, like those that opened the replacement transcript at its
        // start (`Rehydrate::Begin`): the set-aside transcript keeps a copy,
        // so a load that fails puts the notice back with the carried history
        // rather than losing it (R-20EX4). Viewers get the event once.
        if kind == NoticeKind::CheckoutPrep
            && let Some(set_aside) = self.set_aside.as_mut()
        {
            for part in fit_event(event.clone()) {
                set_aside.push(part);
            }
        }
        self.emit(event);
    }

    /// The events produced since the last call, for viewers, ending with a
    /// phase, wait or pending change not yet told ([`Self::note_phase`],
    /// [`Self::note_waits`], [`Self::note_pending`]). Every caller either
    /// publishes them or replaces the viewers' channel, so from here on the
    /// viewers know the current phase, through these events or through the
    /// snapshot they attach with.
    pub(crate) fn take_fresh(&mut self) -> Vec<DirectAgentOutput> {
        self.note_phase();
        self.note_waits();
        self.note_pending();
        std::mem::take(&mut self.fresh)
    }

    // ---- The write-ahead record ---------------------------------------------

    /// Settle the record against an adopted host's `Info` (module docs,
    /// "Delivery of outbound messages") and mark output already journaled
    /// so neither adoption nor a deferred re-read dates it by receipt.
    pub(crate) fn reconcile(&mut self, info: &Info) {
        self.replay_end = info.end;
        self.driver.on_replay_start(info.end);
        self.replay_exit = info.child_exit.is_some();
        let accepted = info.input_accepted;
        let written = info.input_written;
        let mut kept = VecDeque::new();
        let mut lost = Vec::new();
        for mut intent in std::mem::take(&mut self.intents) {
            let (Some(start), Some(end)) = (intent.delivery.start(), intent.end()) else {
                kept.push_back(intent);
                continue;
            };
            if end <= written {
                for id in intent.prompts() {
                    self.driver.on_prompt_written(id, Some(info.end));
                }
                continue;
            }
            if start >= accepted {
                intent.unassign(self.driver.as_mut());
                kept.push_back(intent);
            } else if end > accepted {
                // Half accepted: never so with whole-message `Input`s, but a
                // suffix the host never took is still the host's to get.
                intent.bytes.drain(..(accepted - start) as usize);
                intent.unassign(self.driver.as_mut());
                kept.push_back(intent);
            } else if info.stdin == StdinState::Closed {
                lost.push((intent.kind, intent.prompts().cloned().collect::<Vec<_>>()));
            } else {
                intent.delivery = Delivery::Inherited {
                    start,
                    unwritten_through: (written <= start).then_some(info.end),
                };
                kept.push_back(intent);
            }
        }
        self.intents = kept;
        // Only the host's input cursor can prove that a handoff saved
        // on the previous connection never reached it.
        self.withdraw_finished_compact();
        for (kind, prompts) in lost {
            self.undelivered_prompts(&prompts);
            self.lost(kind);
        }
        // An earlier supervisor may have seen the discard and checkpointed
        // the record without the lost message: the host's stdin state is
        // what still says the input broke ([`Self::settle_lost_input`]).
        if info.stdin == StdinState::Closed
            && matches!(
                self.driver.phase(),
                DriverPhase::NotStarted | DriverPhase::Starting
            )
        {
            self.input_lost = true;
        }
        self.dirty = true;
    }

    /// Settle inherited intents and remember any output the host reported
    /// even if the connection dies before it delivers the next byte.
    pub(crate) fn settle_inherited(&mut self, info: &Info) {
        self.known_end = self.known_end.max(info.end);
        let mut lost = Vec::new();
        self.intents.retain(|intent| {
            if !matches!(intent.delivery, Delivery::Inherited { .. }) {
                return true;
            }
            if intent.end().is_some_and(|end| end <= info.input_written) {
                for id in intent.prompts() {
                    self.driver.on_prompt_written(id, Some(info.end));
                    self.dirty = true;
                }
                return false;
            }
            if info.stdin == StdinState::Closed {
                lost.push((intent.kind, intent.prompts().cloned().collect::<Vec<_>>()));
                return false;
            }
            true
        });
        for (kind, prompts) in lost {
            self.undelivered_prompts(&prompts);
            self.lost(kind);
        }
    }

    /// A later response on this run must never mark discarded input read.
    fn undelivered_prompts(&mut self, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        self.report_losses(&[], &[], ids, false);
        for id in ids {
            self.driver.forget_prompt(id);
        }
    }

    /// A message the host discarded: the user is warned, and the driver
    /// settles what waited for its answer (a clear that would otherwise
    /// wait in `Clearing` for good, R-BWGME).
    ///
    /// A discard while the run is still starting also starts the grace
    /// after which the start fails ([`Self::settle_lost_input`]); its clock
    /// starts when the runtime next settles it, as a restored closed
    /// stdout's does, since an acknowledgement carries no time.
    fn lost(&mut self, kind: OutboundKind) {
        self.dirty = true;
        if matches!(
            self.driver.phase(),
            DriverPhase::NotStarted | DriverPhase::Starting
        ) {
            self.input_lost = true;
        }
        if kind != OutboundKind::Prompt {
            self.notice(
                NoticeKind::Warning,
                format!(
                    "{} was not delivered: the agent stopped reading its input",
                    capitalized(kind.noun())
                ),
            );
        }
        let mut out = Effects::default();
        self.driver.on_undelivered(kind, &self.plan, &mut out);
        // Settled whenever the host reports it, deferred output or not, so
        // no admission covers it: the driver sends nothing here.
        debug_assert!(
            out.outbound.is_empty(),
            "an undelivered message sends nothing"
        );
        self.apply(out, 0);
    }

    /// An earlier connection's input gets no acknowledgement on this one,
    /// so [`serve`] needs to poll the host while any remains.
    pub(crate) fn has_inherited(&self) -> bool {
        self.intents
            .iter()
            .any(|intent| matches!(intent.delivery, Delivery::Inherited { .. }))
    }

    /// Give every intent that has no position one, from `next`. Returns
    /// whether any was assigned (so a checkpoint must precede sending).
    pub(crate) fn assign(&mut self, mut next: u64) -> bool {
        if let Some(end) = self.intents.iter().filter_map(Intent::end).max() {
            next = next.max(end);
        }
        let mut assigned = false;
        for intent in &mut self.intents {
            if intent.delivery == Delivery::Unassigned {
                intent.delivery = Delivery::Assigned { start: next };
                if intent.kind == OutboundKind::Compact {
                    self.driver.compact_assigned(Some(next));
                }
                next += intent.bytes.len() as u64;
                assigned = true;
            }
        }
        if assigned {
            self.dirty = true;
        }
        assigned
    }

    /// Whether an assigned intent waits to be sent on this connection.
    pub(crate) fn has_unsent(&self) -> bool {
        self.intents
            .iter()
            .any(|intent| intent.delivery.candidate_start().is_some())
    }

    /// Whether a message waits that this connection could send, assigned a
    /// position yet or not: what makes `serve` flush again at once when
    /// the connection is free, rather than wait for an event.
    pub(crate) fn waits_to_send(&self) -> bool {
        self.intents
            .iter()
            .any(|intent| intent.delivery.waits_to_send())
    }

    /// The next candidate's start and bytes. [`flush`] waits for checkpoint
    /// acceptance and the connection's permission to send.
    #[cfg(test)]
    pub(crate) fn next_unsent(&self) -> Option<(u64, Vec<u8>)> {
        self.intents
            .iter()
            .find_map(|intent| Some((intent.delivery.candidate_start()?, intent.bytes.clone())))
    }

    /// The frame is out. An acknowledgement during the write may
    /// already have retired the intent.
    pub(crate) fn mark_sent(&mut self, start: u64) {
        if let Some(intent) = self
            .intents
            .iter_mut()
            .find(|i| i.delivery.start() == Some(start))
        {
            intent.delivery = Delivery::Sent { start };
        }
    }

    /// An `Input` ending at `end` was resolved.
    pub(crate) fn acknowledged(&mut self, end: u64, outcome: InputOutcome) {
        match outcome {
            InputOutcome::Written => {
                // The host writes in order: everything up to `end` is out.
                self.intents.retain(|intent| {
                    if intent.end().is_none_or(|e| e > end) {
                        return true;
                    }
                    for id in intent.prompts() {
                        // Acknowledgements keep coming while output waits.
                        // Only the next Info can date that unread tail.
                        self.driver
                            .on_prompt_written(id, (!self.deferred).then_some(self.replay_end));
                    }
                    false
                });
            }
            InputOutcome::Discarded => {
                if let Some(index) = self.intents.iter().position(|i| i.end() == Some(end)) {
                    let intent = self.intents.remove(index).expect("just found");
                    let prompts: Vec<_> = intent.prompts().cloned().collect();
                    self.undelivered_prompts(&prompts);
                    self.lost(intent.kind);
                }
            }
        }
        self.dirty = true;
    }

    /// Every outbound message is written (or settled otherwise).
    #[cfg(test)]
    pub(crate) fn delivered(&self) -> bool {
        self.intents.is_empty()
    }

    // ---- Views -------------------------------------------------------------

    pub(crate) fn status(&self) -> CoreStatus {
        let view = self.driver.view();
        // The excerpt is taken when status is read, not when the error
        // happened: the host reads the two pipes independently, so the
        // stderr a failing agent wrote last can arrive after the stdout
        // closure or exit that made it an error.
        let error = self
            .error
            .as_deref()
            .map(|reason| self.runtime_error_detail(reason, ErrorExcerpt::StatusLine))
            .or(match &view.phase {
                DriverPhase::Failed(detail) => Some(detail.clone()),
                _ => None,
            });
        let waiting = !view.pending_permissions.is_empty()
            || view.pending_questions.iter().any(|q| q.blocking);
        CoreStatus {
            run_id: self.run_id,
            waiting,
            has_background_work: view.subagents.background_count > 0,
            background_work_unknown: view.subagents.incomplete,
            compacting: view.meta.compacting(),
            restart_settling: self.plan.restart
                && view.phase == DriverPhase::Starting
                && view.turn.is_none()
                && !waiting,
            turn: view.turn,
            phase: view.phase,
            exit: self.exit,
            error,
            last_activity_ms: self.last_activity_ms,
            // Withheld while a cleared conversation is unsaved
            // (`opening_unsaved`): a capture of it could be undone by a
            // reconnect that rebuilds the core in the old one. A core still
            // catching up with its host's tail is not published (`serve`),
            // unless its output waits for room (`INTERNALS.md`, R-K32D7).
            conversation: view.conversation.filter(|_| !self.opening_unsaved()),
            yolo_latched: view.yolo_latched,
            permission_summary: self.listed_permissions(),
            ended_before_opening: matches!(
                self.error.as_deref(),
                Some(ENDED_BEFORE_OPENING | LEGACY_ENDED_BEFORE_OPENING)
            ),
        }
    }

    /// Publish warnings immediately. A change awaiting a checkpoint
    /// cannot make the shield safer, even if the adapter has already
    /// switched back to a restricted mode.
    fn listed_permissions(&self) -> Option<PermissionSummary> {
        let mut summary = self
            .live_offer()
            .map(|offer| offer.summary)
            .or_else(|| self.driver.permission_evidence(&self.plan))
            .or_else(|| {
                self.permission_history.map(|history| PermissionSummary {
                    observed_unrestricted: history.observed_unrestricted,
                    accepted_unrestricted: history.accepted_unrestricted,
                    possible_bypass: history.possible_bypass,
                    ..Default::default()
                })
            })?;
        if self.opening_unsaved() || self.permission_unsaved() || self.deferred || self.ended() {
            summary.source = Default::default();
            summary.risk = Default::default();
        }
        Some(summary)
    }

    /// Where the agent's protocol session stands, as viewers are told it
    /// (`CONTRACT.md`, R-ZE9PQ).
    ///
    /// A run that failed to start is `Failed`. So is a failed Guarded
    /// setup on an ACP clear an earlier supervisor saved after switching.
    /// Viewers then have only the new transcript and that conversation
    /// never took a prompt (R-AE47K). Dropping a candidate keeps the old
    /// conversation ready (R-BWGME).
    ///
    /// A session that opened and then lost its protocol stream while the agent kept
    /// running (R-8SQ2T), whose agent broke the protocol (R-FW5K0), or
    /// whose driver could no longer enforce the agreed permissions, is
    /// `SessionLost`, so a viewer never calls it a failed start. A clear in
    /// progress stays `Ready`, as the driver's phase does: the agent is not
    /// starting again. An agent's exit is told by its own `Exited` event and
    /// changes no phase but an unopened run's, which its driver ends as
    /// `Failed`.
    pub(crate) fn direct_agent_phase(&self) -> DirectAgentPhase {
        match self.driver.phase() {
            DriverPhase::NotStarted | DriverPhase::Starting => DirectAgentPhase::Starting,
            DriverPhase::Failed(_) if self.driver.lost_session() => DirectAgentPhase::SessionLost,
            DriverPhase::Failed(_) => DirectAgentPhase::Failed,
            DriverPhase::Ready if self.error.is_some() => DirectAgentPhase::SessionLost,
            DriverPhase::Ready => DirectAgentPhase::Ready,
        }
    }

    /// A viewer's catch-up snapshot, listing the prompts the driver holds
    /// for the agent (R-6A50T): the driver is the one place an accepted
    /// prompt waits, whether a viewer or another agent sent it. Its phase is
    /// the current one; the attach takes it after bringing the viewers up
    /// to date (`sync_viewers`), so the told phase is the same and only a
    /// later change comes as a `PhaseChanged`.
    ///
    /// Its run is the one this core was adopted from, which a served core
    /// always has (the adoption sets it before publishing the core). A core
    /// without one reports `Unknown`, which matches no run (R-6A50T), so a
    /// missing identity can never pass for the run a viewer's waiting
    /// prompts were typed for (R-A70GF).
    pub(crate) fn snapshot(&self) -> DirectAgentOutput {
        let view = self.driver.view();
        snapshot(
            DirectAgentSnapshot {
                conversation: self.conversation,
                unexpected_reset: self.driver.unexpected_reset(),
                phase: self.direct_agent_phase(),
                run: self.run_id.unwrap_or(FailedRun::Unknown),
                meta: farhelm_proto::direct_agent::SessionMeta {
                    permissions: self.live_offer(),
                    ..view.meta
                },
                plan: view.plan,
                turn: view.turn,
                pending_permissions: view.pending_permissions,
                pending_questions: view.pending_questions,
                subagents: view.subagents,
                queued_prompts: self.listed_prompts(),
                unread_prompts: self.unread_prompts(),
                pending: self.driver.pending_change(&self.plan),
                transcript: Vec::new(),
                earlier_omitted: false,
            },
            &self.transcript,
        )
    }

    /// The transcript, oldest first, as a Restart carries it into the next
    /// run's initial checkpoint.
    pub(crate) fn transcript_events(&self) -> Vec<DirectAgentOutput> {
        self.transcript.events().cloned().collect()
    }

    /// Recovery can issue warnings during a load. Keep those when a
    /// failure or Restart replaces the partial replay with the history
    /// from before it. Checkout notices already occur in both copies.
    fn replay_warnings(&self) -> Vec<DirectAgentOutput> {
        current_run_warnings(&self.transcript)
    }

    /// Only a clear racing Restart can make this copy the final transcript
    /// (R-BQ832). Keep its warnings in the history then, including those
    /// from an unfinished replay. Only the close can settle the prompts.
    fn restart_decision(&self) -> CarriedRun {
        let mut transcript = self
            .set_aside
            .as_ref()
            .unwrap_or(&self.transcript)
            .events()
            .cloned()
            .collect::<Vec<_>>();
        if self.set_aside.is_some() {
            transcript.extend(self.replay_warnings());
        }
        CarriedRun {
            transcript,
            conversation: self.driver.view().conversation,
            interrupted_load: self.driver.interrupted_load().map(str::to_owned),
            unconfirmed: self.unconfirmed,
            ..Default::default()
        }
    }

    /// A Restart settles a copy. If starting the new run fails, the
    /// old one may still have to send every prompt it holds.
    ///
    /// The conversation is the driver's, and not
    /// [`CoreStatus::conversation`], which withholds a cleared
    /// conversation not yet saved. The transcript is already the cleared
    /// one's then, so naming no conversation here would let Restart carry
    /// it under the conversation the store still holds. Naming the cleared
    /// one instead lets Restart refuse the mismatch, even when it reads
    /// the transcript from an earlier launch's host (R-BQ832).
    ///
    /// While a `session/load` replays, the transcript is the one set aside:
    /// the Restart ends the replay, and what it had repeated so far is only
    /// part of a conversation its agent still holds (R-A6JEC). Keep
    /// warnings separate even after a failed load. The next successful
    /// replay would otherwise erase them along with that history (R-TK73X).
    pub(crate) fn carried_run(&self) -> CarriedRun {
        let (transcript, mut warnings) = self.restart_transcript();
        let (record, list, settled) = self.settled_copy();
        warnings.extend(settled.warnings);
        CarriedRun {
            evicted: settled.evicted,
            transcript,
            warnings,
            conversation: self.driver.view().conversation,
            interrupted_load: self.driver.interrupted_load().map(str::to_owned),
            unconfirmed: self.unconfirmed,
            saved_conversation: self.conversation,
            prompts: Some((record, list)),
        }
    }

    /// Only the private copy read from an old host can settle in place.
    /// Include its last open prompts in the same total as those settled
    /// by reconciliation or journal replay, even across an interrupted load.
    /// The exit can replace the transcript and retire the pending call.
    /// The driver still remembers which conversation it was loading, so
    /// only the transcript and warnings need the copy from before the exit.
    fn finish_host_read(
        &mut self,
        interrupted_history: Option<(Vec<DirectAgentOutput>, Vec<DirectAgentOutput>)>,
    ) -> CarriedRun {
        self.settle_prompts();
        let mut run = self.carried_run();
        if let Some((transcript, warnings)) = interrupted_history {
            run.transcript = transcript;
            run.warnings = warnings;
        }
        let held = self
            .prompt_warnings
            .take()
            .expect("reading a host for Restart");
        run.evicted |= held.evicted;
        run.warnings.extend(held.finish());
        run
    }

    /// The prompt record must continue through an exit that interrupts
    /// a load, but the history to carry is already known before the exit.
    fn restart_transcript(&self) -> (Vec<DirectAgentOutput>, Vec<DirectAgentOutput>) {
        let warnings = self.restart_warnings();
        let history = self.set_aside.as_ref().unwrap_or(&self.transcript);
        let transcript = if warnings.is_empty() {
            history.events().cloned().collect()
        } else {
            without_current_run_warnings(history)
        };
        (transcript, warnings)
    }

    /// An exit or live discard can already have settled prompts. Only
    /// the transcript still has those warnings and their batch counts.
    /// Keep them with the list so choosing an earlier
    /// transcript after a racing clear, or loading the conversation in
    /// the new run can't discard them. Prompt warnings are ordinary
    /// notices. Keep the run's warnings together so this works without
    /// recognizing them by their wording. An interrupted load also owes
    /// the warnings it gave while replaying (R-TK73X).
    fn restart_warnings(&self) -> Vec<DirectAgentOutput> {
        if let Some(kept) = &self.set_aside {
            let mut warnings = current_run_warnings(kept);
            warnings.extend(self.replay_warnings());
            warnings
        } else if !self.undelivered.0.is_empty() || self.unfinished_continuation() {
            current_run_warnings(&self.transcript)
        } else {
            Vec::new()
        }
    }

    /// A failed setup can also belong to a later clear. Only the opening
    /// of a clear can have changed the driver's conversation. Comparing
    /// the IDs works even on checkpoints predating the conversation counter.
    fn unfinished_continuation(&self) -> bool {
        self.plan.conversation.as_ref().is_some_and(|requested| {
            self.driver.phase() != DriverPhase::Ready
                && self
                    .driver
                    .view()
                    .conversation
                    .as_ref()
                    .is_none_or(|id| id == requested)
        })
    }

    /// Whether a checkpoint would carry something new.
    pub(crate) fn dirty(&self) -> bool {
        self.dirty
    }

    /// The state as a checkpoint body, clearing `dirty`.
    pub(crate) fn checkpoint_body(&mut self) -> CheckpointV1Out {
        self.dirty = false;
        CheckpointV1Out {
            plan: self.plan.clone(),
            protocol: self.protocol.to_string(),
            driver: self.driver.save(),
            runtime: RuntimeV1Out {
                permission_history: self.permission_history,
                record: self.record.clone(),
                undelivered: self.undelivered.clone(),
                conversation: self.conversation,
                transcript: self.transcript_events(),
                earlier_omitted: self.transcript.omitted,
                set_aside: self
                    .set_aside
                    .as_ref()
                    .map(|kept| kept.events().cloned().collect()),
                stdout_partial: if self.driver.replay_partial_stdout() {
                    String::new()
                } else {
                    checkpoint::base64(&self.stdout.partial)
                },
                stderr_through: (self.checkpoint_offset() < self.offset
                    || self.stderr_through > self.offset)
                    .then_some(self.offset.max(self.stderr_through)),
                stderr_partial: checkpoint::base64(&self.stderr.partial),
                stdout_skipping: self.stdout.skipping,
                stderr_skipping: self.stderr.skipping,
                stderr_tail: self.stderr_tail.iter().cloned().collect(),
                // Frozen checkpoint slot for the former startup notice count.
                stderr_notices: 0,
                intents: self
                    .intents
                    .iter()
                    .map(|intent| IntentV1 {
                        prompt_id: intent.prompt_id.clone(),
                        joined: intent.joined.clone(),
                        client_user_message_id: intent.client_user_message_id.clone(),
                        start: intent.delivery.start(),
                        bytes: checkpoint::base64(&intent.bytes),
                        kind: intent.kind,
                    })
                    .collect(),
                exit: self.exit,
                stdout_closed: self.stdout_closed,
                stderr_closed: self.stderr_closed,
                last_activity_ms: self.last_activity_ms,
                error: self.error.clone(),
            },
        }
    }
}

/// What a directly integrated agent was doing just before or after one line of
/// its output.
#[derive(Clone, Copy)]
struct Doing {
    /// Still opening its session on a first launch. A Restart's
    /// handshake and replay would re-date the old conversation.
    starting: bool,
    open: OpenWork,
}

impl Doing {
    /// Starting a first launch or in a turn, and not held up by a question. An
    /// agent can ask before its session is open, too.
    fn works(self) -> bool {
        self.open.waiting == 0 && (self.starting || self.open.turn.is_some())
    }
}

/// Whether a line of the agent's output moves its session's activity time,
/// and with it the age and the unseen dot (R-R1Z4Y).
///
/// Not every line does. An agent at rest answers a changed model and reports
/// its usage, and one that asked something can keep writing while the question
/// waits; neither is news to the user.
///
/// `live` says that the line was written on this connection. A replayed one
/// carries no time of its own: it may be hours old, and dating it now would
/// make every session look active after a supervisor restart. The exception is
/// a line that ended the turn, or on which a queued prompt went out: finished
/// work the user has not seen must turn the session unseen, even though its
/// age then counts from when Farhelm read it. A question from that time keeps
/// the saved time, an accepted gap. A protocol break clears the turn
/// too, so a replayed change counts only if the run continued.
///
/// A manual command can finish before its optional summary reply.
/// Use the driver's evidence independently of the editor's busy state.
fn line_dates_activity(
    live: bool,
    before: Doing,
    after: Doing,
    output_over: bool,
    compact: Option<CompactActivity>,
) -> bool {
    ((before.open.turn != after.open.turn || compact == Some(CompactActivity::Finished))
        && (live || !output_over))
        || (live && compact == Some(CompactActivity::Progress) && before.open.waiting == 0)
        || (live && (before.works() || after.works() || after.open.waiting > before.open.waiting))
}

fn capitalized(noun: &str) -> String {
    let mut chars = noun.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

// ---- The handle ------------------------------------------------------------------

/// The task's connection to its host, as status shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Link {
    /// Connecting, or adopting (nothing restored yet on a first adoption).
    Connecting,
    /// Connected and current.
    Connected,
    /// The host answers but cannot be used (or its checkpoint cannot be
    /// read); it is left alone. The task keeps trying while `stopped` is
    /// `None`; otherwise it has stopped for good, for the reason given.
    Unavailable {
        /// Diagnostic for the supervisor log. Use the typed cause or
        /// retry refusal for anything shown to the user.
        reason: String,
        stopped: Option<Stopped>,
        /// The same retry loop handles a lost connection and an unsafe folder.
        /// Keep the viewer's explanation beside the diagnostic so an attach
        /// neither repeats the check nor quotes arbitrary text from a peer.
        retry_refusal: Option<NotServing>,
        /// A checkpoint can be unreadable even though its host's tag
        /// identifies the run. A retrying connection proves nothing.
        run_id: Option<FailedRun>,
    },
    /// Nothing serves the socket: the host ended.
    Gone,
    /// The runtime was closed.
    Closed {
        /// Whether it had refused its host for good before that
        /// (`Unavailable` with `stopped` set). Closing the runtime does not
        /// tell anyone more about that host, so the session keeps the
        /// refusal's authoritative Unknown ([`DirectStatus::refused_for_good`],
        /// R-N0Z5E) instead of falling back to the exit its record holds.
        refused: bool,
    },
}

impl Link {
    /// Whether this is a host refused for good, or a runtime closed after
    /// it refused one.
    fn refused_for_good(&self) -> bool {
        match self {
            Self::Unavailable { stopped, .. } => stopped.is_some(),
            Self::Closed { refused } => *refused,
            Self::Connecting | Self::Connected | Self::Gone => false,
        }
    }

    /// The link of a runtime closed while this was its link. Every close
    /// goes through here, so none can forget a permanent refusal.
    fn closed(&self) -> Self {
        Self::Closed {
            refused: self.refused_for_good(),
        }
    }
}

/// Why a runtime stopped trying its host for good, sorted by what the user
/// can still do about it. Stop's and Restart's refusals name that way out
/// (`service::core::direct_agents`), so each cause lands in the variant
/// whose remedy would actually work.
///
/// The split that matters most is whether Delete can end the host. Delete
/// ends a recorded agent host only when its tag reads as this session's
/// (`Supervisor::end_agent_host_adopted`), and keeps the session otherwise, so a
/// refusal may offer Delete only for the variants whose host carries such a
/// tag ([`Self::delete_ends_host`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stopped {
    /// The host's tag is this session's, but its checkpoint is in a format
    /// newer than this build knows: a newer Farhelm wrote it. Updating
    /// Farhelm on this host lets a supervisor that reads it adopt the host,
    /// and Delete ends it.
    NewerCheckpoint,
    /// The host's tag is of a version newer than this build knows: a newer
    /// Farhelm started it. Updating Farhelm lets a supervisor adopt it.
    /// Delete cannot end it, since this build cannot tell whose it is.
    NewerTag,
    /// Neither an unknown version below ours nor a damaged tag proves
    /// that updating helps. Both prevent verifying ownership.
    UnknownTag,
    DamagedTag,
    /// The tag names the session but the saved conversation has an
    /// unknown format or fails validation.
    UnknownCheckpoint,
    DamagedCheckpoint,
    /// No recognizable Farhelm tag. This tells us nothing about ownership.
    Foreign,
    /// The tag positively identifies a different session. Delete leaves
    /// this host alone too, but we can say why with certainty.
    OtherSession,
    /// The address identifies another process of this session. Delete can
    /// end it, but attaching would show the wrong conversation.
    Tab,
    LaterLaunch,
    /// This can be the requested generation itself after restoring a
    /// backup. The generation tells us nothing about which agent it ran.
    /// Keep the tag's generation so Replace can distinguish a leftover
    /// from a competing launch even if the host stops answering.
    OtherAgent {
        generation: i64,
    },
    /// This session's agent could not restore or save the conversation.
    /// Delete can still end the process in each case.
    MissingCheckpoint,
    SaveFailed,
    Unusable,
}

/// State the cost before offering Delete, even where a guard can block it.
pub(crate) const DELETE_LOSS: &str = "Delete removes the session and its Farhelm history.";

const UPDATE_HOST: &str = "You can update Farhelm on this host.";

/// Only a newer tag version is evidence that updating may help.
impl From<&UnreadableTag> for Stopped {
    fn from(error: &UnreadableTag) -> Self {
        match error {
            UnreadableTag::UnknownVersion(version) if *version > TAG_VERSION => Self::NewerTag,
            UnreadableTag::UnknownVersion(_) => Self::UnknownTag,
            UnreadableTag::NotFarhelm => Self::Foreign,
            UnreadableTag::Malformed(_) => Self::DamagedTag,
        }
    }
}

impl Stopped {
    /// The evidence means the same thing to a viewer and a lifecycle
    /// request. Only the caller knows what failed and which remedies apply.
    pub(crate) fn cause(self) -> &'static str {
        match self {
            Self::NewerCheckpoint => {
                "A newer version of Farhelm saved this session's conversation."
            }
            Self::NewerTag => {
                "A newer version of Farhelm started this agent, so this version can't verify its identity."
            }
            Self::UnknownCheckpoint => {
                "Farhelm doesn't recognize the format of this session's saved conversation."
            }
            Self::DamagedCheckpoint => {
                "Farhelm can't read this session's saved conversation because it appears damaged."
            }
            Self::UnknownTag => {
                "This agent's identity uses an unknown format, so Farhelm can't verify that it belongs to this session."
            }
            Self::DamagedTag => {
                "This agent's identity is damaged, so Farhelm can't verify that it belongs to this session."
            }
            Self::Foreign => "Farhelm can't verify that this agent belongs to this session.",
            Self::OtherSession => "This agent belongs to another session.",
            Self::Tab => "Farhelm found a terminal tab for this session instead of the agent.",
            Self::LaterLaunch => "Farhelm found a later run of this agent.",
            Self::OtherAgent { .. } => "Farhelm found another agent in this session.",
            Self::MissingCheckpoint => "Farhelm found no saved conversation for this session here.",
            Self::SaveFailed => "Farhelm couldn't save this session's conversation.",
            Self::Unusable => "Farhelm can't restore this session's conversation.",
        }
    }

    /// Whether deleting the session ends a host stopped for this cause:
    /// whether its tag reads as this session's, which is all Delete's end
    /// of a recorded host checks.
    pub(crate) fn delete_ends_host(self) -> bool {
        match self {
            Self::NewerCheckpoint
            | Self::UnknownCheckpoint
            | Self::DamagedCheckpoint
            | Self::Tab
            | Self::LaterLaunch
            | Self::OtherAgent { .. }
            | Self::MissingCheckpoint
            | Self::SaveFailed
            | Self::Unusable => true,
            Self::NewerTag
            | Self::UnknownTag
            | Self::DamagedTag
            | Self::Foreign
            | Self::OtherSession => false,
        }
    }

    /// Attach and lifecycle refusals must agree about the way out.
    /// The two surfaces explain failed-run guards separately.
    pub(crate) fn advice(self) -> Option<String> {
        const OFFER: &str = "If you no longer need this session, try deleting it.";
        match (self.newer_version(), self.delete_ends_host()) {
            (true, true) => Some(format!("{UPDATE_HOST} {DELETE_LOSS} {OFFER}")),
            (true, false) => Some(UPDATE_HOST.into()),
            (false, true) => Some(format!("{DELETE_LOSS} {OFFER}")),
            (false, false) => None,
        }
    }

    /// Unknown formats (including zero) aren't evidence of a newer writer.
    pub(crate) fn newer_version(self) -> bool {
        matches!(self, Self::NewerTag | Self::NewerCheckpoint)
    }
}

/// Input that may be absent from the host's checkpoint. Positions
/// are local to a core, so only IDs and message kinds survive here.
#[derive(Debug, Clone, Default)]
struct UnsavedInput {
    conversation: u64,
    before_clear: Vec<Undelivered>,
    prompts: Vec<Undelivered>,
    messages: Vec<OutboundKind>,
    settings: usize,
}

impl UnsavedInput {
    /// A lost opening rolls back its empty list too. A checkpoint
    /// that did save the opening must never revive these older losses.
    fn missing_since(&self, saved_conversation: u64) -> Vec<Undelivered> {
        let mut missing = Vec::new();
        if saved_conversation < self.conversation {
            missing.extend_from_slice(&self.before_clear);
        }
        missing.extend_from_slice(&self.prompts);
        missing
    }
}

/// What survives a lost host or an unsuccessful attempt to replace it.
/// Restart can carry the whole settled copy. A different agent gets
/// only [`CarriedRun::undelivered_only`]. Reopening the same host uses
/// its checkpoint and adds back only input it missed.
#[derive(Debug, Clone, Default)]
pub(crate) struct Recovery {
    pub(crate) run: CarriedRun,
    unsaved: UnsavedInput,
}

impl Recovery {
    /// A failed Restart can leave the previous host alive. Keep the
    /// unsaved prompts to check against that host, and the settled copy
    /// and unfinished load in case it dies. Other input belongs only to
    /// a same-host reopen.
    pub(crate) fn prompts_only(mut self) -> Option<Self> {
        self.run.prompts.as_ref()?;
        self.unsaved.messages.clear();
        self.unsaved.settings = 0;
        Some(self)
    }
}

impl Core {
    fn recovery(&self) -> Recovery {
        // Losing the transcript doesn't mean a load completed. Restart
        // still needs to know if another load could hang again (R-TK73X).
        // Include losses on either side of an opening the host hadn't saved.
        let mut warnings = self
            .before_clear_list
            .as_ref()
            .map_or_else(Vec::new, |before| UndeliveredList::warnings(&before.0, &[]));
        warnings.extend(UndeliveredList::warnings(&self.undelivered.0, &[]));
        let (record, list, settled) = self.settled_copy();
        warnings.extend(settled.warnings);
        Recovery {
            run: CarriedRun {
                evicted: settled.evicted,
                prompts: Some((record, list)),
                interrupted_load: self.driver.interrupted_load().map(str::to_owned),
                unconfirmed: self.unconfirmed && !self.opening_unsaved(),
                warnings,
                ..Default::default()
            },
            unsaved: self.unsaved_input(),
        }
    }
}

/// The settled run for Restart ([`DirectAgentHandle::carried_run`]).
/// Project it through [`Self::undelivered_only`] before changing agents.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CarriedRun {
    /// An append during settlement dropped older entries. Track that
    /// separately so Replace never has to recognize a warning by its text.
    /// This bit lasts only in memory.
    pub(crate) evicted: bool,
    pub(crate) transcript: Vec<DirectAgentOutput>,
    /// Warnings kept with the list or from an unfinished continuation,
    /// followed by those for prompts settled by Restart itself.
    /// They follow the separator so a load in the new run repeats them.
    pub(crate) warnings: Vec<DirectAgentOutput>,
    pub(crate) conversation: Option<String>,
    /// A load cut short can make the next Restart try resume first for
    /// this ID. It says nothing about which conversation actually opened
    /// and must never supply the Restart target.
    pub(crate) interrupted_load: Option<String>,
    /// An older capture cannot stand in for this root, even while a
    /// Restart still holds a snapshot from before its withdrawal.
    pub(crate) unconfirmed: bool,
    /// When reading an old host, the generation it actually saved.
    /// Replaying an opening can advance the live generation again.
    pub(crate) saved_conversation: u64,
    /// No record means there was no runtime to read. Even a record
    /// with nothing open keeps its ledger and lifetime acceptance count.
    pub(crate) prompts: Option<(PromptRecord, UndeliveredList)>,
}

impl From<Vec<DirectAgentOutput>> for CarriedRun {
    fn from(transcript: Vec<DirectAgentOutput>) -> Self {
        Self {
            transcript,
            ..Self::default()
        }
    }
}

impl CarriedRun {
    /// A host read after a failed Restart is authoritative for what
    /// it saved. A closed runtime can still hold later prompts. Only
    /// those absent by ID are new acceptances for the host's ledger.
    pub(crate) fn include_missing(&mut self, old: &Recovery) {
        if let Some((record, list)) = &mut self.prompts {
            // The host might have cleared an older list, or trimmed
            // settled entries. Adding those back would undo the clear.
            let missing = old.unsaved.missing_since(self.saved_conversation);
            let update = record.recover(list, missing, 0);
            self.evicted |= update.evicted;
            self.warnings.extend(update.warnings);
        }
    }

    /// What a different agent may inherit after the close or host read.
    /// Call after `include_missing` so the old record still decides which
    /// prompts the host lacked. The new host gets this exact list in its
    /// initial checkpoint. Until then, keep the same copy as a fallback.
    /// None of it is unsaved input to recover on top of that checkpoint.
    pub(crate) fn undelivered_only(self) -> Recovery {
        let Some((_, list)) = self.prompts else {
            return Recovery::default();
        };
        if list.0.is_empty() && !self.evicted {
            return Recovery::default();
        }
        let mut warnings = UndeliveredList::warnings(&list.0, &[]);
        if self.evicted {
            warnings.push(UndeliveredList::eviction_warning());
        }
        // A viewer could have supplied any ID, even one of the form
        // `initial-<ledger>`. Pick the ledger before making either copy.
        let record = loop {
            let record = PromptRecord::new(uuid::Uuid::new_v4().simple().to_string());
            if !list.contains(&record.initial_id()) {
                break record;
            }
        };
        Recovery {
            run: Self {
                prompts: Some((record, list)),
                warnings,
                ..Self::default()
            },
            ..Recovery::default()
        }
    }

    /// Whether the run has anything a Restart would show the user. Warnings
    /// or held prompts alone count: this run may be their only copy.
    pub(crate) fn has_history(&self) -> bool {
        !self.transcript.is_empty()
            || !self.warnings.is_empty()
            || self.prompts.as_ref().is_some_and(|(record, list)| {
                !list.0.is_empty() || record.entries.iter().any(|entry| entry.open())
            })
    }
}

/// Both a replayed exit and one known only from the host must preserve
/// the distinction between a signal and an exit code.
impl From<ChildExit> for ExitV1 {
    fn from(exit: ChildExit) -> Self {
        match exit {
            ChildExit::Code(code) => Self {
                code: Some(code),
                signal: None,
            },
            ChildExit::Signal(signal) => Self {
                code: None,
                signal: Some(signal),
            },
        }
    }
}

/// What Restart read from a live runtime or recovered from a host when it
/// decided whether to close it: the status as the session list reads it,
/// with the core's part taken from the core itself while there is one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClosingReading {
    pub(crate) status: DirectStatus,
    /// A pending withdrawal must veto a stale Restart even when the
    /// published status still names the old conversation.
    pub(crate) unconfirmed: bool,
}

/// One coherent look at a run ([`DirectAgentHandle::reading`]). `status` is
/// the published one, never newer than `conversation`.
pub(crate) struct DirectReading {
    pub(crate) status: DirectStatus,
    pub(crate) conversation: Option<String>,
    /// A clear lost with the host or a root still awaiting confirmation
    /// supersedes an earlier launch's ID (R-BWGME).
    pub(crate) lost_clear: bool,
    pub(crate) continues_none: bool,
    /// Whether the host may have held unread output, so `conversation` may
    /// lack one the agent named (`SharedState::unread`).
    pub(crate) unread: bool,
}

/// A direct agent's status, as the session list and its alerts read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DirectStatus {
    pub(crate) link: Link,
    /// The core's status, once one was restored.
    pub(crate) core: Option<CoreStatus>,
    /// Whether an earlier runtime refused this host for good, for a runtime
    /// reopened on it after a failed Delete ([`KnownRun::refused`]). Kept
    /// apart from `link`, which says what this runtime itself found: it still
    /// connects, and may find the host usable or gone, and either one clears
    /// this ([`publish_status`], [`retire`]).
    pub(crate) refused_before: bool,
}

impl DirectStatus {
    /// A reconnect keeps the previous core around. Never pair its error
    /// with a different host's tag. A permanent checkpoint refusal can
    /// identify the run without restoring a core, which keeps Delete
    /// available for a launch failure recorded by the shim.
    pub(crate) fn run_id(&self) -> Option<FailedRun> {
        let core = self.core.as_ref();
        match self.link {
            Link::Connected | Link::Gone => core?.run_id,
            Link::Unavailable {
                stopped: Some(_),
                run_id,
                ..
            } if core.is_none_or(|core| core.run_id == run_id) => run_id,
            Link::Connecting | Link::Unavailable { .. } | Link::Closed { .. } => None,
        }
    }

    /// Whether the agent is running (`Some(true)`), known ended
    /// (`Some(false)`), or cannot be told (`None`): the one liveness answer
    /// every lifecycle operation, the session list (whether a witnessed exit
    /// still counts, and `agent_ended`), the exit observer and the status
    /// watch read, so none of them can disagree about a run.
    ///
    /// A witnessed exit survives a transient loss of the host. Once the
    /// runtime refuses a host for good ([`Self::refused_for_good`]), that
    /// exit still settles the launch's hold wait, but this answers `None`:
    /// the host it refused may be another run's, or this one's under a
    /// checkpoint it cannot read, so it may still be running (R-BQ832,
    /// R-1PMHJ).
    ///
    /// A closed runtime answers `None` too, whatever exit its core holds
    /// (R-N0Z5E): it no longer reads its host.
    pub(crate) fn agent_running(&self) -> Option<bool> {
        match (&self.link, &self.core) {
            (Link::Gone, _) => Some(false),
            // Ahead of the exit, which both can still hold in their core.
            (
                Link::Closed { .. }
                | Link::Unavailable {
                    stopped: Some(_), ..
                },
                _,
            ) => None,
            (_, Some(core)) if core.exit.is_some() => Some(false),
            (Link::Connected, Some(_)) => Some(true),
            (Link::Connecting | Link::Unavailable { stopped: None, .. }, _)
            | (Link::Connected, None) => None,
        }
    }

    /// Why the runtime has stopped trying to read its host
    /// (`Link::Unavailable` with `stopped` set), without its log diagnostic,
    /// or `None` while it still tries or never had to. [`Self::agent_running`]
    /// then stays `None` for good, so a verb that refuses it must name a way
    /// out the user can take rather than "try again shortly"
    /// (`service::core::direct_agents::stopped_direct_refusal`).
    pub(crate) fn stopped_for_good(&self) -> Option<Stopped> {
        match &self.link {
            Link::Unavailable { stopped, .. } => *stopped,
            Link::Connecting | Link::Connected | Link::Gone | Link::Closed { .. } => None,
        }
    }

    /// Whether the runtime refused its host for good, including one closed
    /// since, or was reopened on a host refused before and has not settled
    /// it again ([`Self::refused_before`]). The session then reads
    /// authoritative Unknown over everything but an Error (R-N0Z5E,
    /// `service::status::session_status`), and the session list tells the
    /// helm so
    /// (`farhelm_proto::SessionInfo::unknown_authoritative`).
    /// [`Self::stopped_for_good`] is the narrower question a refusal asks:
    /// it needs the cause, which a closed runtime no longer holds.
    pub(crate) fn refused_for_good(&self) -> bool {
        self.refused_before || self.link.refused_for_good()
    }

    /// The session's status (`CONTRACT.md`, R-N0Z5E). An `Error` says the
    /// agent ended only on [`Self::agent_running`]'s authoritative answer,
    /// and a witnessed exit counts only while that answer rests on it.
    pub(crate) fn session_status(&self) -> SessionStatus {
        if let Some(core) = &self.core {
            if let Some(detail) = &core.error {
                return SessionStatus::Error {
                    detail: detail.clone(),
                    failed_run: self.run_id(),
                    agent_ended: self.agent_running() == Some(false),
                };
            }
            if let Some(exit) = core.exit
                && self.agent_running() == Some(false)
            {
                return SessionStatus::Exited {
                    exit_code: exit.code,
                };
            }
        }
        // Only a runtime talking to its host knows what the agent does now.
        // A core kept across a lost connection (for the reconnect's
        // warnings, `Core::warn_about_lost_input`) or one a host that
        // became unusable left behind describes the past, so the session
        // reads Unknown, as `service::status::direct_evidence` judges it;
        // the link changing is then also a listed change
        // (`service::core::direct_agents::listed_status`, R-MQYER).
        match (&self.link, &self.core) {
            (Link::Gone, _) => SessionStatus::Exited { exit_code: None },
            (Link::Connecting | Link::Unavailable { .. } | Link::Closed { .. }, _)
            | (Link::Connected, None) => SessionStatus::Unknown,
            (Link::Connected, Some(core)) => {
                if core.waiting {
                    SessionStatus::Waiting
                } else if core.turn.is_some()
                    || core.compacting
                    || core.phase == DriverPhase::Starting
                    || core.has_background_work
                {
                    SessionStatus::Running
                } else if core.phase == DriverPhase::Ready {
                    SessionStatus::Idle
                } else {
                    SessionStatus::Unknown
                }
            }
        }
    }

    /// Like the root's turn, only a live core can vouch for work still in
    /// progress. A retained core on reconnect describes the previous link.
    pub(crate) fn has_background_work(&self) -> bool {
        self.agent_running() == Some(true)
            && self
                .core
                .as_ref()
                .is_some_and(|core| core.has_background_work)
    }

    /// A gap can outlast reconnection. Once connected, Suspend still
    /// needs the driver's assessment of whether all children are covered.
    pub(crate) fn background_work_unknown(&self) -> bool {
        self.agent_running() == Some(true)
            && self
                .core
                .as_ref()
                .is_some_and(|core| core.background_work_unknown)
    }

    /// Only a live reading can silence a Restart. A disconnected runtime
    /// can keep its last core long after the agent has finished startup.
    pub(crate) fn restart_settling(&self) -> bool {
        self.core.as_ref().is_some_and(|core| core.restart_settling)
            && self.session_status() == SessionStatus::Running
    }

    /// The agent's host is gone (`SessionInfo::terminal_missing`, R-NMG3V).
    pub(crate) fn host_missing(&self) -> bool {
        self.link == Link::Gone
    }

    /// Retain adverse evidence across a lost link. The last reading
    /// can no longer vouch for the current state of the process.
    pub(crate) fn permission_summary(&self) -> Option<PermissionSummary> {
        let mut summary = self.core.as_ref()?.permission_summary?;
        if self.link != Link::Connected {
            summary.source = Default::default();
            summary.risk = Default::default();
        }
        Some(summary)
    }

    /// The agent was switched to an unrestricted mode this run (R-3CZP5),
    /// which the session list shows as the YOLO marker a terminal agent's
    /// footer earns (`SessionInfo::screen_yolo`). False until a core is
    /// restored: an adoption still connecting has not read the latch yet.
    pub(crate) fn yolo_latched(&self) -> bool {
        self.core.as_ref().is_some_and(|core| core.yolo_latched)
    }
}

/// What the task and the handle share.
struct Shared {
    /// The session whose published files this driver may ask the agent
    /// to open. Taken from the supervisor's expected tag, never a path,
    /// session ID or checkpoint supplied by the agent.
    upload_session: Option<String>,
    /// Shared by the host task and the session entry. Only runtimes
    /// in isolated protocol tests have no session to update.
    capture: Option<crate::service::DirectCapture>,
    /// Closing normally leaves the host untouched. Only the supervisor's
    /// final close supplies a deadline. The runtime watches it separately
    /// from `wake` so even a request waiting for a silent host ends in time.
    stop_deadline: watch::Sender<Option<tokio::time::Instant>>,
    /// The core and the viewers' channel, swapped together on adoption so
    /// an attach always pairs a snapshot with the events after it.
    state: Mutex<SharedState>,
    status: watch::Sender<DirectStatus>,
    /// How many outbound messages are not yet known written, for an
    /// orderly stop's wait ([`DirectAgentHandle::delivered`]).
    unwritten: watch::Sender<usize>,
    /// Wakes the task: new outbound messages to send, or a close.
    wake: Notify,
    /// The host's socket, which the lifecycle reads to tell the hosts the
    /// session map holds from the rest (the orphan reclaim never connects
    /// to a held one, since a connection takes the host over).
    socket: PathBuf,
}

const UPLOAD_REFUSAL: &str = "An attachment is missing or isn't a completed upload for this session. Remove it and attach it again.";

impl Shared {
    /// The agent socket is always under `<state>/agents/` (checked by
    /// `hosts::check_agent_socket` before connection). A bad layout
    /// must never turn a missing state directory into permission.
    fn valid_uploads(&self, session: &str, paths: &[String]) -> bool {
        paths.is_empty()
            || self
                .socket
                .parent()
                .and_then(Path::parent)
                .is_some_and(|state| crate::attachments::are_published(state, session, paths))
    }
}

/// Which core and conversation a viewer saw. Both installing another
/// core and opening a new conversation invalidate earlier input. A
/// clear can switch before the checkpoint that ends the old receivers,
/// so the count advances in the switching step (R-BWGME).
///
/// Every adoption of the host installs a core rebuilt from the stored
/// checkpoint, which can be older than what viewers of the previous core
/// saw. An input names what it is about by numbers from that view (a
/// permission request, a choice), and the rebuilt core may use them for
/// something else, most dangerously an Allow. The old viewers are ended at
/// the swap, but one that is slow or paused can keep its attachment for a
/// while, and what it sends then has to be refused
/// ([`DirectAgentHandle::viewer_input_with_refusals`], R-HCKBW).
///
/// It means nothing outside the runtime that gave it. A Restart's or a
/// reopened session's runtime counts again from the start, but nothing can
/// mix them up, since an attachment keeps the handle beside the count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CoreInstall(pub(crate) u64);

/// Why input from before a re-adoption or conversation switch was refused.
/// Its viewer attaches again to get the new state, so the words point at what
/// the session shows then.
const SENT_BEFORE_READOPTION: &str = "The session changed before your view updated, so \
     nothing was sent. Check what the session shows now and try again.";

/// Both stream input and a permission change can reach the agent.
const STOPPING: &str = "The session is stopping, so nothing was sent.";

/// A conversation an agent's run named, with how far into its host's output
/// that run had read. Two cores can follow the same host at once (a
/// reconnect catches up beside the one it replaces), so the position, not
/// the order they were dropped in, tells which one knew more.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NamedConversation {
    conversation: String,
    /// The core's place in the host's output ([`Core::offset`]).
    offset: u64,
    /// How many clears this report includes, on this host alone.
    clears: u64,
}

/// Bulk Replace still needs the furthest report even if the host went
/// during a later clear. Restart instead goes on from the capture then
/// (R-BWGME), which can have advanced since that report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LastConversation {
    named: Option<NamedConversation>,
    /// The latest clear seen without a checkpoint, even when no core
    /// left an ID. Otherwise Restart could revive an earlier launch's ID.
    pending_clear: Option<u64>,
}

impl LastConversation {
    /// A replay can prove the host saved a switch whose acknowledgement
    /// the displaced core missed. Compare clear counts for that proof.
    /// The displaced core may have read more bytes before losing the
    /// connection, and either core can be dropped first.
    fn observe(&mut self, core: &Core) {
        if core.unconfirmed && !core.opening_unsaved() {
            // No older named conversation survives an unconfirmed root.
            // Keep the same fence against an earlier launch's ID as a
            // lost clear until the first turn confirms this one.
            self.named = None;
            self.pending_clear = Some(core.conversation);
        } else if core.opening_unsaved() {
            if self
                .named
                .as_ref()
                .is_none_or(|named| named.clears < core.conversation)
            {
                self.pending_clear = self.pending_clear.max(Some(core.conversation));
            }
        } else if let Some(conversation) = core.status().conversation {
            if self
                .pending_clear
                .is_some_and(|clear| clear <= core.conversation)
            {
                self.pending_clear = None;
            }
            if self
                .named
                .as_ref()
                .is_none_or(|named| named.offset <= core.offset())
            {
                self.named = Some(NamedConversation {
                    conversation,
                    offset: core.offset(),
                    clears: core.conversation,
                });
            }
        }
    }
}

/// Only the Stop that reserved input can release it. Dropping the guard
/// covers cancellation as well as a failed intent write or process sweep.
pub(crate) struct StopInputGuard {
    shared: Option<Arc<Shared>>,
}

impl StopInputGuard {
    /// The process tree is gone. Do not reopen input while its exit is
    /// still in flight, even if writing the outcome failed.
    pub(crate) fn commit(mut self) {
        self.shared = None;
    }
}

impl Drop for StopInputGuard {
    fn drop(&mut self) {
        if let Some(shared) = &self.shared {
            shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .stopping = false;
        }
    }
}

struct SharedState {
    core: Option<Core>,
    /// Advance under the lock that installs a core or switches the
    /// conversation. A viewer can act only on the state it saw.
    install: CoreInstall,
    viewers: broadcast::Sender<DirectEventBatch>,
    closed: bool,
    /// Stop reserves input without detaching viewers. After a confirmed
    /// reap this stays set, but the ended core handles input once it sees
    /// the exit, including its ordinary refusal (R-BYFGV, R-0HQSX).
    stopping: bool,
    /// A Restart or Delete sweep can end this child even if the operation
    /// itself fails and a new runtime has to replay its exit.
    user_ended: bool,
    /// Whether the host has accepted a checkpoint this runtime took. Every
    /// such checkpoint was taken from a core this runtime adopted, so once
    /// one is stored, what a starting supervisor's first adoption cleared
    /// (`RuntimeConfig::after_supervisor_start`) is on the host. Until
    /// then the stored checkpoint is still the earlier supervisor's, and a
    /// reconnect that restores it must clear again (`serve`).
    checkpoint_stored: bool,
    /// The agent host's child as this runtime last pinned it, at its latest
    /// adoption of the host (`serve`): its pid with its start identity, read
    /// between two `Info`s that both said it runs (`hosts::terminal::
    /// pin_child`). Until the first adoption it is what the runtime was
    /// started with ([`KnownRun::pinned_child`], usually `None`); an adoption
    /// that found the child reaped makes it `None`. Kept through a lost
    /// connection, a host that ended and the runtime's close, since the child
    /// can outlive its host (one that ignored the hangup) and a closed
    /// runtime's host is still ended after it (Restart, Delete); every use
    /// rechecks it against the process table
    /// ([`DirectAgentHandle::pinned_child_root`]), so a pid reused since
    /// never passes for the child.
    child: Option<ProcessRoot>,
    /// Whether the agent is known to continue no conversation while there is
    /// no core to ask: what the core this runtime dropped knew, on finding
    /// its host unusable for good or gone ([`retire`]), or, before the first
    /// adoption, what the runtime was started with
    /// ([`KnownRun::continues_none`]). The session list then keeps not
    /// offering Restart (R-3XDE5) rather than offer one only to refuse it.
    continues_none: bool,
    /// The run this runtime retired, or the one a failed Delete or
    /// Restart left it before its first adoption.
    recovery: Recovery,
    /// Whether this runtime, or the one it was reopened for
    /// ([`KnownRun::followed`]), ever had a run in hand: a core caught up
    /// with its host. It stays set once the core is dropped, since what it
    /// answers is whether this session's transcript was here and went with
    /// its host. A Restart then has nothing to carry, and must not bring
    /// back an older host's history, which would lack that run without
    /// saying so ([`DirectAgentHandle::followed_a_run`]).
    followed: bool,
    /// Whether this runtime reads the run of a launch the session no longer
    /// has ([`KnownRun::replaced_launch`]). Set at the start and for good.
    replaced_launch: bool,
    /// The model and effort the core this runtime dropped ([`retire`])
    /// would have offered for saving, with the position its agent accepted
    /// them at. A switch can be accepted and its host die before a tick has
    /// saved it, and the next plain Restart must still use it (R-K32D7).
    /// `None` when that core had none. Until a core is dropped it holds what
    /// the runtime was started with ([`KnownRun::config_overrides`], usually
    /// `None`).
    dropped_config_overrides: Option<DirectConfigOverrides>,
    /// The last conversation seen, for bulk Replace (R-M429Y) and, once
    /// the host is gone, the listing and Restart's refusal (R-05KGH).
    /// It covers what the published status cannot. A run dropped
    /// while it was still catching up with its host was never published, and
    /// a reopened runtime starts with no status ([`KnownRun::last_named`]).
    /// A run still catching up can name a conversation it already left
    /// (R-K32D7), so never take this as a report to save or resume.
    /// A clear that no checkpoint holds leaves only its count so
    /// Restart knows to ignore an older report (R-BWGME).
    ///
    /// Only what was read of the host's output counts. Whether there
    /// could have been more is [`Self::unread`]'s to say.
    last_named: LastConversation,
    /// Evidence for bulk Replace (R-M429Y). Set while catching up
    /// with the end reported by the host, and also if a host answered a
    /// connection that failed before we could establish that end
    /// ([`doubt_output`]). The next connection checks again. Once
    /// published, the core tracks its own progress
    /// ([`Core::leaves_unread`]), including output waiting for room
    /// (R-PS4ZX). Every reader asks it too, and [`retire`] keeps its
    /// answer when it goes.
    unread: bool,
    /// The last error output of the core this runtime dropped ([`retire`]),
    /// as [`DirectAgentHandle::stderr_tail_text`] gives it. A launch that
    /// never started is often classified only after its host has gone, and
    /// its error still quotes the agent (R-NB4RF). `None` until a core is
    /// dropped, in a reopened runtime too: the text is quoted only once the
    /// run's exit was processed, which takes a core.
    dropped_stderr_tail: Option<String>,
    /// The agent host's own process as this runtime adopted it: the peer of
    /// the connection whose `Info` carried this session's tag (`serve`),
    /// pinned to its start identity. Until the first adoption it is the one
    /// the runtime was started with ([`KnownRun::adopted_host`], usually
    /// `None`); `None` too when the adopting connection could not name its
    /// peer. Kept, like `child`,
    /// through a lost connection and the runtime's close: it is what Delete
    /// and a Restart fall back to signalling when the host they end no
    /// longer answers (R-FYA95, R-AZJV7). The verified signal re-checks the
    /// pid's start identity and its `--socket` path before every signal, so
    /// a process that took the pid since is never signalled (R-BY6RJ).
    host: Option<HostProcess>,
}

/// Everything a runtime needs to find and drive its host.
#[cfg_attr(not(any(test, feature = "test-seams")), derive(Debug))]
#[derive(Clone)]
pub(crate) struct RuntimeConfig {
    /// Production runtimes share their capture with the session map.
    pub(crate) capture: Option<crate::service::DirectCapture>,
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) wire_tap: Option<DirectWireTap>,
    /// See `FaultHooks::agent_adoption_gate`.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) adoption_gate: Option<crate::service::BoundaryGate>,
    /// The agent host's socket.
    pub(crate) socket: PathBuf,
    /// Expected session, launch generation and optional agent ID from the
    /// session row. Only the same agent can supply a conversation, even
    /// from an earlier generation after a failed Restart ([`tag_is_adoptable`]).
    /// A host that fails this check is left alone.
    pub(crate) tag: HostTag,
    /// The session's agent kind, which picks the driver.
    pub(crate) kind: farhelm_proto::AgentKind,
    pub(crate) deadlines: ClientDeadlines,
    /// This runtime is a starting supervisor's, adopting a host an earlier
    /// supervisor left: the startup reload's, or a keyed create retry's
    /// recovery of an unconfirmed launch whose host no runtime of this
    /// supervisor has driven (`Supervisor::agent_hosts_driven_here`, the
    /// first adoption of that run since the restart). Its adoptions settle what a
    /// supervisor restart clears
    /// (`DirectAgentDriver::after_supervisor_restart`: the YOLO latch,
    /// R-P951M) until the host has stored a checkpoint this runtime took;
    /// a reconnect before that restores the earlier supervisor's checkpoint,
    /// so it settles again. Every other runtime (a create's, a Restart's,
    /// one reopened on the previous host after a refused Restart or a
    /// failed Delete, a retry's recovery of a host this supervisor already
    /// drove) continues a run this supervisor already showed, and
    /// so does a reconnect after that checkpoint: those keep the saved
    /// latch as it is. A reopened runtime does so even when the startup
    /// runtime it replaces never stored a checkpoint, which errs toward
    /// showing the YOLO marker.
    pub(crate) after_supervisor_start: bool,
    /// How long a changed core waits for a checkpoint that nothing else
    /// forces (input to send, a quarter of the journal of output).
    /// Always [`CHECKPOINT_INTERVAL`] in production; a field so that a
    /// test whose step must come before the next timed checkpoint can
    /// put that checkpoint out of reach, instead of racing a fixed
    /// two seconds on a loaded machine.
    pub(crate) checkpoint_interval: Duration,
    /// What is already known of the host and its run, which this runtime
    /// answers with until it adopts the host. See [`KnownRun`] for what
    /// a reopened runtime or a failed launch can hand on.
    pub(crate) known: KnownRun,
}

/// What a runtime knows of its host and run before it has adopted the host.
///
/// A runtime reopened on its host after a failed Delete, or after a Restart
/// that did not complete, starts with what the closed one knew and a later
/// Stop, Restart or Delete needs ([`DirectAgentHandle::known_run`]). Its host
/// may have died or stopped answering by then, so it may never adopt it, and
/// what is not handed on is lost: the processes to clean up, and what the
/// user last did. The runtime
/// started on a failed Restart's new host, which could not be confirmed
/// ended, starts with the child that Restart pinned and a prompt-only
/// fallback for the next Restart if this host never answers (R-KTME5).
/// A retried create that finds this host can start with that fallback too.
///
/// Apart from that fallback it describes only the run on this host. A
/// new launch gets none: an old run's model choice saved for it would undo
/// the clearing a Restart with another launch makes (R-RXD4A). When undoing
/// such a Restart could not be saved, the runtime does read the old run's
/// host while the row holds the new launch, and
/// [`Self::replaced_launch`] says so.
///
/// The closed runtime's last error output is left out
/// (`SharedState::dropped_stderr_tail` says why), and so is the status it
/// published: the YOLO marker, a recorded exit and a run's error. Until it
/// adopts the host, a reopened runtime answers none of those. The exceptions
/// are that the host was refused for good ([`Self::refused`]), and the
/// evidence for refusing a bulk Replace or an unnamed Restart (R-05KGH).
/// Neither [`Self::last_named`] nor [`Self::unread`] is a status report.
#[derive(Debug, Clone, Default)]
pub(crate) struct KnownRun {
    /// Only follows the original host. Its replacement can crash independently.
    pub(crate) user_ended: bool,
    /// The host's child as it was last pinned. Without it a runtime that
    /// never adopts would give no root for an agent that ignored the host's
    /// hangup and still runs, and the next Restart or Stop would leave that
    /// agent running (R-KQHJK, R-SB991). Safe to hand on because every use
    /// rechecks it against the process table
    /// ([`DirectAgentHandle::pinned_child_root`]).
    pub(crate) pinned_child: Option<ProcessRoot>,
    /// The host's own process as it was adopted. Without it a Delete could
    /// not end a host that no longer answers, and would refuse (R-FYA95).
    /// Safe to hand on because the verified signal rechecks it.
    pub(crate) adopted_host: Option<HostProcess>,
    /// The model and effort last accepted, saved or not, with the position
    /// they were accepted at. The store takes only a later position than it
    /// holds, so handing on a saved pair changes nothing (R-ZRWZT).
    pub(crate) config_overrides: Option<DirectConfigOverrides>,
    /// The previous runtime's evidence in case the host never answers,
    /// and its unsaved input to check against the host if it does.
    /// Until a runtime has followed this host, the prompts belong to
    /// an earlier host. Only Restart can use them (R-BQ832).
    pub(crate) recovery: Recovery,
    /// Whether the closed runtime ever followed a run. Without it a Restart
    /// after a second failure could take the reopened runtime for one that
    /// never read its host, and carry an older host's history in place of
    /// the run that was lost (R-BQ832).
    pub(crate) followed: bool,
    /// Whether the run belongs to launch settings the session no longer has:
    /// a Restart with replaced them, its start failed, and undoing it could
    /// not be saved (R-BQ832). What the run says of its own launch must then
    /// not be taken for the new one's: its model and effort are not offered
    /// for saving (R-ZRWZT), and an agent that can continue no conversation
    /// does not withdraw Restart (R-A6JEC). It stays so in every runtime
    /// reopened on that host, since none of them is the new launch's.
    pub(crate) replaced_launch: bool,
    /// The last report and any later clear still awaiting a checkpoint,
    /// for the same checks as `SharedState::last_named`. Without them a
    /// session whose host went with a failed Delete or Restart could start
    /// over or resume an older conversation unasked (R-M429Y, R-BQ832).
    pub(crate) last_named: LastConversation,
    /// Whether the closed runtime may have left output unread, for bulk
    /// Replace alone (`SharedState::unread`).
    pub(crate) unread: bool,
    /// Whether the agent is known to continue no conversation (R-3XDE5).
    pub(crate) continues_none: bool,
    /// Whether the host was refused for good. Without it the exit in the
    /// session's record would show again, for as long as the host hangs, and
    /// an Uninstall could pass over an agent that may still run (R-N0Z5E).
    /// It holds until the runtime adopts the host or finds it gone.
    pub(crate) refused: bool,
}

/// A running direct agent's runtime, cheap to clone. Equal only to its
/// own clones.
///
/// Dropping the last clone closes the runtime ([`Self::close`]). Every
/// connection takes the agent host over, so a runtime nothing holds any
/// more would otherwise keep reconnecting and take the host back from
/// whichever runtime is meant to own it: the next supervisor's, after one
/// that was dropped without an orderly stop (as an in-process test harness
/// does), or a Restart's replacement.
#[derive(Clone)]
pub(crate) struct DirectAgentHandle {
    shared: Arc<Shared>,
    _closer: Arc<CloseOnDrop>,
    /// The conversation the session last tried to commit from this runtime's
    /// report ([`Self::first_commit_attempt`]).
    commit_attempted: Arc<Mutex<Option<String>>>,
    /// Last pair and acceptance position handled by this runtime. The
    /// ticker and Restart sample different clones of the handle, so
    /// the cache belongs to both.
    committed_config_overrides: Arc<Mutex<Option<DirectConfigOverrides>>>,
    /// Set by [`Self::close_for_stop`]: this runtime was closed only because
    /// an orderly supervisor stop had begun, not because its launch failed
    /// or its session was deleted. Shared without the runtime, so the
    /// stop's hold wait can read it without keeping the runtime open
    /// ([`Self::stop_closed_flag`]).
    stop_closed: Arc<std::sync::atomic::AtomicBool>,
}

/// Closes the runtime when the last [`DirectAgentHandle`] goes away (see
/// there). The task holds `Shared`, never this, so only handles count.
struct CloseOnDrop(Arc<Shared>);

impl Drop for CloseOnDrop {
    fn drop(&mut self) {
        close_shared(&self.0);
    }
}

impl PartialEq for DirectAgentHandle {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.shared, &other.shared)
    }
}

impl std::fmt::Debug for DirectAgentHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DirectAgentHandle")
            .field("status", &*self.shared.status.borrow())
            .finish()
    }
}

/// The refusal and its classification describe one status observation.
/// Reading the link again to decide between NotFound and Unavailable
/// could pair a new result with an obsolete reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NotServing {
    pub(crate) message: String,
    pub(crate) lasting_refusal: bool,
    pub(crate) gone: bool,
}

impl NotServing {
    /// A failed read can clear on the next attempt. Only positive
    /// evidence about the folder justifies asking for a repair.
    fn folder(error: &crate::hosts::HostsDirError) -> Self {
        match error.unsafe_folder() {
            Some(problem) => Self {
                message: problem,
                lasting_refusal: true,
                gone: false,
            },
            None => Self::temporary("Farhelm couldn't check the folder for this session."),
        }
    }

    /// Waiting for a connection or for a save gives no evidence that
    /// the session needs repair.
    fn temporary(message: &str) -> Self {
        Self {
            message: message.into(),
            lasting_refusal: false,
            gone: false,
        }
    }
}

impl DirectAgentHandle {
    /// Start the runtime's task for the host `config` names. It connects,
    /// adopts the host and runs until [`Self::close`].
    pub(crate) fn start(mut config: RuntimeConfig) -> DirectAgentHandle {
        // The state holds it from here on; the task never needs it.
        let known = std::mem::take(&mut config.known);
        let (viewers, _) = broadcast::channel(VIEWER_BACKLOG);
        let (status, _) = watch::channel(DirectStatus {
            link: Link::Connecting,
            core: None,
            refused_before: known.refused,
        });
        let shared = Arc::new(Shared {
            upload_session: super::requires_session_uploads(config.kind)
                .then(|| config.tag.session_id.clone()),
            capture: config.capture.take(),
            stop_deadline: watch::channel(None).0,
            state: Mutex::new(SharedState {
                core: None,
                install: CoreInstall::default(),
                viewers,
                closed: false,
                stopping: false,
                user_ended: known.user_ended,
                checkpoint_stored: false,
                child: known.pinned_child,
                continues_none: known.continues_none,
                recovery: known.recovery,
                followed: known.followed,
                replaced_launch: known.replaced_launch,
                dropped_config_overrides: known.config_overrides,
                last_named: known.last_named,
                unread: known.unread,
                dropped_stderr_tail: None,
                host: known.adopted_host,
            }),
            status,
            unwritten: watch::channel(0).0,
            wake: Notify::new(),
            socket: config.socket.clone(),
        });
        tokio::spawn(run(Arc::clone(&shared), config));
        DirectAgentHandle {
            _closer: Arc::new(CloseOnDrop(Arc::clone(&shared))),
            shared,
            commit_attempted: Arc::new(Mutex::new(None)),
            committed_config_overrides: Arc::default(),
            stop_closed: Arc::default(),
        }
    }

    /// A handle that reports `status` and changes it only when a test calls
    /// [`DirectAgentHandle::report`]: no task, no host, no core to attach
    /// to. For tests of what the service reads from a runtime's status (the
    /// listing's precedence, say), where a real host would only add the
    /// timing of getting there.
    #[cfg(test)]
    pub(crate) fn reporting(status: DirectStatus) -> DirectAgentHandle {
        let last_named = Self::named_in(&status);
        let (viewers, _) = broadcast::channel(VIEWER_BACKLOG);
        let shared = Arc::new(Shared {
            upload_session: None,
            capture: None,
            stop_deadline: watch::channel(None).0,
            state: Mutex::new(SharedState {
                core: None,
                install: CoreInstall::default(),
                viewers,
                closed: false,
                stopping: false,
                user_ended: false,
                checkpoint_stored: false,
                child: None,
                continues_none: false,
                recovery: Recovery::default(),
                followed: false,
                replaced_launch: false,
                dropped_config_overrides: None,
                last_named,
                unread: false,
                dropped_stderr_tail: None,
                host: None,
            }),
            status: watch::channel(status).0,
            unwritten: watch::channel(0).0,
            wake: Notify::new(),
            socket: std::path::PathBuf::new(),
        });
        DirectAgentHandle {
            _closer: Arc::new(CloseOnDrop(Arc::clone(&shared))),
            shared,
            commit_attempted: Arc::new(Mutex::new(None)),
            committed_config_overrides: Arc::default(),
            stop_closed: Arc::default(),
        }
    }

    /// Replace what a [`DirectAgentHandle::reporting`] handle reports, as
    /// the runtime does when its agent's state moves, so a test can walk the
    /// service through a sequence of statuses (working, then idle, then
    /// exited) without a real host.
    #[cfg(test)]
    pub(crate) fn report(&self, status: DirectStatus) {
        self.shared.state.lock().expect("state").last_named = Self::named_in(&status);
        self.shared.status.send_replace(status);
    }

    /// The conversation `status` names, as [`retire`] keeps it beside the
    /// status it publishes: a [`Self::reporting`] handle has no core, so
    /// [`Self::reading`] looks for it there.
    #[cfg(test)]
    fn named_in(status: &DirectStatus) -> LastConversation {
        let named = status
            .core
            .as_ref()
            .and_then(|core| core.conversation.clone())
            .map(|conversation| NamedConversation {
                conversation,
                offset: 0,
                clears: 0,
            });
        LastConversation {
            named,
            pending_clear: None,
        }
    }

    /// The settings to save for Restart: the published core's, or, once its
    /// host is gone or refused for good, what that core last offered
    /// (`SharedState::dropped_config_overrides`). Before a reopened
    /// runtime adopts its host, it is the closed runtime's
    /// ([`KnownRun::config_overrides`]). During adoption the
    /// checkpoint can be behind a switch already committed to the store, so
    /// `serve` keeps the recovering core private until catch-up. A gap can
    /// still hide that switch, so the store also compares acceptance
    /// positions. A missing value leaves any stored settings in place. The
    /// run of a launch that was replaced has none to save
    /// ([`KnownRun::replaced_launch`]).
    pub(crate) fn settled_config_overrides(&self) -> Option<DirectConfigOverrides> {
        let state = self.shared.state.lock().expect("direct agent state lock");
        if state.replaced_launch {
            return None;
        }
        match state.core.as_ref() {
            Some(core) => core.offered_config_overrides(),
            None => state.dropped_config_overrides.clone(),
        }
    }

    /// The capture claim serializes writers across the store call. Drop
    /// this guard before awaiting that call and update the cache only
    /// after success so a failed write stays eligible for retry.
    pub(crate) fn committed_config_overrides(
        &self,
    ) -> std::sync::MutexGuard<'_, Option<DirectConfigOverrides>> {
        self.committed_config_overrides
            .lock()
            .expect("direct agent config commit lock")
    }

    /// Whether `conversation` is a value the session has not yet tried to
    /// commit from this runtime, noting it as tried. The service commits
    /// the conversation the agent reports on every tick until it sticks
    /// (`service::core::direct_agents`); a value that is refused, or whose
    /// write keeps failing, would otherwise be retried and warned about on
    /// every tick for the rest of the run. Only refusals stay marked.
    pub(crate) fn first_commit_attempt(&self, conversation: &str) -> bool {
        let mut attempted = self
            .commit_attempted
            .lock()
            .expect("direct agent commit lock");
        if attempted.as_deref() == Some(conversation) {
            return false;
        }
        *attempted = Some(conversation.to_string());
        true
    }

    /// Retry a transient store error on the next tick. A successful
    /// write needs no mark either. Its mirror prevents a duplicate
    /// until withdrawal, after which the same ID can be reported again.
    pub(crate) fn forget_commit_attempt(&self) {
        *self
            .commit_attempted
            .lock()
            .expect("direct agent commit lock") = None;
    }

    /// The session entry must mirror the same withdrawals as this task.
    pub(crate) fn capture(&self) -> Option<&crate::service::DirectCapture> {
        self.shared.capture.as_ref()
    }

    /// The agent host's socket this runtime drives.
    pub(crate) fn socket(&self) -> &std::path::Path {
        &self.shared.socket
    }

    /// The last lines the agent wrote to stderr, oldest first and joined
    /// with newlines: what a never-started launch's error quotes for a
    /// directly integrated agent, whose agent host has no screen (R-NB4RF,
    /// R-2SM19). It outlives the host: a run dropped because its host is gone
    /// or refused for good keeps its text
    /// (`SharedState::dropped_stderr_tail`). `None` while the runtime has
    /// never held a core (before its first adoption, say). The tail is
    /// bounded by the runtime's own line limits.
    pub(crate) fn stderr_tail_text(&self) -> Option<String> {
        let state = self.shared.state.lock().expect("direct agent state lock");
        match state.core.as_ref() {
            Some(core) => Some(core.stderr_tail_text()),
            None => state.dropped_stderr_tail.clone(),
        }
    }

    /// The root Stop, Restart and Delete sweep this agent's process tree
    /// from (R-KQHJK): the agent host's child as this runtime pinned it at
    /// adoption, if the process table still shows that very process running
    /// ([`ProcessRoot::recheck`]), whatever the runtime's link now says.
    ///
    /// The agent host's child carries no session marker until the launch
    /// shim gives it one, and a wrapper or a program the agent started may
    /// scrub it or have its environment withheld, so on a launch without a
    /// confirmed scope this root is what reaches the agent's foreground tree
    /// (R-VWAAM). Like a terminal host's `HostStatus::pinned_child_root`, a
    /// host that went away does not stop it: a child that ignored the hangup
    /// of a host killed outright still runs under its pinned identity, and is
    /// reaped from here (R-SB991). The runtime never connects again to answer
    /// this: it reads what its last adoption pinned, so no caller opens a
    /// second connection to the host the runtime holds (R-K6QFQ).
    ///
    /// `Ok(None)` when there is nothing to root at: no adoption has pinned a
    /// child yet and the runtime was started with none (one still
    /// connecting, or never able to read its host), the last adoption found
    /// the child reaped, or the pinned process has ended. `Err` when the
    /// process table cannot be read; the caller refuses rather than sweep
    /// without a root that may still run (R-TMNM3).
    pub(crate) fn pinned_child_root(&self) -> Result<Option<ProcessRoot>, String> {
        match self.pinned_child_identity() {
            Some(root) => root.recheck(),
            None => Ok(None),
        }
    }

    /// The pinned child as adoption recorded it, NOT checked against the
    /// process table: `HostStatus::pinned_child_identity`'s counterpart, for
    /// the session a failed create keeps after this runtime is gone. Recheck
    /// it at each use.
    pub(crate) fn pinned_child_identity(&self) -> Option<ProcessRoot> {
        self.shared
            .state
            .lock()
            .expect("direct agent state lock")
            .child
    }

    /// The agent host's process as this runtime adopted it, not rechecked
    /// (`SharedState::host`): what `Supervisor::end_agent_host_adopted`
    /// signals, through the verified signal, when the host it ends no
    /// longer answers. `None` before the first adoption, unless the runtime
    /// was started with one ([`KnownRun::adopted_host`]).
    pub(crate) fn adopted_process(&self) -> Option<HostProcess> {
        self.shared
            .state
            .lock()
            .expect("direct agent state lock")
            .host
    }

    /// Mark the original host just before a destructive sweep. A refusal
    /// earlier in preflight leaves real failures worth reporting. If the
    /// sweep fails after signalling, the cause of a later exit is ambiguous.
    /// Keep suppressing the excerpt for this host, even if it survived.
    pub(crate) fn mark_user_ended(&self) {
        let mut state = self.shared.state.lock().expect("direct agent state lock");
        // A cleanup of an already ended run cannot explain its exit.
        if !state.core.as_ref().is_some_and(|core| core.exit.is_some()) {
            state.user_ended = true;
        }
    }

    /// What this runtime knows that one reopened on the same host
    /// starts with ([`KnownRun`]), read together under the state lock: from
    /// its core, or, with none, from what it kept of a dropped one or was
    /// itself started with. So it survives any number of reopenings on a
    /// host nobody can adopt. The identities are as they were pinned, not
    /// rechecked; whatever roots a sweep uses [`Self::pinned_child_root`].
    pub(crate) fn known_run(&self) -> KnownRun {
        let state = self.shared.state.lock().expect("direct agent state lock");
        let (config_overrides, recovery, continues_none) = match state.core.as_ref() {
            Some(core) => (
                core.offered_config_overrides(),
                core.recovery(),
                core.continues_no_conversation(),
            ),
            None => (
                state.dropped_config_overrides.clone(),
                state.recovery.clone(),
                state.continues_none,
            ),
        };
        let mut last_named = state.last_named.clone();
        if let Some(core) = state.core.as_ref() {
            last_named.observe(core);
        }
        KnownRun {
            user_ended: state.user_ended || state.stopping,
            pinned_child: state.child,
            adopted_host: state.host,
            config_overrides,
            recovery,
            followed: state.followed,
            replaced_launch: state.replaced_launch,
            last_named,
            unread: state.unread || state.core.as_ref().is_some_and(Core::leaves_unread),
            continues_none,
            refused: self.shared.status.borrow().refused_for_good(),
        }
    }

    /// Whether this runtime, or one it was reopened for, ever had a run in
    /// hand (`SharedState::followed`). One that did is the only source of the
    /// session's transcript, even once the run went with its host; only one
    /// that did not leaves Restart to read an earlier host (R-BQ832).
    pub(crate) fn followed_a_run(&self) -> bool {
        self.shared
            .state
            .lock()
            .expect("direct agent state lock")
            .followed
    }

    /// The runtime's status now, and a watch of it.
    pub(crate) fn status(&self) -> DirectStatus {
        self.shared.status.borrow().clone()
    }

    pub(crate) fn subscribe_status(&self) -> watch::Receiver<DirectStatus> {
        self.shared.status.subscribe()
    }

    /// A viewer's snapshot and prompt record, the live events after them in batches
    /// of whole runtime steps ([`DirectEventBatch`]), and which core both
    /// are from, for the viewer's input to carry back
    /// ([`Self::viewer_input_with_refusals`]). Refused unless the runtime is connected to
    /// its host, with the link's reason, and while a cleared conversation or
    /// a removal from the queue waits for a checkpoint (module docs). The
    /// receiver closes on re-adoption,
    /// transcript replacement, a host found unusable for good or gone, or
    /// runtime closure; reattach for the current transcript and queue. A
    /// change to the queue arrives on it as a live queue update instead
    /// (R-ZE9PQ).
    pub(crate) fn attach(&self) -> Result<Attachment, NotServing> {
        let mut guard = self.shared.state.lock().expect("direct agent state lock");
        let state = &mut *guard;
        if state.closed {
            return Err(NotServing::temporary(
                "The connection to this agent closed.",
            ));
        }
        // Events the core made since the task last published them are in
        // the snapshot already: hand them to the viewers attached so far
        // first, so the new viewer neither misses nor repeats them.
        sync_viewers(state);
        // A core is served only while the runtime talks to its host. One
        // kept across a lost connection waits for the reconnect, which
        // replaces it and its viewers (R-05KGH); serving it meanwhile would
        // hand out a snapshot nothing will keep up to date (R-ZE9PQ).
        let core = {
            let status = self.shared.status.borrow();
            let (Link::Connected, Some(core)) = (&status.link, &mut state.core) else {
                return Err(unserved_link(&status));
            };
            core
        };
        if core.opening_unsaved() {
            // The core already holds the cleared conversation, which a
            // reconnect could still take back: no snapshot of it goes out
            // until a checkpoint holding it is accepted (`sync_viewers`).
            // That is one round trip to the host away, and this arm is only
            // reached while connected (above).
            return Err(NotServing::temporary(
                "Farhelm is still saving the new conversation.",
            ));
        }
        if core.permission_unsaved() {
            return Err(NotServing::temporary(
                "Farhelm is still saving a permission change.",
            ));
        }
        if core.queue_change_unsaved() {
            if core.driver.view().meta.compact.is_some() {
                return Err(NotServing::temporary(
                    "Farhelm is still saving the conversation.",
                ));
            }
            // Likewise a removal from the queue: the snapshot would already
            // list the queue without the removed prompts (module docs,
            // "Publishing a removal from the queue").
            return Err(NotServing::temporary(
                "Farhelm is still saving a change to the queued prompts.",
            ));
        }
        let messages = core
            .record
            .messages(&core.undelivered, |id| core.driver.prompt_turn(id))
            .map_err(|error| {
                tracing::warn!(%error, "cannot show the agent's prompts");
                NotServing::temporary("Farhelm can't show this session's prompts yet.")
            })?;
        // The service holds the attachment lock across takeover.
        // The displaced input can still be alive until teardown,
        // but its outbox no longer owns any new refusal.
        if core.expire_staged_permission() {
            // Takeover can itself withdraw a staged choice. A snapshot
            // must not publish that withdrawal ahead of the checkpoint.
            self.shared.wake.notify_one();
            return Err(NotServing::temporary(
                "Farhelm is still saving a permission change.",
            ));
        }
        core.prompt_senders.clear();
        core.permission_viewer = Some(*uuid::Uuid::new_v4().as_bytes());
        let offer = core.live_offer();
        core.remember_warnings(offer.as_deref());
        core.last_offer = offer;
        Ok((
            core.snapshot(),
            state.viewers.subscribe(),
            state.install,
            messages,
        ))
    }

    /// Hand the agent what a viewer did over the core `seen`, the one its
    /// attachment came from ([`Self::attach`]). Refused with a reason the
    /// viewer is shown.
    ///
    /// Input from before a rebuild or clear is refused (R-HCKBW).
    /// The request an answer names,
    /// the turn a stop names or the conversation a prompt continues may no
    /// longer be what the viewer was looking at. Taking a queued prompt back
    /// is the exception. It is dropped without a word, like any retraction
    /// that finds nothing. A rebuilt queue can still hold the same ID,
    /// but only a viewer of this core can change it (R-ACCKR).
    pub(crate) fn viewer_input_with_refusals(
        &self,
        seen: CoreInstall,
        input: DirectAgentInput,
        route: RefusalRoute,
    ) -> Result<(), String> {
        self.deliver(Some(seen), input, Some(route))
    }

    /// Hand the agent a group of prompts from one viewer, so that they reach
    /// it in one turn if it takes prompts now (`CONTRACT.md`, R-ACCKR). Each
    /// is judged as [`Self::viewer_input_with_refusals`] judges one, and one
    /// that is refused takes none of the others with it. The answers are in
    /// the order of `prompts`.
    pub(crate) fn viewer_prompts(
        &self,
        seen: CoreInstall,
        prompts: Vec<DirectAgentInput>,
        route: &RefusalRoute,
    ) -> Vec<Result<(), String>> {
        let results = {
            let mut state = self.shared.state.lock().expect("direct agent state lock");
            if let Some(core) = state.core.as_mut() {
                core.driver.gather_prompts(true);
            }
            let results: Vec<_> = prompts
                .into_iter()
                .map(|prompt| {
                    self.deliver_locked(&mut state, Some(seen), prompt, Some(route.clone()))
                })
                .collect();
            if let Some(core) = state.core.as_mut() {
                core.driver.gather_prompts(false);
                // Having taken one, the core had room for a release with it.
                // Without one this step was never admitted.
                if results.iter().any(Result::is_ok) {
                    core.release_prompts(now_ms());
                }
            }
            results
        };
        refresh(&self.shared);
        self.shared.wake.notify_one();
        results
    }

    /// Called under the attachment lock between attach and insertion.
    /// The install alone cannot distinguish two viewers of the same core.
    pub(crate) fn permission_viewer(&self, seen: CoreInstall) -> Option<[u8; 16]> {
        let state = self.shared.state.lock().expect("direct agent state lock");
        if state.install != seen {
            return None;
        }
        state.core.as_ref()?.permission_viewer
    }

    /// A displaced input may outlive its successor's snapshot. Its
    /// destructor can revoke only the identity it originally received.
    pub(crate) fn detach_viewer(&self, viewer: [u8; 16]) {
        let mut state = self.shared.state.lock().expect("direct agent state lock");
        if let Some(core) = state.core.as_mut()
            && core.permission_viewer == Some(viewer)
            && core.expire_viewer()
        {
            self.shared.wake.notify_one();
        }
    }

    /// Read and admission use the same checks. No lock crosses an await.
    /// The caller holds the service's attachment lock for this whole call.
    fn with_offer<T>(
        &self,
        seen: CoreInstall,
        binding: PermissionBinding,
        use_offer: impl FnOnce(&mut Core, Box<PermissionOffer>) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut state = self.shared.state.lock().expect("direct agent state lock");
        if state.closed
            || state.install != seen
            || self.shared.status.borrow().link != Link::Connected
        {
            return Err(SENT_BEFORE_READOPTION.into());
        }
        // Stop can win between permission preflight and submission. A
        // change that restores permissions on /clear can itself start a
        // new conversation, so it needs the same protection as stream input.
        if state.stopping && !state.core.as_ref().is_some_and(Core::ended) {
            return Err(STOPPING.into());
        }
        let core = state.core.as_mut().ok_or(SENT_BEFORE_READOPTION)?;
        if core.driver.view().meta.compacting() {
            return Err("Wait for compaction to finish before changing permissions.".into());
        }
        if core.opening_unsaved()
            || core.queue_change_unsaved()
            || core.deferred
            || !core.step_room()
            || core.driver.has_unsettled_restored()
        {
            return Err("The agent isn't accepting input right now. Try again in a moment.".into());
        }
        let offer = core
            .live_offer()
            .filter(|offer| {
                offer.binding == Some(binding) && Some(offer.as_ref()) == core.last_offer.as_deref()
            })
            .ok_or("The permission choices changed. Open Permissions again.")?;
        use_offer(core, offer)
    }

    pub(crate) fn permission_offer(
        &self,
        seen: CoreInstall,
        binding: PermissionBinding,
    ) -> Result<Box<PermissionOffer>, String> {
        self.with_offer(seen, binding, |_, offer| Ok(offer))
    }

    /// Transfer the change to the checkpoint owner before releasing
    /// admission. Success is delivered by recorded_through, never by
    /// dropping the sender on a rebuild or a failed checkpoint.
    pub(crate) fn change_permission(
        &self,
        seen: CoreInstall,
        change: PermissionChange,
    ) -> Result<tokio::sync::oneshot::Receiver<()>, String> {
        let receipt = self.with_offer(seen, change.binding, |core, offer| {
            if core
                .permission_history
                .and_then(|history| history.last_request)
                == Some(change.request)
                || !offer.permits(&change)
            {
                return Err("The permission choices changed. Open Permissions again.".into());
            }
            let now = now_ms();
            let mut effects = Effects::observed(now);
            let before = core.intents.len();
            let original = matches!(
                change.target,
                farhelm_proto::direct_agent::permissions::PermissionTarget::RestoreOnClear
            )
            .then(|| core.settled_config_overrides())
            .flatten();
            core.driver
                .change_permission(&change, &core.plan, &mut effects)?;
            if let Some(pair) = original {
                core.before_clear = Some(pair);
            }
            let (send, receive) = tokio::sync::oneshot::channel();
            core.permission_history.get_or_insert_default().last_request = Some(change.request);
            // Closing drops the receipt. The last save still needs to cover
            // the user's input, even for a change with no staged pick to expire.
            core.unsaved_input = Some(core.next_input_seq);
            core.saving_permission = Some((core.next_input_seq, send));
            core.next_input_seq += 1;
            // Consume the revision even when labels are unchanged. Keep
            // the projection on metadata emitted during this same step.
            core.publish_offer(true);
            core.apply(effects, now);
            if matches!(
                change.target,
                farhelm_proto::direct_agent::permissions::PermissionTarget::Choose(_)
            ) {
                for intent in core.intents.iter_mut().skip(before) {
                    intent.user_setting = true;
                }
            }
            core.urgent = true;
            Ok(receive)
        })?;
        refresh(&self.shared);
        self.shared.wake.notify_one();
        Ok(receipt)
    }

    /// Runtime-only tests can exercise the install fence without
    /// constructing a live attachment's private refusal channel.
    #[cfg(test)]
    fn viewer_input(&self, seen: CoreInstall, input: DirectAgentInput) -> Result<(), String> {
        self.deliver(Some(seen), input, None)
    }

    /// Hand the agent input that comes from no attachment, a prompt another
    /// agent sent. It is about the session and not about anything a screen
    /// showed, so it goes to whichever core is there (R-D4659). What a viewer
    /// sends goes through [`Self::viewer_input_with_refusals`].
    pub(crate) fn input(&self, input: DirectAgentInput) -> Result<(), String> {
        self.deliver(None, input, None)
    }

    /// Viewer stream input and relayed prompts arrive here. Typed
    /// permission changes go through [`Self::with_offer`]. Both paths
    /// judge input and hand it to the core under one
    /// hold of the state lock. `seen` is the core a viewer's input was made
    /// over. The adoption that replaces a core takes the same lock, so a
    /// viewer's input either reaches the core it was made over or is refused.
    ///
    /// A closed runtime takes nothing, judged under the same state lock
    /// [`Self::close`] and [`Self::close_if`] set the flag under: its task
    /// sends nothing more, so input it accepted would be reported as taken
    /// and then silently lost. The published link alone cannot tell, since
    /// it says `Closed` only once the task notices. This is also what lets a
    /// Restart's last consent check stand (`close_if`): no prompt can start
    /// a turn in the old run after that check let the run close.
    fn deliver(
        &self,
        seen: Option<CoreInstall>,
        input: DirectAgentInput,
        route: Option<RefusalRoute>,
    ) -> Result<(), String> {
        let result = {
            let mut state = self.shared.state.lock().expect("direct agent state lock");
            self.deliver_locked(&mut state, seen, input, route)
        };
        refresh(&self.shared);
        self.shared.wake.notify_one();
        result
    }

    /// The part of [`Self::deliver`] under the state lock. The caller
    /// publishes what changed and wakes the task.
    fn deliver_locked(
        &self,
        state: &mut SharedState,
        seen: Option<CoreInstall>,
        input: DirectAgentInput,
        route: Option<RefusalRoute>,
    ) -> Result<(), String> {
        {
            // The closed flag comes first: once closed, the task soon
            // publishes `Link::Closed`, and a refusal read from the link
            // would tell the sender to try again shortly, which no retry
            // of this runtime can satisfy.
            if state.closed {
                return Err(
                    "this session's agent runtime has closed (the session is restarting, \
                     stopping or being deleted), so this was not sent"
                        .to_string(),
                );
            }
            // Before the link, whose refusal asks the viewer to try again
            // shortly: from this attachment no retry can succeed.
            if seen.is_some_and(|seen| seen != state.install) {
                return match input {
                    DirectAgentInput::Stop {
                        target: StopTarget::Queued { .. },
                    } => Ok(()),
                    _ => Err(SENT_BEFORE_READOPTION.to_string()),
                };
            }
            // Only a connected runtime takes input: one that is
            // reconnecting will rebuild its core from the host's
            // checkpoint, which would not hold what was accepted meanwhile.
            // The published status is read under the state lock, as
            // `close_if` reads it; nothing holds the watch while taking
            // this lock, so the order cannot deadlock.
            if self.shared.status.borrow().link != Link::Connected {
                return Err(
                    "The agent process isn't connected right now. Try again shortly.".to_string(),
                );
            }
            // Keep stale attachments and link failures ahead of Stop. The
            // core still owns retractions and the final ended-run refusal.
            if state.stopping
                && !state
                    .core
                    .as_ref()
                    .is_some_and(|core| core.ended() || core.is_queue_only_stop(&input))
            {
                return Err(STOPPING.into());
            }
            // Refuse the whole prompt while its sender can still recover
            // it by ID. No file content is read under the lock.
            if let Some(session) = &self.shared.upload_session
                && let DirectAgentInput::SendPrompt { attachments, .. } = &input
                && !self.shared.valid_uploads(session, attachments)
            {
                return Err(UPLOAD_REFUSAL.to_string());
            }
            match state.core.as_mut() {
                Some(core) if seen.is_some() => {
                    let prompt = match &input {
                        DirectAgentInput::SendPrompt { prompt_id, .. } => Some(prompt_id.clone()),
                        _ => None,
                    };
                    core.on_viewer_input(input, now_ms()).inspect(|()| {
                        if let (Some(id), Some(route)) = (prompt, route) {
                            core.prompt_senders.insert(id, route);
                        }
                    })
                }
                // A remote prompt carries no viewer authority. Expire
                // an undispatched choice before it can ride that turn.
                Some(core) => {
                    if matches!(
                        input,
                        DirectAgentInput::Compact { .. }
                            | DirectAgentInput::Stop {
                                target: StopTarget::Compact { .. }
                            }
                    ) {
                        return Err("Choose /compact from the session.".into());
                    }
                    if matches!(input, DirectAgentInput::SendPrompt { .. })
                        && core.expire_staged_permission()
                    {
                        Err(
                            "A pending permission change expired. Try sending the prompt again."
                                .into(),
                        )
                    } else {
                        core.on_input(input, now_ms())
                    }
                }
                None => Err("The agent process isn't ready yet. Try again shortly.".to_string()),
            }
        }
    }

    /// Check consent and reserve input together (R-JGQCF). The reading
    /// includes any turn a racing prompt started first, and delivery refuses
    /// a prompt that arrives later. A prompt already queued while the session
    /// reads Idle, during a clear's setup for example, is neither. Its release
    /// isn't held back here. The caller holds the lifecycle claim. A retry after a successful reap
    /// sees the old reservation but must never acquire the right to undo it.
    ///
    /// `may_stop` runs under the input lock and must not reenter the runtime.
    pub(crate) fn begin_stop(
        &self,
        may_stop: impl FnOnce(&DirectStatus) -> bool,
    ) -> (DirectStatus, Option<StopInputGuard>) {
        let mut state = self.shared.state.lock().expect("direct agent state lock");
        let status = self.status_under_lock(&state);
        let reservation =
            if status.agent_running() == Some(true) && may_stop(&status) && !state.stopping {
                state.stopping = true;
                Some(StopInputGuard {
                    shared: Some(Arc::clone(&self.shared)),
                })
            } else {
                None
            };
        (status, reservation)
    }

    /// A caller that also closes the runtime must keep the lock until it has done both.
    /// Once the host is gone, the published status holds the last core's reading.
    fn status_under_lock(&self, state: &SharedState) -> DirectStatus {
        let mut status = self.status();
        if state.closed {
            status.link = status.link.closed();
        }
        if let Some(core) = &state.core {
            status.core = Some(core.status());
        }
        status
    }

    /// Close the runtime as [`Self::close`] does, but only if `may_close`
    /// allows it on the run as it stands at that very moment; otherwise
    /// leave it running, viewers attached, and return what was judged.
    ///
    /// The reading and the close happen under one hold of the state lock,
    /// which [`Self::input`] also takes before it hands anything to the
    /// core. So no viewer's prompt, and no prompt delivered for another
    /// agent, can start a turn between the reading and the close: input
    /// either reached the core first, and the reading shows it, or comes
    /// after and is refused. That is the serialization a Restart's last
    /// consent check needs (`CONTRACT/sessions-restart.md`, R-2AHS7;
    /// `service/core/host_launch/CONTRACT.md`, R-BB0YW), which no lifecycle
    /// lock can give, since input never takes one.
    ///
    /// The reading's core status is computed from the core itself, not the
    /// published status, which catches up only at the core's next publish.
    /// Once the core was dropped with its host (gone, or refused for good)
    /// the published status holds that core's final one ([`retire`]), and
    /// the reading uses it. Without it, a host refused for good that names
    /// run B would be taken for the run this session showed, run A, and the
    /// refusal would leave out that Delete is blocked too (R-KMFRF). The
    /// link decides ahead of that status whether the agent runs, so an exit
    /// in it lets no Restart past a refused host or a closed runtime.
    ///
    /// A clear can release prompts and set the agent working just
    /// before this lock is taken. Prompts still waiting at the close
    /// go into the copy Restart carries. A runtime someone else already
    /// closed reads as `Link::Closed` whatever its task has published yet.
    ///
    /// The lock is held only while the core's status is computed and
    /// `may_close` runs, so `may_close` must be quick and touch no
    /// filesystem or lock of its own; the caller words a refusal from the
    /// returned reading after this returns (boxed: a refusal is rare and
    /// the reading is large).
    pub(crate) fn close_if(
        &self,
        may_close: impl FnOnce(&ClosingReading) -> bool,
    ) -> Result<(), Box<ClosingReading>> {
        let mut guard = self.shared.state.lock().expect("direct agent state lock");
        let state = &mut *guard;
        let reading = ClosingReading {
            status: self.status_under_lock(state),
            unconfirmed: state
                .core
                .as_ref()
                .map_or(state.recovery.run.unconfirmed, |core| {
                    core.unconfirmed || core.opening_unsaved()
                }),
        };
        if !may_close(&reading) {
            return Err(Box::new(reading));
        }
        mark_closed(state);
        drop(guard);
        self.shared.wake.notify_one();
        Ok(())
    }

    /// End the task without touching the host: viewers are ended, and the
    /// host keeps running for whoever adopts it next.
    pub(crate) fn close(&self) {
        close_shared(&self.shared);
    }

    /// Leave the host for the next supervisor. A runtime closed at
    /// publication has taken no input and needs no save deadline. Its
    /// launch may still be starting, so the hold wait needs to know
    /// why it closed (R-PZH2F). For a published runtime the deadline
    /// bounds the last save, including any host request in progress.
    pub(crate) fn close_for_stop(&self, deadline: Option<tokio::time::Instant>) {
        let mut state = self.shared.state.lock().expect("direct agent state lock");
        if state.closed {
            // Restart or Delete already owns this close. A late save
            // could change the checkpoint after the run was carried.
            return;
        }
        self.stop_closed
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.shared.stop_deadline.send_replace(deadline);
        mark_closed(&mut state);
        drop(state);
        self.shared.wake.notify_one();
    }

    /// Whether [`Self::close_for_stop`] closed this runtime, as a flag that
    /// outlives the handle: the stop's hold wait keeps this rather than a
    /// handle, which would keep a closed runtime alive.
    pub(crate) fn stop_closed_flag(&self) -> Arc<std::sync::atomic::AtomicBool> {
        Arc::clone(&self.stop_closed)
    }

    /// Whether [`Self::close`] has been called on this runtime, as of the
    /// moment it returned: the flag is set synchronously, while the
    /// published `Link::Closed` follows only once the task notices. A
    /// caller that closed the runtime itself and must decide whether to
    /// reopen it (Delete's failed teardown) reads this, not the status,
    /// which could still say `Connected` and leave the session with a
    /// runtime that ended no one's view and serves no one.
    pub(crate) fn is_closed(&self) -> bool {
        is_closed(&self.shared)
    }

    /// Wait until every outbound message was written to the agent (or
    /// settled otherwise), up to `deadline`, for tests that must know the
    /// agent has its input. Nothing in the lifecycle waits for this: an
    /// orderly stop leaves the host running with its write-ahead intents in
    /// the checkpoint, for the next runtime to settle, and Delete and
    /// Restart end the agent whatever it was still to be sent.
    ///
    /// The watch's borrow ends before the state lock is taken: the `Ref`
    /// that `wait_for` returns holds the watch for as long as it lives, and
    /// [`publish_status`] sends on this watch with the state lock held, so
    /// keeping it across [`with_core`] can deadlock the two.
    #[cfg(test)]
    pub(crate) async fn delivered(&self, deadline: Duration) -> bool {
        let mut unwritten = self.shared.unwritten.subscribe();
        let written = matches!(
            tokio::time::timeout(deadline, unwritten.wait_for(|count| *count == 0)).await,
            Ok(Ok(_))
        );
        written && with_core(&self.shared, |core| core.delivered()).unwrap_or(true)
    }

    /// Whether the agent answered its handshake advertising no way to
    /// continue a conversation, so the session is not offered Restart
    /// (R-3XDE5; `service::status::continues_no_conversation`). `false`
    /// until a core is restored: the flag is in the checkpointed driver
    /// state, so a new runtime knows it only once it has adopted the host,
    /// unless it was started knowing it ([`KnownRun::continues_none`]).
    /// A runtime whose host is gone, or that found it unusable for good,
    /// keeps what its dropped core knew (`SharedState::continues_none`).
    /// Read here rather than in [`DirectStatus`], whose core status the
    /// format 1 golden views pin as they are. `false` too for the run of a
    /// launch that was replaced: another agent would run at the next Restart
    /// ([`KnownRun::replaced_launch`]).
    pub(crate) fn continues_no_conversation(&self) -> bool {
        let state = self.shared.state.lock().expect("direct agent state lock");
        !state.replaced_launch
            && state
                .core
                .as_ref()
                .map_or(state.continues_none, Core::continues_no_conversation)
    }

    /// A resume owns its target even before the server answers. After a
    /// clear, the reported thread supersedes that original launch plan.
    /// An unread live host cannot establish that the thread is free.
    pub(crate) fn may_own_thread(&self, thread_id: &str) -> bool {
        let state = self.shared.state.lock().expect("direct agent state lock");
        state.core.as_ref().is_none_or(|core| {
            core.driver
                .view()
                .conversation
                .as_deref()
                .or(core.plan.conversation.as_deref())
                == Some(thread_id)
        })
    }

    /// The run's status, conversation and Restart flag, read together: bulk
    /// Replace deletes the session on them (R-M429Y), and separate reads
    /// could miss a conversation the agent named just before it exited.
    /// Takes the state lock, then the watch, as [`publish_status`] does.
    /// The conversation is [`Self::carried_run`]'s, or, once the core is
    /// dropped, the last one any dropped run named, published or not
    /// (`SharedState::last_named`; never an unsaved cleared one, R-BWGME).
    /// Unless a later clear went with the host, Restart can refuse over
    /// that ID without ever resuming it unasked (R-05KGH).
    pub(crate) fn reading(&self) -> DirectReading {
        let state = self.shared.state.lock().expect("direct agent state lock");
        let (status, core) = (self.status(), state.core.as_ref());
        let view = core.map(|core| core.driver.view());
        DirectReading {
            lost_clear: core.map_or_else(
                || state.last_named.pending_clear.is_some(),
                |core| core.unconfirmed,
            ),
            // As [`Self::continues_no_conversation`] answers.
            continues_none: !state.replaced_launch
                && (view.as_ref())
                    .map_or(state.continues_none, |view| view.continues_no_conversation),
            conversation: match core {
                Some(_) => view.and_then(|view| view.conversation),
                None => state
                    .last_named
                    .named
                    .as_ref()
                    .map(|named| named.conversation.clone()),
            },
            unread: state.unread || core.is_some_and(Core::leaves_unread),
            status,
        }
    }

    /// Read only the history that could survive a racing clear. With
    /// no core there is no live conversation to check (R-BQ832), but
    /// an unconfirmed root still rules out a pre-clear snapshot.
    pub(crate) fn restart_decision(&self) -> CarriedRun {
        let state = self.shared.state.lock().expect("direct agent state lock");
        state
            .core
            .as_ref()
            .map(Core::restart_decision)
            .unwrap_or_else(|| CarriedRun {
                interrupted_load: state.recovery.run.interrupted_load.clone(),
                unconfirmed: state.recovery.run.unconfirmed,
                ..Default::default()
            })
    }

    /// What a Restart carries from this run, read together under the
    /// state lock so the transcript is the conversation's it names: the
    /// transcript (empty with no core), the conversation the core is in
    /// (R-K32D7; a cleared one not yet saved included, [`Core::carried_run`]),
    /// and the settled prompts and any unfinished load, even after a
    /// host disappears or a reopened runtime never adopts it
    /// ([`KnownRun::recovery`]).
    /// A core still catching up with its host's tail is not the one read
    /// here: `serve` installs a core only once it has caught up, or once its
    /// output waits for room (`INTERNALS.md`, R-K32D7).
    ///
    /// A cleared conversation not yet saved goes with its host, since the
    /// core does: [`retire`] drops it in the step that marks the host gone,
    /// so no reader finds a gone host's core. No checkpoint will ever
    /// save that switch. Naming it in either this read or [`Self::reading`]
    /// would prevent an unnamed Restart from going on in the recorded
    /// conversation (R-BWGME).
    pub(crate) fn carried_run(&self) -> CarriedRun {
        let state = self.shared.state.lock().expect("direct agent state lock");
        match state.core.as_ref() {
            Some(core) => core.carried_run(),
            None => state.recovery.run.clone(),
        }
    }
}

/// Use the same ownership evidence as Stop and Restart. Keep the internal
/// diagnostic out of the viewer, even when no remedy applies.
fn unserved_link(status: &DirectStatus) -> NotServing {
    let message = match &status.link {
        Link::Unavailable {
            stopped: Some(stopped),
            ..
        } => {
            let mut message = stopped.cause().to_owned();
            if stopped.delete_ends_host() && status.run_id().is_none() {
                // The supervisor doesn't know whether the helm created
                // an environment for this session. Its failed-run guard
                // can rule out even individual Delete (R-1P2ZG).
                if stopped.newer_version() {
                    message.push(' ');
                    message.push_str(UPDATE_HOST);
                }
                message.push(' ');
                message.push_str(DELETE_LOSS);
                message.push_str(
                    " If the session shows Error and runs in its own sandbox or container, \
                     Delete may be blocked. Otherwise, try deleting the session on its own in the Farhelm app.",
                );
            } else if let Some(advice) = stopped.advice() {
                message.push(' ');
                message.push_str(&advice);
            }
            message
        }
        Link::Unavailable {
            retry_refusal: Some(problem),
            stopped: None,
            ..
        } => {
            let mut refusal = problem.clone();
            if refusal.lasting_refusal {
                refusal
                    .message
                    .insert_str(0, "Farhelm can't open this session. ");
            }
            return refusal;
        }
        Link::Unavailable { .. } => {
            return NotServing::temporary("Farhelm can't reach this agent right now.");
        }
        Link::Gone => {
            return NotServing {
                gone: true,
                ..NotServing::temporary("This agent is gone.")
            };
        }
        Link::Closed { .. } => {
            return NotServing::temporary("The connection to this agent closed.");
        }
        Link::Connecting | Link::Connected => {
            return NotServing::temporary("Farhelm is still connecting to this agent.");
        }
    };
    NotServing {
        message,
        lasting_refusal: true,
        gone: false,
    }
}

/// Send the core's fresh events to viewers, as one batch: everything since
/// the last publish is whole steps' output, which a viewer's sender writes
/// without interleaving anything of its own ([`DirectEventBatch`]). An
/// empty batch is not sent, so the backlog counts only batches that carry
/// events.
fn publish(core: &mut Core, viewers: &broadcast::Sender<DirectEventBatch>) {
    let fresh = core.take_fresh();
    if !fresh.is_empty() {
        let _ = viewers.send(DirectEventBatch::from(fresh));
    }
    // The sender drains batches already published before a private
    // refusal. Otherwise a late queue listing could put a returned
    // steer back among the messages the app thinks are waiting.
    for (route, prompt_id) in core.pending_refusals.drain(..) {
        if let Some(sender) = route.upgrade()
            && let Err(mpsc::error::TrySendError::Full(_)) =
                sender.try_send(DirectAgentOutput::PromptRefused {
                    prompt_id,
                    text: "The agent didn't take this message.".into(),
                })
        {
            // A fresh attachment settles even a lost refusal from
            // the saved record. Never block a driver on a slow viewer.
            core.reset_viewers = true;
        }
    }
}

/// Bring the viewers up to date with the core; the caller holds the state
/// lock, so an attach pairs its snapshot with exactly the events after it.
///
/// A `session/load` replay starting or failing and a fresh conversation
/// replace the transcript, which no live event can do (R-6A50T), so they
/// end the old receivers and each viewer attaches again. A retraction does
/// not: its live queue update carries the change (R-ZE9PQ). Taking the snapshot under this same lock keeps a new
/// viewer from subscribing to the channel that served the old state
/// (R-05KGH).
///
/// While a clear, queue removal, permission change or compact is unsaved
/// ([`Core::opening_unsaved`], [`Core::queue_change_unsaved`]), nothing
/// goes out: the viewers keep what they were last shown and their
/// receivers, and the step's events wait with every later step's, until
/// the host accepts a checkpoint holding it. Then the waiting events go
/// out in order as one batch (a removal's queue update among them), or a
/// pending reset ends the receivers as above and the snapshot they attach
/// again with carries what the waiting events said.
fn sync_viewers(state: &mut SharedState) {
    let Some(core) = state.core.as_mut() else {
        return;
    };
    if core.opening_unsaved() || core.queue_change_unsaved() {
        return;
    }
    if !core.reset_viewers {
        publish(core, &state.viewers);
    }
    if core.take_reset_viewers() {
        core.take_fresh();
        core.pending_refusals.clear();
        core.prompt_senders.clear();
        let (viewers, _) = broadcast::channel(VIEWER_BACKLOG);
        state.viewers = viewers;
    }
}

/// Unix milliseconds now.
pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

// ---- The task --------------------------------------------------------------------

/// How one connection ended.
enum Ended {
    /// Retry with both a supervisor diagnostic and a viewer-safe reason.
    /// Only the diagnostic may include the host's own refusal text.
    Lost(String, &'static str),
    /// The host cannot be used; leave it alone and stop trying it.
    Unusable {
        reason: String,
        stopped: Stopped,
        run_id: Option<FailedRun>,
    },
    /// Nothing serves the socket any more.
    Gone,
    /// The handle was closed.
    Closed,
    /// The socket directory failed its check, so nothing was contacted;
    /// check again, as after [`Self::Lost`]. Kept apart from a lost
    /// connection so the log does not report one that never existed. It
    /// keeps the typed error until the link can distinguish a failed read
    /// from a folder needing repair. Stop, Restart, Delete and the bulk
    /// Replace precheck check the directory again themselves
    /// (`service::core::direct_agents::retrying_host_refusal`).
    Refused(crate::hosts::HostsDirError),
}

impl Ended {
    /// The process serving a chat can outlive the agent. Its answers tell
    /// us about the connection, never whether the agent is still running.
    fn connect_failed(error: &ConnectError) -> Self {
        let message = match error {
            ConnectError::Gone(_) => "Farhelm lost the connection to this chat.",
            ConnectError::Busy { .. } => "The connection to this chat is busy.",
            ConnectError::Unavailable { reason, .. } => match reason {
                Unavailable::UnsupportedVersion(_) => {
                    "This version of Farhelm can't open this chat."
                }
                Unavailable::Refused { .. } => "The connection to this chat was refused.",
                Unavailable::Malformed(_) => {
                    "Farhelm couldn't read the reply while opening this chat."
                }
                Unavailable::Timeout => "Farhelm couldn't connect to this chat in time.",
                Unavailable::Closed => "The connection closed before Farhelm received a reply.",
                Unavailable::NotAccepting => "This chat isn't accepting connections.",
                Unavailable::Io(_) => "Farhelm couldn't reach this chat.",
            },
        };
        Self::Lost(agent_connect_problem(error), message)
    }

    /// A request can fail on a live connection. Keep protocol details
    /// in the diagnostic even when the viewer needs only the cause.
    fn request_failed(error: &ClientError) -> Self {
        let message = match error {
            ClientError::Closed | ClientError::Io(_) => "Farhelm lost the connection to this chat.",
            ClientError::Host { .. } => "A request for this chat was refused.",
            ClientError::Malformed(_) => "Farhelm couldn't read the reply for this chat.",
            ClientError::Timeout => "Farhelm didn't receive a reply in time.",
            ClientError::ReadAlreadyStarted => {
                "Farhelm couldn't start reading this agent's output."
            }
            ClientError::EventQueueFull => "Farhelm couldn't keep up with the agent's output.",
            ClientError::InvalidRequest(_) | ClientError::InputWindowFull { .. } => {
                "Farhelm couldn't send a request to the agent."
            }
        };
        Self::Lost(agent_client_problem(error), message)
    }

    /// Restart needs to identify which process it tried to read. On the
    /// chat card the user only needs to know why the history didn't load.
    fn replay_failed(socket: &Path, error: ClientError) -> Self {
        let message = match &error {
            ClientError::Closed => {
                "The connection closed while Farhelm was reading the conversation history."
            }
            ClientError::Timeout => "Farhelm couldn't read the conversation history in time.",
            _ => HISTORY_UNREADABLE,
        };
        Self::Lost(conversation_read_error(socket, error).into(), message)
    }
}

/// The reason a runtime reports while its host's socket directory fails its
/// check (`error`): refused for a shape R-9Q4QD refuses, and "cannot be
/// checked" for an I/O error, which shows nothing about the directory's
/// shape, so it must not be called refused.
fn socket_dir_reason(error: &crate::hosts::HostsDirError) -> String {
    use crate::hosts::HostsDirError;
    match error {
        HostsDirError::Io { .. } => format!("its socket directory cannot be checked: {error}"),
        HostsDirError::NotADirectory { .. }
        | HostsDirError::WrongOwner { .. }
        | HostsDirError::WrongMode { .. }
        | HostsDirError::NotInSocketDir { .. } => {
            format!("its socket directory is refused: {error}")
        }
    }
}

/// The stop deadline covers the whole recovery, including a connect
/// already in progress and the wait between attempts. A silent host
/// can hold up any one of these steps.
async fn run(shared: Arc<Shared>, config: RuntimeConfig) {
    let mut stop = shared.stop_deadline.subscribe();
    tokio::select! {
        () = run_connections(Arc::clone(&shared), &config) => {}
        () = async {
            let deadline = (*stop.wait_for(Option::is_some).await
                .expect("the runtime holds the sender")).expect("a stop deadline");
            tokio::time::sleep_until(deadline).await;
        } => {
            tracing::warn!(socket = %config.socket.display(), "agent host did not finish closing before exit");
            set_closed(&shared);
        }
    }
}

/// An orderly stop can find us between connections, with input only
/// the displaced core knows about. A failed Delete or Restart can
/// also leave that evidence in a reopened runtime still connecting.
/// Only a stop with a deadline can keep trying after a close.
fn closed_without_recovery(shared: &Shared) -> bool {
    let state = shared.state.lock().expect("direct agent state lock");
    if !state.closed || shared.stop_deadline.borrow().is_none() {
        return state.closed;
    }
    if let Some(core) = &state.core {
        return !core.needs_stop_checkpoint();
    }
    // An earlier host's prompts can't be checkpointed on this host.
    if !state.followed {
        return true;
    }
    let lost = &state.recovery.unsaved;
    lost.prompts.is_empty() && lost.before_clear.is_empty()
}

/// The runtime's task: connect to the agent's host and serve it, again after
/// every lost connection, until the runtime is closed or the host is gone or
/// refused for good.
///
/// The waits between attempts double from [`RECONNECT_FIRST`] to
/// [`RECONNECT_MAX`], so a host that keeps failing is not hammered. A
/// connection that lasted starts them over, since messages are refused while
/// the link is down: without that, a session that ran for days would answer
/// every later hiccup with the longest wait.
async fn run_connections(shared: Arc<Shared>, config: &RuntimeConfig) {
    let mut backoff = RECONNECT_FIRST;
    // The socket directory reason last warned about, so a directory that
    // keeps failing its check logs once rather than on every retry. A
    // different reason (the directory changed shape) warns again.
    let mut warned_refusal: Option<String> = None;
    loop {
        if closed_without_recovery(&shared) {
            set_closed(&shared);
            return;
        }
        // The socket directory is checked before every connection, the
        // first included, and a refusal leaves the link unavailable while
        // this loop keeps checking (R-9K9QQ): the session comes back once
        // the directory passes again. The startup reload relies on this
        // for the hosts it finds by a row's address.
        let ended = if let Err(refused) = crate::hosts::check_agent_socket(&config.socket) {
            Ended::Refused(refused)
        } else {
            let connected = match AgentConnection::greet(&config.socket, config.deadlines).await {
                Ok(welcomed) => {
                    let connected = welcomed.first_info().await;
                    if connected.is_err() {
                        // The host answered and then failed before `serve`
                        // could record anything about its output.
                        doubt_output(&shared);
                    }
                    connected
                }
                Err(error) => Err(error),
            };
            match connected {
                Ok((connection, info)) => {
                    set_link(&shared, Link::Connecting);
                    let since = tokio::time::Instant::now();
                    let ended = serve(&shared, config, connection, info).await;
                    // Judged by how long it lasted and not by whether the
                    // host was adopted: a host that fails right after its
                    // adoption must still back off, while one that served
                    // for a while has nothing left of its earlier trouble.
                    // An attempt that hung this long unadopted resets it too,
                    // which is harmless: it took as long as the longest delay.
                    if since.elapsed() >= RECONNECT_MAX {
                        backoff = RECONNECT_FIRST;
                    }
                    ended
                }
                Err(ConnectError::Gone(_)) => Ended::Gone,
                Err(error) => Ended::connect_failed(&error),
            }
        };
        match ended {
            Ended::Closed => {
                set_closed(&shared);
                return;
            }
            Ended::Gone => {
                // Nothing serves the host any more, so no event will reach
                // its viewers again: they end now and attach again to be
                // told the host is gone (R-05KGH, R-ZE9PQ). The core goes with
                // them: a Restart then has no transcript to carry from this
                // runtime (R-BQ832; `service/core/host_launch`
                // `CONTRACT.md`, R-KTME5). Keep the prompt record, list
                // and warnings in `SharedState::recovery`.
                retire(&shared, Link::Gone);
                return;
            }
            Ended::Unusable {
                reason,
                stopped,
                run_id,
            } => {
                tracing::warn!(socket = %config.socket.display(), %reason, "direct agent host unusable");
                // Nothing will reconnect, so no core will replace this one:
                // its viewers end now rather than wait on events that never
                // come, and later attaches are refused (R-05KGH, R-ZE9PQ).
                // The published status keeps the core's last report, which
                // holds the run's YOLO latch (R-3CZP5), any error already
                // recorded, and any witnessed exit for the launch's hold wait
                // (R-PZH2F). The refusal makes everything but an error read
                // authoritative Unknown, after a close too (R-N0Z5E).
                retire(
                    &shared,
                    Link::Unavailable {
                        reason,
                        retry_refusal: None,
                        stopped: Some(stopped),
                        run_id,
                    },
                );
                wait_closed(&shared).await;
                set_closed(&shared);
                return;
            }
            Ended::Refused(error) => {
                let reason = socket_dir_reason(&error);
                if warned_refusal.as_ref() != Some(&reason) {
                    tracing::warn!(socket = %config.socket.display(), %reason,
                        "not connecting to a direct agent host until its socket directory passes its check");
                }
                set_link(
                    &shared,
                    Link::Unavailable {
                        reason: reason.clone(),
                        retry_refusal: Some(NotServing::folder(&error)),
                        stopped: None,
                        run_id: None,
                    },
                );
                warned_refusal = Some(reason);
            }
            Ended::Lost(reason, message) => {
                warned_refusal = None;
                tracing::info!(socket = %config.socket.display(), %reason, "direct agent host connection lost");
                set_link(
                    &shared,
                    Link::Unavailable {
                        reason,
                        retry_refusal: Some(NotServing::temporary(message)),
                        stopped: None,
                        run_id: None,
                    },
                );
            }
        }
        tokio::select! {
            () = tokio::time::sleep(backoff) => {}
            () = shared.wake.notified() => {}
        }
        backoff = (backoff * 2).min(RECONNECT_MAX);
    }
}

/// Record that a host may hold output nobody read, after it answered a
/// connection that then failed before the end of its output was known
/// (R-M429Y). If the host is gone by the next attempt, nothing else would
/// say so.
///
/// Only a core that already read the exit can rule out missing a
/// conversation. Output after the exit is ignored.
fn doubt_output(shared: &Shared) {
    let mut state = shared.state.lock().expect("direct agent state lock");
    state.unread |= state.core.as_ref().is_none_or(|core| core.exit.is_none());
}

/// End the runtime's service of its core for good, for a host it will never
/// read again (gone, or refused for good): `link` says why. The core goes,
/// the viewers' channel is replaced, which ends every receiver of the old
/// one, and the link is published, all as one step under the state lock.
///
/// One step, because readers decide on the pair: a gone link says the agent
/// ended and this runtime has no transcript to carry (R-KTME5), so one that
/// found the link gone beside a core still held could restart onto the
/// transcript of a run that is over. An attach takes the same lock, so it is
/// served by the running core or refused with `link`'s reason, never handed
/// a channel about to end.
///
/// What a later read still needs from the core is kept in [`SharedState`]:
/// whether its agent continues no conversation, the prompts it still held
/// for a Restart to name, any interrupted load, the unsaved model and
/// effort, the conversation it last named, whether it left output unread, and its
/// last error output. A clear lost with the host leaves the previous
/// report for bulk Replace alone (R-05KGH, R-BWGME). Only the
/// published status can still advance the capture
/// (R-K32D7). It gets the core's final report in the same update as the
/// link. The core can have moved on since it was last published (a
/// checkpoint making a cleared conversation reportable just before a send
/// failed), and nothing publishes it again. With no core to drop, all of
/// these stay as they are, which keeps what a reopened runtime was started
/// with ([`KnownRun`]) when its host turns out gone.
///
/// The state lock is taken before the watch, the order [`publish_status`]
/// documents.
fn retire(shared: &Shared, link: Link) {
    let mut guard = shared.state.lock().expect("direct agent state lock");
    let state = &mut *guard;
    let last = state.core.take().map(|core| {
        state.continues_none = core.continues_no_conversation();
        state.recovery = core.recovery();
        state.dropped_config_overrides = core.offered_config_overrides();
        state.last_named.observe(&core);
        state.unread |= core.leaves_unread();
        state.dropped_stderr_tail = Some(core.stderr_tail_text());
        core.status()
    });
    end_receivers(state);
    shared.status.send_modify(|status| {
        if link == Link::Gone {
            status.refused_before = false;
        }
        status.link = link;
        if last.is_some() {
            status.core = last;
        }
    });
}

/// Replace the viewers' channel, which closes every receiver of the old
/// one, for a caller holding the state lock. Nothing is ever sent on the
/// new one when the runtime will not serve again; it only stands in.
fn end_receivers(state: &mut SharedState) {
    let (viewers, _) = broadcast::channel(1);
    state.viewers = viewers;
}

/// [`DirectAgentHandle::close`], for the handle and its last-drop guard.
fn close_shared(shared: &Shared) {
    // A poisoned lock still closes: the guard runs in `Drop`, where a
    // second panic would abort.
    let mut state = shared
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    mark_closed(&mut state);
    drop(state);
    shared.wake.notify_one();
}

/// The close itself, for a caller holding the state lock: input and
/// attaches are refused from here on, and the viewers' receivers end. The
/// caller wakes the task once the lock is released.
fn mark_closed(state: &mut SharedState) {
    state.closed = true;
    if let Some(core) = &mut state.core {
        core.expire_viewer();
        core.saving_permission = None;
    }
    end_receivers(state);
}

fn is_closed(shared: &Shared) -> bool {
    shared.state.lock().expect("direct agent state lock").closed
}

async fn wait_closed(shared: &Shared) {
    while !is_closed(shared) {
        shared.wake.notified().await;
    }
}

/// Publish a link that leaves the core as it is: one still trying its host,
/// which keeps its core for the reconnect, or a closed one. A runtime that
/// gives its host up goes through [`retire`] instead.
fn set_link(shared: &Shared, link: Link) {
    shared.status.send_if_modified(|status| {
        let changed = status.link != link;
        status.link = link;
        changed
    });
}

/// Publish that the runtime is closed, keeping a permanent refusal
/// ([`Link::closed`]).
fn set_closed(shared: &Shared) {
    let closed = shared.status.borrow().link.closed();
    set_link(shared, closed);
}

/// What a test runs inside a publish, given the runtime's shared state
/// ([`PUBLISH_PROBE`]).
#[cfg(test)]
type PublishProbe = Box<dyn FnOnce(&Shared)>;

#[cfg(test)]
thread_local! {
    /// A test's look at a publish between reading the core and sending what
    /// it read ([`publish_status`]): the one moment at which a second
    /// publisher could overtake the first. Per thread, and taken when it
    /// runs, so a publish the probe itself starts runs without it.
    static PUBLISH_PROBE: std::cell::RefCell<Option<PublishProbe>> =
        const { std::cell::RefCell::new(None) };
}

/// Publish the core's fresh events and status.
fn refresh(shared: &Shared) {
    publish_status(shared, false);
}

/// On adoption, publish Connected and the restored core in one watch
/// update. Otherwise a reader could mistake the previous core's failure
/// for evidence about the host that just answered.
///
/// Everything is published under the state lock. Events are, so an attach
/// (which takes the lock too) pairs its snapshot with exactly the events
/// after it. The status and the unwritten count are, so publishes land in
/// the order the core reached those states: the input handle and the host
/// task both publish, and one that read the core and then published after
/// releasing the lock could overwrite a newer status with its older one.
/// A conversation a `/clear` had just opened would then be replaced in the
/// status by the one it left, and the store, which commits the captured
/// conversation from that status, could write the old one back
/// (`INTERNALS.md`, R-K32D7). A send waits only while something holds a
/// borrow of the watch, and the lock order is the one readers of the
/// status already follow: the state lock first, then the watch, never a
/// watch borrow held while taking the state lock. That includes the `Ref`
/// a `wait_for` returns, which borrows the watch for as long as it lives:
/// a waiter that goes on to take the state lock drops it first, as
/// [`DirectAgentHandle::delivered`] does.
fn publish_status(shared: &Shared, adopted: bool) {
    let mut guard = shared.state.lock().expect("direct agent state lock");
    let state = &mut *guard;
    sync_viewers(state);
    let Some(core) = state.core.as_ref() else {
        return;
    };
    let (status, unwritten) = (core.status(), core.intents.len());
    // The probe sits directly before the sends: its test can see whether
    // the lock is held here, not whether it stays held until they are done.
    #[cfg(test)]
    if let Some(probe) = PUBLISH_PROBE.with(|probe| probe.borrow_mut().take()) {
        probe(shared);
    }
    shared.unwritten.send_if_modified(|count| {
        let changed = *count != unwritten;
        *count = unwritten;
        changed
    });
    shared.status.send_if_modified(|current| {
        let changed = current.core.as_ref() != Some(&status) || adopted;
        if adopted {
            current.link = Link::Connected;
            current.refused_before = false;
        }
        current.core = Some(status);
        changed
    });
}

/// Whether a host tagged `found` may be adopted by a runtime configured for
/// `wanted`. Both tags must name the same session and agent (R-KMFRF).
/// A generation alone can't identify an agent after a backup is restored.
///
/// An earlier generation is the session's own host after a Restart that
/// failed definitively: the store has moved the row to the generation that
/// Restart claimed, while the row's address still names the previous host,
/// which kept running. Terminal rows adopt such a host by the same rule
/// (`service::core::host_handover`, `earlier_at_address`). A later
/// generation, a tab, or another session's host is never this row's.
fn tag_is_adoptable(found: &HostTag, wanted: &HostTag) -> bool {
    if found.session_id != wanted.session_id {
        return false;
    }
    match (&found.role, &wanted.role) {
        (
            HostRole::Agent { generation, .. },
            HostRole::Agent {
                generation: latest,
                agent_instance,
            },
        ) => generation <= latest && found.role.is_agent_instance(agent_instance.as_deref()),
        (HostRole::Agent { .. } | HostRole::Tab { .. }, _) => false,
    }
}

/// Supervisor diagnostic. The host refuses with a fixed text that says
/// more than its code, so keep both. Use [`connect_cause`] for anything
/// shown to the user.
pub(crate) fn agent_connect_problem(error: &ConnectError) -> String {
    match error {
        ConnectError::Gone(why) => why.to_string(),
        ConnectError::Busy { .. } => "it stayed busy".into(),
        ConnectError::Unavailable {
            reason: Unavailable::Refused { code, message },
            ..
        } => {
            format!("it refused the connection ({code:?}): {message:?}")
        }
        ConnectError::Unavailable { reason, .. } => reason.to_string(),
    }
}

/// As for [`agent_connect_problem`], but for a request on an open connection.
/// Keep the cause so a timeout and a broken protocol remain distinguishable.
/// Use [`request_cause`] for anything shown to the user.
pub(crate) fn agent_client_problem(error: &ClientError) -> String {
    match error {
        ClientError::Closed => "the agent process closed the connection".into(),
        ClientError::Host { code, message } => {
            format!("the agent process refused a request ({code:?}): {message:?}")
        }
        ClientError::Malformed(why) => format!("the agent process broke the protocol: {why}"),
        ClientError::Timeout => "the agent process did not answer in time".into(),
        ClientError::Io(why) => format!("the connection to the agent process failed: {why}"),
        ClientError::ReadAlreadyStarted => "Farhelm is already reading the agent's output".into(),
        ClientError::EventQueueFull
        | ClientError::InvalidRequest(_)
        | ClientError::InputWindowFull { .. } => error.to_string(),
    }
}

/// Keep rejection codes and text in the diagnostic, out of lifecycle errors.
pub(crate) fn connect_cause(error: &ConnectError) -> String {
    match error {
        ConnectError::Unavailable { reason, .. } => match reason {
            Unavailable::Refused { .. } => "it refused the connection".into(),
            Unavailable::Malformed(_) => "it sent an unreadable reply".into(),
            Unavailable::UnsupportedVersion(_) => "its version is incompatible".into(),
            _ => agent_connect_problem(error),
        },
        _ => agent_connect_problem(error),
    }
}

/// As for [`connect_cause`], after connection.
pub(crate) fn request_cause(error: &ClientError) -> String {
    match error {
        ClientError::Host { .. } => "the agent process refused a request".into(),
        ClientError::Malformed(_) => "the agent process sent an unreadable reply".into(),
        _ => agent_client_problem(error),
    }
}

/// Supervisor diagnostic. Keep the tag version or structural failure here,
/// separate from the ownership evidence the user gets via [`Stopped::cause`].
pub(crate) fn agent_tag_problem(error: &UnreadableTag) -> String {
    match error {
        UnreadableTag::NotFarhelm => "it has no Farhelm tag".into(),
        UnreadableTag::UnknownVersion(version) => {
            format!("this build cannot read tag version {version}")
        }
        UnreadableTag::Malformed(why) => format!("its tag is malformed: {why}"),
    }
}

/// Why a runtime configured for `wanted` refuses a host whose tag is `tag`,
/// as the reason it reports and the cause's [`Stopped`], or `None` when it
/// adopts the host ([`tag_is_adoptable`]).
///
/// Keep same-session refusals distinct for `Stopped::delete_ends_host`
/// (R-FYA95). Only a tag version above [`TAG_VERSION`] is a newer
/// Farhelm's. Version 0 was never written by any build, so it is as
/// untrusted as a tag that is not Farhelm's, a malformed one, or another
/// session's. Keep these causes distinct for the viewer.
pub(crate) fn tag_refusal(tag: &[u8], wanted: &HostTag) -> Option<(String, Stopped)> {
    match HostTag::decode(tag) {
        Ok(found) if tag_is_adoptable(&found, wanted) => None,
        Ok(found) if found.session_id != wanted.session_id => Some((
            "it belongs to another session".to_string(),
            Stopped::OtherSession,
        )),
        Ok(found) => Some(match (&found.role, &wanted.role) {
            (HostRole::Tab { .. }, _) => (
                "it belongs to one of this session's tabs".into(),
                Stopped::Tab,
            ),
            (role @ HostRole::Agent { generation, .. }, HostRole::Agent { agent_instance, .. })
                if !role.is_agent_instance(agent_instance.as_deref()) =>
            {
                (
                    "it belongs to another agent in this session".into(),
                    Stopped::OtherAgent {
                        generation: *generation,
                    },
                )
            }
            (HostRole::Agent { .. }, _) => (
                "it belongs to a later launch of this session".into(),
                Stopped::LaterLaunch,
            ),
        }),
        Err(error) => Some((agent_tag_problem(&error), Stopped::from(&error))),
    }
}

/// The [`Stopped`] cause of a checkpoint this build cannot restore from a
/// host whose tag it adopted: a newer format is a newer Farhelm's
/// ([`Stopped::NewerCheckpoint`]); every other cause is a corrupt or
/// hostile blob or an unknown version. The tag is this session's either
/// way, so Delete ends the host.
pub(crate) fn checkpoint_refusal(unreadable: &Unreadable) -> Stopped {
    if unreadable.is_newer_format() {
        Stopped::NewerCheckpoint
    } else if matches!(unreadable, Unreadable::Format(_)) {
        Stopped::UnknownCheckpoint
    } else {
        Stopped::DamagedCheckpoint
    }
}

/// Keep the host's private tag out of session listings: the listed run
/// identity is a digest of the agent host's tag under a fixed domain
/// (`agent-host\0`), so a listing never reveals the tag itself.
pub(crate) fn run_digest(domain: &[u8], identity: &[u8]) -> FailedRun {
    use sha2::{Digest as _, Sha256};
    let digest = Sha256::new()
        .chain_update(domain)
        .chain_update(identity)
        .finalize();
    FailedRun::Id(digest[..16].try_into().expect("SHA-256 has 32 bytes"))
}

/// A core rebuilt from a host's stored checkpoint, about to have the output
/// after it replayed ([`start_replay`]).
struct ReplayStart {
    core: Core,
    /// The stored checkpoint's sequence number, which [`apply_event`]
    /// judges the stream's later checkpoint records against.
    seq: u64,
    /// The output offset the checkpoint was taken at.
    offset: u64,
}

const CONNECTION_LOST: &str =
    "Farhelm lost its connection to the process holding the conversation history";
const NO_ANSWER: &str = "The process holding the conversation history didn't answer in time";
const READ_FAILED: &str =
    "Farhelm couldn't read the conversation history from the process holding it";
const HISTORY_UNREADABLE: &str = "Farhelm couldn't read the conversation history.";

/// Keep protocol details in the log. Even an orderly close can be a
/// takeover by another connection, so it tells us nothing about exit.
pub(crate) fn conversation_read_error(socket: &Path, error: ClientError) -> &'static str {
    tracing::warn!(socket = %socket.display(), error = %agent_client_problem(&error), "reading from an agent host failed");
    match error {
        ClientError::Closed => CONNECTION_LOST,
        ClientError::Timeout => NO_ANSWER,
        ClientError::Host { .. }
        | ClientError::Malformed(_)
        | ClientError::Io(_)
        | ClientError::ReadAlreadyStarted
        | ClientError::EventQueueFull
        | ClientError::InvalidRequest(_)
        | ClientError::InputWindowFull { .. } => READ_FAILED,
    }
}

/// Connecting includes the first request for the run's identity, so a
/// peer that closes or sends a bad answer can fail here too. Busy means
/// the connection deadline passed without a usable answer (R-ESHTV).
pub(crate) fn conversation_connect_error(socket: &Path, error: ConnectError) -> &'static str {
    tracing::warn!(socket = %socket.display(), error = %agent_connect_problem(&error), "connecting to an agent host failed");
    const CANNOT_CONNECT: &str =
        "Farhelm couldn't connect to the process holding the conversation history";
    match error {
        ConnectError::Busy { .. } => NO_ANSWER,
        ConnectError::Gone(_) => CANNOT_CONNECT,
        ConnectError::Unavailable { reason, .. } => match reason {
            Unavailable::Timeout => NO_ANSWER,
            Unavailable::Closed => CONNECTION_LOST,
            Unavailable::NotAccepting | Unavailable::Io(_) => CANNOT_CONNECT,
            Unavailable::Malformed(_)
            | Unavailable::Refused { .. }
            | Unavailable::UnsupportedVersion(_) => READ_FAILED,
        },
    }
}

/// Start reading a host from its stored checkpoint and rebuild the core that
/// checkpoint holds. The caller settles the core against `info`
/// ([`Core::reconcile`]) and feeds it the events that follow
/// ([`apply_event`]) until it has caught up or defers.
///
/// Both readers of a host's run come through here: `serve`, which goes on to
/// follow the host, and [`read_host_run`], which only reads what a Restart
/// carries. A second way to rebuild a run would drift from this one, and a
/// Restart would then carry another history than the session showed.
///
/// Nothing may have been read on `connection` before. `Err` is how a
/// connection serving a runtime ends: [`Ended::Unusable`] for a checkpoint
/// this build cannot read (R-HADPJ), [`Ended::Lost`] for a connection that
/// failed.
async fn start_replay(
    connection: &mut AgentConnection,
    info: &Info,
    kind: farhelm_proto::AgentKind,
) -> Result<ReplayStart, Ended> {
    if let Err(error) = connection.start_read(info.checkpoint_offset).await {
        return Err(Ended::replay_failed(connection.socket(), error));
    }
    // The stream starts with the stored checkpoint (a read at its offset
    // always gets it first).
    let (seq, offset, blob) = match connection.next_event().await {
        Ok(AgentEvent::Checkpoint { seq, offset, blob }) => (seq, offset, blob),
        Ok(_) => {
            // An output event can hold the conversation itself.
            tracing::warn!(socket = %connection.socket().display(),
                "agent host stream did not start with its checkpoint");
            return Err(Ended::Lost(READ_FAILED.into(), HISTORY_UNREADABLE));
        }
        Err(error) => {
            return Err(Ended::replay_failed(connection.socket(), error));
        }
    };
    // A definitive Restart rollback can leave the row a generation
    // ahead of its host. Use the actual tag, once both the tag and
    // the presence of a checkpoint establish whose launch this is.
    // Decoding the checkpoint decides whether we can drive the agent.
    let run_id = Some(run_digest(b"agent-host\0", &info.tag));
    let end = info.end;
    let restored = tokio::task::spawn_blocking(move || {
        let mut restored = checkpoint::decode(&blob)?;
        if restored.format < checkpoint::FORMAT_V10
            && let Some(FailedRun::Id(bytes)) = run_id
        {
            restored.record.ledger = uuid::Uuid::from_bytes(bytes).simple().to_string();
        }
        let (driver, protocol) =
            super::restore_driver(kind, &restored.protocol, restored.driver.clone())?;
        if restored
            .stderr_through
            .is_some_and(|at| !driver.replay_partial_stdout() || at < offset || at > end)
        {
            return Err(Unreadable::Bound("invalid stderr replay position".into()));
        }
        // Only the host supplies the checkpoint offset. Accepting a
        // position beyond it could fence out genuine later switches.
        if driver.config_accepted_at() > offset {
            return Err(Unreadable::Bound(
                "the saved model and effort settings are newer than the checkpoint".into(),
            ));
        }
        Core::restore(restored, offset, driver, protocol)
    })
    .await;
    let mut core = match restored {
        Ok(Ok(core)) => core,
        Ok(Err(unreadable)) => {
            return Err(Ended::Unusable {
                reason: unreadable.to_string(),
                stopped: checkpoint_refusal(&unreadable),
                run_id,
            });
        }
        Err(join) => {
            return Err(Ended::Unusable {
                reason: checkpoint_task_failure("restoring", &join),
                stopped: Stopped::Unusable,
                run_id,
            });
        }
    };
    core.run_id = run_id;
    Ok(ReplayStart { core, seq, offset })
}

/// JoinError's Display can include the panic payload, which can contain
/// bytes from the conversation being encoded or restored.
fn checkpoint_task_failure(action: &str, error: &tokio::task::JoinError) -> String {
    let cause = if error.is_panic() {
        "panicked"
    } else {
        "was cancelled"
    };
    format!(
        "{action} the checkpoint failed because task {} {cause}",
        error.id()
    )
}

/// Why [`read_host_run`] could not read a host's run. The host is left as it
/// was either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HostRunUnread {
    /// The host did not answer in time, or the connection failed: another
    /// try may read it.
    NotNow(String),
    /// The host's state cannot be read by this build, now or later.
    /// `reason` is for the log. Show the user [`Stopped::cause`].
    Unusable { reason: String, stopped: Stopped },
}

/// The run an agent host holds, for a Restart that has no runtime to take a
/// transcript from (R-BQ832): what the host's stored checkpoint says, brought
/// up to where its output stood at `info`.
///
/// This only reads. It sends no input and stores no checkpoint. Restart
/// can thus check for work before a refusal reconnects a live runtime.
/// An ordinary runtime started on the host would do both before
/// Restart had decided anything.
///
/// Output that waits for room in the record of unsent messages (R-PS4ZX) ends
/// the read: room comes only from sending, which never happens here, so
/// waiting for it would never finish. What was read up to there is returned.
///
/// An exit or lost input during the read can settle a prompt before
/// we reach the end of the journal. Its warning belongs below the new
/// separator too, where a subsequent load can repeat it (R-ACCKR).
/// Read the warning split from the restored run even when the load
/// had already failed at the checkpoint (R-BQ832).
///
/// `connection` must have read nothing yet, and `info` must be the newest
/// answer on it, so that an exit it reports is waited for. It is taken by
/// value and dropped on every path: nothing may hold a stream nobody reads
/// through the start that follows. Dropping it leaves the host running. The
/// whole read takes at most `limit`.
pub(crate) async fn read_host_run(
    mut connection: AgentConnection,
    info: &Info,
    kind: farhelm_proto::AgentKind,
    limit: Duration,
    user_ended: bool,
) -> Result<(CarriedRun, ClosingReading), HostRunUnread> {
    if info.checkpoint_seq == 0 {
        return Err(HostRunUnread::Unusable {
            reason: NO_CHECKPOINT.to_string(),
            stopped: Stopped::MissingCheckpoint,
        });
    }
    let read = async {
        let ReplayStart { mut core, seq, .. } = start_replay(&mut connection, info, kind).await?;
        let saved_conversation = core.conversation;
        core.prompt_warnings = Some(LossWarnings::default());
        core.reconcile(info);
        let mut interrupted_history = None;
        while !(core.deferred || core.caught_up_with(info)) {
            let event = connection
                .next_event()
                .await
                .map_err(|error| Ended::replay_failed(connection.socket(), error))?;
            if matches!(event, AgentEvent::Exited { .. }) && core.set_aside.is_some() {
                interrupted_history = Some(core.restart_transcript());
            }
            if let Some(ended) = apply_event(Some(&mut core), event, seq, now_ms(), user_ended) {
                if let Ended::Lost(reason, _) = ended {
                    tracing::warn!(socket = %connection.socket().display(), %reason,
                        "agent host replay failed");
                    return Err(Ended::Lost(READ_FAILED.into(), HISTORY_UNREADABLE));
                }
                return Err(ended);
            }
        }
        let mut run = core.finish_host_read(interrupted_history);
        run.saved_conversation = saved_conversation;
        // Deferred output can leave the exit event beyond our replay.
        // The host's own observation still settles whether consent is needed.
        let mut status = core.status();
        if let Some(exit) = info.child_exit {
            status.exit = Some(exit.into());
        }
        let reading = ClosingReading {
            unconfirmed: run.unconfirmed,
            status: DirectStatus {
                link: Link::Connected,
                core: Some(status),
                refused_before: false,
            },
        };
        Ok((run, reading))
    };
    match tokio::time::timeout(limit, read).await {
        Ok(Ok(run)) => Ok(run),
        Ok(Err(Ended::Unusable {
            reason, stopped, ..
        })) => Err(HostRunUnread::Unusable { reason, stopped }),
        Ok(Err(Ended::Lost(reason, _))) => Err(HostRunUnread::NotNow(reason)),
        Ok(Err(Ended::Refused(error))) => Err(HostRunUnread::NotNow(socket_dir_reason(&error))),
        // Only connecting can establish Gone. This read already has a
        // connection and at most knows that it lost it.
        Ok(Err(Ended::Gone | Ended::Closed)) => Err(HostRunUnread::NotNow(CONNECTION_LOST.into())),
        Err(error) => {
            tracing::warn!(socket = %connection.socket().display(), ?limit, %error,
                "agent host replay timed out");
            Err(HostRunUnread::NotNow(NO_ANSWER.into()))
        }
    }
}

/// The reason a host without any checkpoint is refused with. Every launch
/// starts its host with one, so such a host is not one Farhelm can read.
const NO_CHECKPOINT: &str = "it holds no checkpoint";

/// The startup probe must reject exactly the hosts the runtime cannot read.
/// An answering socket alone proves neither ownership nor replayability.
pub(crate) fn adoption_refusal(info: &Info, wanted: &HostTag) -> Option<(String, Stopped)> {
    tag_refusal(&info.tag, wanted).or_else(|| {
        (info.checkpoint_seq == 0).then(|| (NO_CHECKPOINT.to_string(), Stopped::MissingCheckpoint))
    })
}

/// Run one connection: adopt the host, then follow it.
async fn serve(
    shared: &Arc<Shared>,
    config: &RuntimeConfig,
    mut connection: AgentConnection,
    mut info: Info,
) -> Ended {
    // The host must be this session's agent, of this run or an earlier one.
    if let Some((reason, stopped)) = adoption_refusal(&info, &config.tag) {
        return Ended::Unusable {
            reason,
            stopped,
            run_id: None,
        };
    }
    // This host has answered, and nothing of what it holds past the published
    // core, if there is one, has been read. Said before anything can fail
    // (`SharedState::unread`).
    {
        let mut state = shared.state.lock().expect("direct agent state lock");
        state.unread = (state.core.as_ref()).is_none_or(|core| core.offset() < info.end);
    }
    #[cfg(any(test, feature = "test-seams"))]
    if let Some(gate) = &config.adoption_gate {
        gate().await;
    }
    // Pin the agent's process, the host's child, before anything else
    // happens on this connection, so that by the time this adoption reports
    // the runtime connected the root Stop, Restart and Delete sweep from is
    // this host's child (`DirectAgentHandle::pinned_child_root`, R-KQHJK).
    // Before `Read` no stream record can precede a reply and this connection
    // has sent no input, so the `Info`s go through the connection's own
    // request path with nothing to hand on (one record there would be
    // malformed and end the connection, as at the connect's own `Info`).
    // A host that says its child runs while the child cannot be read is
    // not adopted: without a root, a Stop on a launch with no scope could
    // report the agent stopped while its unmarked tree runs on, so this
    // connection is given up and the next one tries again, the link
    // unavailable meanwhile, as a terminal host's adoption does
    // (`Unavailability::ChildUnpinned`).
    //
    // Even a core caught up to the first answer can fall behind during
    // the pin.
    let failed_pin = |ended| {
        doubt_output(shared);
        ended
    };
    let (child, newest) = match pin_child(&mut connection).await {
        Ok((Child::Running(root), newest)) => (Some(root), newest),
        Ok((Child::Reaped, newest)) => (None, newest),
        Ok((Child::Unpinned, info)) => {
            return failed_pin(Ended::Lost(
                format!(
                    "Farhelm could not check whether the agent (process {}) is still running",
                    info.child_pid
                ),
                "Farhelm couldn't verify whether the agent is still running.",
            ));
        }
        Err(error) => return failed_pin(Ended::request_failed(&error)),
    };
    // The pin asked again, still before `Read`, and only its newest answer
    // may settle the record (`Core::reconcile`): the connection counts the
    // input that answer reports written or discarded as settled, so nothing
    // asks again for a message an older one left pending (R-650Q4). A child
    // reaped since the first answer is an exit to wait for before the
    // protocol begins (`Core::caught_up_with`).
    info = Info {
        child_exit: info.child_exit.or(newest.child_exit),
        ..newest
    };
    // This write may land after `close()`, which only marks the runtime
    // closed: a caller that read the pin after closing (Restart) can miss
    // it. That is harmless, because an agent host has one child for life, so
    // a later pin names the same child or, once it was reaped, none. And
    // Restart never reads a pin this first write could still be missing
    // from: it reads the pin only after `direct_restart_may_stop` (in
    // `service::core::direct_agents`) has refused a runtime that has not
    // adopted its host, unless its agent is known to have exited, both when
    // Restart decides and again in the check it closes the runtime under
    // (`restart_may_close`, through `close_if`). A change to those checks
    // must keep this. A failed create's rollback waits for this adoption
    // before it closes the runtime (`LaunchedHost::child_to_sweep`).
    {
        let mut state = shared.state.lock().expect("direct agent state lock");
        // Output may have come since the first answer.
        state.unread |= (state.core.as_ref()).is_none_or(|core| core.offset() < info.end);
        state.child = child;
        // The tag above names this session, so the process serving this
        // connection is the session's host: what a teardown that can no
        // longer reach it over the protocol may signal (R-FYA95).
        state.host = connection.peer();
    }
    let ReplayStart {
        mut core,
        seq,
        offset,
    } = match start_replay(&mut connection, &info, config.kind).await {
        Ok(started) => started,
        Err(ended) => return ended,
    };
    // An opening found later in the journal is still speculative.
    // Its first checkpoint, below, will own the withdrawal instead.
    let restored_unconfirmed = core.unconfirmed;
    // Only a starting supervisor's runtime, and only until the host has
    // stored a checkpoint this runtime took. After that the stored
    // checkpoint already holds what the clear settled, and anything the run
    // latched since, so a reconnect keeps it as saved. Before that the
    // stored checkpoint is still the earlier supervisor's: a reconnect in
    // that window (the connection lost within the first checkpoint
    // interval) restores the latch the first adoption cleared, so the clear
    // is repeated. Repeating it loses nothing this run latched, since a
    // switch after the stored checkpoint is in the tail replayed after it.
    let first_after_supervisor_start = config.after_supervisor_start
        && !shared
            .state
            .lock()
            .expect("direct agent state lock")
            .checkpoint_stored;
    #[cfg(any(test, feature = "test-seams"))]
    {
        core.wire_tap = config.wire_tap.clone();
    }
    let mut last_seq = seq;
    if first_after_supervisor_start {
        core.after_supervisor_restart();
    }
    core.reconcile(&info);
    // Compare against the checkpoint before the tail can move a
    // prompt out of the queue. Keep the old evidence until installation
    // in case this attempt loses the connection too.
    {
        let state = shared.state.lock().expect("direct agent state lock");
        if let Some(old) = state.core.as_ref() {
            core.warn_about_lost_input(old);
        } else if state.followed {
            // Only a reopen can have lost input on this host. A failed
            // replacement's fallback belongs to the earlier launch.
            core.recover_input(state.recovery.unsaved.clone());
        }
    }
    // Replay the tail into this core while the link reads connecting and
    // the core is nobody's but this task's (`Core::caught_up_with`,
    // R-K32D7). Nothing is sent to the host meanwhile. A core that defers
    // the output stops here too: the messages it waits on go out only from
    // the live loop (module docs, "Deferring the agent's output"), and
    // what it stops at is output no earlier core processed either, since
    // one stopped at the same byte with the same messages unsent.
    // A stop can still save recovered prompts. Finish replay to
    // the ordinary installation boundary first. Saving the old
    // core could overwrite a checkpoint whose reply was lost.
    let save_on_close =
        |core: &Core| shared.stop_deadline.borrow().is_some() && core.needs_stop_checkpoint();
    let interrupted = loop {
        if core.deferred || core.caught_up_with(&info) {
            break None;
        }
        tokio::select! {
            event = connection.next_event() => {
                let event = match event {
                    Ok(event) => event,
                    Err(error) => break Some(Ended::request_failed(&error)),
                };
                let user_ended = {
                    let state = shared.state.lock().expect("direct agent state lock");
                    state.stopping || state.user_ended
                };
                if let Some(ended) = apply_event(Some(&mut core), event, last_seq, now_ms(), user_ended) {
                    break Some(ended);
                }
            }
            () = shared.wake.notified() => {}
        }
        if is_closed(shared) && !save_on_close(&core) {
            break Some(Ended::Closed);
        }
    };
    let (closing, began) = {
        let mut state = shared.state.lock().expect("direct agent state lock");
        let interrupted = interrupted
            .or_else(|| (state.closed && !save_on_close(&core)).then_some(Ended::Closed));
        if let Some(ended) = interrupted {
            // Nothing else ever sees this core. If the host is gone at the
            // next connect, only this memory can stop Restart from going
            // back to an older conversation. Bulk Replace also needs to
            // know whether we missed any output (R-05KGH).
            state.last_named.observe(&core);
            state.unread &= core.leaves_unread();
            return ended;
        }
        // Viewers of the replaced core may have seen events the replay
        // repeated: end them; they attach again from this core's snapshot,
        // which holds every event the replay made, so none is sent live.
        let (viewers, _) = broadcast::channel(VIEWER_BACKLOG);
        state.viewers = viewers;
        // Settle saved requests before the first snapshot or input. Only
        // a published core can drain the write-ahead record, so follow
        // retries if we couldn't finish replay or there's no room yet.
        let began =
            !state.closed && !core.deferred && core.caught_up_with(&info) && core.begin(now_ms());
        core.take_fresh();
        core.take_reset_viewers();
        state.recovery = Recovery::default();
        // A complete replay can put us back in the old conversation.
        // A core installed with deferred output hasn't settled that yet.
        if !core.leaves_unread() {
            state.last_named.pending_clear = None;
        }
        state.core = Some(core);
        // Under the same hold, so no input made over the replaced core can
        // reach this one ([`CoreInstall`]).
        state.install.0 += 1;
        state.followed = true;
        state.unread = false;
        (state.closed, began)
    };
    // Only the installed core may replace this host's checkpoint. Before
    // installation there can still be a core from a different connection
    // in SharedState. Every close of the live connection comes back here,
    // including one noticed while a request was reading output.
    let ended = if closing {
        // Installed for the save alone. Never offer this connection
        // to viewers or start the protocol on it.
        Ended::Closed
    } else {
        // The checkpoint can outlive a supervisor that died between
        // its acceptance and the database write. Do this before marking
        // the link connected, while no snapshot can reach a viewer.
        if restored_unconfirmed && let Err(ended) = withdraw_capture(shared).await {
            return ended;
        }
        publish_status(shared, true);
        follow(
            shared,
            config,
            &mut connection,
            &info,
            offset,
            &mut last_seq,
            began,
        )
        .await
    };
    if !matches!(ended, Ended::Closed) || shared.stop_deadline.borrow().is_none() {
        return ended;
    }
    // A checkpoint can hold unassigned intents. The next supervisor
    // assigns their positions before sending. Running flush here
    // would also try to hand the input over after the close.
    if with_core(shared, |core| core.needs_stop_checkpoint()) == Some(true)
        && publish_checkpoint(shared, &mut connection, &mut last_seq)
            .await
            .is_err()
    {
        tracing::warn!(socket = %config.socket.display(), "could not save outstanding agent input before exit");
    }
    ended
}

/// Drive an adopted host until the connection ends. Keep the connection
/// with the caller for the final checkpoint on an orderly stop. A false
/// `began` means adoption left the start step to this loop, even for an
/// open conversation if a saved request still needs an answer.
async fn follow(
    shared: &Shared,
    config: &RuntimeConfig,
    connection: &mut AgentConnection,
    info: &Info,
    offset: u64,
    last_seq: &mut u64,
    mut began: bool,
) -> Ended {
    // The drain may have taken a wake meant for the loop (input, a close):
    // the loop's first round looks at everything anyway.

    let mut checkpointed_at = tokio::time::Instant::now();
    let mut checkpointed_offset = offset;
    let mut poll = tokio::time::interval(INHERITED_POLL);
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        if is_closed(shared) {
            return Ended::Closed;
        }
        // A deferred adoption must read the rest of the tail before
        // starting the protocol or cancelling a saved request.
        if !began {
            // Acknowledgements that make room come back here.
            began = match retry_begin(shared, info) {
                Ok(done) => done,
                Err(ended) => return ended,
            };
        }
        if began {
            // A restored request can already be overdue. Check before
            // the first handoff and on every round, even with busy stdout.
            let mut state = shared.state.lock().expect("direct agent state lock");
            if state.closed {
                return Ended::Closed;
            }
            if let Some(core) = &mut state.core {
                core.settle_driver_deadline(now_ms());
            }
        }
        let flushed = match flush(shared, connection, last_seq).await {
            Ok(flushed) => flushed,
            Err(ended) => return ended,
        };
        if with_core(shared, |core| core.deferral_can_end()) == Some(true) {
            match resume_deferred_output(shared, config, connection, last_seq).await {
                Ok(at) => {
                    checkpointed_at = tokio::time::Instant::now();
                    checkpointed_offset = at;
                }
                Err(ended) => return ended,
            }
            refresh(shared);
            continue;
        }
        let due = with_core(shared, |core| {
            core.dirty()
                && (checkpointed_at.elapsed() >= config.checkpoint_interval
                    || core.offset().saturating_sub(checkpointed_offset) >= CHECKPOINT_OUTPUT)
        });
        if due == Some(true) {
            match publish_checkpoint(shared, connection, last_seq).await {
                Ok((_, at)) => {
                    checkpointed_at = tokio::time::Instant::now();
                    checkpointed_offset = at;
                }
                Err(ended) => return ended,
            }
        }
        // Pending input this connection hears no acknowledgement for is
        // settled by asking `Info`: inherited intents, and whether the
        // host's earlier input is written, which must be known before the
        // first send (module docs of `hosts::agent_client`).
        let ask_info = !connection.input_drained()
            && with_core(shared, |core| core.has_inherited() || core.has_unsent()) == Some(true);
        let wake_after = with_core(shared, |core| {
            let now = now_ms();
            core.settle_closed_output(now);
            core.settle_lost_input(now);
            core.wake_after(now, began)
        })
        .flatten();
        // A request above (an `Input`'s write, a checkpoint) hands the
        // events that arrive meanwhile to the core, the acknowledgement
        // that frees the connection's one `Input` slot among them. That
        // acknowledgement is then no event for the `select!` below, and
        // with nothing else coming (an idle agent, or deferred output whose
        // stream the host has finished sending) the next message would
        // wait for the checkpoint timer: one message per interval for an
        // agent draining a deferred record. So a free slot with a message
        // waiting goes round again at once. Not after a refused `Input`,
        // which would only be refused again.
        let send_now = flushed != Flushed::Refused
            && connection.may_send_input()
            && with_core(shared, |core| core.waits_to_send()) == Some(true);
        // The same goes for a checkpoint that output read during a request
        // above made urgent: a switch is held back from viewers,
        // attaches and Restart until a checkpoint holding it is accepted
        // (R-BWGME), and nothing else may come to wake the loop for up to a
        // checkpoint interval. `flush` takes the request on the next round,
        // so this goes round once per request, not forever.
        let checkpoint_now = with_core(shared, |core| core.wants_checkpoint_now()) == Some(true);
        refresh(shared);
        tokio::select! {
            () = std::future::ready(()), if send_now || checkpoint_now => {}
            event = connection.next_event() => {
                let event = match event {
                    Ok(event) => event,
                    Err(error) => return Ended::request_failed(&error),
                };
                if let Some(ended) = on_event(shared, event, *last_seq) {
                    return ended;
                }
                refresh(shared);
            }
            () = shared.wake.notified() => {}
            _ = poll.tick(), if ask_info => {
                let mut feed = Feed::new(shared, *last_seq);
                let info = connection.info(&mut |event| feed.take(event)).await;
                if let Err(ended) = feed.finish_poll(info) {
                    return ended;
                }
                refresh(shared);
            }
            () = tokio::time::sleep(config.checkpoint_interval) => {}
            // A silent agent may never produce another host event.
            () = tokio::time::sleep(wake_after.unwrap_or_default()), if wake_after.is_some() => {}
        }
    }
}

/// Retry the start step after catch-up, under the lock Restart takes
/// to close this run. Settling a saved request can put a held prompt
/// in the transcript Restart carries, even before any host handoff.
/// The loop's earlier close check can't exclude that race (R-650Q4).
fn retry_begin(shared: &Shared, info: &Info) -> Result<bool, Ended> {
    let began = {
        let mut state = shared.state.lock().expect("direct agent state lock");
        if state.closed {
            return Err(Ended::Closed);
        }
        let Some(core) = &mut state.core else {
            return Ok(false);
        };
        if !core.caught_up_with(info) {
            return Ok(false);
        }
        core.begin(now_ms())
    };
    refresh(shared);
    Ok(began)
}

fn with_core<T>(shared: &Shared, f: impl FnOnce(&mut Core) -> T) -> Option<T> {
    let mut state = shared.state.lock().expect("direct agent state lock");
    state.core.as_mut().map(f)
}

/// Feeds the events a request hands over while it waits for its reply
/// (`hosts::agent_client`, "Records reach the owner while it waits for a
/// reply") to the core, as [`on_event`] does for the ones `serve` takes
/// itself, and keeps the first way they end the connection for the caller
/// to act on once the request returns.
struct Feed<'a> {
    shared: &'a Shared,
    last_seq: u64,
    ended: Option<Ended>,
    fed: bool,
}

impl<'a> Feed<'a> {
    fn new(shared: &'a Shared, last_seq: u64) -> Self {
        Self {
            shared,
            last_seq,
            ended: None,
            fed: false,
        }
    }

    /// Once closed, keep accounting for unread output. A request may
    /// see the close on an acknowledgement and only then deliver output
    /// before it returns. A marked Replace needs that evidence too.
    fn take(&mut self, event: AgentEvent) {
        if matches!(self.ended, None | Some(Ended::Closed)) {
            self.fed = true;
            self.ended = on_event(self.shared, event, self.last_seq);
        }
    }

    /// An acknowledgement can see a close before the poll's reply
    /// reports more output. Preserve that evidence for bulk Replace
    /// without settling inputs in a transcript Restart may have copied.
    fn finish_poll(self, reply: Result<Info, ClientError>) -> Result<(), Ended> {
        let shared = self.shared;
        let events = self.finish();
        let info = match reply {
            Ok(info) => info,
            Err(error) => {
                events?;
                return Err(Ended::request_failed(&error));
            }
        };
        let mut state = shared.state.lock().expect("direct agent state lock");
        if state.closed || events.is_err() {
            state.unread |= state
                .core
                .as_ref()
                .is_none_or(|core| core.offset() < info.end);
            return events.and(Err(Ended::Closed));
        }
        if let Some(core) = &mut state.core {
            core.settle_inherited(&info);
        }
        Ok(())
    }

    /// After the request: publish what the events changed, or say how the
    /// connection ended.
    fn finish(self) -> Result<(), Ended> {
        if let Some(ended) = self.ended {
            return Err(ended);
        }
        if self.fed {
            refresh(self.shared);
        }
        Ok(())
    }
}

/// A close freezes the run Restart is copying. A late reply must
/// never release a waiting prompt into that transcript. Keep track of
/// any unread output even after ignoring the reply (R-M429Y).
fn on_event(shared: &Shared, event: AgentEvent, last_seq: u64) -> Option<Ended> {
    let now = now_ms();
    let mut state = shared.state.lock().expect("direct agent state lock");
    if state.closed {
        state.unread |= matches!(event, AgentEvent::Output { .. } | AgentEvent::Gap { .. });
        return Some(Ended::Closed);
    }
    // Only a live host event can name a new conversation in an
    // installed core. Replay into a replacement core is fenced by the
    // installation itself. One output frame can hold several steps.
    let previous = state.core.as_ref().map(|core| core.conversation);
    let user_ended = state.stopping || state.user_ended;
    let ended = apply_event(state.core.as_mut(), event, last_seq, now, user_ended);
    if previous != state.core.as_ref().map(|core| core.conversation) {
        state.install.0 += 1;
    }
    ended
}

/// Feed one host event to `core`: the runtime's, or one `serve` is still
/// replaying the tail into before it installs it. Returns how the
/// connection ends, if it does; a checkpoint this connection did not write
/// ends it whether or not there is a core.
fn apply_event(
    core: Option<&mut Core>,
    event: AgentEvent,
    last_seq: u64,
    now: u64,
    user_ended: bool,
) -> Option<Ended> {
    // A checkpoint record is judged with or without a core: it is the
    // host's word on which checkpoint this stream continues.
    if let AgentEvent::Checkpoint { seq, .. } = event {
        return (seq != last_seq).then(|| {
            Ended::Lost(
                "the agent process replaced its checkpoint with one this connection did not write"
                    .to_string(),
                "The saved conversation changed while Farhelm was reading it.",
            )
        });
    }
    let core = core?;
    match event {
        // Judged above.
        AgentEvent::Checkpoint { .. } => {}
        AgentEvent::Output {
            offset,
            stream,
            data,
        } => core.on_output(offset, stream, &data, now),
        AgentEvent::Gap { from, to } => core.on_gap(from, to, now),
        AgentEvent::Exited { exit, .. } => core.on_exited(exit, now, user_ended),
        AgentEvent::StreamClosed { stream, .. } => core.on_stream_closed(stream, now),
        AgentEvent::InputAcknowledged { end, outcome } => core.acknowledged(end, outcome),
    }
    None
}

/// Checkpoint when new messages were given positions or the user changed
/// state, including a retraction alone (R-QNCX4). Then send the next message
/// if the connection may send one (one `Input` unacknowledged at a time,
/// R-2EFTN's recipe, which `hosts::agent_client` documents).
/// The checkpoint's acceptance is awaited
/// before any `Input` goes out, never pipelined ahead of it: a rejected
/// checkpoint would leave input accepted that no stored checkpoint records
/// (`crates/agent-host/CONTRACT.md`, R-P9XSW). Says what it did with the
/// `Input` slot ([`Flushed`]).
async fn flush(
    shared: &Shared,
    connection: &mut AgentConnection,
    last_seq: &mut u64,
) -> Result<Flushed, Ended> {
    let next = connection.next_input_position();
    let must = with_core(shared, |core| {
        let assigned = core.assign(next);
        core.take_urgent() || assigned
    });
    if must == Some(true) {
        publish_checkpoint(shared, connection, last_seq).await?;
    }
    if !connection.may_send_input() {
        // An acknowledgement, or an `Info` showing the host's earlier input
        // written, makes way; `serve` comes back here after each.
        return Ok(Flushed::Done);
    }
    let Some((start, bytes)) = take_input(shared, connection.next_input_position())? else {
        return Ok(Flushed::Done);
    };
    let mut feed = Feed::new(shared, *last_seq);
    // A reply can arrive during the checkpoint wait. Observing the
    // driver's intent before that wait would put the next message ahead
    // of such a reply even though the host hadn't seen it yet.
    #[cfg(any(test, feature = "test-seams"))]
    with_core(shared, |core| {
        if let Some(tap) = &core.wire_tap {
            tap(
                DirectWireDirection::ToAgent,
                bytes.strip_suffix(b"\n").unwrap_or(&bytes),
            );
        }
    });
    let sent = connection
        .send_input(&bytes, &mut |event| feed.take(event))
        .await;
    finish_input(feed, start, &sent)?;
    match sent {
        Ok(_) => Ok(Flushed::Done),
        // Refused before anything was sent, and the connection is still
        // usable: reconnecting would only meet the same refusal. It is a
        // bug here (messages are bounded well below the host's limit, and
        // the recipe was checked above), so it is logged; a message the
        // host can never take is dropped with a notice rather than retried
        // forever.
        Err(ClientError::InvalidRequest(what)) => {
            tracing::error!(
                start,
                len = bytes.len(),
                what,
                "the agent host client refused an input"
            );
            Ok(Flushed::Refused)
        }
        Err(error) => Err(Ended::request_failed(&error)),
    }
}

/// Whether every file named by a prompt message still passes `valid`. The
/// agent opens the files of all the prompts in the message, so one prompt
/// whose contents the driver can't show, or whose files changed, holds the
/// whole message back. The bytes are already on record and can't be split.
fn files_stand(
    intent: &Intent,
    driver: &dyn DirectAgentDriver,
    valid: impl Fn(&[String]) -> bool,
) -> bool {
    intent.prompt_id.is_some()
        && intent.prompts().all(|id| {
            driver
                .pending_prompt(id)
                .is_some_and(|prompt| valid(&prompt.attachments))
        })
}

/// Restart closes under this lock too. It must see either a message
/// that can never go out or a handoff that may already have succeeded.
fn take_input(shared: &Shared, next: u64) -> Result<Option<(u64, Vec<u8>)>, Ended> {
    let mut state = shared.state.lock().expect("direct agent state lock");
    if state.closed {
        return Err(Ended::Closed);
    }
    let Some(core) = &mut state.core else {
        return Ok(None);
    };
    // The host may already have recorded the unsubscribe and first
    // prompt when the supervisor dies. An adopter must finish the
    // capture withdrawal before either write can reach the agent.
    if core.withdraw_capture {
        return Ok(None);
    }
    // A slow checkpoint can span the remaining deadline. Give the
    // next round of the host loop a chance to settle it before taking
    // the bytes, even if the driver was still waiting before the save.
    if core
        .intents
        .iter()
        .find(|i| i.delivery.candidate_start().is_some())
        .is_some_and(|i| i.kind == OutboundKind::Compact)
        && core.driver_deadline_ms().is_some_and(|at| at <= now_ms())
    {
        return Ok(None);
    }
    let Some((start, intent)) = core
        .intents
        .iter_mut()
        .find_map(|intent| Some((intent.delivery.candidate_start()?, intent)))
    else {
        return Ok(None);
    };
    if start != next {
        return Err(Ended::Lost(
            format!("the next input would start at {next}, not at {start}"),
            "Farhelm couldn't verify what the agent received.",
        ));
    }
    // The check on receipt may predate a long wait in the queue or
    // even a supervisor restart. Recheck the driver's original paths
    // before the handoff, never paths from transcript or agent output.
    if let Some(session) = &shared.upload_session
        && intent.kind == OutboundKind::Prompt
        && !files_stand(intent, core.driver.as_ref(), |files| {
            shared.valid_uploads(session, files)
        })
    {
        core.refused_input(start, now_ms());
        core.notice(NoticeKind::Warning, UPLOAD_REFUSAL.to_string());
        drop(state);
        refresh(shared);
        return Ok(None);
    }
    intent.delivery = Delivery::Handing { start };
    Ok(Some((start, intent.bytes.clone())))
}

/// A local refusal proves nothing went out, even if an event ended
/// this connection. Settle it before returning that event. Once Restart
/// has closed the run, preserve the uncertainty it may already have copied.
fn finish_input(feed: Feed<'_>, start: u64, sent: &Result<u64, ClientError>) -> Result<(), Ended> {
    {
        let mut state = feed.shared.state.lock().expect("direct agent state lock");
        if state.closed {
            return Err(Ended::Closed);
        }
        if let Some(core) = &mut state.core {
            match sent {
                Ok(_) => core.mark_sent(start),
                Err(ClientError::InvalidRequest(_)) => core.refused_input(start, now_ms()),
                // A transport error leaves delivery for adoption to resolve.
                Err(_) => {}
            }
        }
    }
    feed.finish()
}

/// How one [`flush`] ended, which tells `serve` whether flushing again
/// without waiting for an event can do anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flushed {
    /// An `Input` went out, or none could (the slot was taken, or nothing
    /// waited). Either way a free slot with a message waiting is worth
    /// another flush at once: a sent `Input`'s acknowledgement may already
    /// have arrived while it was written.
    Done,
    /// The client refused the next `Input` before sending it, which no
    /// retry changes (a bug, logged where it happens).
    Refused,
}

/// Stop reporting the previous ID before taking the capture claim.
/// A ticker holding the claim can still save that ID, but will finish
/// before our withdrawal. One waiting for it re-reads this watch. No
/// runtime state lock is held across the claim or the database write.
async fn withdraw_capture(shared: &Shared) -> Result<(), Ended> {
    if with_core(shared, |core| {
        if core.withdraw_capture {
            shared.status.send_if_modified(|status| {
                status
                    .core
                    .as_mut()
                    .and_then(|old| old.conversation.take())
                    .is_some()
            });
        }
        core.withdraw_capture
    }) != Some(true)
    {
        return Ok(());
    }
    if let Some(capture) = &shared.capture {
        capture
            .withdraw(|| is_closed(shared))
            .await
            .map_err(|error| {
                Ended::Lost(
                    format!("could not withdraw the previous conversation: {error:#}"),
                    "Farhelm couldn't finish switching conversations.",
                )
            })?;
    }
    with_core(shared, |core| core.withdraw_capture = false);
    Ok(())
}

/// A checkpoint reply can arrive after the next opening. Only the
/// checkpoint holding the switch authorizes withdrawal of its old
/// capture. If the database write fails, leave the publication barrier
/// in place. Adoption will retry it from the host's checkpoint.
async fn accept_checkpoint(
    shared: &Shared,
    mark: u64,
    saved: Option<DirectAgentOutput>,
) -> Result<(), Ended> {
    // Output fed during the request can open a later root.
    // Only release the switch covered by this acknowledgement.
    if with_core(shared, |core| {
        core.unsaved_opening.is_some_and(|seq| seq < mark)
    }) == Some(true)
        && !is_closed(shared)
        && let Err(ended) = withdraw_capture(shared).await
        && !is_closed(shared)
    {
        return Err(ended);
    }
    // Close can also win while withdrawal waits for the capture
    // lock. No viewer can attach then. Adoption owes the withdrawal,
    // but this host already saved the input and needs no retry.
    with_core(shared, |core| core.checkpoint_accepted(mark, saved));
    shared
        .state
        .lock()
        .expect("direct agent state lock")
        .checkpoint_stored = true;
    Ok(())
}

/// Checkpoint the core as it is now, encoding on the blocking pool, and wait
/// for the host to accept it. Return the journal position for reconnect
/// and the processed position for checkpoint cadence. They differ while
/// a private reply is split across reads.
async fn publish_checkpoint(
    shared: &Shared,
    connection: &mut AgentConnection,
    last_seq: &mut u64,
) -> Result<(u64, u64), Ended> {
    let Some((offset, processed, body, mark, saved)) = with_core(shared, |core| {
        (
            core.checkpoint_offset(),
            core.offset(),
            core.checkpoint_body(),
            core.input_mark(),
            core.prompt_acknowledgement(),
        )
    }) else {
        return Ok((0, 0));
    };
    let blob = tokio::task::spawn_blocking(move || checkpoint::encode(body))
        .await
        .map_err(|join| {
            Ended::Lost(
                checkpoint_task_failure("encoding", &join),
                "Farhelm couldn't save the conversation.",
            )
        })?;
    let mut feed = Feed::new(shared, *last_seq);
    let reply = connection
        .checkpoint(offset, blob, &mut |event| feed.take(event))
        .await;
    // Output after close belongs to the next supervisor's replay. It
    // cannot undo a checkpoint the host accepted while we ignored it.
    // Record that acceptance before deciding whether any newer input
    // needs one last save.
    if !matches!(feed.ended, Some(Ended::Closed)) {
        feed.finish()?;
    }
    match reply {
        Ok(CheckpointReply::Accepted { seq, .. }) => {
            *last_seq = seq;
            accept_checkpoint(shared, mark, saved).await?;
            Ok((offset, processed))
        }
        Ok(CheckpointReply::Rejected { reason, .. }) => Err(Ended::Lost(
            format!("the agent process rejected a checkpoint: {reason:?}"),
            "Farhelm couldn't save the conversation.",
        )),
        // A blob over the host's limit, refused before it was sent: a bug,
        // since the encoder keeps every checkpoint within its budget. A
        // reconnect would build the same blob, so the runtime stops trying
        // and says why; nothing more is sent without a checkpoint.
        Err(ClientError::InvalidRequest(what)) => {
            tracing::error!(offset, what, "the agent host client refused a checkpoint");
            Err(Ended::Unusable {
                reason: format!("Farhelm could not checkpoint the agent (a bug: {what})"),
                stopped: Stopped::SaveFailed,
                run_id: shared.status.borrow().run_id(),
            })
        }
        Err(error) => Err(Ended::request_failed(&error)),
    }
}

/// Read the agent's deferred output again (module docs, "Deferring the
/// agent's output"), keeping the core. Returns the processed position for
/// checkpoint cadence. The stream can start earlier to replay an unfinished
/// private reply.
///
/// The host serves one stream per connection and starts a stream at a
/// checkpoint's offset with that checkpoint, the gap if output after it
/// was trimmed, and the rest (agent host R-00SKY, R-7ZG3F). So this stores
/// a checkpoint at [`Core::checkpoint_offset`], connects again (which takes the
/// host over and ends the old connection), and reads from there; the
/// stream's leading checkpoint record is the one just stored, which
/// [`on_event`] passes over by its sequence number. Input the old
/// connection had in flight is settled from the new connection's `Info`
/// ([`Core::reconcile`]), as on any adoption; the new connection sends
/// only once that `Info` shows the host's earlier input written.
///
/// Anything but the same host still holding that checkpoint ends the
/// connection as lost, so the task adopts the host afresh from whatever it
/// holds: the stored checkpoint is this core's own state, so that reaches
/// the same place the slow way.
async fn resume_deferred_output(
    shared: &Shared,
    config: &RuntimeConfig,
    connection: &mut AgentConnection,
    last_seq: &mut u64,
) -> Result<u64, Ended> {
    let (at, processed) = publish_checkpoint(shared, connection, last_seq).await?;
    // The new connection is held to what every contact is (module docs,
    // "Deferring the agent's output"): a closed runtime makes none, and the
    // socket directory is checked first. Both end the connection the way
    // `run` already handles, after the checkpoint above is stored.
    if is_closed(shared) {
        return Err(Ended::Closed);
    }
    if let Err(refused) = crate::hosts::check_agent_socket(&config.socket) {
        return Err(Ended::Refused(refused));
    }
    let (mut resumed, info) =
        match AgentConnection::connect_with(&config.socket, config.deadlines).await {
            Ok(pair) => pair,
            Err(ConnectError::Gone(_)) => return Err(Ended::Gone),
            Err(error) => return Err(Ended::connect_failed(&error)),
        };
    if tag_refusal(&info.tag, &config.tag).is_some()
        || info.checkpoint_seq != *last_seq
        || info.checkpoint_offset != at
    {
        return Err(Ended::Lost(
            "the agent process's checkpoint changed while the agent's output was deferred"
                .to_string(),
            "The saved conversation changed while Farhelm was catching up.",
        ));
    }
    resumed
        .start_read(at)
        .await
        .map_err(|error| Ended::request_failed(&error))?;
    with_core(shared, |core| {
        core.reconcile(&info);
        core.resume_output();
    });
    *connection = resumed;
    Ok(processed)
}

#[cfg(test)]
pub(crate) mod tests;
