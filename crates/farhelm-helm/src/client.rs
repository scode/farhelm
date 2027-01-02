//! The helm's client half of the supervisor protocol.
//!
//! One connection per supervisor, multiplexing concurrent requests
//! (correlated by `req_id`) and terminal, file and raw TCP streams
//! (routed by data-channel id). The transport is opaque: a unix socket
//! for the local host, an ssh exec channel for a remote one — handed in
//! as a reader/writer pair so this code cannot tell the difference,
//! which is the transport-blindness of `crates/farhelm-helm/src/client/CONTRACT.md` made structural.

mod downloads;
mod tcp_relays;
pub use downloads::DownloadGuard;
pub use tcp_relays::TcpTunnelAccepted;

use anyhow::bail;
use farhelm_proto::io::{
    FrameReader, FrameWriter, ProgressWrite, handshake, handshake_as_helm, parse_control,
    write_frame_before_stall,
};
use farhelm_proto::session_requests::BrowseDirectoryReply;
use farhelm_proto::{
    ControlMsg, CredentialFileSlot, ErrorKind, Frame, FrameKind, HelmHello, HelmOwnerRefusal,
    SecretText, SessionInfo, StreamKind, TabInfo, TerminalSelector, UPLOAD_CHUNK_BYTES,
    UPLOAD_WINDOW_BYTES,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::{Mutex, OwnedSemaphorePermit, Semaphore, mpsc, oneshot, watch};
use tokio::time::Instant;
use tracing::warn;

/// Depth of an attachment's [`TermEvent`] queue, counted in events.
///
/// The helm's half of PLAN_M2_5.md's bounded-queue work, and the hop with
/// the unusual rule: a full queue here DETACHES that terminal instead of
/// backpressuring, because every terminal on this connection shares one
/// multiplexed reader (see [`SupervisorClient::dispatch`]).
///
/// A grid stream is bounded by bytes ([`TERM_QUEUE_BYTES`]), not by this:
/// its catch-up is the whole scrollback (about 3,000 messages of about
/// 32 KiB for 12,000 lines of truecolor output, measured while building the
/// supervisor's sender), most of its live messages are a few hundred bytes,
/// and what can still arrive after the helm pauses it ([`GRID_PAUSE_BYTES`])
/// is counted in frames: the supervisor's writer queue alone holds 64, and a
/// link's buffers more. A bound of a few hundred events would end an
/// attachment whose client is still reading on those frames rather than on
/// their bytes. This limit only bounds the per-event overhead (a few dozen
/// bytes each) of a queue whose payload the byte budget already bounds.
///
/// Item ordering matters as much as the numbers: the supervisor enqueues
/// `Attached` BEFORE it starts sending the catch-up, so `attach()` returns
/// and the consumer starts draining while the catch-up is still being
/// written; without that, no queue depth would be safe, because nothing is
/// allowed to read until the reply lands.
const GRID_EVENT_QUEUE: usize = 4096;

/// Most payload bytes one attached terminal's event queue may hold before
/// the terminal is detached as stalled, like a full event queue: 16 MiB.
///
/// It is an attachment's memory bound. A grid stream's frames can be up to
/// `farhelm_proto::grid::GRID_MAX_MESSAGE` (1 MiB) and its event bound
/// ([`GRID_EVENT_QUEUE`]) only limits per-event overhead, so without this a
/// queue of large rows could hold gigabytes. The figure is sized against the
/// helm's own flow control: the helm pauses a stream at [`GRID_PAUSE_BYTES`]
/// (2 MiB), and the 14 MiB above that mark hold what was already on its way
/// when the pause was decided (about 2 MiB of full supervisor writer queue
/// locally, about 6 MiB over ssh) more than twice over. [`GRID_PAUSE_BYTES`]
/// names the one extreme it does not cover.
const TERM_QUEUE_BYTES: usize = 16 * 1024 * 1024;

/// How full an attachment's queue may get before the helm asks the
/// supervisor to stop sending (`ControlMsg::PauseOutput`): 2 MiB, or 512
/// events, whichever comes first.
///
/// # Why the helm pauses grid streams
///
/// The grid client sends no pause or resume: it applies each message as it
/// arrives, so its backlog is never in the client but here, in this queue,
/// while the socket to the client drains. Without
/// a pause from this end the supervisor's sender would never see its writer
/// queue fill (this side reads the connection without waiting on any one
/// terminal), and a client slower than the supervisor's link, at a large
/// catch-up or a flood, would overflow the queue and be detached as stalled.
/// A paused grid stream sends nothing, history included, until the resume,
/// then the history lines it owes (or a history reset) and one screen update
/// from where the viewer is, so pausing costs screen frames, never output
/// (`farhelm_proto::grid`, "Flow control").
///
/// # The marks, and the slowest client that is not detached
///
/// The supervisor ends an attachment that stays paused past its stall
/// timeout (60 s), counted from the pause, whoever sent it. That is what
/// ends a client which stopped reading, and it is also the floor below
/// which a client that reads is ended: after the pause it must drain the
/// queue from its peak to the resume mark within the timeout. The peak is
/// the pause mark plus what was already on its way when the pause was
/// decided: up to the supervisor's writer queue (64 frames, about 2 MiB at
/// its sender's 32 KiB packing), what the link holds (a unix socket's buffer
/// of a few hundred KiB locally; over ssh, its channel window and socket
/// buffers, a few MiB more), and the sender's 8 ms cycles while the pause
/// crosses. With the resume mark 512 KiB below the pause mark, the client
/// must drain 512 KiB plus that in-flight data within 60 s:
///
/// - about 47 KB/s locally during a scrollback catch-up, the realistic
///   case for a pause: the sender then fills its writer queue
///   (512 KiB + 2.2 MiB);
/// - about 10 KB/s when little was in flight, as in live output that a
///   client falls behind slowly;
/// - about 110 KB/s over ssh, if its channel window and socket buffers hold
///   about 4 MiB more on top of a full writer queue (512 KiB + about
///   6 MiB); the figure moves with however much the link actually holds.
///
/// The resume's own wait comes out of the same 60 s: it is sent through the
/// helm's shared writer queue, behind whatever input, uploads and other
/// terminals' control messages are already there, and the supervisor's
/// deadline runs until it arrives.
///
/// A slower client is ended as stalled, which the desktop app shows as any
/// stall, waiting for the user to reconnect.
///
/// Rearming the supervisor's deadline while the client keeps draining would
/// remove the floor, but needs the helm to report progress and the
/// supervisor to act on it: a protocol and supervisor change, for a floor
/// these marks already keep low. Not done.
///
/// The pause mark leaves 14 MiB of the byte budget, and 3,584 events, for
/// what arrives after it. That covers the cases above many times over at the
/// sender's packing. It does not cover the extreme: a row too large for one
/// packed message goes alone in a message of up to 1 MiB, and a writer queue
/// full of such rows (output that makes huge rows, such as long lines of
/// distinct wide or combining characters, or rows of many links) can exceed
/// the budget, which ends the attachment as stalled; the desktop app shows it as
/// any stall until the user reconnects. The budget stays the hard bound;
/// per-attachment credits that would avoid this are not built.
const GRID_PAUSE_BYTES: usize = 2 * 1024 * 1024;
/// See [`GRID_PAUSE_BYTES`]: an eighth of [`GRID_EVENT_QUEUE`], for streams
/// of small messages, which reach it before the byte mark.
const GRID_PAUSE_EVENTS: usize = GRID_EVENT_QUEUE / 8;

/// How far a paused grid stream's queue must drain, in events AND in bytes,
/// before the helm resumes it (`ControlMsg::ResumeOutput`): to 1.5 MiB and
/// 384 events.
///
/// A quarter below the pause marks. Close to them, because everything a
/// client must drain between the pause and the resume counts against the
/// supervisor's stall deadline ([`GRID_PAUSE_BYTES`]); far enough below that
/// each pause moves at least 512 KiB, rather than a pause and a resume for
/// every message of a queue hovering at a mark.
const GRID_RESUME_BYTES: usize = GRID_PAUSE_BYTES / 4 * 3;
/// See [`GRID_RESUME_BYTES`].
const GRID_RESUME_EVENTS: usize = GRID_PAUSE_EVENTS / 4 * 3;

/// Depth of the single outbound queue to the supervisor.
///
/// Deliberately small: this direction is dominated by terminal INPUT
/// (keystrokes and paste parts, each one grid input message of at most
/// `GRID_MAX_INPUT_MESSAGE`) and control messages (requests, resizes, the
/// helm's pause/resume), all of them small and latency-critical — input
/// stays off the flow-control path entirely — so a deep queue would buy
/// nothing but a longer window in which a dead supervisor still looks alive.
/// Like every `mpsc` bound here this counts MESSAGES, not bytes; an input
/// message is at most 64 KiB, so the ceiling is 64 of those.
///
/// Attachment uploads and raw TCP relays are the BULK producers sharing
/// this queue, and they are rationed rather than accommodated:
/// [`UPLOAD_ENQUEUE_FRAMES`] caps how much of it their data may occupy at
/// once. That is what lets
/// this bound stay sized for the interactive traffic it exists to serve
/// instead of growing to fit a megabyte-scale producer that would then
/// sit in front of every keystroke.
pub(crate) const SUPERVISOR_WRITER_QUEUE: usize = 64;

/// How long the writer task may make NO byte progress before declaring
/// the supervisor gone.
///
/// The helm's mirror of the supervisor's own writer bound, needed for the
/// same reason: once the outbound queue is bounded, a supervisor that
/// stops consuming parks this task and — through the queue — every request
/// and every WebSocket handler behind it, with no error to report and no
/// EOF to notice. Sixty seconds is generous by construction; the residual
/// is only that a transport accepting not one byte for a full minute is
/// called gone, which is indistinguishable from gone at this layer.
const WRITER_STALL_TIMEOUT: Duration = Duration::from_secs(60);

/// How long an upload may sit on a closed credit window without the
/// supervisor's cumulative `UploadAck` ADVANCING before the sender gives
/// the transfer up as stalled.
///
/// This is the supervisor-facing leg of PLAN_M4.md item 4's per-hop
/// progress timeout, and the proto names the evidence it watches for us:
/// `ControlMsg::UploadAck`'s docs make an advancing ack the receiver's
/// obligation and "a window that stays open with no advancing ack" the
/// definition of a stalled transfer. Without it a peer that keeps the
/// connection open but stops writing bytes parks the relay — and the HTTP
/// handler behind it — forever, because the client-facing body timeout
/// is not running while this hop is the one that is blocked.
///
/// Only a STRICTLY advancing ack rearms it. A receiver repeating its last
/// cumulative count is reporting no progress, so treating a duplicate as
/// liveness would let a peer hold a transfer open indefinitely with acks
/// that never move. Sixty seconds matches [`WRITER_STALL_TIMEOUT`] and the
/// helm's client-facing body timeout, so every hop of one transfer is
/// declared stalled on the same generous timescale.
const UPLOAD_ACK_STALL_TIMEOUT: Duration = Duration::from_secs(60);

/// How many upload or raw TCP data frames this connection may have sitting
/// in the shared writer queue at once, across every concurrent bulk producer.
///
/// The credit window is not enough on its own, and `UPLOAD_CHUNK_BYTES`'s
/// own docs say why: "the credit window bounds transit, the sender bounds
/// queue occupancy". A sender that only respected the window could hand
/// the writer a full 4 MiB — 128 back-to-back bulk frames — and every
/// keystroke, resize and control reply enqueued after that would wait
/// behind megabytes of attachment data on a queue that carries them all.
///
/// The bound is global rather than per-stream so that concurrent producers
/// cannot multiply their way back to the same problem, and it is enforced
/// with a semaphore whose permit rides the queued frame (see [`Outbound`]),
/// so an allowance is returned only once the writer has actually WRITTEN
/// that frame — occupancy of the shared queue, not merely bytes accepted
/// by this client. `tokio::sync::Semaphore` hands out permits in FIFO
/// order, which is what keeps several uploads sharing the allowance fairly
/// instead of one starving the rest.
///
/// Four is small on purpose: one frame in the writer's hands plus a few
/// queued keeps the transport busy on a fast link, while capping how much
/// bulk data an input frame can find ahead of it at 128 KiB. This does not
/// bound bytes already accepted by the pipe or ssh/TCP buffers, or latency.
const UPLOAD_ENQUEUE_FRAMES: usize = 4;

/// How many agent upcalls one connection will answer at a time.
///
/// An admission bound, applied BEFORE the answering task is spawned, and
/// the connection is the right unit for it: a supervisor forwards agent
/// requests for every session on its host, so one wedged or hostile host
/// must not be able to conscript the helm's runtime, its database, and its
/// memory on behalf of the whole fleet. Each answer walks the merged
/// listing and materializes a reply that can reach megabytes, so the
/// interesting resource is not the task but what the task allocates.
///
/// Four rather than one because these are read-only questions that mostly
/// wait on helm.db, so a little concurrency costs nothing and keeps a slow
/// listing from serializing an unrelated fast one — and rather than dozens
/// because there is no user waiting on the fifth: the overflow answer is an
/// immediate `Unavailable` telling the agent to retry, which is a better
/// outcome than a queue that turns into the upcall timeout.
///
/// ## What the slot covers, and what it therefore bounds
///
/// A permit is held from admission until the WRITER has transmitted the
/// answer's frame, not merely until the frame was accepted onto the queue
/// (it rides the queued [`Outbound`], exactly as an upload's allowance
/// does). So the bound is on queued answer BYTES as well as on concurrent
/// work: at most `AGENT_ANSWER_SLOTS × MAX_FRAME_LEN` of agent replies can
/// occupy the shared writer queue at any moment, whatever the peer does.
///
/// That is a count of frames, not a byte-weighted admission: four answers
/// that happen to be near the frame limit still qualify, so the ceiling is
/// coarse — about 32 MiB — even though a realistic listing is a tiny
/// fraction of one frame. Weighting admission by encoded size (and giving
/// interactive control traffic priority over bulk answers) is a possible
/// follow-up; it was deliberately not built here, because choosing those
/// weights is a policy decision and the count already closes the unbounded
/// case this constant exists for.
const AGENT_ANSWER_SLOTS: usize = 4;

/// The refusal of a request whose frame no connection could carry (R-T8BX6).
///
/// It has no final period: messages that go on after a refusal's words, such
/// as a failed environment launch's, add their own.
pub(crate) const REQUEST_TOO_LARGE: &str =
    "Farhelm didn't send this request because it's too large for the connection to the host";

/// Source of [`SupervisorClient::connection_id`] values.
///
/// Process-wide and never reused, which is the whole requirement: the id
/// exists so a request that travelled up one connection can be checked
/// against whatever connection the manager currently publishes for that
/// host, and a recycled number would make a dead connection's request look
/// live again.
static NEXT_CONNECTION_ID: AtomicU64 = AtomicU64::new(1);

/// A classified refusal whose origin only its constructors can choose, carried as a distinct type
/// (rather than a bare string `anyhow` error) so callers above this client
/// — the HTTP layer's `http_error`, in particular — can recover `kind`
/// without parsing `message`. `request()` builds it from the `kind` a
/// `ControlMsg::Error` reply already carries, and helm code that refuses a
/// request itself (a validation failure in `sessions`, say) builds one
/// through its helm constructor. `origin` records which of the two it was:
/// most consumers treat
/// them alike, but the HTTP layer must not, because a remote supervisor is
/// untrusted and a kind it chose means something at the supervisor's level
/// of abstraction, not at the helm's (see [`ErrorOrigin`]). From there it rides the ordinary `anyhow::Error` chain, so a
/// caller downcasts with `error.downcast_ref::<SupervisorError>()` —
/// `anyhow`'s own `downcast_ref` searches the root cause and every
/// `.context(...)` layer above it, so this finds a `SupervisorError`
/// whatever later callers stack on top, whether it was attached as the
/// root or as context. `Display` is just `message`, matching the existing
/// contract that a supervisor error reaches the user's terminal or HTTP
/// body verbatim.
#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct SupervisorError {
    origin: ErrorOrigin,
    kind: ErrorKind,
    message: String,
    lasting_refusal: bool,
}

impl SupervisorError {
    /// Record a refusal whose classification the helm chose for its own caller.
    ///
    /// A supervisor's same-named wire kind carries a different meaning. Callers
    /// cannot supply an origin: only the reply decoder may attribute a refusal
    /// to a supervisor. The message is retained verbatim for Display and error chains.
    pub fn helm(kind: ErrorKind, message: String) -> Self {
        Self {
            origin: ErrorOrigin::Helm,
            kind,
            message,
            lasting_refusal: false,
        }
    }

    /// Preserve a correlated supervisor refusal without giving it helm authority.
    ///
    /// This constructor stays inside the client module, where replies are decoded;
    /// HTTP handlers and agent verbs can create only helm-decided refusals.
    fn from_reply(kind: ErrorKind, message: String, lasting_refusal: bool) -> Self {
        Self {
            origin: ErrorOrigin::SupervisorReply,
            kind,
            message,
            lasting_refusal,
        }
    }

    /// Identify who chose the kind, so a peer's refusal cannot become a helm signal.
    pub fn origin(&self) -> ErrorOrigin {
        self.origin
    }

    /// Return the unchanged classification; interpreting it still depends on origin.
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Borrow the original refusal text, also used verbatim by Display.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The supervisor explicitly said this attach needs intervention.
    /// False includes older peers that can't say either way.
    pub(crate) fn lasting_refusal(&self) -> bool {
        self.lasting_refusal
    }
}

/// Build a peer refusal for pure boundary tests without exposing a production origin setter.
///
/// Sibling tests exercise HTTP and discovery translation without transport setup.
/// They use the same constructor as the correlated-reply decoder; production
/// siblings cannot access either this fixture or that private constructor.
#[cfg(test)]
pub(crate) fn supervisor_reply_error_for_test(kind: ErrorKind, message: String) -> SupervisorError {
    SupervisorError::from_reply(kind, message, false)
}

/// Who decided a [`SupervisorError`]'s `kind`.
///
/// The same `ErrorKind` name does not mean the same thing at both levels.
/// A supervisor's `Unauthorized` says a session-scoped peer asked for
/// something outside its slice; the helm's HTTP 401 tells the client that
/// the helm refused its credential. Passing the first through as the second
/// once let any remote supervisor, which the helm treats as untrusted, force
/// every tab of the old browser client back to its token prompt. So the HTTP
/// layer translates a
/// [`ErrorOrigin::SupervisorReply`] kind case by case (`http_error` in
/// `lib.rs` carries the reasoning for each), while a helm-decided kind maps
/// directly. R-R73TB states the general rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorOrigin {
    /// The helm refused the request itself and chose the kind.
    Helm,
    /// Built from a `ControlMsg::Error` a supervisor sent: both the kind and
    /// the message are the supervisor's, and neither is trusted.
    SupervisorReply,
}

/// A request that produced no USABLE reply, split by the one fact that
/// changes what a caller may safely do next: whether the frame had already
/// been handed to the writer queue when the answer was lost.
///
/// The split is two-phase and the variants are four, because the post-send
/// half has three shapes that look nothing alike and mean exactly the same
/// thing to a caller: no reply, a reply of the wrong variant, and a reply
/// of the right variant this side had to throw away. They stay separate so
/// the sentence a human reads names what actually happened.
///
/// A typed error rather than the bare `anyhow` string this replaces,
/// because the two halves of that split are indistinguishable in prose and
/// the distinction is exactly the one an agent's `Rename`/`Stop`/`Restart`
/// turns on. Everything above this client used to see both endings as an
/// unclassified failure, which [`crate::error_kind`] reads as `Internal` —
/// a kind that says nothing about retrying, for a situation where "may I
/// send this again?" is the whole question. See
/// [`crate::agent_requests`]'s `transport_outcome` for who consults it and
/// what each variant then means to an agent.
///
/// The supervisor's own relay makes the SAME split one hop further out
/// (`service::agent_relay::connection_lost_after_queueing`), and for the
/// same reason: a rename that was handed to a peer that then died may
/// already have taken effect, and telling its caller "nothing happened" is
/// an invitation to apply it twice.
///
/// The two connection-loss `Display` strings keep the words "connection
/// closed" the previous untyped errors carried, since callers and tests
/// across two crates match on that phrase to recognize a dead transport.
#[derive(Debug, Clone, thiserror::Error)]
pub enum SupervisorTransportError {
    /// The connection was already gone when the request was made: the
    /// writer queue refused it, or the pending registry was closed. Nothing
    /// was sent, so nothing happened, so a retry is free.
    #[error("the supervisor connection closed before the request was sent")]
    NotSent,
    /// The frame reached the writer queue and the connection died before a
    /// reply came back. The supervisor may have performed the request and
    /// lost only the answer.
    #[error("the supervisor connection closed after the request was sent")]
    SentUnanswered,
    /// The frame reached the writer queue, the supervisor answered, and the
    /// answer was not the reply this request's own wrapper accepts — a
    /// correlated frame of the wrong variant.
    ///
    /// A third phase rather than a plain protocol error because the FACTS
    /// about the request are the same ones `SentUnanswered` records: it went
    /// out, and nothing came back that says what became of it. A peer buggy
    /// or hostile enough to answer a `StopSession` with a `SessionRenamed`
    /// may well have performed the stop, so a caller that reads this as
    /// "something is broken, try again" can kill an agent somebody restarted
    /// in between — and one that answers a `CreateSession` with anything but
    /// a `SessionCreated` may well have started a session whose id the
    /// caller can now never be told. Wrappers used by the agent relay retain
    /// this classification; the relay interprets it according to whether the
    /// failed request was mutating or read-only.
    #[error("the supervisor answered {request} with an unexpected {reply}")]
    SentWrongReply {
        /// The request this client sent, named as its `ControlMsg` variant.
        request: &'static str,
        /// What came back instead, as its `ControlMsg` VARIANT NAME and
        /// nothing else.
        ///
        /// Bounded on purpose, and it used to be the whole `{reply:?}`
        /// rendering. Two things were wrong with that, and both are
        /// realized by one legal frame — a near-limit `SessionList`
        /// answering a `StopSession`. It is unbounded: this string is
        /// re-encoded into the agent's own reply frame, so an oversized
        /// wrong reply pushed that frame past `MAX_FRAME_LEN` and the size
        /// backstop in [`agent_response_frame`] replaced the whole outcome
        /// — turning the `Timeout`-plus-remedy vocabulary this variant
        /// exists to produce back into the bare `Internal` it exists to
        /// avoid. And it is indiscriminate: a `SessionInfo` carries a raw
        /// invocation argv and cwd, which the agent-facing surfaces redact
        /// and which a wrong-variant diagnostic has no business restoring.
        /// The variant name is the whole of what a caller can act on.
        reply: &'static str,
    },
    /// The frame reached the writer queue, the supervisor answered with the
    /// RIGHT reply variant, and the payload inside it was unusable — the
    /// ingress rules refused it, so this client threw the answer away.
    ///
    /// The same post-send phase [`Self::SentWrongReply`] records, reached
    /// one step later, and it is here for exactly that reason: the facts a
    /// caller can act on are identical. The request went out, something
    /// came back, and nothing that came back says what became of it. A
    /// `SessionCreated` whose id breaks the ingress rule (empty, over the
    /// cap, carrying control characters, a dot segment) is the case this
    /// exists for — the target has in all likelihood STARTED the session,
    /// and the one thing that could address it afterwards is the id this
    /// client just refused. A caller told "internal error" retries an
    /// unkeyed create and gets a second real session; a caller told
    /// "outcome unknown, go look" does not.
    ///
    /// Refusing the payload rather than sanitizing it is
    /// [`created_session`]'s decision and its docs carry the reasoning;
    /// this variant only carries the classification consequence of that
    /// refusal.
    #[error("the supervisor answered {request} with an unusable {reply}: {problem}")]
    SentInvalidReply {
        /// The request this client sent, named as its `ControlMsg` variant.
        request: &'static str,
        /// The reply variant that carried the unusable payload, named the
        /// same way. Not "wrong" — it is the variant this request asked
        /// for, which is what separates this from [`Self::SentWrongReply`].
        reply: &'static str,
        /// WHICH rule the payload broke, as a fixed phrase.
        ///
        /// A `&'static str` for [`Self::SentWrongReply::reply`]'s reason:
        /// this text is re-encoded into the asking agent's own reply frame,
        /// so anything derived from the peer's bytes could push that frame
        /// past `MAX_FRAME_LEN` and cost the caller the very
        /// outcome-unknown vocabulary this variant exists to deliver. The
        /// refused id itself is therefore never quoted, and neither is its
        /// length: which rule it broke is the whole of what a reader can do
        /// anything with, and the value that broke it belongs to the peer.
        problem: &'static str,
    },
}

/// The writer took the request and no usable answer came back. Losing
/// the connection mid-write counts too, since the helm has no delivery
/// receipt. A timeout the supervisor reports is itself an answer.
pub(crate) fn sent_without_answer(error: &anyhow::Error) -> bool {
    use crate::SupervisorTransportError as Lost;
    match crate::find_cause::<Lost>(error) {
        Some(
            Lost::SentUnanswered | Lost::SentWrongReply { .. } | Lost::SentInvalidReply { .. },
        ) => true,
        Some(Lost::NotSent) | None => false,
    }
}

/// Only losing the write's answer makes the mode uncertain. The
/// preceding offer read cannot have authorized a change on its own.
fn permission_write_error(error: anyhow::Error) -> anyhow::Error {
    if sent_without_answer(&error) {
        error.context(
            "The host didn't confirm the permission change. Check Permissions before trying again",
        )
    } else {
        error
    }
}

/// Bound and sanity-check a session a supervisor says it just created,
/// before it is cached, projected, or printed.
///
/// The ingress rule `manager::drain_sessions` applies to every id in a
/// LISTING ([`crate::session_cache::session_reference_problem`], one function for
/// both), applied to replies that need not travel through a listing.
/// Nothing before this point checks a `SessionCreated` reply's id at all,
/// and the value goes on to three places that each assume it is well
/// formed: the helm's own cache and REST paths, a REST body, and — through
/// the agent relay — a CLI that prints it on stdout as its machine-readable
/// answer. The rule's own doc says which clause protects which of those.
///
/// Refused rather than sanitized. A truncated or scrubbed id is not the
/// session's id, and every later use of it — stopping it, renaming it —
/// would address something that does not exist. A checkout-origin
/// reference has the same admission rule, since it becomes a full client reference too.
/// A create whose
/// reply cannot be trusted is a create that failed, and the session it
/// nonetheless started shows up in the next listing, where the same rules
/// apply to it.
///
/// The refusal is a TYPED post-send failure
/// ([`SupervisorTransportError::SentInvalidReply`]) rather than the bare
/// string error it started as, because "the session it nonetheless started"
/// is the whole problem: this is a create that reached its target, and the
/// agent relay has to say "outcome unknown, look before you retry" rather
/// than the `Internal` an unclassified error becomes. See that variant and
/// `agent_requests::transport_outcome` for the vocabulary.
fn created_session(session: SessionInfo) -> anyhow::Result<SessionInfo> {
    created_session_from(session, "CreateSession", "SessionCreated")
}

/// The host kept a session after the replacement launch failed (R-A2RY0).
/// Keep the bare ID out of Display because the notices bell uses that text.
/// The caller has the entry needed to qualify it (R-5ET5A, R-YKTKW).
#[derive(Debug, thiserror::Error)]
#[error(
    "The new session's launch failed or couldn't be confirmed. Farhelm kept both sessions. Check the new session before removing either one."
)]
pub(crate) struct RetainedReplacement {
    pub(crate) session_id: String,
}

/// Accept a mutation reply only if it describes the session that was asked
/// about.
///
/// Restart and rename answer with the session's recomputed `SessionInfo`,
/// which the helm records into its view and returns to the caller (agents
/// included). Nothing checked that it was the SAME session: a misbehaving
/// host could answer "X renamed" with Y's details, planting Y's row on its
/// own cache or, for a host with no identity, in memory with no cross-host
/// check at all. Refused as a typed invalid reply, since the request itself
/// was sent and may have taken effect. The matching row's related references
/// must also pass admission before any public projection can use it.
fn same_session(
    session: SessionInfo,
    requested: &str,
    request: &'static str,
    reply: &'static str,
) -> anyhow::Result<SessionInfo> {
    if session.id != requested {
        return Err(anyhow::Error::new(
            SupervisorTransportError::SentInvalidReply {
                request,
                reply,
                problem: "the reply describes a different session",
            },
        ));
    }
    created_session_from(session, request, reply)
}

/// [`created_session`]'s checks for a created session that arrives in some
/// other reply, named in the refusal.
///
/// A retried fresh-checkout create is answered by `GithubCheckoutReconciled`
/// rather than `SessionCreated`, but it carries the same untrusted session
/// into the same cache write-back, create history and REST reply, so it gets
/// the same checks. It used to skip them.
fn created_session_from(
    session: SessionInfo,
    request: &'static str,
    reply: &'static str,
) -> anyhow::Result<SessionInfo> {
    if let Some(problem) = crate::session_cache::session_reference_problem(&session) {
        return Err(anyhow::Error::new(
            SupervisorTransportError::SentInvalidReply {
                request,
                reply,
                problem,
            },
        ));
    }
    Ok(session)
}

/// One host's whole session list, with its payload's admission state explicit.
/// The wire client returns raw [`SessionInfo`] by default; a manager drain
/// substitutes admitted [`crate::store::CachedRow`] values before cache writes.
///
/// The listing also carries
/// whether the supervisor's cap cut it.
///
/// A struct rather than a bare `Vec<SessionInfo>` specifically so
/// `truncated` survives this call — a caller needs it to show the cut-list
/// notice (R-39S32) instead of quietly presenting a cut list as a whole
/// one.
///
/// This is ONE HOST's answer, and it is not what `GET /api/sessions`
/// serializes: that body is the merged, multi-host list
/// `crate::aggregate::SessionListBody` describes, built from the cache
/// rather than from a live call. What still reaches this type at serving
/// time is the per-session detail route's live lookup, which asks the
/// owning host directly (a reachable host's detail must never come from the
/// cache — see `crate::get_session`), and the manager's own refresh drain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionListing<T = SessionInfo> {
    pub sessions: Vec<T>,
    /// Whether `sessions` is missing entries the supervisor held back at
    /// its cap (`farhelm_proto::LIST_SESSIONS_CAP`), straight off the wire.
    pub truncated: bool,
    /// Whether the supervisor said it is sealed
    /// (`farhelm_proto::ControlMsg::DeleteSessionOrSeal`), straight off the
    /// wire. Untrusted like everything a supervisor says: it is acted on
    /// only for a host whose removal deletes a disposable machine.
    pub sealed: bool,
}

/// The peer's own hello, retained from the handshake that opened this
/// connection.
///
/// Kept because the handshake is the ONLY moment these values cross the
/// wire — `ControlMsg::Hello` is exchanged once, at connection setup, and
/// never repeated — while the consumer that needs them runs much later.
/// PLAN_M6.md item 4's connection manager decides a host's identity
/// disposition (first contact, mismatch, duplicate) from `host_identity`
/// after the connection is already live, and its diagnostic trail names
/// `build_version` on every reconnection. Without this the manager would
/// have to run its own handshake beside the client's, which is exactly the
/// duplication that lets two hellos drift apart.
///
/// Only the two fields a consumer actually acts on are kept. The hello's
/// `protocol_version` and `role` are not among them: a version this side
/// cannot speak has already failed the handshake by the time this value
/// exists (the skew refusal carries both versions itself), and `role` is
/// diagnostic-only per the wire contract. Retaining them "in case" would
/// invite a future reader to believe the connection's compatibility is
/// still an open question here.
///
/// `host_identity` is `Option` because the wire's is: a supervisor whose
/// construction has no standing to mint an identity legitimately reports
/// none (see `ControlMsg::Hello::host_identity`). `None` here means
/// exactly that and is never papered over with a synthesized value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerHello {
    pub build_version: String,
    pub host_identity: Option<String>,
    /// Valid only for this connection. A replacement may run a different build.
    pub claude_direct_supported: bool,
}

/// What an attached terminal receives from the supervisor side.
#[derive(Debug)]
pub enum TermEvent {
    /// One data frame: one grid message (`farhelm_proto::grid`), the
    /// catch-up first, then live updates.
    Data(Vec<u8>),
    /// This attach's INITIAL catch-up is over: everything the supervisor
    /// replays for THIS attach's own catch-up phase precedes this event in
    /// the queue, and live output follows (PLAN_M5.md item 4;
    /// `farhelm_proto::ControlMsg::ReplayComplete`'s docs carry the full
    /// contract — exactly once per attach that completes its catch-up, never
    /// owed to an attach a takeover/detach/stall ended early). The qualifier
    /// is load-bearing, mirroring that same doc's own boundary: a grid
    /// stream's `history_reset` can send history into this SAME attachment
    /// LATER, mid-stream, with no `ReplayComplete` of its own — so "live
    /// output follows" describes what comes after THIS marker, not a
    /// promise that history can never reappear on the channel again.
    ///
    /// Deliberately rides the SAME bounded queue as `Data`, unlike
    /// `Detached`'s out-of-band watch (see [`TerminalHandle`]'s docs for
    /// why detach needs the opposite treatment). A detach must be
    /// deliverable even when the queue is full — that is precisely the
    /// stalled-viewer case — but this marker means nothing except its
    /// POSITION between the catch-up messages before it and the live ones
    /// after: pulling it out of order onto its own channel would let it
    /// race ahead of data it is supposed to follow, which would make the
    /// marker actively wrong instead of merely late. If the queue is
    /// backed up, the marker waits behind the very data it describes —
    /// that wait is the feature, not a cost of reusing the queue.
    ReplayComplete,
    /// The attachment ended. Preserve both fields for the relay (R-PSX9S).
    Detached(Detach),
}

impl TermEvent {
    /// The payload bytes this event holds while it waits in a terminal's
    /// queue, as [`TERM_QUEUE_BYTES`] counts them.
    fn queued_bytes(&self) -> usize {
        match self {
            TermEvent::Data(bytes) => bytes.len(),
            TermEvent::ReplayComplete | TermEvent::Detached(_) => 0,
        }
    }
}

/// A display `reason` from the supervisor or helm and the
/// [`DetachCode`](farhelm_proto::DetachCode) a consumer may act on.
/// Keep the code intact for the viewer (R-NVPBC, R-48MNQ).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detach {
    pub reason: String,
    pub code: farhelm_proto::DetachCode,
}

impl Detach {
    /// A detach whose only meaning is its text: the connection dropped, the
    /// client went away, or anything else no consumer decides behavior from.
    pub fn other(reason: impl Into<String>) -> Detach {
        Detach {
            reason: reason.into(),
            code: farhelm_proto::DetachCode::Other,
        }
    }
}

impl std::fmt::Display for Detach {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason)
    }
}

/// One attached terminal, as the client holds it: the bounded event queue
/// (`Data` and, as of PLAN_M5.md item 4, `ReplayComplete`) plus an
/// out-of-band detach signal.
///
/// The detach reason travels on its own `watch` rather than through the
/// event queue, and that separation is what makes teardown always possible.
/// The queue can be full at exactly the moment a terminal must be told it
/// is finished — that is, definitionally, the stalled-terminal case — so a
/// notice that needed queue capacity could not be delivered to the one
/// consumer that most needs it, and the sender would sit pinned behind a
/// client that has stopped reading. A watch never blocks and never needs
/// capacity.
struct TerminalHandle {
    /// Both streams share an input limit. Only a grid refusal should
    /// leave the user checking a terminal for missing input.
    stream_kind: StreamKind,
    events: mpsc::Sender<TermEvent>,
    detach: watch::Sender<Option<Detach>>,
    /// The queue's byte and frame bounds, shared with the [`TermStream`].
    gauge: Arc<QueueGauge>,
}

/// A handle leaves the terminals map exactly when its attachment ends, on
/// every path (a detach, a takeover, a stall, a closed connection), so this
/// is where the helm's pause of a grid stream stops: the stream may still
/// be drained after the end, and the supervisor must not be sent pauses and
/// resumes for an attachment it has already let go. The gauge is marked
/// released too, so a reply processed after the end cannot start the pause
/// again ([`QueueGauge::start_grid_flow`]). A decision made just before the
/// end can still arrive after the `Detach`; the supervisor ignores pause and
/// resume for a channel it no longer has.
impl Drop for TerminalHandle {
    fn drop(&mut self) {
        let mut state = self.gauge.state();
        state.released = true;
        state.grid_flow = None;
    }
}

/// What one attachment's event queue holds, shared by the demultiplexer that
/// fills it and the [`TermStream`] that drains it, and the bounds and grid
/// flow control that depend on it.
///
/// It enforces the queue's bounds: events ([`GRID_EVENT_QUEUE`]), the bytes
/// those events carry ([`TERM_QUEUE_BYTES`]), and the largest data frame
/// (`GRID_MAX_MESSAGE`). Once the supervisor has accepted the attach, it
/// also decides the helm's own pause ([`GRID_PAUSE_BYTES`]). A std
/// mutex rather than atomics because the fields are read and changed
/// together and every hold is a few comparisons; nothing awaits under it.
struct QueueGauge(std::sync::Mutex<GaugeState>);

/// The fields behind [`QueueGauge`]'s lock.
struct GaugeState {
    /// Events queued and not yet taken by the stream.
    events: usize,
    /// Their payload bytes ([`TermEvent::queued_bytes`]).
    bytes: usize,
    /// The helm's pause of the stream; `None` until the supervisor's reply to
    /// the attach arrives, and once the attachment ended. Starting at the
    /// reply is an order left from when the reply named the stream kind and
    /// so decided whether the helm paused at all; nothing needs it now (the
    /// writer is in order, so a pause decided after the `Attach` was sent
    /// cannot overtake it), and frames that arrived before the reply already
    /// count toward the queue when it starts.
    grid_flow: Option<GridFlow>,
    /// The attachment ended (its [`TerminalHandle`] was dropped); the pause
    /// never starts after this.
    released: bool,
}

/// The helm's pause state for one grid stream.
struct GridFlow {
    /// What this side last decided: paused from either pause mark until the
    /// queue drains to both resume marks.
    paused: bool,
    /// Where each decision goes, for the task that tells the supervisor
    /// (`SupervisorClient::spawn_grid_flow`). A watch, so decisions made
    /// faster than the supervisor's writer queue takes them collapse into
    /// the latest, and arrive in order.
    tell: watch::Sender<bool>,
}

/// What a queue holds, without the flow's watch: enough to read a
/// [`TermStream`] in a test failure or a log line.
impl std::fmt::Debug for QueueGauge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = self.state();
        f.debug_struct("QueueGauge")
            .field("events", &state.events)
            .field("bytes", &state.bytes)
            .field("released", &state.released)
            .field(
                "grid_paused",
                &state.grid_flow.as_ref().map(|flow| flow.paused),
            )
            .finish()
    }
}

impl QueueGauge {
    /// A gauge for a new attach: nothing queued, and no pause until the
    /// reply ([`Self::start_grid_flow`]).
    fn new() -> Arc<QueueGauge> {
        Arc::new(QueueGauge(std::sync::Mutex::new(GaugeState {
            events: 0,
            bytes: 0,
            grid_flow: None,
            released: false,
        })))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, GaugeState> {
        self.0.lock().expect("terminal queue gauge mutex poisoned")
    }

    /// Count `event` in, or refuse it because it would break a bound: a
    /// data frame larger than `GRID_MAX_MESSAGE`, more than
    /// [`GRID_EVENT_QUEUE`] events, or more queued bytes than
    /// [`TERM_QUEUE_BYTES`]. Called before
    /// the event is queued, so the stream can never take an event this has
    /// not counted.
    fn admit(&self, event: &TermEvent) -> bool {
        let size = event.queued_bytes();
        let mut state = self.state();
        if size > farhelm_proto::grid::GRID_MAX_MESSAGE
            || state.events >= GRID_EVENT_QUEUE
            || state.bytes + size > TERM_QUEUE_BYTES
        {
            return false;
        }
        state.events += 1;
        state.bytes += size;
        state.steer();
        true
    }

    /// Count `event` out: the stream took it, or it was admitted and then
    /// could not be queued after all.
    fn release(&self, event: &TermEvent) {
        let mut state = self.state();
        state.events = state.events.saturating_sub(1);
        state.bytes = state.bytes.saturating_sub(event.queued_bytes());
        state.steer();
    }

    /// The supervisor accepted the attach: start the helm's own pause and
    /// resume, returning where its decisions go, or `None` when the
    /// attachment already ended between the reply's arrival and this call.
    /// Frames that arrived before the reply already count, so this decides
    /// once at start (see `GaugeState::grid_flow` for why it starts here).
    fn start_grid_flow(&self) -> Option<watch::Receiver<bool>> {
        let mut state = self.state();
        if state.released {
            return None;
        }
        let (tell, decisions) = watch::channel(false);
        state.grid_flow = Some(GridFlow {
            paused: false,
            tell,
        });
        state.steer();
        Some(decisions)
    }
}

impl GaugeState {
    /// Pause a stream whose queue reached either pause mark, and resume it
    /// once the queue is at or below both resume marks. Nothing before the
    /// pause has started or after the attachment ended.
    fn steer(&mut self) {
        let (events, bytes) = (self.events, self.bytes);
        let Some(flow) = self.grid_flow.as_mut() else {
            return;
        };
        let paused = if flow.paused {
            events > GRID_RESUME_EVENTS || bytes > GRID_RESUME_BYTES
        } else {
            events >= GRID_PAUSE_EVENTS || bytes >= GRID_PAUSE_BYTES
        };
        if paused != flow.paused {
            flow.paused = paused;
            flow.tell.send_replace(paused);
        }
    }
}

/// The receiving half of one attachment: bounded terminal events plus the
/// out-of-band detach signal (see [`TerminalHandle`]).
///
/// Exposes `recv()` with the obvious semantics — events in order, then a
/// final `Detached`, then `None` — while keeping the detach signal
/// separately observable via [`Self::detach_signal`] so a consumer parked
/// on something else (a WebSocket write to a client that stopped reading)
/// can be woken and torn down without that write ever completing.
#[derive(Debug)]
pub struct TermStream {
    /// From this channel's attach reply. A separate list request could already name another agent.
    pub(crate) agent_instance: Option<String>,
    events: mpsc::Receiver<TermEvent>,
    detach: watch::Receiver<Option<Detach>>,
    ended: bool,
    /// The queue's accounting, shared with the demultiplexer's
    /// [`TerminalHandle`]: every event taken here is counted out, which is
    /// what resumes a grid stream the helm paused.
    gauge: Arc<QueueGauge>,
}

impl TermStream {
    /// Next event, or `None` once the attachment has ended and its
    /// backlog is drained.
    ///
    /// Buffered data is preferred over the detach signal, deliberately:
    /// a takeover or a dead terminal must not truncate output the
    /// supervisor already delivered, so the reason is reported only once
    /// there is genuinely nothing left to hand over. The one case that
    /// discards a backlog is the overflow detach, and there the backlog is
    /// exactly the content the consumer already proved it was not reading.
    pub async fn recv(&mut self) -> Option<TermEvent> {
        if self.ended {
            return None;
        }
        loop {
            match self.events.try_recv() {
                Ok(event) => return Some(self.taken(event)),
                Err(mpsc::error::TryRecvError::Empty) => {}
                // The queue closed. That happens at the same moment the
                // handle is dropped, which is the same moment the reason
                // was published — so the reason must be reported here
                // rather than collapsing to a bare end-of-stream. Getting
                // this wrong is exactly a silent disappearance: the client
                // would see its terminal stop with no explanation.
                Err(mpsc::error::TryRecvError::Disconnected) => return self.end_with_reason(),
            }
            if let Some(reason) = self.detach.borrow_and_update().clone() {
                self.ended = true;
                return Some(TermEvent::Detached(reason));
            }
            tokio::select! {
                event = self.events.recv() => match event {
                    Some(event) => return Some(self.taken(event)),
                    None => return self.end_with_reason(),
                },
                changed = self.detach.changed() => {
                    if changed.is_err() {
                        return self.end_with_reason();
                    }
                }
            }
        }
    }

    /// End the stream, reporting a detach reason if one was published.
    ///
    /// The `None` answer means the attachment ended without anyone ever
    /// saying why — which the client's own paths do not do, so it stands
    /// for "the whole client was dropped mid-flight" rather than a normal
    /// detach.
    fn end_with_reason(&mut self) -> Option<TermEvent> {
        self.ended = true;
        self.detach
            .borrow_and_update()
            .clone()
            .map(TermEvent::Detached)
    }

    /// Take an event only if one is already buffered.
    ///
    /// Deliberately narrower than `recv`: it never reports the detach
    /// signal, because its callers use it to sweep up data still queued
    /// behind a detach they have ALREADY observed. `Err` means nothing is
    /// buffered right now, not that the stream has ended.
    pub fn try_recv(&mut self) -> Result<TermEvent, mpsc::error::TryRecvError> {
        self.events.try_recv().map(|event| self.taken(event))
    }

    /// Count an event out of the queue as it is handed over.
    fn taken(&self, event: TermEvent) -> TermEvent {
        self.gauge.release(&event);
        event
    }

    /// A separate view of the detach signal, for consumers that must be
    /// able to abandon an unrelated await when the attachment ends. Yields
    /// the reason; never resolves while the attachment is live.
    pub fn detach_signal(&self) -> TermDetachSignal {
        TermDetachSignal(self.detach.clone())
    }
}

/// Standalone view of one attachment's detach signal — see
/// [`TermStream::detach_signal`].
#[derive(Debug)]
pub struct TermDetachSignal(watch::Receiver<Option<Detach>>);

impl TermDetachSignal {
    /// Resolve with the detach reason once the attachment ends, or with
    /// `None` if the client itself disappeared first.
    pub async fn detached(&mut self) -> Option<Detach> {
        loop {
            if let Some(reason) = self.0.borrow_and_update().clone() {
                return Some(reason);
            }
            if self.0.changed().await.is_err() {
                return None;
            }
        }
    }
}

/// One item on its way to the shared writer: the frame, plus whatever
/// queue allowance its producer had to take out to enqueue it.
///
/// The permit exists to be DROPPED at the right moment. It is released
/// when the writer task drops this item, which happens only after the
/// frame has been written — so an upload's allowance measures occupancy
/// of the shared queue rather than "frames this client accepted", which
/// is the distinction [`UPLOAD_ENQUEUE_FRAMES`] exists to enforce.
///
/// Two producers ration themselves this way, and for the same reason:
/// bulk upload data ([`UPLOAD_ENQUEUE_FRAMES`]) and answered agent
/// upcalls ([`AGENT_ANSWER_SLOTS`]), the only two that can put megabytes
/// ahead of a keystroke. Everything else on this connection (input,
/// control, replies, and the small agent REFUSALS, which hold no
/// admission at all) converts from a bare `Frame` and carries no permit.
struct Outbound {
    frame: Frame,
    _allowance: Option<OwnedSemaphorePermit>,
}

impl From<Frame> for Outbound {
    fn from(frame: Frame) -> Self {
        Self {
            frame,
            _allowance: None,
        }
    }
}

/// One attachment upload's flow-control and outcome state, shared between
/// the demultiplexer (which publishes acks and terminal outcomes) and the
/// single task relaying that upload (PLAN_M4.md item 5). Carried over a
/// `watch` exactly like [`TerminalHandle`]'s detach signal, and for the
/// identical reason: a sender only ever cares about the LATEST cumulative
/// ack and whether the transfer has ended, never the individual events
/// that produced them, and `watch::Sender::send_modify` never blocks —
/// essential since [`SupervisorClient::dispatch`] is the only writer and
/// must never park on one upload's consumer.
///
/// `declared` and `sent` live here rather than in the relaying task's own
/// stack because ack VALIDATION happens on the demux side: `UploadAck`'s
/// contract ("monotonic, never exceeds the bytes actually sent, never
/// exceeds `BeginUpload`'s declared `size`") can only be checked against
/// numbers the demultiplexer can see.
#[derive(Debug, Clone)]
struct UploadProgress {
    /// `BeginUpload`'s declared size — the ceiling any valid ack must
    /// respect, fixed for the upload's lifetime.
    declared: u64,
    /// Bytes this side has handed to the writer for this channel.
    /// Recorded BEFORE the frame is enqueued, so it is always at least
    /// what the supervisor could possibly have received; an ack past it
    /// is a protocol violation rather than a benign race.
    sent: u64,
    /// Highest cumulative byte count the supervisor has acknowledged
    /// (`ControlMsg::UploadAck::received`), after validation. Outstanding
    /// bytes are `sent - received`, which is what the credit window
    /// bounds.
    received: u64,
    /// How this upload ended, once it has: the supervisor's
    /// `UploadAborted`, this connection's death, or a local
    /// give-up (stall, protocol violation) whose `AbortUpload` has
    /// already been handed to an independent task.
    ///
    /// `Some` is terminal — the first reason wins and is never rewritten,
    /// because the user is shown the cause that actually ended the
    /// transfer, not whatever happened next.
    ///
    /// What makes the reason survivable is that [`UploadGuard`] holds a
    /// `watch::Receiver` for the upload's whole life: an abort landing
    /// while the relay is parked on its HTTP body (the common case — no
    /// credit wait is subscribed then) is still readable at the next send
    /// or at commit. A design that published the reason only to whoever
    /// happened to be listening at that instant would degrade a precise
    /// supervisor message into a generic "no longer active", which is
    /// exactly the failure this field's lifetime is shaped to avoid.
    ///
    /// It also doubles as the "an abort is already accounted for" flag:
    /// every local path sets it only after arranging delivery, so
    /// `UploadGuard`'s drop can tell an upload that still owes the
    /// supervisor an `AbortUpload` from one that does not.
    ended: Option<UploadEnd>,
}

/// How one upload ended: the words the user is shown, and whether the
/// supervisor itself ended it.
#[derive(Debug, Clone)]
struct UploadEnd {
    reason: String,
    /// The supervisor sent `UploadAborted`, which promises that the upload
    /// published nothing and no longer can (R-69QAJ). Every other end (a lost
    /// connection, an ack this side refused, this side's own stall or abort)
    /// proves nothing about a commit that was already sent.
    by_supervisor: bool,
}

impl UploadEnd {
    /// An end this side decided or observed, which says nothing about what
    /// the supervisor published.
    fn local(reason: impl Into<String>) -> UploadEnd {
        UploadEnd {
            reason: reason.into(),
            by_supervisor: false,
        }
    }
}

/// Why [`UploadGuard::commit`] returned no path.
#[derive(Debug)]
pub struct CommitFailure {
    /// What went wrong, as `http_error` maps it.
    pub error: anyhow::Error,
    /// Nothing was published, and nothing will be. `false` means unknown, not
    /// "published": the file may be on the host although no path came back
    /// (R-EH4TX), so nobody may tell the user that nothing was stored on the
    /// strength of it (R-632BV).
    pub unpublished: bool,
}

/// The optional fields a `CreateSession` may carry beyond the four that
/// describe the session itself.
///
/// Keep the create's identity separate from the checks on this attempt
/// (PLAN_M3.md item 6). The key and the checkout join the resolved fields that a retry must repeat,
/// so changing any of them is a different request, refused as a key reuse
/// rather than merged. `request_fingerprint`, when present, replaces those
/// resolved fields as what a retry is compared by. `Default` is the pre-M3
/// create in every respect.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateExtras {
    /// One attempt's goal check. A retry needs its own check, even if the
    /// same intent key ultimately returns an already-created session.
    pub goal_consent: Option<farhelm_proto::ResumeGoalConsent>,
    /// A condition on admitting this create on behalf of a marked row.
    /// The new session never inherits its source's bulk action.
    pub bulk_replace: Option<farhelm_proto::BulkReplace>,
    /// Carry the same source, guard and optional saved launch as the
    /// subsequent removal (R-0RPAD).
    pub agent_replace: Option<farhelm_proto::AgentReplace>,
    /// Helm policy for this start. The supervisor keeps the accepted choice across retries of a pending create.
    pub setup_persistent_hooks: bool,
    /// Instructions for the agent at this start (`ControlMsg::CreateSession::extra_instructions`).
    pub extra_instructions: Option<String>,
    /// Literal one-time first message, excluded from reusable launch settings.
    pub prompt: Option<String>,
    /// Allowing an agent's request doesn't make its message human input.
    pub synthetic_prompt: bool,
    /// A one-time command, never recorded in reusable session launch settings.
    pub named_start: Option<farhelm_proto::NamedConversationStart>,
    /// See [`SupervisorClient::create_session_with_key`].
    pub intent_key: Option<String>,
    /// The helm-resolved fresh-checkout payload: repo identity, root, hook,
    /// and the preview binding the create re-verdicts. `None` is every
    /// existing create (Existing destination); `Some` reaches the
    /// supervisor's allocation path. The binding's config revision must
    /// match what the helm resolved at preview time.
    pub github_checkout: Option<farhelm_proto::ResolvedGithubCheckout>,
    /// The create is a `farhelm spawn` on the asking session's own host,
    /// whose key lives only as long as the child; see
    /// `ControlMsg::CreateSession::key_lives_with_session`.
    pub key_lives_with_session: bool,
    /// The digest of an agent's request that a keyed retry is compared by
    /// instead of the resolved launch; see
    /// `ControlMsg::CreateSession::request_fingerprint`. `None` for every
    /// create the helm makes on the user's behalf.
    pub request_fingerprint: Option<String>,
}

/// A live connection to one supervisor, shared by every request in flight.
///
/// All methods take `&self` and the type is `Send + Sync`: axum handlers
/// hit it concurrently from many tasks, and multiplexing is what makes
/// that safe — requests are correlated by `req_id`, terminals by data
/// channel, and every outbound frame funnels through one writer task.
///
/// There is no reconnect. A lost connection is terminal for this value:
/// pending requests fail, terminals get a `Detached`, and later calls fail
/// fast rather than queueing onto a corpse. Reconnection with bounded
/// retries (R-HJNNB) arrives with the host registry.
pub struct SupervisorClient {
    /// What the peer said about itself when this connection came up. Fixed
    /// for the connection's whole life — a hello is exchanged once and
    /// never repeated — which is what makes retaining it here correct
    /// rather than a cache that could go stale. See [`PeerHello`].
    peer: PeerHello,
    /// Pin supplied when the transport opened this exact stream. Uninstall
    /// uses it to associate a live session list with its prepared peer.
    tailscale_peer: Option<Box<crate::ssh::tailscale::TailscaleSshAccess>>,
    /// The connection-is-dead flag both background halves publish to (see
    /// [`Self::closed`]). A RECEIVER, never a sender: holding a sender here
    /// would keep the channel alive past the tasks and, worse, invert the
    /// weak-handle discipline the two tasks are built on.
    closed: watch::Receiver<bool>,
    writer_tx: mpsc::Sender<Outbound>,
    pending: Mutex<Pending>,
    terminals: Mutex<HashMap<u32, TerminalHandle>>,
    /// In-flight attachment uploads, keyed by the same connection-unique
    /// data-channel ids `terminals` uses — the two maps share
    /// `next_channel`'s allocator (an upload and a terminal can never
    /// collide on one id) but not their entries, since an upload is a
    /// send-direction attachment while a terminal is receive-direction.
    ///
    /// An entry outlives the transfer it describes: it is created before
    /// `BeginUpload` goes out and removed only by the [`UploadGuard`] that
    /// owns it, never by the demultiplexer. Single ownership of the
    /// removal is what keeps the two sides from having to agree about
    /// timing — the demux only ever publishes into an entry it knows is
    /// there, including the terminal outcome, and the owner decides when
    /// the upload is finished with.
    uploads: Mutex<HashMap<u32, watch::Sender<UploadProgress>>>,
    /// Receive-direction reads share the channel allocator, never terminal
    /// routing or upload lifecycle. The consumer guard owns retirement.
    downloads: Mutex<HashMap<u32, downloads::DownloadHandle>>,
    /// Bidirectional raw TCP channels. Their futures own route retirement;
    /// demux only appends bounded bytes or publishes credit/terminal state.
    tcp_relays: Mutex<HashMap<u32, Arc<farhelm_proto::tcp_relay::TcpRelayState>>>,
    /// Outbound tunnels have one owner on a connection. The synchronous lock
    /// also lets cancellation withdraw an event receiver without an async task.
    tcp_tunnel_claim: std::sync::Mutex<tcp_relays::TunnelClaim>,
    /// Admission includes events queued for the tunnel manager and destination
    /// dials, not just channels which have already begun forwarding bytes.
    tcp_tunnel_admission: Arc<Semaphore>,
    /// Refusals of accepted tunnel connections which got no admission permit
    /// and are waiting for room in the writer queue (R-8GDN4). A separate pool
    /// because the admission pool is empty exactly when most of these are
    /// needed; bounded because each one is a parked task the supervisor caused.
    tcp_tunnel_refusals: Arc<Semaphore>,
    /// Whether this connection has already said that its outbound tunnels are
    /// full. A program that keeps retrying would otherwise log a line per
    /// attempt.
    outbound_cap_logged: AtomicBool,
    /// The desktop app's localhost tunnel connections this host carries, all
    /// its sessions together, counted apart from outbound tunnels (R-ES0QW). A
    /// count per client is a count per host, since a host has one live client
    /// and every relay ends with it.
    localhost_relays: Arc<Semaphore>,
    /// What [`Self::outbound_cap_logged`] is, for the localhost tunnels.
    localhost_cap_logged: AtomicBool,
    /// The connection-wide ration of bulk frames allowed to occupy the
    /// shared writer queue at once — see [`UPLOAD_ENQUEUE_FRAMES`].
    upload_enqueue: Arc<Semaphore>,
    /// How long a credit wait may go without an advancing ack before the
    /// transfer is declared stalled ([`UPLOAD_ACK_STALL_TIMEOUT`]),
    /// injectable so tests can observe the give-up without waiting out a
    /// production minute.
    upload_stall: Duration,
    next_req: AtomicU64,
    /// Wider than the wire's u32 on purpose: ids are never recycled (see
    /// `allocate_channel`), so the counter must be able to walk past the
    /// u32 range and fail allocation instead of wrapping back into it.
    next_channel: AtomicU64,
    /// Who answers a request the SUPERVISOR sends up this connection
    /// (`ControlMsg::AgentRequest`), and which host to answer it as.
    ///
    /// `None` for a connection nobody wired a handler into — every test
    /// double, and any future caller that has no fleet to describe. Such a
    /// connection still answers, with a refusal: a supervisor that
    /// forwarded a request is holding an agent's process open, and silence
    /// costs that agent the whole upcall budget.
    agent: Option<AgentUpcalls>,
    /// This connection's identity, for the life of the process — see
    /// [`SupervisorClient::connection_id`].
    connection_id: u64,
    /// Read-only answering tasks this connection currently owns, so
    /// connection death can end work being done only for its benefit. A
    /// started mutation is never in here; see
    /// [`SupervisorClient::abort_agent_tasks`].
    ///
    /// A `std::sync::Mutex` rather than the tokio one because every use is
    /// a push or a drain with no await inside — and because the pushing
    /// side ([`SupervisorClient::spawn_agent_answer`]) is called from the
    /// demultiplexer, which must not acquire an async lock that some other
    /// task could be holding across an await.
    agent_tasks: std::sync::Mutex<AgentTasks>,
    /// A test-only interruption between spawning an answer's work task and
    /// registering its abort handle, so the one interval retirement could
    /// once have slipped through can be produced on demand rather than
    /// raced for.
    ///
    /// See [`SupervisorClient::spawn_agent_answer`]'s "Registered before it
    /// can run" section for the property it exists to pin, and
    /// `an_answer_spawned_into_a_retirement_never_runs` for the fixture.
    #[cfg(test)]
    agent_spawn_seam: std::sync::Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    /// Whether this connection has already logged an agent refusal it could
    /// not enqueue — see [`SupervisorClient::refuse_agent_request`], whose
    /// failure mode floods by nature and is worth exactly one line.
    refusal_undeliverable_logged: AtomicBool,
    /// The connection-is-done signal, held so [`SupervisorClient::retire`]
    /// can end both background halves at a moment of the manager's
    /// choosing.
    ///
    /// A SENDER here, unlike `closed`'s receiver, and the two are the same
    /// channel: the tasks publish death into it, and this end injects it.
    /// The client holding one does not resurrect the weak-handle discipline
    /// the tasks are built on — a `watch` sender keeps no task alive and
    /// holds no transport — but it does mean nothing observes "all senders
    /// dropped" while the client lives, which is why both halves set the
    /// flag explicitly on their way out rather than relying on that.
    shutdown: watch::Sender<bool>,
    /// How many `SessionsChanged` hints the supervisor has sent on this
    /// connection. A counter in a `watch` rather than a queue, because a
    /// hint carries nothing but its arrival: a reader that missed three
    /// needs to know only that the count moved, and its ordering against a
    /// refresh (which hint a refresh STARTED after) is a comparison of
    /// counts. See [`Self::hints`].
    hints: watch::Sender<u64>,
}

impl Drop for SupervisorClient {
    /// Close the transport and cancel owned answers when the final handle goes.
    ///
    /// An answer task retains its own writer sender, so dropping this client's
    /// sender alone cannot close the queue. On a quiet connection nothing else
    /// would wake either transport half. Explicit retirement still handles
    /// withdrawal while callers retain handles; this is the final-owner backstop.
    fn drop(&mut self) {
        // Exclusive access needs no lock, and teardown must also release tasks
        // if earlier code poisoned the bookkeeping mutex while unwinding.
        let tasks = self
            .agent_tasks
            .get_mut()
            .unwrap_or_else(|e| e.into_inner());
        for handle in tasks.handles.drain(..) {
            handle.abort();
        }
        let _ = self.shutdown.send(true);
    }
}

/// The answering work one connection owns, plus the fact that decides
/// whether any MORE of it may start.
///
/// The flag is what makes "no answer starts after retirement, and no
/// read-only answer escapes its abort" a property of the code rather than of
/// the scheduler. Registration and the question "has this connection been
/// retired?" have to be answered under ONE lock hold, because they are the
/// two halves of a single decision: a listing registered after the last
/// drain would be a task nothing is left to abort, and a mutation let
/// through the gate after it would route to another host on behalf of a peer
/// that is provably gone. (A mutation is never registered at all; for it the
/// flag only decides whether it may start.) See
/// [`SupervisorClient::spawn_agent_answer`] for the start gate that makes
/// the decision reachable before the work has run.
///
/// Terminal, deliberately: a retired connection is never revived (the
/// manager builds a new one), so nothing ever clears the flag.
#[derive(Default)]
struct AgentTasks {
    /// The read-only WORK tasks' abort handles — not their owners'; see
    /// [`SupervisorClient::abort_agent_tasks`].
    handles: Vec<tokio::task::AbortHandle>,
    /// Whether [`SupervisorClient::abort_agent_tasks`] has run, i.e. this
    /// connection has been failed or retired.
    retired: bool,
}

/// Host connections identify the helm and associate any upcalls with the
/// host they came from. Plain supervisor tools do neither.
struct HostHandshake {
    helm: HelmHello,
    handler: crate::agent_requests::AgentRequestSlot,
    host: crate::store::HostId,
    tailscale_peer: Option<Box<crate::ssh::tailscale::TailscaleSshAccess>>,
}

/// What the supervisor did with a credential file delivery it accepted
/// ([`SupervisorClient::sync_credential_file`]); a refusal is an error instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CredentialFileSync {
    /// The slot holds the request's content, or no file for a removal.
    Synced,
    /// Nothing was applied: the request's order was not above `tried`,
    /// the slot's last tried order (the last one whose file operation the
    /// supervisor attempted there). Some other sender, such as a helm that
    /// took the supervisor over, delivered there with higher orders; a
    /// caller that still wants its content in place resends it above
    /// `tried` (R-0FYHC).
    Behind { tried: u64 },
    /// Nothing was applied, whatever the order: a helm connection the
    /// supervisor admitted after this one has since sent it a credential
    /// file, and it takes none from an older connection after that
    /// ([`ControlMsg::CredentialFileReplaced`], R-4FXJF). What the delivery
    /// makes of it depends on whether this is still the host's newest
    /// connection (R-0FYHC).
    Replaced,
}

/// The supervisor finished its hello but refused this helm. Retain the
/// host identity so recovery can distinguish a new owner from a new host.
#[derive(Debug, thiserror::Error)]
#[error("the host is managed by another Farhelm ({})", owner.tag)]
pub(crate) struct HelmOwnershipRefused {
    pub(crate) owner: HelmOwnerRefusal,
    pub(crate) host_identity: Option<String>,
}

/// What one connection needs to answer an agent's question: the shared
/// handler slot, who to answer as, and this connection's ration of
/// concurrent answers.
///
/// The ORIGIN is here because it is the thing the handler cannot work out
/// for itself. An upcall arrives on exactly one host actor's connection,
/// and that host is by construction the asking session's own — which is how
/// `current` gets answered (see [`crate::agent_requests`]'s module docs) —
/// while the connection id is what lets the handler check that this
/// connection is still the one that host is served by.
#[derive(Clone)]
struct AgentUpcalls {
    handler: crate::agent_requests::AgentRequestSlot,
    host: crate::store::HostId,
    connection: u64,
    /// [`AGENT_ANSWER_SLOTS`] permits, shared by every answer on this
    /// connection.
    permits: Arc<Semaphore>,
}

/// In-flight requests plus the connection-dead flag, under one mutex on
/// purpose: `fail_all` sets `closed` and drains the map in a single lock
/// hold, and `request` checks the flag and inserts under that same lock.
/// Anything looser leaves a window where a request observes "not closed",
/// is preempted by the drain, and then inserts a sender nobody will ever
/// complete — a permanently hung HTTP handler. Keeping the flag inside
/// the guarded state makes that invariant structural instead of a
/// comment on an atomic that was only ever touched under the lock anyway.
#[derive(Default)]
struct Pending {
    map: HashMap<u64, oneshot::Sender<ControlMsg>>,
    /// Set when either half of the connection dies (read EOF/error in the
    /// demux loop, or a write failure in the writer task). Requests made
    /// afterwards fail immediately rather than queueing onto a connection
    /// that will never answer.
    closed: bool,
}

/// Hand out the next terminal channel id. Ids are never recycled within a
/// connection's lifetime; allocation fails once the u32 wire range is spent.
///
/// Recycling — even "carefully", skipping ids still present in `terminals`
/// — is unsound, because absence from that map does not mean an id is
/// retired end-to-end. Callers keep the raw number after their map entry is
/// gone: every cleanup path calls `detach(channel)` unconditionally,
/// including after a server-side `Detached` already removed the entry, and
/// frames addressed to a dead channel can still be in flight on the wire.
/// A recycled id would let that stale cleanup tear down the new owner, or
/// route a stale frame into it. Making ids unique for the connection's
/// lifetime closes the whole class.
///
/// The cost is exhaustion after `u32::MAX` attachments on one connection,
/// which no real deployment approaches; if it ever happens, a clean attach
/// error (reconnect recovers, since ids are per-connection) beats silent
/// cross-attachment corruption. The backing counter is u64, so it does not
/// itself wrap; once past the u32 range every later call keeps failing.
///
/// Id 0 is never produced — the counter starts at 1, because 0 is the
/// control channel and the supervisor rejects an Attach naming it.
fn allocate_channel(next_channel: &AtomicU64) -> anyhow::Result<u32> {
    let id = next_channel.fetch_add(1, Ordering::Relaxed);
    u32::try_from(id)
        .map_err(|_| anyhow::anyhow!("terminal channel ids exhausted on this connection"))
}

/// The refusal an agent gets when this connection cannot take its question
/// right now.
///
/// [`farhelm_proto::ErrorKind::Unavailable`] rather than `Internal`,
/// because every case it covers is transient and the caller's correct
/// response is to try again: a helm that has not finished starting will
/// have finished in a moment, a connection at its concurrent-answer limit
/// will have a slot shortly, and a connection with no handler belongs to a
/// caller that is not serving a fleet at all. Each message names its own
/// remedy, because "retry" is right for the first two and "there is nothing
/// here to ask" for the third.
fn not_ready(message: &str) -> farhelm_proto::AgentOutcome {
    farhelm_proto::AgentOutcome::Err {
        kind: farhelm_proto::ErrorKind::Unavailable,
        message: message.to_string(),
    }
}

/// The error for any request answered with a correlated reply of
/// the wrong variant — see [`SupervisorTransportError::SentWrongReply`].
///
/// Every request wrapper that checks its reply variant routes a mismatch
/// here, so no wrong reply is ever rendered with `{:?}` (see `reply` below
/// for what that cost). The phase claim it makes ("it was sent") is true of
/// all of them, and it is load-bearing for the verbs an agent can drive
/// across two hops (`stop`, `rename`, `restart`, the creates): there a wrong
/// answer has to keep that fact rather than degrade into an untyped protocol
/// complaint, because a peer that answered `CreateSession` with something
/// other than `SessionCreated` may still have started a session whose id the
/// caller can no longer learn.
///
/// BOTH sides are `ControlMsg` variant NAMES rather than messages, because
/// this string is rendered into an agent-facing error chain and re-encoded
/// into the agent's own reply frame: a message carries session ids, raw
/// invocations and cwds, and a reply message carries however many megabytes
/// the peer chose to send. See [`SupervisorTransportError::SentWrongReply`]'s
/// `reply` field for what the unbounded rendering actually cost.
fn wrong_reply(request: &'static str, reply: &ControlMsg) -> anyhow::Error {
    anyhow::Error::new(SupervisorTransportError::SentWrongReply {
        request,
        reply: reply.variant_name(),
    })
}

/// The answer an upcall gets when the task that was preparing it DIED —
/// panicked, or ended in any way that produced no outcome of its own.
///
/// It exists because "the answer task is gone" is not a state the rest of
/// the relay can observe. The connection stays healthy, so nothing calls
/// `fail_all`; the supervisor's pending entry stays in a LIVE link's map,
/// so its answer-budget expiry retains the mutation's delete fence and then
/// waits for a resolution that can no longer come. The asking session would
/// get a timeout and the asker's session id would stay fenced against
/// deletion for the rest of the connection's life. So the supervising task
/// answers on the dead one's behalf, which both frees the fence and tells
/// the asker something true.
///
/// A MUTATION gets [`farhelm_proto::ErrorKind::Timeout`] and the
/// check-before-retrying remedy for the same reason every other
/// delivered-outcome-unknown ending does: the handler had already begun,
/// and this side cannot know how far it got. For Replace, the old session
/// can look unchanged even after the new one started. A listing gets the ordinary
/// retry-safe refusal, having changed nothing whatever it did.
fn panic_fallback(mutation_remedy: Option<&str>) -> farhelm_proto::AgentOutcome {
    let Some(remedy) = mutation_remedy else {
        return not_ready("the helm failed while answering this request; retry");
    };
    farhelm_proto::AgentOutcome::Err {
        kind: farhelm_proto::ErrorKind::Timeout,
        message: format!(
            "the helm failed while performing this request, so the outcome is unknown — {remedy}"
        ),
    }
}

/// Encode one `AgentResponse`, substituting a small refusal for a reply
/// that would not fit in a frame.
///
/// The size check is what keeps ONE oversized answer from costing the whole
/// connection. Frames are encoded by the writer task, which discovers a
/// too-large body only as a write error it cannot attribute — and treats it
/// exactly like a broken transport, tearing down the multiplexed connection
/// that carries every terminal, upload and request for this host. Checking
/// here lets the request that caused it fail alone (see
/// [`Frame::exceeds_max_len`], which exists for this).
///
/// It is a BACKSTOP, not the bound: the listing handler holds its own reply
/// under a byte allowance well below the frame limit and the CLI caps its
/// column widths, so a well-behaved helm never reaches this. It is here
/// because "well-behaved" is an assumption about code on the other side of
/// a trait object, and the cost of the assumption being wrong is a
/// connection rather than a request.
///
/// `Internal` rather than `Unavailable`: nothing about retrying or waiting
/// changes the answer, since the same question would produce the same
/// oversized reply.
///
/// ## When the caller has to check before trying again
///
/// A replacement that always said `Internal` could DOWNGRADE the answer it
/// was replacing, and the case is not hypothetical: an outcome that already
/// carries [`farhelm_proto::ErrorKind::Timeout`] is the relay's
/// "queued, outcome unknown" verdict on a mutation (R-56C4C, R-HPPNW), built by
/// [`crate::agent_requests`]'s `transport_outcome` out of an error chain
/// this side does not control the length of. Rewriting that to `Internal`
/// tells the asking agent "this should not happen" about a mutation — a
/// rename/stop/restart, or a create/clone — that may well have taken
/// effect: the exact substitution the mutation vocabulary exists to
/// prevent, arrived at through a size check.
/// So the kind and the check-before-retrying remedy survive the
/// replacement; only the oversized prose is dropped.
///
/// The kind decides whether to preserve a timeout. The verb decides what
/// to check. A successful Replace can also lose its answer here. The new
/// session and the cleanup notice can each fit in a frame even when the
/// combined reply doesn't. In that case the caller loses the new ID.
fn agent_response_frame(
    req_id: u64,
    outcome: farhelm_proto::AgentOutcome,
    mutation_remedy: Option<&str>,
) -> Frame {
    // Read before `outcome` moves into the frame; nothing is cloned.
    let outcome_unknown = matches!(
        &outcome,
        farhelm_proto::AgentOutcome::Err {
            kind: farhelm_proto::ErrorKind::Timeout,
            ..
        } | farhelm_proto::AgentOutcome::Ok {
            reply: farhelm_proto::AgentReply::Replaced { .. },
        }
    );
    let frame = Frame::control(&ControlMsg::AgentResponse { req_id, outcome });
    if frame.exceeds_max_len() {
        warn!(
            req_id,
            bytes = frame.encoded_len(),
            outcome_unknown,
            "an agent reply exceeded the protocol's frame limit and was replaced by a refusal"
        );
        let replacement = if outcome_unknown {
            farhelm_proto::AgentOutcome::Err {
                kind: farhelm_proto::ErrorKind::Timeout,
                message: format!(
                    "the reply to this request is too large to send, so the outcome is unknown \
                     — {}",
                    mutation_remedy.unwrap_or(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY)
                ),
            }
        } else {
            farhelm_proto::AgentOutcome::Err {
                kind: farhelm_proto::ErrorKind::Internal,
                message: "the reply to this request is too large to send".to_string(),
            }
        };
        return Frame::control(&ControlMsg::AgentResponse {
            req_id,
            outcome: replacement,
        });
    }
    frame
}

/// Enqueue one answered `AgentResponse`, carrying its admission permit onto
/// the writer queue.
///
/// The permit is MOVED into the queued item rather than dropped when this
/// returns, which is what makes [`AGENT_ANSWER_SLOTS`] bound queued bytes
/// as well as concurrent work: the allowance comes back when the writer has
/// written the frame, so a connection can never hold more than its slots'
/// worth of near-frame-sized answers in the shared queue at once. Releasing
/// it at enqueue time — the shape this replaces — let each answer free its
/// slot the moment the frame was accepted, so a slow-but-progressing
/// transport could accumulate a queue of megabyte replies ahead of every
/// keystroke on the connection. It is the same discipline uploads already
/// use; see [`Outbound`].
async fn send_agent_outcome(
    writer_tx: &mpsc::Sender<Outbound>,
    req_id: u64,
    outcome: farhelm_proto::AgentOutcome,
    mutation_remedy: Option<&'static str>,
    allowance: OwnedSemaphorePermit,
) {
    let frame = agent_response_frame(req_id, outcome, mutation_remedy);
    let _ = writer_tx
        .send(Outbound {
            frame,
            _allowance: Some(allowance),
        })
        .await;
}

/// Tell one terminal it is finished, without ever blocking and without
/// ever needing queue capacity.
///
/// Publishing on the handle's out-of-band watch rather than pushing a
/// `TermEvent` is what makes this always possible. Every caller is on the
/// shared demux path — the multiplexed reader loop, or `fail_all` running
/// from either connection half — where blocking on one terminal's bounded
/// queue would stall every OTHER terminal, request, and control reply on
/// the connection (see `dispatch`'s head-of-line note). Yet the notice
/// must not be dropped either: a client that never learns it was detached
/// shows a live-looking terminal that has silently stopped.
///
/// The first reason wins. A terminal is detached once, and a later cause
/// (the connection dying after a takeover already landed) must not rewrite
/// the specific reason the user is shown.
fn signal_detached(handle: &TerminalHandle, reason: Detach) {
    handle.detach.send_if_modified(|current| {
        if current.is_some() {
            return false;
        }
        *current = Some(reason);
        true
    });
}

/// Publish one upload's terminal outcome, without ever blocking and
/// without removing the entry that carries it.
///
/// `signal_detached`'s upload twin, down to the first-reason-wins rule and
/// the reason it exists: the callers are the shared demux path and
/// `fail_all`, where blocking on anything one relay owns would stall every
/// other transfer, terminal and reply on the connection.
///
/// The first reason wins because it is the one that actually ended the
/// transfer — a connection death arriving after the supervisor already
/// explained itself must not overwrite "disk full" with "connection lost".
/// The retained entry (see `UploadProgress::ended`) is what lets a relay
/// that was not watching at this instant still read the reason later.
fn end_upload(progress: &watch::Sender<UploadProgress>, end: UploadEnd) {
    progress.send_if_modified(|p| {
        if p.ended.is_some() {
            return false;
        }
        p.ended = Some(end);
        true
    });
}

impl SupervisorClient {
    /// Perform the hello handshake and start the demux loop. Fails fast
    /// on protocol-version mismatch — the R-7H7DZ skew rule fires here,
    /// at connection time, not on first use.
    ///
    /// The hello does NOT declare this connection the owning helm's, so the
    /// supervisor never sends it agent requests or change hints. That is
    /// right for every caller of this constructor, which has no
    /// agent-request handler to answer with; the host connection uses
    /// [`Self::start_for_host`] instead.
    pub async fn start<R, W>(r: R, w: W) -> anyhow::Result<Arc<SupervisorClient>>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        Self::start_with_stall_timeout(r, w, WRITER_STALL_TIMEOUT).await
    }

    /// Like [`Self::start`], but with the writer's no-progress window
    /// supplied explicitly — the seam tests use to observe a wedged-peer
    /// teardown without waiting out a full production minute.
    pub async fn start_with_stall_timeout<R, W>(
        r: R,
        w: W,
        writer_stall: Duration,
    ) -> anyhow::Result<Arc<SupervisorClient>>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        Self::start_with_stall_timeouts(r, w, writer_stall, UPLOAD_ACK_STALL_TIMEOUT).await
    }

    /// Like [`Self::start_with_stall_timeout`], but also overriding the
    /// upload credit wait's no-progress window
    /// ([`UPLOAD_ACK_STALL_TIMEOUT`]).
    ///
    /// The two bounds are separate parameters because they catch different
    /// peers: `writer_stall` catches a transport that accepts no bytes at
    /// all, `upload_stall` a supervisor that is reading happily and simply
    /// never acknowledges an upload. A test for one wants the other left
    /// at its production value, so that a bug in the bound under test
    /// cannot be masked by the other firing first.
    pub async fn start_with_stall_timeouts<R, W>(
        r: R,
        w: W,
        writer_stall: Duration,
        upload_stall: Duration,
    ) -> anyhow::Result<Arc<SupervisorClient>>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        Self::start_with_seams(r, w, writer_stall, upload_stall, None, None).await
    }

    /// Like [`Self::start`], but able to answer the supervisor's agent
    /// upcalls — the shape the connection manager uses for every real host
    /// (PROTOCOL_VERSION 13).
    ///
    /// The hello carries the helm's durable identity, which lets
    /// the supervisor route its sessions' agent requests here whatever is
    /// on screen.
    ///
    /// The handler arrives as a SLOT rather than a value, and reading it
    /// per request rather than capturing it here is what closes a startup
    /// window: actors begin dialling before the helm's `AppState` (and so
    /// the handler) exists, and a connection that captured `None` at that
    /// moment would answer "not ready" for the rest of its life. See
    /// [`crate::agent_requests::AgentRequestSlot`].
    pub async fn start_for_host<R, W>(
        r: R,
        w: W,
        handler: crate::agent_requests::AgentRequestSlot,
        host: crate::store::HostId,
        helm: HelmHello,
    ) -> anyhow::Result<Arc<SupervisorClient>>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        Self::start_for_host_with_heartbeat(r, w, handler, host, helm, false, None).await
    }

    /// Enable `heartbeat` when the proxy has an input deadline (R-D7275 says
    /// which connections have one). The writer emits an
    /// empty channel-zero data frame every 30 seconds, independently of requests
    /// or cache work. See R-GFD8X for compatibility with older peers.
    pub(crate) async fn start_for_host_with_heartbeat<R, W>(
        r: R,
        w: W,
        handler: crate::agent_requests::AgentRequestSlot,
        host: crate::store::HostId,
        helm: HelmHello,
        heartbeat: bool,
        tailscale_peer: Option<Box<crate::ssh::tailscale::TailscaleSshAccess>>,
    ) -> anyhow::Result<Arc<SupervisorClient>>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        Self::start_with_seams(
            r,
            w,
            WRITER_STALL_TIMEOUT,
            UPLOAD_ACK_STALL_TIMEOUT,
            Some(HostHandshake {
                helm,
                handler,
                host,
                tailscale_peer,
            }),
            heartbeat.then_some(Duration::from_secs(30)),
        )
        .await
    }

    /// Every knob the constructors above vary, in one place, so that the
    /// handshake and task wiring exist exactly once.
    ///
    /// The agent origin also needs this connection's freshly allocated id,
    /// so it is only constructed after a successful hello.
    async fn start_with_seams<R, W>(
        r: R,
        w: W,
        writer_stall: Duration,
        upload_stall: Duration,
        mut agent: Option<HostHandshake>,
        heartbeat: Option<Duration>,
    ) -> anyhow::Result<Arc<SupervisorClient>>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        // Byte-level write progress, so the writer task below can tell a
        // slow supervisor from one that has stopped consuming.
        let (w, bytes_written) = ProgressWrite::new(w);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        let hello = if let Some(agent) = &agent {
            handshake_as_helm(&mut reader, &mut writer, agent.helm.clone()).await?
        } else {
            handshake(&mut reader, &mut writer, "helm").await?
        };
        // Retained rather than discarded: the peer's identity and build
        // reach this process exactly once, here. See [`PeerHello`].
        // The handshake guarantees the reply is a `Hello` (anything else is
        // already an `Err` above), so the `else` arm below is unreachable
        // in practice — it is written as a hard failure rather than a
        // silent default so a future change to that guarantee cannot
        // quietly hand every host a `None` identity.
        let peer = match hello {
            ControlMsg::Hello {
                host_identity,
                helm_owner_refusal: Some(owner),
                ..
            } => {
                return Err(HelmOwnershipRefused {
                    owner,
                    host_identity,
                }
                .into());
            }
            ControlMsg::Hello {
                build_version,
                host_identity,
                claude_direct_supported,
                ..
            } => PeerHello {
                build_version,
                host_identity,
                claude_direct_supported,
            },
            other => bail!("handshake returned a non-hello reply: {other:?}"),
        };

        let (writer_tx, mut writer_rx) = mpsc::channel::<Outbound>(SUPERVISOR_WRITER_QUEUE);
        let (connection_done, _) = watch::channel(false);

        let connection_id = NEXT_CONNECTION_ID.fetch_add(1, Ordering::Relaxed);
        let tailscale_peer = agent.as_mut().and_then(|host| host.tailscale_peer.take());
        let agent = agent.map(|HostHandshake { handler, host, .. }| AgentUpcalls {
            handler,
            host,
            connection: connection_id,
            permits: Arc::new(Semaphore::new(AGENT_ANSWER_SLOTS)),
        });

        let client = Arc::new(SupervisorClient {
            peer,
            tailscale_peer,
            closed: connection_done.subscribe(),
            writer_tx,
            pending: Mutex::new(Pending::default()),
            terminals: Mutex::new(HashMap::new()),
            uploads: Mutex::new(HashMap::new()),
            downloads: Mutex::new(HashMap::new()),
            tcp_relays: Mutex::new(HashMap::new()),
            tcp_tunnel_claim: std::sync::Mutex::new(tcp_relays::TunnelClaim::default()),
            tcp_tunnel_admission: Arc::new(Semaphore::new(
                farhelm_proto::MAX_TCP_TUNNEL_CONNECTIONS,
            )),
            tcp_tunnel_refusals: Arc::new(Semaphore::new(
                farhelm_proto::MAX_TCP_TUNNEL_CONNECTIONS,
            )),
            outbound_cap_logged: AtomicBool::new(false),
            localhost_relays: Arc::new(Semaphore::new(farhelm_proto::MAX_TCP_TUNNEL_CONNECTIONS)),
            localhost_cap_logged: AtomicBool::new(false),
            upload_enqueue: Arc::new(Semaphore::new(UPLOAD_ENQUEUE_FRAMES)),
            upload_stall,
            next_req: AtomicU64::new(1),
            // Channel 0 is the control channel; attachments start at 1.
            next_channel: AtomicU64::new(1),
            agent,
            connection_id,
            agent_tasks: std::sync::Mutex::new(AgentTasks::default()),
            #[cfg(test)]
            agent_spawn_seam: std::sync::Mutex::new(None),
            refusal_undeliverable_logged: AtomicBool::new(false),
            shutdown: connection_done.clone(),
            hints: watch::channel(0).0,
        });

        // A `Weak`, deliberately: the client owns `writer_tx`, so a
        // strong handle here would be a cycle — `writer_rx.recv()` only
        // returns `None` once every sender is gone, and the task would
        // be holding one alive through its own `Arc`. The task would
        // then park forever after the read side died, leaking itself,
        // the channel, and the whole client. Upgrading only to report a
        // failure keeps the client droppable — which requires the demux
        // task below to be weak too, or the cycle just moves there.
        let wclient = Arc::downgrade(&client);
        let writer_done = connection_done.clone();
        let mut writer_cancel = connection_done.subscribe();
        tokio::spawn(async move {
            // Keep the timer in the writer rather than enqueueing from a
            // refresh task. Cache/database stalls cannot stop it, and a full
            // outbound queue cannot hide a due heartbeat behind bulk work.
            let mut heartbeat = heartbeat.map(|period| {
                let mut timer =
                    tokio::time::interval_at(tokio::time::Instant::now() + period, period);
                timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                timer
            });
            loop {
                let item = tokio::select! {
                    biased;
                    _ = writer_cancel.changed() => break,
                    _ = async {
                        match heartbeat.as_mut() {
                            Some(timer) => { timer.tick().await; }
                            None => std::future::pending::<()>().await,
                        }
                    } => Some(Frame::data(0, Vec::new()).into()),
                    item = writer_rx.recv() => item,
                };
                // Held across the write, not just up to it: an upload's
                // queue allowance is returned when this value drops, and
                // returning it early would let the next bulk frame take
                // the slot while this one is still occupying the writer.
                let Some(item) = item else {
                    break;
                };
                let frame = &item.frame;
                // Logged, not swallowed: a write failure here (broken
                // ssh pipe, dead socket) is the one diagnostic that
                // explains why every later request starts failing. A
                // supervisor that stops consuming entirely is treated the
                // same way and for the same reason as the supervisor's own
                // writer treats a stalled helm — see
                // `write_frame_before_stall`: without a bound, bounding
                // the outbound queue would let a wedged peer park this
                // task and every producer behind it forever.
                // A live peer may make slow progress for arbitrarily long,
                // but retirement must release an in-flight write immediately.
                // Cancelling mid-frame is safe only because this path closes
                // the transport instead of attempting another frame on it.
                let result = tokio::select! {
                    _ = writer_cancel.changed() => break,
                    result = write_frame_before_stall(
                        &mut writer, &bytes_written, frame, writer_stall,
                    ) => result,
                };
                if let Err(e) = result {
                    warn!(error = %e, "frame write to supervisor failed");
                    // The write half dying must fail waiters too: a
                    // half-broken pipe (remote stops reading, keeps
                    // writing) never EOFs the read half, so without this
                    // a request already in `pending` when the write broke
                    // would hang its HTTP handler forever.
                    if let Some(client) = wclient.upgrade() {
                        client.fail_all("supervisor connection lost").await;
                    }
                    let _ = writer_done.send(true);
                    return;
                }
            }
            // Closing this half is also terminal for the connection. Tell
            // the demux to drop its read future rather than leaving a
            // generic split stream alive behind the closed writer.
            let _ = writer_done.send(true);
            // Final-owner drop and explicit retirement both signal shutdown.
            // Closing the writer matters for generic split streams, whose
            // other half may otherwise keep the peer's read alive.
            let _ = writer.shutdown().await;
        });

        // Weak here too, and for the same reason as the writer task: a
        // strong handle would keep `writer_tx` alive, which keeps the
        // writer task parked, which holds the transport's write half
        // open — so dropping every external handle to a HEALTHY client
        // would tear nothing down, the peer would never see a close, and
        // (over ssh) the child process would never be reaped. With both
        // tasks weak, the last external drop closes the write half, the
        // peer EOFs, and this loop unwinds.
        // The upgrade happens per frame, never across the read: holding
        // a strong handle while parked in `read_frame` — where this loop
        // spends essentially all its time — would defeat the point.
        let demux = Arc::downgrade(&client);
        let reader_done = connection_done;
        let mut reader_cancel = reader_done.subscribe();
        tokio::spawn(async move {
            loop {
                let frame = tokio::select! {
                    // `break`, not `return`: cancellation is the manager
                    // withdrawing this connection ([`SupervisorClient::retire`])
                    // or the writer half having already died, and BOTH leave
                    // requests sitting in `pending` whose frames the writer
                    // queue accepted. Returning here skipped the `fail_all()`
                    // tail below and left every one of them parked on a
                    // `oneshot` nothing would ever complete — for an agent's
                    // rename/stop/restart, a supervisor-side delete fence held
                    // against the asking session for the life of the process
                    // while its host reconnected happily on a new connection.
                    // Every ending of this loop must drain, so they all leave
                    // it the same way.
                    _ = reader_cancel.changed() => break,
                    frame = reader.read_frame() => frame,
                };
                match frame {
                    Ok(Some(frame)) => match demux.upgrade() {
                        Some(client) => {
                            if let Err(e) = client.dispatch(frame).await {
                                // Parse errors can quote the supervisor's malformed input.
                                warn!(error = %crate::manager::peer_text(&format!("{e:#}")), "invalid frame from supervisor");
                                break;
                            }
                        }
                        None => break,
                    },
                    Ok(None) => break,
                    Err(e) => {
                        warn!(error = %e, "supervisor connection lost");
                        break;
                    }
                }
            }
            if let Some(client) = demux.upgrade() {
                client.fail_all("supervisor connection lost").await;
            }
            let _ = reader_done.send(true);
        });

        Ok(client)
    }

    /// Declare the connection dead: detach every terminal, abort every
    /// in-flight upload, fail every pending request, and make later
    /// requests fail fast. Idempotent, and called from BOTH halves — the
    /// demux loop on read EOF/error, the writer task on write failure —
    /// because either half dying alone (a half-broken ssh pipe) leaves
    /// the other alive and waiters hung. The demux loop also arrives here
    /// by way of the shutdown signal, which is how a manager-driven
    /// [`Self::retire`] drains what the connection was carrying instead of
    /// abandoning it.
    ///
    /// Terminals and uploads each get an explicit out-of-band notice
    /// (`signal_detached`, `end_upload` on the upload's watch); pending
    /// requests are failed by dropping their oneshot senders, which makes
    /// `request()` return [`SupervisorTransportError::SentUnanswered`]
    /// instead of hanging an HTTP handler. That variant rather than the
    /// other one is the whole point of draining here: every entry in this
    /// map belongs to a frame the writer queue already accepted, so a
    /// caller must be told its request may have been acted on.
    ///
    /// Terminals are DRAINED here while uploads are only marked: a
    /// terminal's consumer owns its receiver and learns the reason from
    /// it, whereas an upload's reason lives in the map entry until the
    /// [`UploadGuard`] that owns the transfer retires it. Draining
    /// uploads would throw that reason away in exactly the case it is
    /// most needed — a relay parked between body chunks when the
    /// supervisor died.
    async fn fail_all(&self, reason: &str) {
        let mut terms = self.terminals.lock().await;
        for (_, handle) in terms.drain() {
            signal_detached(&handle, Detach::other(reason));
        }
        drop(terms);
        let uploads = self.uploads.lock().await;
        for progress in uploads.values() {
            end_upload(progress, UploadEnd::local(reason));
        }
        drop(uploads);
        for route in self.downloads.lock().await.values() {
            if route.end.borrow().is_none() {
                route.end.send_replace(Some(Err(reason.to_string())));
            }
        }
        for state in self.tcp_relays.lock().await.values() {
            state.finish(Err(reason.to_string()));
        }
        self.tcp_tunnel_admission.close();
        self.tcp_tunnel_refusals.close();
        self.localhost_relays.close();
        *self
            .tcp_tunnel_claim
            .lock()
            .expect("TCP tunnel claim mutex poisoned") = tcp_relays::TunnelClaim::Closed;
        // Flag and drain in one lock hold; see `Pending` for why.
        let mut pending = self.pending.lock().await;
        pending.closed = true;
        pending.map.clear();
        drop(pending);
        // Agent answers are the one kind of work this connection does on
        // somebody ELSE's behalf, so they are the one kind that has to be
        // stopped explicitly rather than merely failed: the supervisor that
        // asked has already been told (its own teardown fails every upcall
        // it was carrying), and what remains is a fleet listing being
        // assembled — a database walk and a reply that can reach megabytes
        // — for a peer that can no longer receive it.
        self.abort_agent_tasks();
    }

    /// Stop every read-only answer this connection is assembling, and let
    /// no further answer of any kind start.
    ///
    /// Shared by the two endings that must not leave one running: the
    /// connection dying ([`Self::fail_all`]) and the manager withdrawing
    /// the connection ([`Self::retire`]). Dropping an `AbortHandle` does
    /// not abort anything, so nothing but this call ends that work.
    ///
    /// These handles are the WORK tasks, not their supervisors (see
    /// [`Self::spawn_agent_answer`]). Each supervisor observes its task's
    /// cancellation, sends nothing, and releases the admission slot — the
    /// one termination that is deliberately not answered, because this is
    /// exactly the case where the peer is already gone.
    ///
    /// Only READ-ONLY answers are in the list. A mutation that has started
    /// is deliberately absent and runs to completion: the helm owns an
    /// accepted action, and stopping one at an arbitrary await would leave
    /// it half done at its target host (see [`Self::spawn_agent_answer`],
    /// "A started mutation belongs to the helm"). A mutation that has NOT
    /// started is still covered, by the retired flag below rather than by
    /// the list: it is aborted at its start gate and never runs.
    ///
    /// Marks the connection retired in the SAME lock hold that drains the
    /// handles, which is what closes the door behind it: an answer whose
    /// task was spawned but not yet registered would otherwise be inserted
    /// into a list this call had already emptied and run on unabortably.
    /// See [`AgentTasks`] and [`Self::spawn_agent_answer`].
    fn abort_agent_tasks(&self) {
        let handles = {
            let mut tasks = self.agent_tasks.lock().expect("agent task list poisoned");
            tasks.retired = true;
            std::mem::take(&mut tasks.handles)
        };
        for handle in handles {
            handle.abort();
        }
    }

    /// End this connection because the manager has stopped publishing it —
    /// a retarget, an adoption, a reconnect, or a retired host entry.
    ///
    /// Synchronous, and callable from inside a `watch::send_modify`
    /// closure, because that is where a client is withdrawn (see
    /// `manager::HostActor::publish_refresh`). Withdrawal must not wait for
    /// the final `Arc` drop: callers may still own this obsolete client.
    /// It does exactly two things:
    ///
    /// - aborts the read-only answering tasks, which is what stops a fleet
    ///   listing being assembled for a peer nobody will accept an answer
    ///   from, and keeps any mutation not yet started from starting (a
    ///   started one runs on; see [`Self::abort_agent_tasks`]);
    /// - signals both background halves, which shuts the write half and
    ///   lets the transport (an ssh child, a socket) actually close.
    ///
    /// Signalling the halves is also what FAILS this connection's pending
    /// requests, and that is a requirement rather than a side effect: the
    /// demux loop answers the signal by breaking into [`Self::fail_all`],
    /// so a request whose frame the writer queue had already accepted comes
    /// back as [`SupervisorTransportError::SentUnanswered`] instead of
    /// waiting on a connection nobody is reading any more. A retirement is
    /// ordinary — a reconnect, a retarget, an adoption — so the waiter is
    /// typically an agent's rename/stop/restart being relayed to this host,
    /// and the supervisor that asked holds a delete fence until it hears
    /// something back. Retiring without draining strands that fence for the
    /// life of the process, on a fleet that has otherwise recovered.
    /// Asynchronous only in the sense that the drain happens on the demux
    /// task rather than under this call.
    ///
    /// The destructor provides the same cleanup once no handle remains,
    /// but waiting for it would let an in-flight listing finish against a
    /// connection the registry replaced. For a host listing that means
    /// naming the OLD connection's row as the asking session's `current`
    /// host after that row's machine has already changed. Retiring explicitly
    /// makes withdrawal and teardown the same event.
    ///
    /// Idempotent: a second call re-signals a flag that is already set and
    /// drains an empty task list.
    pub(crate) fn retire(&self) {
        self.abort_agent_tasks();
        let _ = self.shutdown.send(true);
    }

    /// Route one inbound frame to whoever is waiting for it: data frames
    /// to their terminal, replies to the request that carries their
    /// `req_id`, `Detached` to the terminal it names, `ReplayComplete`
    /// (PLAN_M5.md item 4) into that SAME terminal's data queue rather
    /// than its detach watch (see [`TermEvent::ReplayComplete`]'s docs for
    /// why), and — PLAN_M4.md item 5's upload vocabulary —
    /// `UploadAck`/`UploadAborted` to the upload it names by `channel`,
    /// the same channel-correlated, no-`req_id` shape `Detached` already
    /// uses.
    ///
    /// A frame for a channel or request that no longer exists is dropped:
    /// that is the normal outcome of a detach racing in-flight output.
    /// Malformed control JSON is different. Framing has no
    /// resynchronization or way to recover the `req_id`, so keeping the
    /// connection alive could strand the corresponding request forever;
    /// it is returned as a fatal protocol error.
    ///
    /// A reply correlated to a `req_id` this connection NEVER ISSUED is
    /// fatal for the same reason and not for the "no longer exists" one —
    /// see the arm itself, which is where the distinction between an
    /// impossible correlation and an ordinary late answer is drawn.
    ///
    /// The `req_id != 0` guard is the protocol's "not tied to any
    /// request" rule (see `ControlMsg::Error`): request ids start at 1, so
    /// an `Error` carrying 0 is unsolicited and falls through to the log
    /// rather than completing somebody's request.
    ///
    /// # Why this hop detaches instead of backpressuring
    ///
    /// Every other bounded hop on the terminal path answers a full queue
    /// by blocking, which propagates backpressure upstream to the
    /// supervisor's sender for the attachment, which coalesces its screen
    /// updates. This one must not, and the
    /// asymmetry is deliberate (PLAN_M2_5.md calls it the one failure this
    /// hop must never have): every terminal, every pending request, and
    /// the control channel itself are multiplexed over the SINGLE reader
    /// loop that calls this function. Awaiting capacity on one terminal's
    /// channel would stall all of them — one wedged client terminal freezing
    /// every other session's output and every control reply on the
    /// connection.
    ///
    /// So a full per-terminal queue is treated as that terminal being
    /// stalled: `try_send` never blocks, the upstream attachment is torn
    /// down with a `Detach`, and the terminal gets a final
    /// [`TermEvent::Detached`] carrying the same
    /// `DETACH_REASON_STALLED` string the supervisor's own stall detach
    /// uses (they must be identical — that is why the constant exists).
    /// Losing the tail of a wedged terminal's output is the accepted cost;
    /// it is bounded, visible to the user as a detach banner, and
    /// recoverable by reattaching, whereas the alternative is an
    /// unbounded, invisible stall of everything else.
    ///
    /// A grid stream's client sends no pause of its own, so for those the
    /// helm pauses the supervisor itself well before the queue fills
    /// (`GRID_PAUSE_BYTES`); the detach stays the backstop for a client
    /// that stopped reading, and for a supervisor that ignores the pause.
    async fn dispatch(self: &Arc<Self>, frame: Frame) -> anyhow::Result<()> {
        match frame.kind {
            FrameKind::Data => {
                let relay = self.tcp_relays.lock().await.get(&frame.channel).cloned();
                if let Some(state) = relay {
                    state.push(&frame.body);
                } else if self.downloads.lock().await.contains_key(&frame.channel) {
                    self.route_download_bytes(frame.channel, frame.body).await;
                } else {
                    self.route_terminal_event(frame.channel, TermEvent::Data(frame.body))
                        .await;
                }
            }
            FrameKind::Control => {
                let msg = parse_control(&frame)?;
                // WHICH messages are replies is the protocol's question,
                // not this client's: [`ControlMsg::reply_req_id`] answers
                // it beside the enum, so a reply variant added there cannot
                // arrive here unrouted and hang its caller forever. It
                // deliberately answers `None` for the REQUESTS that carry a
                // `req_id` too — a peer echoing one back must never be
                // delivered as that request's answer.
                //
                // `req_id` 0 means "tied to no request" (an unsolicited
                // `Error`); it has no pending entry to complete and falls
                // through to the arms below, which log it.
                if let Some(req_id) = msg.reply_req_id().filter(|req_id| *req_id != 0) {
                    // A reply naming an id this connection has NEVER handed
                    // out is impossible rather than merely late, and the
                    // two must be told apart here because only one of them
                    // is survivable. See `Self::request`'s own docs: a
                    // waiter on this map has no deadline, so a peer that
                    // answers under an id nobody is waiting for — and never
                    // under the real one — parks that waiter for the life
                    // of a connection that stays perfectly healthy, along
                    // with the agent-answer permit and, one hop out, the
                    // asking session's delete fence. Killing the connection
                    // converts it into the one ending the whole relay
                    // already knows how to report (`fail_all`, hence
                    // `SentUnanswered` for everything already queued).
                    //
                    // "Issued" is exactly `< next_req`, and `request()`
                    // maintains that for every id it sends rather than
                    // trusting callers to have minted theirs with
                    // `req_id()` — see the `fetch_max` there. The relaxed
                    // load is ordered by causality rather than by the
                    // atomic: a peer can only name an id whose request
                    // reached the wire, which is after that update and
                    // after the writer queue's own synchronization.
                    if req_id >= self.next_req.load(Ordering::Relaxed) {
                        anyhow::bail!(
                            "the supervisor answered with req_id {req_id}, which this connection \
                             never issued"
                        );
                    }
                    // An id that WAS issued and is no longer in the map is
                    // the ordinary late answer — a cancelled HTTP handler,
                    // a request whose caller went away — and is dropped in
                    // silence, exactly as before. Nothing here can tell a
                    // late answer from a peer re-answering a completed id,
                    // so that residual case is bounded only by the
                    // connection's own life; the supervisor's retained
                    // fence is bounded independently
                    // (`service::agent_relay::HelmLink::upcall`).
                    if let Some(tx) = self.pending.lock().await.map.remove(&req_id) {
                        let _ = tx.send(msg);
                    }
                    return Ok(());
                }
                match &msg {
                    ControlMsg::TcpTunnelAccepted { accepted, port } => {
                        self.deliver_tcp_tunnel(*accepted, *port);
                    }
                    ControlMsg::TcpRelayEof { channel } => {
                        if let Some(state) = self.tcp_relays.lock().await.get(channel) {
                            state.eof();
                        }
                    }
                    ControlMsg::TcpRelayAck { channel, received } => {
                        if let Some(state) = self.tcp_relays.lock().await.get(channel) {
                            state.ack(*received);
                        }
                    }
                    ControlMsg::TcpRelayEnded { channel, reason } => {
                        if let Some(state) = self.tcp_relays.lock().await.get(channel) {
                            state.finish(match reason {
                                Some(reason) => Err(reason.clone()),
                                None => Ok(()),
                            });
                        }
                    }
                    ControlMsg::DownloadEnded { channel, reason } => {
                        if let Some(route) = self.downloads.lock().await.get(channel) {
                            // A prior overflow must not become a later EOF success.
                            if route.end.borrow().is_none() {
                                route.end.send_replace(Some(match reason {
                                    Some(reason) => Err(reason.clone()),
                                    None => Ok(()),
                                }));
                            }
                        }
                    }
                    ControlMsg::Detached {
                        channel,
                        reason,
                        code,
                    } => {
                        if let Some(handle) = self.terminals.lock().await.remove(channel) {
                            signal_detached(
                                &handle,
                                Detach {
                                    reason: reason.clone(),
                                    code: *code,
                                },
                            );
                            // Acknowledge upstream, so the SUPERVISOR can
                            // retire the connection-local routing this
                            // channel still has (its `input_routes` entry,
                            // which pins the `SessionEntry` it resolved).
                            // A server-initiated detach — a delete, a
                            // restart, a stall — otherwise leaves that
                            // mapping for the life of the connection: a
                            // leak per event, and a stale one, since the
                            // entry it pins describes a session (or a run)
                            // that is gone. The supervisor tolerates a
                            // `Detach` for an attachment it has already
                            // dropped, which is exactly what this is.
                            self.release_upstream(*channel);
                        }
                    }
                    // Unsolicited, channel-correlated like `Detached`
                    // above but routed into the DATA queue instead of the
                    // detach watch (PLAN_M5.md item 4) — see
                    // [`TermEvent::ReplayComplete`]'s docs for why. An
                    // unknown channel (the attachment already ended, or
                    // this connection never knew about it) is discarded
                    // exactly like a stray data frame: `route_terminal_event`
                    // is a no-op when the channel is not in `terminals`.
                    ControlMsg::ReplayComplete { channel } => {
                        self.route_terminal_event(*channel, TermEvent::ReplayComplete)
                            .await;
                    }
                    // Unsolicited progress: extends the sender's credit
                    // window (see `UploadGuard::wait_for_credit`), and is
                    // the liveness evidence its stall deadline watches. A
                    // channel this client no longer knows about is a
                    // normal race (the relay already retired the upload)
                    // and is silently dropped, exactly like a stray data
                    // frame for a dead terminal above.
                    //
                    // Validation is the protocol's, not this client's
                    // invention: `UploadAck`'s docs make `received`
                    // monotonic, bounded by the bytes actually sent and by
                    // the declared size, and make a violating ack an abort
                    // — so a peer cannot manufacture credit it was never
                    // owed, nor push the window arithmetic anywhere it
                    // could overflow.
                    ControlMsg::UploadAck { channel, received } => {
                        let mut violation = None;
                        if let Some(progress) = self.uploads.lock().await.get(channel) {
                            progress.send_if_modified(|p| {
                                if p.ended.is_some() {
                                    return false;
                                }
                                if *received < p.received {
                                    violation = Some(format!(
                                        "supervisor upload ack regressed from {} to {received}",
                                        p.received
                                    ));
                                } else if *received > p.sent {
                                    violation = Some(format!(
                                        "supervisor acknowledged {received} upload bytes but only \
                                         {} were sent",
                                        p.sent
                                    ));
                                } else if *received > p.declared {
                                    violation = Some(format!(
                                        "supervisor acknowledged {received} upload bytes past the \
                                         declared size {}",
                                        p.declared
                                    ));
                                }
                                if let Some(reason) = &violation {
                                    p.ended = Some(UploadEnd::local(reason.clone()));
                                    return true;
                                }
                                // A repeat of the current count is legal
                                // but reports no progress, so it must not
                                // wake the credit wait: doing so would let
                                // a peer hold a transfer open forever with
                                // acks that never move (see
                                // `UPLOAD_ACK_STALL_TIMEOUT`).
                                if *received == p.received {
                                    return false;
                                }
                                p.received = *received;
                                true
                            });
                        }
                        // Outside the map lock, and fire-and-forget: the
                        // demux loop must never park on the writer queue.
                        if let Some(reason) = violation {
                            warn!(channel, %reason, "aborting upload on an invalid ack");
                            self.enqueue_abort(*channel);
                        }
                    }
                    // Unsolicited: the supervisor gave up on this upload.
                    // Unlike `Detached` above, this does NOT remove the
                    // entry — the guard that owns the upload does that,
                    // once it has acted on the outcome. The reason itself
                    // reaches the relay whether or not it is watching
                    // right now, because the guard holds a receiver for
                    // the transfer's whole life (see
                    // `UploadProgress::ended`); leaving the entry in place
                    // keeps the "only the owner retires it" rule intact
                    // rather than making removal a race between two sides.
                    ControlMsg::UploadAborted { channel, reason } => {
                        if let Some(progress) = self.uploads.lock().await.get(channel) {
                            end_upload(
                                progress,
                                UploadEnd {
                                    reason: reason.clone(),
                                    by_supervisor: true,
                                },
                            );
                        }
                    }
                    // The one message on this protocol that arrives here as
                    // a REQUEST rather than a reply or an event: an agent
                    // inside a session asked the helm something, and its
                    // supervisor forwarded the question up the connection
                    // the helm itself opened. See
                    // [`crate::agent_requests`] for why the question
                    // travels this way at all.
                    //
                    // Answered from a SPAWNED task, without exception. This
                    // is the shared demultiplexer for every terminal,
                    // reply, and upload on the connection, so answering
                    // inline would put the whole fleet's traffic behind one
                    // listing — and the listing reads helm.db, which is
                    // exactly the kind of work that must not sit on this
                    // path (see `dispatch`'s head-of-line note above).
                    //
                    // Trust here is scoped by EFFECT, not granted by the
                    // connection (R-KT45S). `session_id`, and the claim that this
                    // connection's host is that session's host, are taken
                    // without re-verification because they only say which
                    // of this host's own sessions is asking: the helm never
                    // sees the per-session credential, and a supervisor that
                    // lies about its own sessions can only hurt its own
                    // host. What the request may DO beyond that host is
                    // decided per verb by the handler, which answers only
                    // what the spec grants any agent; arriving on a
                    // supervisor connection grants nothing more. See
                    // `crates/SHARED/agent-relay.md`.
                    ControlMsg::AgentRequest {
                        req_id,
                        session_id,
                        agent_instance,
                        generation,
                        request,
                    } => {
                        self.spawn_agent_answer(
                            *req_id,
                            session_id.clone(),
                            agent_instance.clone(),
                            *generation,
                            request.clone(),
                        );
                    }
                    // Counted, never acted on here: whoever shows this host's
                    // sessions decides what a hint means (see `Self::hints`).
                    // A connection nobody watches for hints just counts them.
                    ControlMsg::SessionsChanged => {
                        self.hints.send_modify(|count| *count += 1);
                    }
                    other => warn!(?other, "unexpected control message at helm"),
                }
            }
        }
        Ok(())
    }

    /// Remove a terminal after an incoming frame violates its admission bound.
    ///
    /// Oversized data and a full event queue have the same user-visible
    /// outcome: the terminal is stalled, its local detach reason is published
    /// out of band, and the supervisor receives an independent `Detach`.
    /// Keeping that teardown in one helper prevents the two admission checks
    /// from drifting apart.
    fn detach_stalled_terminal(&self, channel: u32, handle: TerminalHandle) {
        signal_detached(
            &handle,
            Detach {
                reason: farhelm_proto::DETACH_REASON_STALLED.to_string(),
                code: farhelm_proto::DetachCode::Stalled,
            },
        );
        self.release_upstream(channel);
    }

    /// Push one event onto `channel`'s bounded queue, applying the same
    /// stall-detach rule to queue overflow (in events or in bytes) and an
    /// oversized incoming data frame. The size checks happen before
    /// `try_send` ([`QueueGauge::admit`]), so frames that arrive before
    /// `Attached` cannot consume queue capacity beyond the byte bounds.
    /// The two queue producers remain uniform: raw `Data` off the wire and
    /// the `ReplayComplete` marker synthesized from a `ControlMsg` (PLAN_M5.md
    /// item 4). A channel `dispatch` does not know about — the attachment
    /// already ended, or never existed on this connection — is a silent
    /// no-op, the same normal race a stray data frame for a dead terminal
    /// already tolerates.
    ///
    /// `entry` rather than get-then-remove so the overflow arm removes the
    /// very entry it just observed, under the SAME lock hold: releasing
    /// first would let a concurrent `detach`/`attach` interleave and leave
    /// this tearing down a channel that is no longer the one that
    /// overflowed.
    async fn route_terminal_event(&self, channel: u32, event: TermEvent) {
        let mut terms = self.terminals.lock().await;
        if let std::collections::hash_map::Entry::Occupied(entry) = terms.entry(channel) {
            if !entry.get().gauge.admit(&event) {
                self.detach_stalled_terminal(channel, entry.remove());
                return;
            }
            match entry.get().events.try_send(event) {
                Ok(()) => {}
                Err(mpsc::error::TrySendError::Full(event)) => {
                    entry.get().gauge.release(&event);
                    self.detach_stalled_terminal(channel, entry.remove());
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    // The consumer dropped its receiver without detaching
                    // (a task cancelled mid-flight, say). Nobody is
                    // listening, so there is no local notice to deliver —
                    // but the SUPERVISOR still holds an attachment for
                    // this channel, and leaving it there would pin a
                    // control client, an input client, and a forwarder
                    // for the life of the connection.
                    entry.remove();
                    self.release_upstream(channel);
                }
            }
        }
    }

    /// Start an independently owned upstream `Detach` send.
    ///
    /// Both demultiplexer cleanup and explicit detach use this task. Waiting
    /// for writer capacity on the reader loop would stall every terminal and
    /// pending request; waiting in the socket handler's teardown future would lose
    /// the notification when that future times out. The task owns its sender
    /// clone, so caller cancellation cannot abandon the send. Connection
    /// shutdown still closes the queue and ends any pending send.
    /// Explicit detach awaits the handle to retain its enqueue barrier;
    /// the demultiplexer drops it so reader progress never waits on capacity.
    ///
    /// The local terminal entry is always removed by the caller before
    /// this runs, so nothing routes to the channel while the `Detach` is
    /// still in flight.
    fn release_upstream(&self, channel: u32) -> tokio::task::JoinHandle<()> {
        let writer_tx = self.writer_tx.clone();
        tokio::spawn(async move {
            let _ = writer_tx
                .send(Frame::control(&ControlMsg::Detach { channel }).into())
                .await;
        })
    }

    /// Enqueue an `AbortUpload` for `channel` from a task this caller does
    /// not own, and never wait for it.
    ///
    /// Every abort in this client goes out this way, and the ownership is
    /// the point. The writer queue is bounded, so enqueueing can park; an
    /// abort awaited inline would be lost exactly when it matters most —
    /// a cancelled relay (its handler's future dropped mid-send) or the
    /// demux loop, which must never block on one upload at all. A task
    /// holding its own sender clone cannot be cancelled by whatever
    /// happened upstream, so the supervisor learns to drop the transfer
    /// and clean its temp file even when nothing is left here to care.
    ///
    /// Delivering an abort more than once, or for a channel the supervisor
    /// never accepted, is harmless by `ControlMsg::AbortUpload`'s own
    /// idempotence contract — which is what lets every teardown path call
    /// this without first proving who won a race.
    fn enqueue_abort(&self, channel: u32) {
        let writer_tx = self.writer_tx.clone();
        tokio::spawn(async move {
            let _ = writer_tx
                .send(Frame::control(&ControlMsg::AbortUpload { channel }).into())
                .await;
        });
    }

    /// This connection's identity within this process — minted with the
    /// connection, never reused, never recycled.
    ///
    /// It exists for one consumer: the agent-request handler, which is
    /// handed a host's registry id and has to decide whether the connection
    /// that carried the request is still the one that host is served by
    /// (see [`crate::agent_requests::AgentOrigin`]). Registry ids survive a
    /// retarget and a machine swap; this does not.
    pub fn connection_id(&self) -> u64 {
        self.connection_id
    }

    /// Answer one agent upcall off the demultiplexer's thread and send the
    /// response back up the same connection.
    ///
    /// Answers on every path it can — no handler wired in, no admission
    /// slot free, a reply too large to send. The supervisor that forwarded
    /// the request is holding an agent's `farhelm` process open until
    /// something arrives, so silence here is not a dropped message: it is a
    /// user watching a command hang for the whole upcall budget and then
    /// fail with a timeout that names the wrong cause.
    ///
    /// The single exception is a refusal that will not fit on a writer
    /// queue that is already full: it is neither queued nor spawned, and
    /// the CONNECTION ends instead, so the supervisor's own teardown is what
    /// tells the asking session — see [`Self::refuse_agent_request`] for why
    /// an accepted request may never be left with no terminal response at
    /// all.
    ///
    /// ## Admission before work
    ///
    /// The permit is taken with `try_acquire` BEFORE anything is spawned,
    /// because what needs bounding is not the task but everything the task
    /// then allocates — a merged fleet listing and a reply that can reach
    /// megabytes. Acquiring inside the task would bound concurrency while
    /// leaving an unbounded queue of tasks waiting to become expensive. A
    /// connection with no slot free gets an immediate refusal naming the
    /// retry, which beats a queue that resolves as the supervisor's
    /// timeout.
    ///
    /// ## Refusals spawn NOTHING
    ///
    /// The two refusal paths — no handler on this connection, no slot free
    /// — enqueue with a non-blocking [`Self::refuse_agent_request`] instead
    /// of a task of their own. A spawned refusal is unbounded by
    /// construction: it holds no permit (it was refused for want of one),
    /// so a peer that sends requests faster than it drains replies parks a
    /// new task on the full writer queue for every one, none of them owned
    /// by this connection's teardown. That is the same unbounded growth
    /// admission control exists to prevent, arrived at through the path
    /// that was supposed to enforce it.
    ///
    /// ## Owned, not merely spawned — and SUPERVISED
    ///
    /// A READ-ONLY answer's handle is retained so [`Self::fail_all`] can
    /// abort it. A connection's death means nobody is left to receive the
    /// answer, and an answer in progress is a database walk and a
    /// multi-megabyte allocation being done for a dead peer. A mutation's is
    /// not; see "A started mutation belongs to the helm" below.
    ///
    /// Two tasks rather than one: the work task computes an outcome, and a
    /// small owner task awaits it and is what actually sends. That shape
    /// exists so that EVERY way the work can end produces a response —
    /// including the one nothing else in this system can see. A panic
    /// anywhere in the handler leaves the connection perfectly healthy, so
    /// no teardown runs and no `fail_all` fires; the supervisor's pending
    /// entry sits in a live link's map, its answer budget expires, and for a
    /// mutation the delete fence it retained is then held against the
    /// asker's session id until the connection eventually dies. Every later
    /// mutation and any delete of that session blocks behind it. Answering
    /// from outside the task is the only place that ending can be caught;
    /// see [`panic_fallback`] for what is said. A CANCELLED task is
    /// deliberately silent — that is this connection's own teardown, where
    /// the answer has nowhere to go.
    ///
    /// ## Registered before it can run
    ///
    /// A spawned task starts when the runtime says so, which on a
    /// multithreaded runtime can be before the next line of this function
    /// executes. Storing the abort handle afterwards therefore used to leave
    /// a real interval — spawn to registration — in which
    /// [`Self::abort_agent_tasks`] could drain an empty list and return,
    /// after which the handle was inserted into a connection that had
    /// already been torn down. The escaped task kept walking the database
    /// for a peer nobody would accept an answer from, and a mutation could
    /// START on the authority of a connection the manager had already
    /// withdrawn.
    ///
    /// So the work task is spawned PARKED, behind a one-shot start gate, and
    /// the gate is opened only after the retirement question is answered —
    /// under the same lock hold that stores the handle (see [`AgentTasks`]).
    /// Retired, and the task is aborted at the gate instead: nothing of the
    /// handler ever runs, and the owner observes an ordinary cancellation.
    /// The ordering is then a property of the code rather than of how the
    /// scheduler felt. This applies to every verb, mutations included: a
    /// request that arrived on a withdrawn connection was never accepted.
    ///
    /// ## A started mutation belongs to the helm
    ///
    /// Past the gate, a mutating verb's work task is NOT registered for
    /// abort, so neither [`Self::fail_all`] nor [`Self::retire`] nor the
    /// final drop can stop it. R-S6GA7
    /// is the rule: a create, clone, replace, rename, stop or restart is a sequence
    /// of steps across the database and a TARGET host's connection (not
    /// this one), and cancelling it at an arbitrary await leaves it half
    /// done. A create cancelled after its target launched the session, for
    /// example, skipped the helm's own handling of the result, so the session
    /// stayed out of the list until the next refresh found it. Losing this
    /// connection costs the asking agent its ANSWER only; the supervisor's
    /// relay already reports a mutating verb whose connection died as
    /// "outcome unknown" rather than as safe to retry
    /// (`service::agent_relay`'s `connection_lost_after_queueing`), which is
    /// exactly what happened. The reply the finished task then tries to queue
    /// almost always goes nowhere: the writer half has shut down with the
    /// rest of the connection. In the narrow window before the writer
    /// notices, it may still be written, which is harmless, since it is the
    /// asker's true answer.
    ///
    /// Read-only verbs stay registered, because for them the answer IS the
    /// work: a listing assembled for a peer that cannot receive it is
    /// wasted, and stopping it changes nothing durable.
    ///
    /// ## The origin is checked twice — but ONLY for a read-only verb
    ///
    /// The handler checks it on the way in (that is where `current` is
    /// computed from), and for `Hosts`/`Sessions` this checks it again with
    /// [`crate::agent_requests::AgentRequestHandler::origin_is_live`]
    /// immediately before an ANSWER is enqueued. The listing between the
    /// two awaits on the database and the manager, and a host that was
    /// retargeted, adopted or reconnected in that window has a registry row
    /// whose machine has changed underneath the answer being assembled for
    /// it. Sending it anyway would cross that boundary — the reply names
    /// the old connection's host as `current` while the row now belongs to
    /// someone else — so the answer is dropped for a refusal the agent can
    /// retry.
    ///
    /// A MUTATING verb that came back `Ok` skips this second check
    /// entirely, and that is not an oversight: by the time `Ok` reaches
    /// here the mutation has already happened, non-retriably, at its
    /// target. Reporting it as [`not_ready`]'s `Unavailable` — which
    /// callers read as "never happened, safe to repeat" — would be false
    /// for an action that just took effect; a retry could re-rename,
    /// re-stop, or re-target the wrong session on the strength of a lie
    /// this connection told about its own liveness, and for a
    /// `Create`/`Clone`/`Replace` it would strand a session that is already running
    /// under an id nobody was told. The ENTRY check inside
    /// `handle` already refused the mutation outright if the connection
    /// was stale before any of it ran (see that function's own docs); there
    /// is no honest "undo" once it has run, so the exit check is skipped
    /// rather than made to lie. This also sidesteps the one thing the exit
    /// check could still have caught for these verbs — a
    /// `Rename`/`Create`/`Clone`/`Replace` reply's own host name going
    /// stale in the same window — because
    /// `agent_requests::agent_row_of_mutation` (behind both
    /// `agent_session_reply` and `agent_created_reply`) pins that name (and
    /// marks the row `stale` when it cannot) against the SAME incarnation
    /// the mutation itself routed through, rather than a fresh, unchecked
    /// lookup this check would otherwise be guarding.
    ///
    /// Fire-and-forget on the writer queue: a response that cannot be
    /// enqueued means the connection is going away, and the supervisor's
    /// own teardown already fails every upcall it was carrying.
    fn spawn_agent_answer(
        &self,
        req_id: u64,
        session_id: String,
        agent_instance: Option<String>,
        generation: i64,
        request: farhelm_proto::AgentVerb,
    ) {
        let Some(agent) = self.agent.clone() else {
            self.refuse_agent_request(req_id, "this helm connection cannot answer agent requests");
            return;
        };
        let Ok(permit) = Arc::clone(&agent.permits).try_acquire_owned() else {
            self.refuse_agent_request(
                req_id,
                "too many agent requests in flight on this host; retry",
            );
            return;
        };
        // Captured before `request` is moved into `handler.handle` below —
        // see this method's own docs ("The origin is checked twice") for
        // why a MUTATING verb's successful outcome must not be re-judged
        // against the origin's liveness the way a listing's is. The
        // classification itself belongs to the verb, not to this file: the
        // supervisor's relay asks the identical question about the identical
        // set, and two hand-maintained lists would eventually disagree.
        let is_mutation = request.is_mutating();
        // The supervising task still needs the verb's advice if the handler dies with the request.
        let mutation_remedy = request.mutation_unknown_remedy();
        let writer_tx = self.writer_tx.clone();
        // The start gate — see "Registered before it can run" above. The
        // sender is released only once this task's abort handle is stored,
        // so everything below the gate is inside the cancellation boundary
        // rather than racing it.
        let (start, started) = oneshot::channel::<()>();
        // The work task ANSWERS rather than sends: what reaches the wire is
        // decided by its owner below, which is what lets a death that
        // produced no answer still produce one.
        let answer = tokio::spawn(async move {
            // The gate is dropped rather than sent on only if registration
            // refused this task, which also aborts it — so this arm is
            // unreachable and is written as a refusal rather than as work,
            // so that a future change which drops the gate WITHOUT aborting
            // cannot turn it into an unowned answer.
            if started.await.is_err() {
                return not_ready("the host connection was replaced; retry");
            }
            match agent.handler.get() {
                Some(handler) => {
                    // Only the supervisor can identify the agent that held the
                    // session when it asked. A listing here could already show
                    // its replacement.
                    let origin = crate::agent_requests::AgentOrigin {
                        host: agent.host,
                        connection: agent.connection,
                        agent_instance: agent_instance.as_deref(),
                        generation,
                    };
                    let outcome = handler.handle(origin, &session_id, request).await;
                    // Re-checked here rather than left to the handler's own
                    // entry check: the lookup that produced this answer has
                    // been awaiting all along, and the question that matters
                    // is whether the connection is current NOW, one step
                    // before the frame is queued. Skipped for a completed
                    // mutation — see this method's docs.
                    match outcome {
                        farhelm_proto::AgentOutcome::Ok { .. }
                            if !is_mutation && !handler.origin_is_live(origin) =>
                        {
                            not_ready("the host connection was replaced; retry")
                        }
                        outcome => outcome,
                    }
                }
                None => not_ready("the helm is still starting up; retry in a moment"),
            }
        });
        let abort = answer.abort_handle();
        tokio::spawn(async move {
            let outcome = match answer.await {
                Ok(outcome) => outcome,
                // Cancelled means THIS CONNECTION is being torn down
                // (`abort_agent_tasks`, from `fail_all` or `retire`), which
                // is the one ending that must stay silent: there is nobody
                // left to receive an answer, the supervisor's own teardown
                // has already failed every upcall it was carrying, and the
                // queue this would push onto is going away with the rest.
                Err(join) if join.is_cancelled() => return,
                Err(_) => {
                    warn!(
                        req_id,
                        is_mutation,
                        "an agent answer task died; the asking session is being told the outcome \
                         is unknown"
                    );
                    panic_fallback(mutation_remedy)
                }
            };
            // The permit goes ONTO the queue with the frame; see
            // `send_agent_outcome`. It rides in this task rather than in the
            // one above so a panic cannot take the admission slot's whole
            // purpose with it: the fallback answer is queued under the same
            // allowance a real one would have been.
            send_agent_outcome(&writer_tx, req_id, outcome, mutation_remedy, permit).await;
        });
        // The interval this seam interrupts is exactly the one the gate
        // above exists to make survivable; see the field's docs.
        #[cfg(test)]
        if let Some(seam) = self
            .agent_spawn_seam
            .lock()
            .expect("agent spawn seam poisoned")
            .as_ref()
        {
            seam();
        }
        {
            let mut tasks = self.agent_tasks.lock().expect("agent task list poisoned");
            if tasks.retired {
                // The connection was withdrawn while this answer was being
                // set up. Aborting BEFORE the gate opens is what makes the
                // cancellation boundary structural: the work task has not
                // been polled past its first await, so the handler never
                // runs, and the owner sees a cancelled join and stays
                // silent exactly as it does for a task aborted mid-flight.
                abort.abort();
                return;
            }
            // Pruned on the way in rather than by each task on its way out: a
            // finishing task would have to reach back into this list to remove
            // itself, and the list can never hold more than the permits allow
            // plus whatever has finished since the last request.
            tasks.handles.retain(|handle| !handle.is_finished());
            // The WORK task's handle, not its owner's: aborting the work is
            // what stops a fleet listing being assembled for a peer that
            // cannot receive it, and the owner then observes the cancellation
            // and releases the admission slot. Storing the owner's instead
            // would leave the work running with nothing left to notice.
            //
            // A mutation is not registered at all: once it has started, the
            // helm owns carrying it out (see "A started mutation belongs to
            // the helm" above), so nothing that ends this connection may
            // stop it partway.
            if !is_mutation {
                tasks.handles.push(abort);
            }
        }
        // Registered, so it may run. Nothing waits on this: the receiver is
        // held by a task that cannot have finished, so the send cannot fail.
        let _ = start.send(());
    }

    /// Enqueue one small `Unavailable` refusal for an upcall this
    /// connection will not do any work for, without blocking and without
    /// spawning — and RETIRE the connection if even that will not fit.
    ///
    /// Called from the demultiplexer, so it must not await — but neither
    /// may it hand the refusal to a task, which is what makes `try_send`
    /// the whole point rather than an optimization. A refusal is issued
    /// precisely when admission was DENIED, so a task carrying one holds no
    /// permit and nothing bounds how many of them a peer can create by
    /// sending faster than it reads.
    ///
    /// ## Why a full queue ends the connection
    ///
    /// The refusal is the SOLE terminal response to a request the
    /// supervisor has already accepted on the asking session's behalf, and
    /// dropping it used to be treated as harmless on the grounds that the
    /// supervisor's own budget would expire. That reasoning holds for a
    /// listing and fails for a mutation: a rename/stop/restart whose answer
    /// budget expires does not END there, because the budget expiring says
    /// nothing about whether the helm is still working, so the supervisor
    /// RETAINS the asking session's delete fence until the request resolves
    /// or the link dies (`service::agent_relay::HelmLink::upcall`). A queue
    /// that later drains on a connection that never closes gives it
    /// neither, and every subsequent mutation from that agent — and any
    /// delete of its session — blocks for the rest of an otherwise healthy
    /// connection's life.
    ///
    /// So the ending is the link's, not the request's: [`Self::retire`]
    /// signals both halves, the write half closes, and the supervisor's own
    /// teardown resolves every upcall it was carrying with the post-queue
    /// vocabulary. That vocabulary is conservative rather than exact — a
    /// mutation refused for want of an admission slot provably did NOT run,
    /// yet arrives as "queued, outcome unknown" (R-66SF7) — which is the right way
    /// round: a bounded, honest overstatement of doubt beats an unbounded
    /// silent hold.
    ///
    /// Retiring is chosen over the alternative of reserving refusal capacity
    /// before admitting a request because it needs no new bookkeeping to go
    /// wrong: this path is only reachable on a connection whose bounded
    /// writer queue is already full. That is usually a connection failing to
    /// keep up with its own peer, so closing it costs a reconnect that the
    /// no-progress timeouts were heading towards anyway. A burst of tunnel
    /// closes can fill the queue too, on a healthy connection. Tunnel refusals
    /// wait for room in that case (R-8GDN4); this path does not.
    ///
    /// Logged once per connection, not once per failure: `retire` is
    /// idempotent and the frames behind this one produce the same ending,
    /// so the first line has said everything the thousandth would.
    fn refuse_agent_request(&self, req_id: u64, message: &str) {
        let frame = agent_response_frame(req_id, not_ready(message), None);
        if self.writer_tx.try_send(frame.into()).is_err() {
            if !self
                .refusal_undeliverable_logged
                .swap(true, Ordering::Relaxed)
            {
                warn!(
                    req_id,
                    host = self.agent.as_ref().map(|agent| agent.host),
                    "the writer queue was full and an agent refusal could not be enqueued; \
                     retiring the connection so the asking session is told something (logged \
                     once per connection)"
                );
            }
            self.retire();
        }
    }

    /// Send a request and await its correlated reply.
    ///
    /// `req_id` is passed separately from `msg` because it lives inside
    /// the message too — caller and registry must agree on the same value,
    /// so it is minted once by `req_id()` and threaded through both.
    ///
    /// A supervisor `Error` reply becomes an `Err` wrapping a
    /// [`SupervisorError`], which carries both the message verbatim (so a
    /// remote precondition failure still reaches the user as prose) and
    /// its `kind` (so `http_error` can pick a status code without parsing
    /// that prose). There is no timeout: the connection dying is what
    /// unblocks a waiter, and inventing a deadline here would abandon
    /// slow-but-fine operations on a loaded host.
    ///
    /// That makes the ONLY terminal event a connection loss, which is why
    /// [`Self::dispatch`] treats a reply naming a never-issued `req_id` as
    /// fatal rather than dropping it: without a deadline of its own, a
    /// waiter whose answer arrived under an impossible id would otherwise
    /// sit here for the life of a connection that is behaving normally in
    /// every other respect.
    ///
    /// A connection that dies instead of answering becomes a
    /// [`SupervisorTransportError`], and WHICH variant depends on how far
    /// the request had got — the two failure sites before the enqueue say
    /// `NotSent`, the wait after it says `SentUnanswered`. That phase split
    /// is load-bearing rather than descriptive: an agent's lifecycle verb
    /// travels this leg, and the difference between "never left this
    /// process" and "the target may have done it and lost the answer" is
    /// the difference between a free retry and one that can stop a session
    /// somebody has since restarted. Both used to be one untyped string.
    ///
    /// A request over the frame ceiling is refused before the enqueue with a
    /// helm-origin [`SupervisorError`] (R-T8BX6), not a transport error: the
    /// connection is fine and carries on.
    async fn request(&self, req_id: u64, msg: ControlMsg) -> anyhow::Result<ControlMsg> {
        self.request_with_receiver(req_id, msg, &mut None).await
    }

    /// Keep the correlated receiver with its caller once the writer owns the
    /// frame. Cancelling before enqueue leaves the slot empty. Cancelling the
    /// wait after enqueue lets the caller still consume that request's reply.
    ///
    /// A request whose frame is over the protocol's ceiling is refused here as
    /// an invalid request, before anything is registered or queued (R-T8BX6).
    /// Every correlated request passes through this method, so no request type
    /// needs a size check of its own to keep the connection safe.
    async fn request_with_receiver(
        &self,
        req_id: u64,
        msg: ControlMsg,
        receiver: &mut Option<oneshot::Receiver<ControlMsg>>,
    ) -> anyhow::Result<ControlMsg> {
        // Record `req_id` as ISSUED before anything can reach the wire.
        //
        // [`Self::dispatch`] rejects a reply naming an id past `next_req` as
        // an impossible correlation, which is only sound if this counter
        // covers every id that ever went out. `req_id()` is where production
        // callers get theirs, but this method ACCEPTS one — the id lives
        // inside `msg` too, so the caller has to mint it — and an id that
        // arrived any other way would otherwise be answered into a
        // connection kill. Maintaining the claim here, at the one place a
        // request is sent, makes it a property of the registry rather than
        // of caller discipline. A no-op on the ordinary path, since
        // `req_id()` has already moved the counter past its own id.
        //
        // Saturating rather than wrapping: an id of `u64::MAX` would have
        // nothing above it to reserve, and pinning the counter there costs
        // only that one unreachable id's answer.
        self.next_req
            .fetch_max(req_id.saturating_add(1), Ordering::Relaxed);
        // Encoded before anything is reserved or registered, so an oversized
        // request leaves no trace. The writer could not send it either, and
        // it takes any write failure for a dead connection, which would end
        // every other request and terminal on this host.
        let frame = Frame::control(&msg);
        if frame.exceeds_max_len() {
            warn!(
                req_id,
                bytes = frame.encoded_len(),
                "refused a request over the protocol's frame limit"
            );
            return Err(anyhow::Error::new(SupervisorError::helm(
                ErrorKind::InvalidRequest,
                REQUEST_TOO_LARGE.to_string(),
            )));
        }
        // Writer capacity is reserved BEFORE the pending entry is
        // registered, and that ordering is the whole point. The queue is
        // bounded, so sending can park; if it parks with the entry already
        // registered and this future is then cancelled — an axum handler
        // whose client disconnected, a `select!` losing a race — the entry
        // is orphaned in a map nothing ever cleans, for the life of the
        // process. With the reservation first, the only await before
        // registration cannot leave anything behind, and the send itself
        // becomes infallible and instant.
        let permit = self
            .writer_tx
            .reserve()
            .await
            .map_err(|_| anyhow::Error::new(SupervisorTransportError::NotSent))?;
        let (tx, rx) = oneshot::channel();
        {
            // Check-and-insert under one lock hold; see `Pending` for
            // why splitting them hangs requests.
            let mut pending = self.pending.lock().await;
            if pending.closed {
                return Err(anyhow::Error::new(SupervisorTransportError::NotSent));
            }
            pending.map.insert(req_id, tx);
        }
        permit.send(frame.into());
        // Everything from here on is POST-ENQUEUE: the sender being dropped
        // means `fail_all` ran, or the whole connection went, with this
        // frame already in the writer's hands.
        let reply = receiver
            .insert(rx)
            .await
            .map_err(|_| anyhow::Error::new(SupervisorTransportError::SentUnanswered))?;
        // Matched by value, not `if let ... = &reply`: an owned `message`
        // moves straight into `SupervisorError` instead of a borrow forcing
        // a clone here for no reason (the reply is not used afterwards
        // either way).
        match reply {
            ControlMsg::Error {
                message,
                kind,
                create_unaccepted,
                lasting_refusal,
                ..
            } => {
                // Only the answer to Attach can qualify the reason displayed
                // for that attempt. Other operations can also be Unavailable.
                let lasting_refusal = lasting_refusal
                    && kind == ErrorKind::Unavailable
                    && matches!(msg, ControlMsg::Attach { .. });
                let error =
                    anyhow::Error::new(SupervisorError::from_reply(kind, message, lasting_refusal));
                // Only a create can use this proof. A peer cannot attach it
                // to Delete's failure and make a successful replacement look
                // unaccepted to the client.
                if create_unaccepted && matches!(msg, ControlMsg::CreateSession { .. }) {
                    Err(error.context(crate::SettledCreateUnaccepted))
                } else {
                    Err(error)
                }
            }
            reply => Ok(reply),
        }
    }

    fn req_id(&self) -> u64 {
        self.next_req.fetch_add(1, Ordering::Relaxed)
    }

    /// Configure placement before this connection may launch any agent or terminal tab.
    /// A success reply means the supervisor applied the policy, not merely queued it.
    pub async fn set_browser_forwarding(&self, enabled: bool) -> anyhow::Result<()> {
        let req_id = self.req_id();
        match self
            .request(req_id, ControlMsg::SetBrowserForwarding { req_id, enabled })
            .await?
        {
            ControlMsg::BrowserForwardingSet { .. } => Ok(()),
            other => Err(wrong_reply("SetBrowserForwarding", &other)),
        }
    }

    /// Replace (`Some`) or remove (`None`) one of Farhelm's private credential files in this supervisor's state
    /// directory, over this already-open connection, as the helm's delivery numbered `order` to this slot.
    ///
    /// This is how an ordinary SSH host receives its managed credentials: it needs no second SSH session, so it
    /// works for a host that signed in interactively and for a server that allows one session (R-26B5T).
    /// [`CredentialFileSync::Synced`] means the supervisor has this request's content durably in place (or the file
    /// gone); [`CredentialFileSync::Behind`] means it applied nothing because `order` is not above the slot's last
    /// tried order, which it names (R-4FXJF); [`CredentialFileSync::Replaced`] means it applied nothing because a
    /// helm connection admitted after this one has sent it a credential file since. A refusal (`Error`) stays the
    /// supervisor's typed error, whose text never quotes the content; the content never appears in this method's
    /// errors either, since [`SecretText`]'s `Debug` is redacted.
    ///
    /// Callers enforce [`CredentialFileSlot::max_bytes`] before sending (R-YRX91), and choose `order` (never 0)
    /// so that it grows with each delivery to this host's slot.
    pub(crate) async fn sync_credential_file(
        &self,
        slot: CredentialFileSlot,
        order: u64,
        content: Option<SecretText>,
    ) -> anyhow::Result<CredentialFileSync> {
        let req_id = self.req_id();
        let reply = self
            .request(
                req_id,
                ControlMsg::SyncCredentialFile {
                    req_id,
                    slot,
                    order,
                    content,
                },
            )
            .await?;
        match reply {
            ControlMsg::CredentialFileSynced { .. } => Ok(CredentialFileSync::Synced),
            ControlMsg::CredentialFileBehind { tried, .. } => {
                Ok(CredentialFileSync::Behind { tried })
            }
            ControlMsg::CredentialFileReplaced { .. } => Ok(CredentialFileSync::Replaced),
            other => Err(wrong_reply("SyncCredentialFile", &other)),
        }
    }

    /// What the supervisor said about itself at handshake time — in
    /// particular its host identity, which PLAN_M6.md item 4's connection
    /// manager runs every first-contact/mismatch/duplicate decision from.
    ///
    /// Immutable for this connection's lifetime by construction: a hello is
    /// exchanged once and never repeated, so a host whose identity changed
    /// is necessarily a DIFFERENT connection, which is precisely why
    /// identity handling belongs on the connect path rather than on a
    /// refresh.
    pub fn peer_hello(&self) -> &PeerHello {
        &self.peer
    }

    /// Original SSH peer and policy of this connected client's requests.
    pub(crate) fn tailscale_peer(&self) -> Option<&crate::ssh::tailscale::TailscaleSshAccess> {
        self.tailscale_peer.as_deref()
    }

    /// Resolves once this connection is dead — either half having failed,
    /// or both background tasks having exited — and stays resolved.
    ///
    /// The HTTP surface never needed this: a request against a dead
    /// connection fails on its own, immediately, which is all a one-shot
    /// handler wants. A connection ACTOR wants the opposite shape
    /// (PLAN_M6.md item 4). It has to notice loss while it is doing
    /// nothing — between refreshes, an idle host is idle for whole
    /// cadence periods — because the reconnect clock starts at the loss,
    /// not at the next thing that happened to fail. Deriving it from a
    /// failed request instead would delay every reconnection by up to one
    /// refresh interval and would make an idle host's outage invisible in
    /// the diagnostic trail until something asked it a question.
    ///
    /// Both a `true` value and the senders being dropped mean the same
    /// thing here, so both end the wait: the flag is set by whichever half
    /// died first (see `start_with_stall_timeouts`), and the senders can
    /// only disappear once both tasks have exited, which is itself the end
    /// of the connection.
    pub async fn closed(&self) {
        let mut rx = self.closed.clone();
        let _ = rx.wait_for(|done| *done).await;
    }

    /// The count of `SessionsChanged` hints this connection has received,
    /// as a `watch` a host's connection actor waits on alongside its poll
    /// timer (see `manager.rs`'s `serve`). The value is the hint's number:
    /// a refresh that starts after the count reached `n` has seen hint `n`.
    pub fn hints(&self) -> watch::Receiver<u64> {
        self.hints.subscribe()
    }

    /// Create and launch a session on this supervisor.
    ///
    /// Success means the session exists, not that the agent is running.
    /// M1 keeps the terminal available when the later `exec` fails, so
    /// its diagnostic remains visible, but does not yet expose structured
    /// launch status. An `Err` here is a precondition failure that left
    /// nothing behind and carries the supervisor's message for display.
    ///
    /// No idempotency: every call is its own create. That is the right
    /// default for the callers this wrapper has — a CLI invocation the user
    /// typed again IS a second intent, and R-V9SA6 explicitly sanctions two
    /// sessions with identical parameters, so a key derived from the fields
    /// would block something the product allows. Intent identity belongs to
    /// the surface that can distinguish a retry from a new request, which
    /// is the GUI; see [`SupervisorClient::create_session_with_key`].
    pub async fn create_session(
        &self,
        cwd: &str,
        invocation: &str,
        title: Option<String>,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<SessionInfo> {
        self.create_session_with_key(cwd, invocation, title, cols, rows, None)
            .await
    }

    // `create_session` and `create_session_with_key` take a bare command
    // line and launch it as a plain command launch (no declared agent type,
    // asserted not YOLO): the helm's own startup create and tests, which
    // only ever run a command. Anything that needs an agent launch or a
    // command launch's other fields goes through
    // `create_session_with_extras`.

    /// [`SupervisorClient::create_session`] carrying a client-supplied
    /// idempotency key (PLAN_M3.md item 6).
    ///
    /// The key belongs to whoever can RETRY — the client, ultimately —
    /// which is why this parameter is threaded through from the HTTP
    /// request body rather than minted here: a key the helm invented would
    /// be a fresh one on every retry the client made, deduplicating
    /// nothing. `None` is the pre-M3 path, where each request is its own
    /// create.
    ///
    /// Same key with the same request replays whatever that intent
    /// resolved to: the session it created, an explicit gone-error if that
    /// session has since been deleted, or the ORIGINAL error — including
    /// one from a precondition the request never got past, which is
    /// replayed rather than re-evaluated against a filesystem that may
    /// have changed. Same key with a DIFFERENT request is refused with
    /// `ErrorKind::Conflict`, which `http_error` renders as a 409. A key
    /// whose create is still being reconciled can also come back as an
    /// `Internal` failure that says so; retrying it is the intended
    /// response.
    pub async fn create_session_with_key(
        &self,
        cwd: &str,
        invocation: &str,
        title: Option<String>,
        cols: u16,
        rows: u16,
        intent_key: Option<String>,
    ) -> anyhow::Result<SessionInfo> {
        self.create_session_with_extras(
            cwd,
            farhelm_proto::SessionLaunch::plain_command(invocation),
            title,
            cols,
            rows,
            CreateExtras {
                prompt: None,
                named_start: None,
                intent_key,
                ..CreateExtras::default()
            },
        )
        .await
    }

    /// [`SupervisorClient::create_session`] carrying a resolved launch as
    /// well as PLAN_M3.md item 6's idempotency key.
    ///
    /// An agent launch arrives already composed by this helm
    /// (`launches::compile`), because the supervisor deliberately has no
    /// launch catalog of its own.
    pub async fn create_session_with_extras(
        &self,
        cwd: &str,
        launch: farhelm_proto::SessionLaunch,
        title: Option<String>,
        cols: u16,
        rows: u16,
        extras: CreateExtras,
    ) -> anyhow::Result<SessionInfo> {
        let source = extras
            .agent_replace
            .as_ref()
            .map(|check| check.session_id.clone());
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::CreateSession {
                    goal_consent: extras.goal_consent,
                    bulk_replace: extras.bulk_replace,
                    agent_replace: extras.agent_replace,
                    setup_persistent_hooks: extras.setup_persistent_hooks,
                    extra_instructions: extras.extra_instructions,
                    named_start: extras.named_start,
                    req_id,
                    inherit_agent: false,
                    cwd: cwd.to_string(),
                    synthetic_prompt: extras.synthetic_prompt,
                    prompt: extras.prompt,
                    launch: Some(launch),
                    title,
                    cols,
                    rows,
                    intent_key: extras.intent_key,
                    // The helm checks a YOLO launch itself before sending
                    // (`yolo_guard`); the field is for a spawn's own lookup.
                    confirm_yolo: false,
                    // The resolved payload is helm-supplied (configuration
                    // plus hook); the supervisor re-verdicts it under
                    // directory admission and allocates the checkout.
                    github_checkout: extras.github_checkout,
                    key_lives_with_session: extras.key_lives_with_session,
                    request_fingerprint: extras.request_fingerprint,
                },
            )
            .await?
        {
            ControlMsg::SessionCreated { session, .. } => created_session(session),
            ControlMsg::AgentReplacementRetained { session_id, .. } if source.is_some() => {
                // A bad reference leaves the same uncertainty as a lost
                // create reply. Even a good one never authorizes removal.
                if let Some(problem) =
                    farhelm_proto::bare_session_id_problem(&session_id).or_else(|| {
                        (source.as_ref() == Some(&session_id))
                            .then_some("the host returned the original session ID")
                    })
                {
                    return Err(SupervisorTransportError::SentInvalidReply {
                        request: "CreateSession",
                        reply: "AgentReplacementRetained",
                        problem,
                    }
                    .into());
                }
                Err(RetainedReplacement { session_id }.into())
            }
            other => Err(wrong_reply("CreateSession", &other)),
        }
    }

    /// Every session this supervisor holds, in one reply, cut only at the
    /// wire's cap (`farhelm_proto::LIST_SESSIONS_CAP`, flagged by
    /// `truncated`). Always a live round trip: THIS call never consults a
    /// cache, and answers only what the supervisor said just now. That is a
    /// claim about this method, not about the helm — the helm keeps a
    /// durable last-known session cache per host, which is what serves the
    /// stale list for a host that is down. Supervisors remain the authority
    /// (R-Y06B7); the cache is what "last we knew" means once there is
    /// nobody to ask.
    ///
    /// The one wire read behind both the manager's refresh drain
    /// (`crate::manager::drain_sessions`) and the per-session detail
    /// lookup: there is no page-walk primitive beside it, because the wire
    /// has no pages.
    pub async fn list_sessions(&self) -> anyhow::Result<SessionListing> {
        self.read_session_list(self.req_id()).await
    }

    /// Read optional display metadata within the caller's budget. If the
    /// reply arrives later, there is no waiter left and dispatch ignores it.
    /// This read never takes the owning connection down on a missed deadline.
    pub(crate) async fn list_sessions_for_description(
        &self,
        budget: Duration,
    ) -> Option<SessionListing> {
        let req_id = self.req_id();
        match tokio::time::timeout(budget, self.read_session_list(req_id)).await {
            Ok(result) => result.ok(),
            Err(_) => {
                self.pending.lock().await.map.remove(&req_id);
                None
            }
        }
    }

    /// Decode the one listing reply for both the authoritative read and the
    /// optional one, whose request ID is also needed on deadline expiry.
    async fn read_session_list(&self, req_id: u64) -> anyhow::Result<SessionListing> {
        match self
            .request(req_id, ControlMsg::ListSessions { req_id })
            .await?
        {
            ControlMsg::SessionList {
                sessions,
                truncated,
                sealed,
                ..
            } => Ok(SessionListing {
                sessions,
                truncated,
                sealed,
            }),
            other => Err(wrong_reply("ListSessions", &other)),
        }
    }

    /// Ask the connected supervisor to browse one directory on its own host.
    ///
    /// The host resolves the paths. Forward any skipped-name examples as
    /// untrusted display text. The registry observation stays off the GUI
    /// wire since the picker has no say in checkout ownership.
    pub async fn browse_directory(&self, cwd: &str) -> anyhow::Result<BrowseDirectoryReply> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::BrowseDirectory {
                    req_id,
                    cwd: cwd.to_string(),
                    membership_only: false,
                },
            )
            .await?
        {
            ControlMsg::DirectoryListing {
                cwd,
                parent,
                children,
                truncated,
                invalid_utf8,
                ..
            } => Ok(BrowseDirectoryReply {
                cwd,
                parent,
                children,
                truncated,
                invalid_utf8,
            }),
            other => Err(wrong_reply("BrowseDirectory", &other)),
        }
    }

    /// Check a launch directory on its own host without listing children.
    /// Trusted approval cards dispatch this canonical path so a symlink
    /// cannot redirect the launch during the wait for Allow.
    pub async fn canonical_launch_directory(&self, cwd: &str) -> anyhow::Result<String> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::BrowseDirectory {
                    req_id,
                    cwd: cwd.to_string(),
                    membership_only: true,
                },
            )
            .await?
        {
            ControlMsg::DirectoryListing { cwd, .. } => Ok(cwd),
            other => Err(wrong_reply("BrowseDirectory path check", &other)),
        }
    }

    /// Treat a missing reply as an unknown outcome. A retry sees only what remains (R-94R08).
    pub(crate) async fn clear_checkout_caches(
        &self,
        scope: farhelm_proto::CheckoutCacheClearScope,
    ) -> anyhow::Result<farhelm_proto::CheckoutCacheClearResult> {
        let req_id = self.req_id();
        match self
            .request(req_id, ControlMsg::ClearCheckoutCaches { req_id, scope })
            .await?
        {
            ControlMsg::CheckoutCachesCleared { mut result, .. } => {
                result.cap_first_error();
                Ok(result)
            }
            other => Err(wrong_reply("ClearCheckoutCaches", &other)),
        }
    }

    /// Fetch this connected host's recorded archives; paths and sizes come
    /// from its supervisor, never from the helm's local filesystem.
    pub async fn list_checkout_trash(
        &self,
        measure_sizes: bool,
    ) -> anyhow::Result<farhelm_proto::CheckoutTrashListing> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::ListCheckoutTrash {
                    req_id,
                    measure_sizes,
                },
            )
            .await?
        {
            ControlMsg::CheckoutTrashListed { listing, .. } => Ok(listing),
            other => Err(wrong_reply("ListCheckoutTrash", &other)),
        }
    }

    /// IDs choose recorded archives, not arbitrary paths. A transport failure
    /// can follow a completed removal; callers refetch rather than inventing
    /// a definite failure for each checkout.
    pub async fn delete_checkout_trash(
        &self,
        ids: Vec<String>,
    ) -> anyhow::Result<farhelm_proto::CheckoutTrashDeleted> {
        let req_id = self.req_id();
        match self
            .request(req_id, ControlMsg::DeleteCheckoutTrash { req_id, ids })
            .await?
        {
            ControlMsg::CheckoutTrashDeleted { deleted, .. } => Ok(deleted),
            other => Err(wrong_reply("DeleteCheckoutTrash", &other)),
        }
    }

    /// Reconcile a previously submitted fresh intent under its durable snapshot.
    /// `None` means unknown and is the only result that permits ordinary create
    /// validation to continue. Transport errors remain ambiguous; callers must
    /// retain the key rather than turning them into an unknown result.
    pub async fn reconcile_github_checkout(
        &self,
        intent_key: String,
        client_identity: String,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<Option<SessionInfo>> {
        self.reconcile_github_checkout_with_refusal(intent_key, client_identity, cols, rows, false)
            .await
    }

    /// Atomically close an unknown key or recover the request that won it.
    /// Only a durable CheckoutConflict proves non-acceptance. An old peer may
    /// ignore the flag and return None; callers must leave that unresolved.
    pub(crate) async fn reconcile_github_checkout_with_refusal(
        &self,
        intent_key: String,
        client_identity: String,
        cols: u16,
        rows: u16,
        refuse_unknown: bool,
    ) -> anyhow::Result<Option<SessionInfo>> {
        self.reconcile_github_checkout_options(
            intent_key,
            client_identity,
            cols,
            rows,
            refuse_unknown,
            false,
            None,
            false,
        )
        .await
        .map(|(session, _)| session)
    }

    /// Inspect a managed-checkout key without recovering its pending launch.
    /// A settled key returns its session, a pending key returns the original
    /// card facts, and an unknown key returns neither. Only an authenticated
    /// helm connection can make this request.
    pub(crate) async fn inspect_github_checkout(
        &self,
        intent_key: String,
        client_identity: String,
    ) -> anyhow::Result<(
        Option<SessionInfo>,
        Option<farhelm_proto::GithubCheckoutRecovery>,
    )> {
        self.reconcile_github_checkout_options(
            intent_key,
            client_identity,
            80,
            24,
            false,
            true,
            None,
            false,
        )
        .await
    }

    /// Recover only the exact snapshot that was inspected before approval.
    /// If another request won the key in between, the supervisor refuses it
    /// under the same create admission lock instead of launching new words.
    /// `approve_wrapper_recovery` records a direct Allow for this exact
    /// pending attempt before a possible relaunch, so another interruption
    /// does not discard the user's answer.
    pub(crate) async fn reconcile_github_checkout_exact(
        &self,
        intent_key: String,
        client_identity: String,
        cols: u16,
        rows: u16,
        expected_fingerprint: String,
        approve_wrapper_recovery: bool,
    ) -> anyhow::Result<Option<SessionInfo>> {
        self.reconcile_github_checkout_options(
            intent_key,
            client_identity,
            cols,
            rows,
            false,
            false,
            Some(expected_fingerprint),
            approve_wrapper_recovery,
        )
        .await
        .map(|(session, _)| session)
    }

    /// Keep inspection, ordinary reconciliation and conditional approval on
    /// one wire path so their authority flags are always explicit together.
    #[expect(
        clippy::too_many_arguments,
        reason = "wire reconciliation options remain explicit"
    )]
    async fn reconcile_github_checkout_options(
        &self,
        intent_key: String,
        client_identity: String,
        cols: u16,
        rows: u16,
        refuse_unknown: bool,
        inspect_only: bool,
        expected_fingerprint: Option<String>,
        approve_wrapper_recovery: bool,
    ) -> anyhow::Result<(
        Option<SessionInfo>,
        Option<farhelm_proto::GithubCheckoutRecovery>,
    )> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::ReconcileGithubCheckout {
                    req_id,
                    intent_key,
                    client_identity,
                    cols,
                    rows,
                    refuse_unknown,
                    inspect_only,
                    expected_fingerprint,
                    approve_wrapper_recovery,
                },
            )
            .await?
        {
            ControlMsg::GithubCheckoutReconciled {
                session, snapshot, ..
            } => session
                .map(|session| {
                    created_session_from(
                        session,
                        "ReconcileGithubCheckout",
                        "GithubCheckoutReconciled",
                    )
                })
                .transpose()
                .map(|session| (session, snapshot.map(|snapshot| *snapshot))),
            other => Err(wrong_reply("ReconcileGithubCheckout", &other)),
        }
    }

    /// Ask the connected supervisor where a fresh GitHub checkout of one
    /// repository would land, as [`ControlMsg::GithubCheckoutPreview`]
    /// carries it.
    ///
    /// Naming and canonical paths depend on the target's filesystem. The
    /// supervisor resolves them without allocating a directory; this client
    /// expands nothing locally and preserves any refusal as a
    /// [`SupervisorError`]. Creation later revalidates the returned binding
    /// under target-side directory admission.
    pub async fn github_checkout_preview(
        &self,
        request: farhelm_proto::GithubPreviewRequest,
    ) -> anyhow::Result<farhelm_proto::GithubPreviewResponse> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::GithubCheckoutPreview { req_id, request },
            )
            .await?
        {
            ControlMsg::GithubCheckoutPreviewed { preview, .. } => Ok(preview),
            other => Err(wrong_reply("GithubCheckoutPreview", &other)),
        }
    }

    /// Kill the first agent's whole process tree while leaving the session and
    /// its terminal in place, closing its terminal tabs (R-B6ZV0's "stop").
    /// Unresolved tab cleanup returns its notice as an error; callers that
    /// present partial outcomes separately use [`Self::stop_session_guarded`].
    /// Idempotent: stopping an
    /// already-stopped or never-live session still succeeds.
    ///
    /// `Err` covers two different things, not one: the connection to the
    /// supervisor itself failing (a dead transport, surfaced as a plain
    /// `anyhow::Error`), or the supervisor answering with an `Error` reply
    /// — which itself can mean either the request was rejected outright
    /// (an unknown `id`) or that it was accepted but the kill sweep could
    /// not be confirmed complete (both surfaced via `SupervisorError`,
    /// `downcast_ref`-able from the returned error). `Ok` is the only
    /// outcome that means the sweep and tab cleanup ran to completion. A
    /// partial tab cleanup is an error carrying the supervisor's notice,
    /// whose wording says that the agent did stop.
    ///
    /// A correlated reply of the WRONG variant is a third thing again, and
    /// comes back as [`SupervisorTransportError::SentWrongReply`] rather
    /// than as an untyped protocol complaint: the stop was sent, so an agent
    /// relaying this must be told its outcome is unknown. See
    /// [`wrong_reply`].
    pub async fn stop_session(&self, id: &str) -> anyhow::Result<()> {
        let outcome = self.stop_session_guarded(id, false, false, None).await?;
        if let Some(notice) = outcome.notice {
            anyhow::bail!(notice);
        }
        Ok(())
    }

    /// Stop the session's first agent when the caller authorizes stopping work,
    /// subject to the displayed agent and tab state. Desktop requests carry a
    /// separate condition on work and can target a replacement agent.
    /// `refuse_if_tabs_open` protects a display with no tabs.
    /// `refuse_if_agent_running` protects a display with an ended agent.
    /// A direct Error instead binds Stop to the failed launch. A failed
    /// check refuses the whole Stop before stopping either resource. A
    /// successful outcome can still name tabs whose cleanup failed. Callers
    /// presenting Stop to a user must show that notice.
    pub async fn stop_session_guarded(
        &self,
        id: &str,
        refuse_if_tabs_open: bool,
        refuse_if_agent_running: bool,
        failed_run: Option<farhelm_proto::FailedRun>,
    ) -> anyhow::Result<farhelm_proto::SessionStopOutcome> {
        self.stop_session_with_request(
            id,
            farhelm_proto::SessionStopRequest {
                expected_agent_instance: None,
                refuse_if_tabs_open,
                refuse_if_agent_running,
                refuse_if_working: false,
                failed_run,
            },
        )
        .await
    }

    /// Forward the whole Stop decision for one target. Taking the request as a unit keeps
    /// permission to close tabs distinct from permission to stop work on the same target.
    pub async fn stop_session_with_request(
        &self,
        id: &str,
        request: farhelm_proto::SessionStopRequest,
    ) -> anyhow::Result<farhelm_proto::SessionStopOutcome> {
        let target = farhelm_proto::AgentTarget::Exact(request.expected_agent_instance.clone());
        let (_, outcome) = self.stop_session_targeted(id, request, target).await?;
        Ok(outcome)
    }

    /// The agent relay can have approval for a Stop whose card lacked
    /// target details. Keep that case out of the desktop request format.
    /// Return the stopped agent's ID separately for the helm's bookkeeping.
    /// Only the cleanup outcome goes back to the caller.
    pub(crate) async fn stop_session_targeted(
        &self,
        id: &str,
        request: farhelm_proto::SessionStopRequest,
        expected_agent: farhelm_proto::AgentTarget,
    ) -> anyhow::Result<(Option<String>, farhelm_proto::SessionStopOutcome)> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::StopSession {
                    expected_agent,
                    req_id,
                    session_id: id.to_string(),
                    refuse_if_tabs_open: request.refuse_if_tabs_open,
                    refuse_if_agent_running: request.refuse_if_agent_running,
                    refuse_if_working: request.refuse_if_working,
                    failed_run: request.failed_run,
                },
            )
            .await?
        {
            ControlMsg::SessionStopped {
                agent_instance,
                notice,
                ..
            } => Ok((agent_instance, farhelm_proto::SessionStopOutcome { notice })),
            other => Err(wrong_reply("StopSession", &other)),
        }
    }

    /// Check the displayed grant on this connection, then submit exactly
    /// that choice on the same connection. A reconnect between the two
    /// calls must fail the request instead of finding a new target.
    pub(crate) async fn change_permission(
        &self,
        id: &str,
        change: farhelm_proto::direct_agent::permissions::PermissionChange,
    ) -> anyhow::Result<SessionInfo> {
        let req_id = self.req_id();
        let reply = self
            .request(
                req_id,
                ControlMsg::ReadPermissionOffer {
                    req_id,
                    session_id: id.into(),
                    binding: change.binding,
                },
            )
            .await?;
        let ControlMsg::PermissionOffered { offer, .. } = reply else {
            return Err(wrong_reply("ReadPermissionOffer", &reply));
        };
        if !offer.permits(&change) {
            return Err(anyhow::Error::new(SupervisorError::helm(
                ErrorKind::Conflict,
                "The permission choices changed. Open Permissions again.".into(),
            )));
        }

        let request_id = change.request;
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::ChangePermission {
                    req_id,
                    session_id: id.into(),
                    change,
                },
            )
            .await
            .map_err(permission_write_error)?
        {
            ControlMsg::PermissionRecorded {
                request, session, ..
            } if request == request_id && session.id == id => Ok(session),
            other => Err(permission_write_error(wrong_reply(
                "ChangePermission",
                &other,
            ))),
        }
    }

    /// Read the target's current display and attachment facts before approval.
    /// This observation does not reserve a run or authorize later delivery;
    /// the supervisor checks eligibility again when the approved prompt arrives.
    pub async fn prompt_target_info(&self, id: &str) -> anyhow::Result<(SessionInfo, bool)> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::PromptTargetInfo {
                    req_id,
                    session_id: id.to_string(),
                },
            )
            .await?
        {
            ControlMsg::PromptTarget {
                session, attached, ..
            } => Ok((session, attached)),
            other => Err(wrong_reply("PromptTargetInfo", &other)),
        }
    }

    /// Confirm the prompt's paste and submit input, without waiting for agent work.
    /// The supervisor checks the agent from the card before sending input.
    /// No ID here means the session's first agent, even after a restart.
    /// A missing or wrong acknowledgement leaves delivery unknown: some input
    /// may already have reached the agent, and retrying sends another prompt.
    pub async fn prompt_session(
        &self,
        id: &str,
        prompt: &str,
        expected_agent_instance: Option<String>,
    ) -> anyhow::Result<()> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::PromptSession {
                    req_id,
                    session_id: id.to_string(),
                    expected_agent_instance,
                    prompt: prompt.to_string(),
                },
            )
            .await?
        {
            ControlMsg::SessionPrompted { .. } => Ok(()),
            other => Err(wrong_reply("PromptSession", &other)),
        }
    }

    /// Relaunch a session's first agent (R-75ND8's restart, PLAN_M3.md item 9),
    /// returning the session's freshly recomputed state.
    ///
    /// A restart always resumes the session's own conversation. The
    /// supervisor recomputes the session's `restart_offer` at handling time
    /// rather than trusting the caller's cached copy: anything but `Resume`
    /// comes back as a [`SupervisorError`] with `ErrorKind::Conflict` naming
    /// why Restart is unavailable, and the caller's correct response is to
    /// refresh the session and show that reason — never to retry the same
    /// request (see `ControlMsg::RestartSession`'s staleness contract).
    ///
    /// Pass the caller's `stop_if_running` decision unchanged. The supervisor
    /// applies R-ZHVGQ to the current row.
    pub async fn restart_session(
        &self,
        id: &str,
        stop_if_running: bool,
    ) -> anyhow::Result<SessionInfo> {
        self.restart_session_with(id, stop_if_running, None, None)
            .await
    }

    /// Restart the session's first agent, or Restart with when `with` carries the replacement launch
    /// (already resolved by the caller: an agent launch composed by this
    /// helm, or a command launch as the user edited it). `None` is the
    /// ordinary restart wire shape. `expected_launch` is the stored launch
    /// an approval card showed, which the supervisor requires to still be
    /// the session's (`ControlMsg::RestartSession::expected_launch`).
    pub async fn restart_session_with(
        &self,
        id: &str,
        stop_if_running: bool,
        with: Option<farhelm_proto::SessionLaunch>,
        expected_launch: Option<farhelm_proto::SessionLaunch>,
    ) -> anyhow::Result<SessionInfo> {
        self.restart_session_named(id, stop_if_running, with, expected_launch, None)
            .await
    }

    /// Read the goal without opening the conversation. A named create
    /// supplies a directory and launch. Restart uses the session's own
    /// directory and, unless edited, its stored launch and capture. When
    /// `use_authorized_launch` is set, `with` must be the exact command
    /// already authorized for this request, including on plain Restart.
    pub(crate) async fn inspect_resume_goal(
        &self,
        session_id: Option<String>,
        cwd: Option<String>,
        named_start: Option<farhelm_proto::NamedConversationStart>,
        with: Option<farhelm_proto::SessionLaunch>,
        use_authorized_launch: bool,
    ) -> anyhow::Result<farhelm_proto::ResumeGoalConsent> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::InspectResumeGoal {
                    req_id,
                    session_id,
                    cwd,
                    named_start,
                    with,
                    use_authorized_launch,
                },
            )
            .await?
        {
            ControlMsg::ResumeGoalInspected { inspection, .. } => Ok(inspection),
            other => Err(wrong_reply("InspectResumeGoal", &other)),
        }
    }

    /// The drift case sets no goal and has nobody to answer a goal question.
    /// Send the inactive observation back unchanged so the supervisor can
    /// detect a change between inspection and Restart.
    #[cfg(feature = "test-seams")]
    pub async fn restart_with_inactive_goal_for_drift(
        &self,
        id: &str,
    ) -> anyhow::Result<SessionInfo> {
        let inspection = self
            .inspect_resume_goal(Some(id.to_owned()), None, None, None, false)
            .await?;
        if inspection.goal.requires_consent() {
            bail!("Drift test cannot restart a conversation with an active or unknown goal");
        }
        self.restart_session_with_hook_setup(
            id,
            false,
            true,
            None,
            None,
            None,
            Some(inspection),
            Default::default(),
            None,
            None,
        )
        .await
    }

    /// Restart the first agent with a resolved one-time selector without changing stored choices.
    pub async fn restart_session_named(
        &self,
        id: &str,
        stop_if_running: bool,
        with: Option<farhelm_proto::SessionLaunch>,
        expected_launch: Option<farhelm_proto::SessionLaunch>,
        named_start: Option<farhelm_proto::NamedConversationStart>,
    ) -> anyhow::Result<SessionInfo> {
        self.restart_session_with_hook_setup(
            id,
            false,
            stop_if_running,
            with,
            expected_launch,
            named_start,
            None,
            Default::default(),
            None,
            None,
        )
        .await
    }

    /// Send the helm's hook setup choice, extra instructions and goal check alongside the resolved launch.
    /// The ordinary client helpers supply none of these and cannot resume a thread that requires inspection.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn restart_session_with_hook_setup(
        &self,
        id: &str,
        bulk: bool,
        stop_if_running: bool,
        with: Option<farhelm_proto::SessionLaunch>,
        expected_launch: Option<farhelm_proto::SessionLaunch>,
        named_start: Option<farhelm_proto::NamedConversationStart>,
        goal_consent: Option<farhelm_proto::ResumeGoalConsent>,
        setup_persistent_hooks: farhelm_proto::PersistentHookOptIns,
        extra_instructions: Option<String>,
        expected_agent_instance: Option<String>,
    ) -> anyhow::Result<SessionInfo> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::RestartSession {
                    expected_agent_instance,
                    goal_consent,
                    bulk,
                    setup_persistent_hooks,
                    extra_instructions,
                    named_start,
                    req_id,
                    session_id: id.to_string(),
                    stop_if_running,
                    with,
                    expected_launch,
                },
            )
            .await?
        {
            ControlMsg::SessionRestarted { session, .. } => {
                same_session(session, id, "RestartSession", "SessionRestarted")
            }
            other => Err(wrong_reply("RestartSession", &other)),
        }
    }

    /// Rename a session (PLAN_M5.md item 4; R-6YE9T's v1 rename verb),
    /// returning the session's freshly recomputed `SessionInfo` — built the
    /// way `list_sessions` builds one, not a stale row with the title
    /// spliced in (see `ControlMsg::SessionRenamed`'s docs).
    ///
    /// `title` travels to the supervisor VERBATIM: this method neither
    /// trims nor validates it. The supervisor is the sole authority on
    /// what title is acceptable (`ControlMsg::RenameSession`'s
    /// control-character refusal and size cap), and duplicating that rule
    /// here would only give it a second place to drift from the real one.
    /// A refusal — an unknown `id`, or a title the supervisor rejects —
    /// arrives as a [`SupervisorError`] the caller can downcast for its
    /// `ErrorKind` and message, exactly like every other request on this
    /// client. A correlated reply of the wrong VARIANT does not: it is
    /// [`SupervisorTransportError::SentWrongReply`], which keeps the fact
    /// that the rename was sent (see [`wrong_reply`]).
    pub async fn rename_session(
        &self,
        id: &str,
        title: &str,
        expected_title: Option<&str>,
    ) -> anyhow::Result<SessionInfo> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::RenameSession {
                    req_id,
                    session_id: id.to_string(),
                    title: title.to_string(),
                    expected_title: expected_title.map(str::to_string),
                },
            )
            .await?
        {
            ControlMsg::SessionRenamed { session, .. } => {
                same_session(session, id, "RenameSession", "SessionRenamed")
            }
            other => Err(wrong_reply("RenameSession", &other)),
        }
    }

    /// Remove a session still on its first agent and all its stored state
    /// (R-K3WPG's "delete"). After this returns `Ok`, the session no longer appears
    /// in `list_sessions` and `attach` against its id fails as unknown.
    ///
    /// `Err` is not only "the supervisor rejected the request" (an unknown
    /// `id`): the supervisor fails the whole delete, row and map entry
    /// intact, if the process-tree kill, the end of the session's terminals,
    /// or the launch-artifact cleanup could not be confirmed complete —
    /// removing the last handle on a possibly-running agent (or leaving a
    /// credential-bearing launch spec behind with nothing left to clean it
    /// up) is the outcome delete must never risk (see
    /// lore/2026-07-27-m2-process-tree-stop.md). A transport failure (the
    /// connection itself going away) is a third, distinct cause, surfaced as
    /// a plain `anyhow::Error` rather than `SupervisorError`. Only `Ok` means
    /// the session and its state are actually gone.
    pub async fn delete_session(&self, id: &str) -> anyhow::Result<()> {
        self.delete_session_with(id, farhelm_proto::DeleteGuard::Unconditional)
            .await
            .map(|_notice| ())
    }

    /// Like [`Self::delete_session`], forwarding the displayed action's guard
    /// unchanged even if the user skipped confirmation (R-9BG71, R-399SH).
    ///
    /// The outcome distinguishes a completed archive from a preserved folder.
    /// A notice must reach the user even though the session Delete succeeded.
    pub async fn delete_session_with(
        &self,
        id: &str,
        guard: farhelm_proto::DeleteGuard,
    ) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
        self.delete_session_fenced(id, guard, false, false, false, None)
            .await
    }

    /// Ordinary Delete, optionally refusing an active target
    /// request instead of waiting. Agent deletes use this to break crossing
    /// deletes without weakening the credential fence or delaying either reply.
    /// A batch's Replace also requires that this source still qualifies for
    /// Replace after the new session started. Pass the caller's force flag
    /// separately from the guard (R-BE18C).
    pub(crate) async fn delete_session_fenced(
        &self,
        id: &str,
        guard: farhelm_proto::DeleteGuard,
        refuse_if_agent_request_in_flight: bool,
        bulk_replace: bool,
        force_damaged_records: bool,
        expected_agent_instance: Option<String>,
    ) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
        let req_id = self.req_id();
        let request = ControlMsg::DeleteSession {
            expected_agent_instance,
            bulk_replace,
            force_damaged_records,
            req_id,
            session_id: id.to_string(),
            guard,
            refuse_if_agent_request_in_flight,
        };
        self.request_delete(req_id, request).await
    }

    /// Finish an agent's Replace with the source from the create request
    /// (R-0RPAD). Ordinary Delete has nowhere to put the copied launch.
    pub(crate) async fn delete_replaced_session(
        &self,
        source: farhelm_proto::AgentReplace,
    ) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
        let req_id = self.req_id();
        self.request_delete(req_id, ControlMsg::DeleteReplacedSession { req_id, source })
            .await
    }

    /// Both session-only removals have the same reply. Keep the request
    /// name for diagnosing a sent mutation with an unusable answer.
    async fn request_delete(
        &self,
        req_id: u64,
        request: ControlMsg,
    ) -> anyhow::Result<farhelm_proto::SessionDeleteOutcome> {
        let name = request.variant_name();
        match self.request(req_id, request).await? {
            ControlMsg::SessionDeleted {
                notice,
                notice_paths,
                archived,
                ..
            } => Ok(farhelm_proto::SessionDeleteOutcome {
                notice,
                notice_paths,
                archived,
                notice_id: None,
                environment_remaining: None,
            }),
            other => Err(wrong_reply(name, &other)),
        }
    }

    /// The environment Delete: delete session `id` on this supervisor and,
    /// if no other session remains there, seal it
    /// (`farhelm_proto::ControlMsg::DeleteSessionOrSeal`). Only for the
    /// supervisor of a disposable environment: a seal is permanent, and on an
    /// ordinary host it would refuse every create for good.
    ///
    /// Like every request here this waits as long as the connection lives;
    /// the caller bounds it. `Ok` carries the supervisor's own outcome and
    /// any notice about what its teardown could not finish. If the caller's
    /// deadline interrupts the wait, `receiver` can still receive the reply
    /// to a request that was sent.
    pub(crate) async fn delete_session_or_seal(
        &self,
        id: &str,
        failed_run: Option<farhelm_proto::FailedRun>,
        expected_agent_instance: Option<String>,
        receiver: &mut Option<oneshot::Receiver<ControlMsg>>,
    ) -> anyhow::Result<(farhelm_proto::SealOutcome, Option<String>, Vec<String>)> {
        let req_id = self.req_id();
        match self
            .request_with_receiver(
                req_id,
                ControlMsg::DeleteSessionOrSeal {
                    expected_agent_instance,
                    req_id,
                    session_id: id.to_string(),
                    failed_run,
                },
                receiver,
            )
            .await?
        {
            ControlMsg::SessionDeletedOrSealed {
                outcome,
                notice,
                notice_paths,
                ..
            } => Ok((outcome, notice, notice_paths)),
            other => Err(wrong_reply("DeleteSessionOrSeal", &other)),
        }
    }

    /// Open a terminal tab on a session (PLAN_M4.md item 2), returning the
    /// supervisor-minted tab identity to attach it by.
    ///
    /// Exists ahead of the helm's own REST plumbing (item 5) for
    /// [`Self::attach_terminal`]'s reason: the supervisor's tab behavior is
    /// only reachable from the integration tests through this client, and
    /// a second, test-only encoding of the same request would be a second
    /// place for the wire shape to drift.
    ///
    /// `Err` distinguishes nothing the caller has to branch on but does
    /// carry the supervisor's own refusal verbatim via [`SupervisorError`]:
    /// a vanished working directory, a session whose agent terminal is
    /// gone (restart it first), and a shell already dead by reply time all
    /// arrive here as errors naming what happened, with the session and its
    /// other terminals untouched in every case.
    pub async fn open_tab(&self, session_id: &str) -> anyhow::Result<TabInfo> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::OpenTab {
                    req_id,
                    session_id: session_id.to_string(),
                },
            )
            .await?
        {
            ControlMsg::TabOpened { tab, .. } => Ok(tab),
            other => Err(wrong_reply("OpenTab", &other)),
        }
    }

    /// Close a terminal tab: kill its shell and everything that shell left
    /// behind, then drop its window.
    ///
    /// `Ok` means the reap ran to completion AND the window is gone —
    /// `SessionStopped`'s honesty rule applied per tab. It carries the
    /// same guarantee [`Self::stop_session`] does and no more: the sweep
    /// confirmed that everything it can find is gone, which on a host
    /// with a systemd user manager includes the tab's whole cgroup, and
    /// on a host without one excludes a descendant that both double-forked
    /// and scrubbed its environment (R-QVMJE's recorded boundary —
    /// the guarantee covers accidental daemonization, not an adversary).
    /// An unknown tab id is a `NotFound` [`SupervisorError`]; a tab whose
    /// shell had already exited still closes successfully.
    pub async fn close_tab(&self, session_id: &str, tab_id: &str) -> anyhow::Result<()> {
        let req_id = self.req_id();
        match self
            .request(
                req_id,
                ControlMsg::CloseTab {
                    req_id,
                    session_id: session_id.to_string(),
                    tab_id: tab_id.to_string(),
                },
            )
            .await?
        {
            ControlMsg::TabClosed { .. } => Ok(()),
            other => Err(wrong_reply("CloseTab", &other)),
        }
    }

    /// Attach to a session's agent terminal under no lease — what every
    /// attach meant before M4, and what the helm's own request path still
    /// means until PLAN_M4.md item 5 gives the helm its tab and lease
    /// plumbing.
    ///
    /// The returned receiver yields the grid stream's catch-up followed by
    /// live updates, and finally a `Detached` if the attachment ends
    /// server-side.
    pub async fn attach(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
    ) -> anyhow::Result<(u32, TermStream)> {
        // Displacing, like every pre-M6 attach: this wrapper exists for
        // callers with no lease and no reconnect flow, and a refusal is
        // something only an automatic retry knows what to do with.
        self.attach_terminal(session_id, cols, rows, TerminalSelector::default(), "")
            .await
    }

    /// Attach naming the terminal and the lease explicitly.
    ///
    /// Exists ahead of the helm's own use of it so the supervisor's
    /// session-scoped takeover (PLAN_M4.md item 3) is reachable from the
    /// integration tests that drive a real supervisor through this
    /// client — those semantics are only observable to a caller that can
    /// mint two distinct leases, which [`Self::attach`] deliberately
    /// cannot. `lease` must be high-entropy and non-empty to group
    /// several terminals into one client; the empty lease means the
    /// pre-M4 singleton reading (see `ControlMsg::Attach`).
    pub async fn attach_terminal(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, TermStream)> {
        self.attach_terminal_stream(session_id, cols, rows, terminal, lease, StreamKind::Grid)
            .await
    }

    /// Attach as [`Self::attach_terminal`] does, asking for the stream the
    /// viewer reads ([`StreamKind`]). The supervisor refuses a stream that is
    /// not the terminal's own (an agent terminal's is its kind's, a tab's is
    /// always the grid) before it takes anything over, and echoes the stream
    /// in `Attached` (`farhelm-proto` R-HJEGZ); a reply naming another stream
    /// is refused here too, so a viewer never reads frames in a format it did
    /// not ask for.
    pub async fn attach_terminal_stream(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
        stream: StreamKind,
    ) -> anyhow::Result<(u32, TermStream)> {
        self.attach_with_policy(session_id, cols, rows, terminal, lease, false, stream)
            .await
    }

    /// Attach only if no OTHER client holds this session, refusing rather
    /// than displacing one that does (`ControlMsg::Attach::if_unowned`).
    ///
    /// The helm itself never makes this attach: its terminal route makes
    /// only the ordinary one, since the app is single-UI (R-QFYPG). The
    /// e2e harnesses still call it, to read a session's terminal without
    /// taking it from the test's own attachment and to pin the supervisor's
    /// support for the flag, which the supervisor keeps for older helms.
    ///
    /// The counterpart to [`Self::attach_terminal`], and a separate entry
    /// point rather than a flag on it because the difference is not a
    /// parameter a caller tunes — it is which of two DIFFERENT operations
    /// is being asked for, and the wrong one is a session taken from
    /// someone who is using it. A bare `false` at forty call sites says
    /// nothing at any of them; a name says which contract each one wants.
    ///
    /// Refused with `ErrorKind::TakenOver` (its message,
    /// [`farhelm_proto::ATTACH_REFUSED_TAKEN_OVER`], is display text only),
    /// and nothing is installed on a refusal — the channel this named stays
    /// unattached.
    pub async fn attach_terminal_if_unowned(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
    ) -> anyhow::Result<(u32, TermStream)> {
        self.attach_with_policy(
            session_id,
            cols,
            rows,
            terminal,
            lease,
            true,
            StreamKind::Grid,
        )
        .await
    }

    /// The shared body of the attach entry points above; `if_unowned` and
    /// `stream` are what they differ in, and both go straight onto the wire.
    #[allow(clippy::too_many_arguments)]
    async fn attach_with_policy(
        &self,
        session_id: &str,
        cols: u16,
        rows: u16,
        terminal: TerminalSelector,
        lease: &str,
        if_unowned: bool,
        stream_kind: StreamKind,
    ) -> anyhow::Result<(u32, TermStream)> {
        let channel = allocate_channel(&self.next_channel)?;
        let (events_tx, events_rx) = mpsc::channel(GRID_EVENT_QUEUE);
        let (detach_tx, detach_rx) = watch::channel(None);
        let gauge = QueueGauge::new();
        let mut stream = TermStream {
            agent_instance: None,
            events: events_rx,
            detach: detach_rx,
            ended: false,
            gauge: Arc::clone(&gauge),
        };
        // Register before sending Attach: catch-up data frames may arrive
        // before the Attached reply is processed. The insert cannot clobber
        // anything — `allocate_channel` never hands out an id twice on this
        // connection.
        self.terminals.lock().await.insert(
            channel,
            TerminalHandle {
                stream_kind,
                events: events_tx,
                detach: detach_tx,
                gauge,
            },
        );

        let req_id = self.req_id();
        let result = self
            .request(
                req_id,
                ControlMsg::Attach {
                    req_id,
                    session_id: session_id.to_string(),
                    channel,
                    cols,
                    rows,
                    terminal,
                    lease: lease.to_string(),
                    if_unowned,
                    stream: stream_kind,
                },
            )
            .await;
        if result.is_err() {
            self.terminals.lock().await.remove(&channel);
        }
        // The reply variant is checked like every other request's: a
        // mis-correlated success reply must not read as a live
        // attachment, or the caller waits on a terminal nobody is
        // feeding.
        match result? {
            ControlMsg::Attached {
                stream: echoed,
                agent_instance,
                ..
            } if echoed == stream_kind => {
                stream.agent_instance = agent_instance;
                // Frames the demultiplexer routed before the reply already
                // count, so the pause decides from them at once.
                if let Some(decisions) = stream.gauge.start_grid_flow() {
                    self.spawn_grid_flow(channel, decisions);
                }
                Ok((channel, stream))
            }
            // An `Attached` for the other stream kind still means the
            // supervisor took this channel and is feeding it, in a format
            // this caller cannot read. Release it upstream as `detach` does,
            // so the supervisor stops streaming to a channel nobody owns.
            other @ ControlMsg::Attached { .. } => {
                self.terminals.lock().await.remove(&channel);
                let _ = self.release_upstream(channel).await;
                Err(wrong_reply("Attach", &other))
            }
            other => {
                self.terminals.lock().await.remove(&channel);
                Err(wrong_reply("Attach", &other))
            }
        }
    }

    /// Every exit path can give up its attachment, even when a takeover
    /// or input failure already removed the channel.
    ///
    /// The local sender is removed from `terminals` before the message
    /// goes out, which discards output still in flight instead of
    /// delivering it to a caller that has stopped listening. Once removed,
    /// upstream notification belongs to an independent task: a caller's
    /// timeout cannot cancel it while the writer queue is full. Normal return
    /// preserves enqueue ordering with subsequent requests, but does not mean
    /// the supervisor has received the notification.
    pub async fn detach(&self, channel: u32) {
        self.terminals.lock().await.remove(&channel);
        let _ = self.release_upstream(channel).await;
    }

    /// Forward one grid or direct-agent input message
    /// as exactly one data frame, unread, while the attachment lasts.
    ///
    /// Cutting one message in two gives the supervisor two malformed
    /// messages. An input over `GRID_MAX_INPUT_MESSAGE` (64 KiB) ends
    /// the attachment here. The stream gets an input failure for a grid
    /// or an ordinary detach for a direct agent. Both release the supervisor.
    /// Refusing here keeps a client's message, which can be up to
    /// `MAX_FRAME_LEN`, from becoming a frame the shared connection's writer
    /// cannot encode, which would end every attachment on it.
    ///
    /// `Err` means nothing was forwarded and the attachment is over: this
    /// message ended it, or it had already ended (a takeover, a stall, an
    /// earlier oversized message), so nothing sent after an oversized
    /// message is ever forwarded, whoever calls next. Input accepted after
    /// some was lost can turn a command into a different one. The caller
    /// stops reading its client.
    pub async fn send_grid_input(&self, channel: u32, message: Vec<u8>) -> Result<(), Detach> {
        let mut terminals = self.terminals.lock().await;
        let std::collections::hash_map::Entry::Occupied(entry) = terminals.entry(channel) else {
            return Err(Detach::other("the terminal attachment has ended"));
        };
        if message.len() > farhelm_proto::grid::GRID_MAX_INPUT_MESSAGE {
            let handle = entry.remove();
            let (subject, code) = match handle.stream_kind {
                StreamKind::Grid => ("terminal input", farhelm_proto::DetachCode::InputFailed),
                StreamKind::DirectAgent => ("message", farhelm_proto::DetachCode::Other),
            };
            let detach = Detach {
                reason: format!(
                    "{subject} was too large ({} bytes, limit {} bytes)",
                    message.len(),
                    farhelm_proto::grid::GRID_MAX_INPUT_MESSAGE
                ),
                code,
            };
            signal_detached(&handle, detach.clone());
            self.release_upstream(channel);
            return Err(detach);
        }
        // Not held across the send: the demultiplexer takes this lock for
        // every frame it routes, and the send can wait for writer capacity.
        drop(terminals);
        let _ = self
            .writer_tx
            .send(Frame::data(channel, message).into())
            .await;
        Ok(())
    }

    /// Tell the supervisor each pause and resume the helm decides for one
    /// attachment (`GRID_PAUSE_BYTES`), in order.
    ///
    /// A task of its own because the decisions are made where waiting is
    /// not allowed (the demultiplexer, and the stream's own `recv`) and
    /// sending waits for room in the writer queue. The watch collapses a
    /// burst of decisions into the latest, and only a change from what the
    /// supervisor was last told is sent, so a resume never overtakes the
    /// pause before it. The task ends with the attachment (the gauge, which
    /// owns the watch's sender, is dropped by both its holders) or with the
    /// connection.
    ///
    /// These are the only pause and resume the supervisor gets from the
    /// helm: the socket relay forwards none from the client (`terminal.rs`,
    /// the inbound task), since the supervisor keeps one paused flag per
    /// attachment and a client's would undo the helm's or hold the stream
    /// paused until the stall detach.
    fn spawn_grid_flow(&self, channel: u32, mut decisions: watch::Receiver<bool>) {
        let writer_tx = self.writer_tx.clone();
        tokio::spawn(async move {
            let mut told = false;
            while decisions.changed().await.is_ok() {
                let paused = *decisions.borrow_and_update();
                if paused == told {
                    continue;
                }
                let message = if paused {
                    ControlMsg::PauseOutput { channel }
                } else {
                    ControlMsg::ResumeOutput { channel }
                };
                if writer_tx
                    .send(Frame::control(&message).into())
                    .await
                    .is_err()
                {
                    return;
                }
                told = paused;
            }
        });
    }

    /// Set the session's terminal size. Fire-and-forget by design: a
    /// client may send these on every drag frame, so there is nothing to
    /// await and nothing to report. `channel` is the attach-time channel:
    /// the supervisor drops the resize unless that channel still holds
    /// the session's attachment, so a resize in flight from a client
    /// that just lost a takeover cannot reflow the winner's terminal.
    pub async fn resize(&self, session_id: &str, channel: u32, cols: u16, rows: u16) {
        let _ = self
            .writer_tx
            .send(
                Frame::control(&ControlMsg::Resize {
                    session_id: session_id.to_string(),
                    channel,
                    cols,
                    rows,
                })
                .into(),
            )
            .await;
    }

    /// Ask the supervisor to stop sending this attachment's output until
    /// a matching [`Self::resume_output`].
    ///
    /// Not used by the helm's own relay, whose pauses come from its queue
    /// (`spawn_grid_flow`). It exists for a caller that drains a
    /// [`TermStream`] itself and needs the supervisor's side of a paused
    /// viewer, such as the e2e suite's stall tests; a pause sent this way
    /// on an attachment whose queue later crosses a mark is overridden by
    /// the helm's own decision. No state is kept here: the supervisor
    /// already ignores a pause for a channel the sender no longer owns.
    ///
    /// Fire-and-forget like `resize`, and for the same reason: there is
    /// no reply to correlate and nothing useful a caller could do with a
    /// failure that the connection dying will not already tell it.
    pub async fn pause_output(&self, channel: u32) {
        let _ = self
            .writer_tx
            .send(Frame::control(&ControlMsg::PauseOutput { channel }).into())
            .await;
    }

    /// Tell the supervisor output may flow to this attachment again. See
    /// [`Self::pause_output`].
    pub async fn resume_output(&self, channel: u32) {
        let _ = self
            .writer_tx
            .send(Frame::control(&ControlMsg::ResumeOutput { channel }).into())
            .await;
    }

    /// Start an attachment upload into a session's attachments directory
    /// (PLAN_M4.md item 5 — the helm's half of the pinned attachment REST
    /// contract), returning the [`UploadGuard`] that owns the transfer
    /// from here on.
    ///
    /// The guard, not a bare channel number, is what callers get, because
    /// an accepted upload is an OBLIGATION: the supervisor is holding a
    /// temp file and admission capacity until this side either commits or
    /// aborts, and "the relay's future was dropped" is a perfectly
    /// ordinary way for that side to end (a client resetting the
    /// connection mid-body cancels the axum handler outright, running no
    /// error branch of any kind). Ownership makes the abort structural:
    /// dropping the guard enqueues one, whatever the reason for the drop.
    ///
    /// The guard exists BEFORE the request goes out — it is created
    /// alongside the `uploads` entry and covers this method's own await —
    /// so a cancellation between registering and hearing `UploadStarted`
    /// cleans up and aborts too, rather than leaking an entry for a
    /// transfer the supervisor may well have accepted.
    ///
    /// # Errors
    ///
    /// Two distinguishable shapes, and callers that map to HTTP care about
    /// the difference:
    ///
    /// - The supervisor REFUSED the begin — an unknown session, channel 0,
    ///   a channel in use, its admission cap — which arrives as a
    ///   [`SupervisorError`] carrying the message verbatim and a `kind` to
    ///   map to a status. Nothing exists on disk (`ControlMsg::
    ///   UploadStarted`'s own words), so nothing is aborted.
    /// - The exchange never completed as asked: a dead connection, a reply
    ///   of the wrong variant, or an `UploadStarted` for another channel.
    ///   The wrong variant is a typed
    ///   [`SupervisorTransportError::SentWrongReply`] (the request was sent,
    ///   so the outcome is unknown); the other two are plain `anyhow` errors.
    ///   None carries a `kind`, and all map to a 500.
    ///
    /// A filename is never in either set: per `ControlMsg::BeginUpload`,
    /// a proposed name is only ever sanitized or replaced.
    pub async fn begin_upload(
        self: &Arc<Self>,
        session_id: &str,
        filename: &str,
        size: u64,
    ) -> anyhow::Result<UploadGuard> {
        let channel = allocate_channel(&self.next_channel)?;
        let (progress_tx, progress_rx) = watch::channel(UploadProgress {
            declared: size,
            sent: 0,
            received: 0,
            ended: None,
        });
        self.uploads.lock().await.insert(channel, progress_tx);
        // Armed from this line on: every exit below either disarms the
        // guard explicitly or lets it drop, and a drop is an abort.
        let req_id = self.req_id();
        let mut guard = UploadGuard {
            client: Arc::clone(self),
            channel,
            admission_req_id: req_id,
            progress: progress_rx,
            retired: false,
        };

        let result = self
            .request(
                req_id,
                ControlMsg::BeginUpload {
                    req_id,
                    session_id: session_id.to_string(),
                    channel,
                    filename: filename.to_string(),
                    size,
                },
            )
            .await;
        let reply = match result {
            Ok(reply) => reply,
            // A refusal created nothing upstream, and a transport failure
            // leaves nothing an abort could reach, so both retire quietly
            // instead of enqueueing an abort for a transfer that does not
            // exist.
            Err(e) => {
                guard.retire().await;
                return Err(e);
            }
        };
        match reply {
            // The echoed channel is checked, not assumed: it is what
            // `UploadStarted` grants credit for, so a mismatch would have
            // this side streaming bytes onto a channel the supervisor
            // never opened while the transfer it DID open sat idle. The
            // guard's drop aborts the channel this side asked for, and no
            // data has been sent.
            ControlMsg::UploadStarted {
                channel: started, ..
            } if started == channel => Ok(guard),
            ControlMsg::UploadStarted {
                channel: started, ..
            } => {
                bail!("supervisor started upload on channel {started}, not the requested {channel}")
            }
            other => Err(wrong_reply("BeginUpload", &other)),
        }
    }
}

/// One in-flight attachment upload, owned by the single task relaying it.
///
/// The send-direction counterpart of `TermStream`, with one extra job that
/// shapes the whole type: it is the upload's CANCELLATION-SAFE owner. Every
/// way this transfer can end — commit, an explicit abort, a supervisor-side
/// abort, a stall, or simply the owning future being dropped — retires the
/// local bookkeeping, and every ending that leaves the supervisor still
/// holding a temp file sends an `AbortUpload`. That is why the relay holds
/// this value rather than a channel id: a channel id has no destructor.
///
/// Terminal state is read through a persistent `watch::Receiver` held for
/// the upload's whole life, which is what lets an abort that arrived while
/// the relay was parked somewhere else (awaiting the next body chunk, or a
/// commit reply) still be reported with the supervisor's own words.
pub struct UploadGuard {
    client: Arc<SupervisorClient>,
    channel: u32,
    /// Abort may suppress admission's reply; the guard owns its cleanup too.
    admission_req_id: u64,
    progress: watch::Receiver<UploadProgress>,
    /// Set once the local entry has been removed by an owner-driven path,
    /// so `Drop` knows there is nothing left to clean up or abort.
    retired: bool,
}

/// Hand-written because the client behind an upload is not `Debug` and
/// would be noise anyway: what identifies a guard is its channel and how
/// far the transfer has got.
impl std::fmt::Debug for UploadGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UploadGuard")
            .field("channel", &self.channel)
            .field("progress", &*self.progress.borrow())
            .field("retired", &self.retired)
            .finish()
    }
}

impl UploadGuard {
    /// The data channel this upload streams on — for the relay's own
    /// logging; the guard's methods never need it passed back.
    pub fn channel(&self) -> u32 {
        self.channel
    }

    /// How the upload ended, if it already has, without awaiting.
    /// Synchronous because `watch::Receiver::borrow` is, which is what lets
    /// `Drop` consult it.
    fn end(&self) -> Option<UploadEnd> {
        self.progress.borrow().ended.clone()
    }

    /// Resolve once this upload has ended for any reason, with the reason
    /// verbatim; never resolves while the transfer is healthy.
    ///
    /// The relay selects on this while reading its HTTP body so a
    /// supervisor-side abort ends the request promptly instead of after
    /// the client's next chunk (or, for a client that has gone quiet,
    /// after the body stall timeout). Cancel-safe: dropping the returned
    /// future loses nothing, since the watch's version counter, not this
    /// call, is what tracks what has been observed.
    pub async fn ended(&mut self) -> String {
        wait_ended(&mut self.progress).await.reason
    }

    /// Wait until `additional` more bytes fit inside the credit window,
    /// or until the transfer ends.
    ///
    /// Two independent ways out besides success: a terminal outcome
    /// (reported verbatim), and the supervisor-credit stall deadline
    /// ([`UPLOAD_ACK_STALL_TIMEOUT`]) that fires when the window stays
    /// shut with no ADVANCING ack. Only a strictly advancing ack rearms
    /// the deadline — the demultiplexer does not even wake this wait for a
    /// repeated count — so a peer cannot keep a transfer alive by
    /// restating progress it already reported.
    ///
    /// The arithmetic is deliberately subtractive: `sent - received` is
    /// the outstanding count, which cannot overflow because ack validation
    /// keeps `received <= sent`, whereas the equivalent `received +
    /// window` comparison would put peer-supplied numbers on the growing
    /// side of an addition.
    async fn wait_for_credit(&mut self, additional: u64) -> Result<(), String> {
        let mut deadline = Instant::now() + self.client.upload_stall;
        let mut last_received = self.progress.borrow().received;
        loop {
            let snapshot = self.progress.borrow_and_update().clone();
            if let Some(end) = snapshot.ended {
                return Err(end.reason);
            }
            let outstanding = snapshot.sent.saturating_sub(snapshot.received);
            if outstanding.saturating_add(additional) <= UPLOAD_WINDOW_BYTES {
                return Ok(());
            }
            // The select's value is taken out before anything acts on it:
            // its arms hold a borrow of `self.progress`, and the stall
            // path needs `&mut self` back to abort.
            let woke = tokio::select! {
                _ = tokio::time::sleep_until(deadline) => None,
                changed = self.progress.changed() => Some(changed),
            };
            match woke {
                None => {
                    let stalled = farhelm_proto::UPLOAD_ABORT_REASON_STALLED.to_string();
                    warn!(
                        channel = self.channel,
                        "upload stalled: no advancing supervisor ack"
                    );
                    self.abort(stalled.clone()).await;
                    return Err(stalled);
                }
                Some(Err(_)) => return Err("supervisor connection lost".to_string()),
                Some(Ok(())) => {
                    let received = self.progress.borrow().received;
                    if received > last_received {
                        last_received = received;
                        deadline = Instant::now() + self.client.upload_stall;
                    }
                }
            }
        }
    }

    /// Forward attachment bytes, rechunked to at most
    /// [`UPLOAD_CHUNK_BYTES`] regardless of the caller's own chunk
    /// boundaries — rechunking is the PROTOCOL-FRAME SENDER's job
    /// (`UPLOAD_CHUNK_BYTES`'s own docs), so the helm relay must split at
    /// this size no matter how its HTTP body stream happened to arrive.
    ///
    /// Two bounds apply per chunk, and they are not the same bound. The
    /// credit window caps unacknowledged bytes in TRANSIT
    /// ([`UPLOAD_WINDOW_BYTES`]); the connection-wide enqueue allowance
    /// ([`UPLOAD_ENQUEUE_FRAMES`]) caps how many upload frames may sit in
    /// the shared writer queue, which is what actually keeps a keystroke
    /// from queueing behind megabytes of attachment data. The window is
    /// waited on first so an allowance is never held while parked on
    /// credit.
    ///
    /// The running byte count lives in the upload's shared state rather
    /// than a caller-threaded total, because ack validation on the demux
    /// side has to see it; callers just hand over bytes. On `Ok` every
    /// byte has been enqueued; on `Err` the reason is user-legible (the
    /// supervisor's abort verbatim, a stall, or this connection's death)
    /// and the transfer is over — it never partially succeeds silently.
    pub async fn send_upload_chunk(&mut self, bytes: &[u8]) -> Result<(), String> {
        for chunk in bytes.chunks(UPLOAD_CHUNK_BYTES) {
            self.wait_for_credit(chunk.len() as u64).await?;
            // A supervisor can refuse the upload while the writer is
            // blocked on earlier frames. Neither a bulk permit nor a
            // queue slot may become available in time to tell the HTTP
            // client why. Race both waits against that refusal, before
            // counting any bytes for a frame we might still abandon.
            let (allowance, slot) = tokio::select! {
                biased;
                end = wait_ended(&mut self.progress) => return Err(end.reason),
                permits = async {
                    let allowance = Arc::clone(&self.client.upload_enqueue)
                        .acquire_owned()
                        .await
                        .map_err(|_| "supervisor connection lost")?;
                    let slot = self.client.writer_tx.reserve().await
                        .map_err(|_| "supervisor connection lost")?;
                    Ok::<_, &str>((allowance, slot))
                } => permits?,
            };
            // Counted before the frame is enqueued, so `sent` is never
            // behind what the supervisor could already have acknowledged
            // — an ack past it has to stay a genuine protocol violation
            // rather than a race this side loses.
            self.publish(|p| p.sent += chunk.len() as u64).await;
            let frame = Outbound {
                frame: Frame::data(self.channel, chunk.to_vec()),
                _allowance: Some(allowance),
            };
            slot.send(frame);
        }
        Ok(())
    }

    /// All bytes sent; ask the supervisor to publish the file, returning
    /// the raw absolute host path `ControlMsg::UploadCommitted::path`
    /// carries.
    ///
    /// Consumes the guard, which is what makes the commit itself
    /// cancellation-safe: if the awaiting future is dropped before the
    /// reply lands, the guard drops with it and the supervisor gets its
    /// `AbortUpload` — rather than a permanently pending transfer and a
    /// local entry nothing would ever remove.
    ///
    /// An abort takes precedence over the commit exchange, before it and
    /// during it. A supervisor that gave up mid-transfer has already
    /// explained why, and that reason is what the user must see; the
    /// correlated commit error for a channel that no longer carries an
    /// upload would say only that the commit failed. Any ANSWERED commit
    /// — published, or refused for a size mismatch or storage failure —
    /// is terminal by `ControlMsg::CommitUpload`'s docs, so the guard
    /// retires either way.
    ///
    /// A failure says whether the file may be on the host all the same
    /// ([`CommitFailure::unpublished`]). It is definitely not when the commit
    /// was never sent, since the supervisor publishes on nothing else, or
    /// when the supervisor sent `UploadAborted`. Losing the connection after
    /// the commit went out proves neither.
    pub async fn commit(mut self) -> Result<String, CommitFailure> {
        let ended = |end: UploadEnd, unpublished: bool| CommitFailure {
            error: anyhow::Error::new(SupervisorError::helm(ErrorKind::Internal, end.reason)),
            unpublished,
        };
        if let Some(end) = self.end() {
            self.retire().await;
            // Whatever ended it, the commit below never went out.
            return Err(ended(end, true));
        }
        let client = Arc::clone(&self.client);
        let channel = self.channel;
        let req_id = client.req_id();
        // A cloned receiver rather than `self.progress`, so the select
        // below borrows nothing that the retire/abort calls in its arms
        // need back.
        let mut progress = self.progress.clone();
        // Filled once the commit is in the writer's hands. While it is empty,
        // the supervisor can't have been told to publish.
        let mut sent = None;
        // The reply is polled FIRST, and the ordering matters in one
        // specific race: a supervisor that answers the commit and then
        // closes the connection publishes a terminal "connection lost" on
        // the way down, and preferring that over a reply already sitting
        // in hand would turn a published upload into a spurious failure.
        // An abort still wins whenever it is the reason the commit has no
        // answer, which is the case this arm exists for — it reached the
        // demultiplexer before any reply could.
        let reply = tokio::select! {
            biased;
            reply = client.request_with_receiver(
                req_id,
                ControlMsg::CommitUpload { req_id, channel },
                &mut sent,
            ) => reply,
            end = wait_ended(&mut progress) => {
                self.retire().await;
                // Once the commit has gone out, only the supervisor's own
                // word settles it.
                let unpublished = sent.is_none() || end.by_supervisor;
                return Err(ended(end, unpublished));
            }
        };
        self.retire().await;
        let error = match reply {
            Ok(ControlMsg::UploadCommitted { path, .. }) => return Ok(path),
            Ok(other) => wrong_reply("CommitUpload", &other),
            Err(error) => error,
        };
        // A supervisor that aborts with the commit already queued, or whose
        // publication failed, sends `UploadAborted` and then an `Error` for
        // the commit. Both can be in hand here, and the reply is polled
        // first, so the abort has to be looked up: the `Error` alone is
        // the same one an unconfirmed publication gets.
        let unpublished = sent.is_none() || self.end().is_some_and(|end| end.by_supervisor);
        Err(CommitFailure { error, unpublished })
    }

    /// Give the transfer up from this side, telling the supervisor to drop
    /// it and clean its temp file.
    ///
    /// `reason` never reaches the wire — `ControlMsg::AbortUpload` carries
    /// no reason field, since the abandoning side has nothing to explain
    /// to the receiver — but it is recorded locally so any later look at
    /// this upload reports why it ended rather than that it merely
    /// vanished.
    ///
    /// Delivery is handed to an independent task (see
    /// [`SupervisorClient::enqueue_abort`]) rather than awaited here, so
    /// an abort cannot be lost to the cancellation that prompted it.
    pub async fn abort(&mut self, reason: String) {
        self.publish(|p| {
            if p.ended.is_none() {
                p.ended = Some(UploadEnd::local(reason));
            }
        })
        .await;
        self.client.enqueue_abort(self.channel);
        self.retire().await;
    }

    /// Mutate this upload's shared state, if the entry is still there.
    ///
    /// A retired upload has no entry, which is not an error: the
    /// bookkeeping only exists to be observed by this guard and the
    /// demultiplexer, and both are done with it by then.
    async fn publish(&self, update: impl FnOnce(&mut UploadProgress)) {
        if let Some(progress) = self.client.uploads.lock().await.get(&self.channel) {
            progress.send_modify(update);
        }
    }

    /// Retire the local bookkeeping and disarm the drop-time abort.
    ///
    /// Called only from paths that have established the supervisor needs
    /// nothing further: a published or refused commit, a refused begin, or
    /// an abort already handed to its own task.
    async fn retire(&mut self) {
        self.client.uploads.lock().await.remove(&self.channel);
        self.retired = true;
    }
}

/// Wait for an upload's end on a receiver the caller holds.
///
/// A free function rather than only a method because [`UploadGuard::commit`]
/// needs to watch for the outcome on a CLONED receiver: its other select arm
/// wants the guard back, and borrowing `self.progress` there would pin it for
/// the whole race. [`UploadGuard::ended`] is the same wait for callers that
/// can borrow the guard.
///
/// Cancel-safe: dropping the returned future loses nothing, since the
/// watch's version counter — not this call — is what tracks what has been
/// observed. A sender dropped without publishing an outcome is only
/// reachable if the whole client went away (the guard's `Arc` normally
/// prevents it), and is reported as the connection loss it is rather than
/// hanging forever.
async fn wait_ended(progress: &mut watch::Receiver<UploadProgress>) -> UploadEnd {
    loop {
        if let Some(end) = progress.borrow_and_update().ended.clone() {
            return end;
        }
        if progress.changed().await.is_err() {
            return progress
                .borrow()
                .ended
                .clone()
                .unwrap_or_else(|| UploadEnd::local("supervisor connection lost"));
        }
    }
}

impl Drop for UploadGuard {
    /// The whole reason this type exists: an upload whose owner went away
    /// without saying so still gets torn down at both ends.
    ///
    /// The cleanup runs on a spawned task because a destructor cannot
    /// await — and because the abort MUST NOT be tied to whatever is being
    /// dropped, which by definition may already have been cancelled. An
    /// upload that already ended (the supervisor aborted it, this side
    /// aborted it, the connection died) owes no further message; anything
    /// else does, and `AbortUpload` is idempotent, so sending one for a
    /// transfer the supervisor never accepted is harmless.
    fn drop(&mut self) {
        if self.retired {
            return;
        }
        let needs_abort = self.end().is_none();
        let client = Arc::clone(&self.client);
        let channel = self.channel;
        let admission_req_id = self.admission_req_id;
        // Guards normally drop inside a task, but a destructor can run
        // anywhere; without a runtime there is nothing to clean up on
        // either — the connection is going away with the process.
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        handle.spawn(async move {
            // Retire locally before an Abort can wait on writer capacity.
            client.uploads.lock().await.remove(&channel);
            client.pending.lock().await.map.remove(&admission_req_id);
            if needs_abort {
                let _ = client
                    .writer_tx
                    .send(Frame::control(&ControlMsg::AbortUpload { channel }).into())
                    .await;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
    use std::io;
    use std::pin::Pin;
    use std::sync::atomic::AtomicBool;
    use std::task::Poll;
    use tokio::time::timeout;

    /// A refusal and a lost write have different remedies. Keep the
    /// original transport phase available to callers in either case.
    #[test]
    fn permission_write_uncertainty_only_after_dispatch() {
        use SupervisorTransportError as Lost;
        for (phase, uncertain) in [
            (Lost::NotSent, false),
            (Lost::SentUnanswered, true),
            (
                Lost::SentWrongReply {
                    request: "ChangePermission",
                    reply: "PermissionOffered",
                },
                true,
            ),
        ] {
            let error = permission_write_error(anyhow::Error::new(phase));
            assert_eq!(error.to_string().contains("Check Permissions"), uncertain);
            // The UI receives the entire error chain, including the
            // separator that anyhow inserts before the underlying cause.
            assert!(!format!("{error:#}").contains(".:"));
            assert!(error.downcast_ref::<Lost>().is_some());
        }
        let refused = SupervisorError::helm(ErrorKind::Conflict, "Choose again.".into());
        let error = anyhow::Error::new(refused);
        let before = error.to_string();
        assert_eq!(permission_write_error(error).to_string(), before);
    }

    /// A write half whose next frame can fail while its read peer stays
    /// open, matching the asymmetric failure possible over ssh.
    struct ToggleWriteFailure<W> {
        inner: W,
        fail_writes: Arc<AtomicBool>,
    }

    impl<W: AsyncWrite + Unpin> AsyncWrite for ToggleWriteFailure<W> {
        fn poll_write(
            mut self: Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            if self.fail_writes.load(Ordering::SeqCst) {
                return Poll::Ready(Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "injected client write failure",
                )));
            }
            Pin::new(&mut self.inner).poll_write(cx, buf)
        }

        fn poll_flush(
            mut self: Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_flush(cx)
        }

        fn poll_shutdown(
            mut self: Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_shutdown(cx)
        }
    }

    /// A transport that can stop accepting bytes after the handshake.
    ///
    /// The notification proves the writer entered a frame write before its
    /// owner disappears; an empty outbound queue cannot exercise that boundary.
    struct ParkableWriter<W> {
        inner: W,
        park: Arc<AtomicBool>,
        entered: Arc<tokio::sync::Notify>,
    }

    impl<W: AsyncWrite + Unpin> AsyncWrite for ParkableWriter<W> {
        fn poll_write(
            mut self: Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            if self.park.load(Ordering::SeqCst) {
                self.entered.notify_one();
                return Poll::Pending;
            }
            Pin::new(&mut self.inner).poll_write(cx, buf)
        }

        fn poll_flush(
            mut self: Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_flush(cx)
        }

        fn poll_shutdown(
            mut self: Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> Poll<io::Result<()>> {
            Pin::new(&mut self.inner).poll_shutdown(cx)
        }
    }

    /// The event-queue capacity [`register_terminal`] gives the tests that
    /// flood a channel: far below [`GRID_EVENT_QUEUE`], so the overflow
    /// detach (the `mpsc` queue's own `Full`, which takes the same stalled
    /// path as the gauge's bounds) is reached in a few hundred small frames.
    const TEST_EVENT_QUEUE: usize = 256;

    /// Register a terminal on `client` directly, returning the receiving
    /// half a real `attach()` caller would have got.
    ///
    /// Bypasses `attach` on purpose: these tests drive scripted peers that
    /// would otherwise have to play out a full attach exchange per
    /// channel, which is irrelevant to what any of them is about.
    async fn register_terminal(
        client: &SupervisorClient,
        channel: u32,
        capacity: usize,
    ) -> TermStream {
        let (events_tx, events_rx) = mpsc::channel(capacity);
        let (detach_tx, detach_rx) = watch::channel(None);
        let gauge = QueueGauge::new();
        client.terminals.lock().await.insert(
            channel,
            TerminalHandle {
                stream_kind: StreamKind::Grid,
                events: events_tx,
                detach: detach_tx,
                gauge: Arc::clone(&gauge),
            },
        );
        TermStream {
            agent_instance: None,
            events: events_rx,
            detach: detach_rx,
            ended: false,
            gauge,
        }
    }

    /// Register an upload on `client` directly, returning the same
    /// [`UploadGuard`] a real `begin_upload` would have handed back.
    ///
    /// Bypasses `begin_upload`'s own `BeginUpload`/`UploadStarted`
    /// exchange — the send-side sibling of `register_terminal`, for the
    /// same reason: the tests that use this are about rechunking,
    /// credit-window, stall, ack-validation and teardown behavior, not
    /// about the begin handshake, so scripting that handshake in every one
    /// of them would only obscure what each test is actually pinning.
    /// Reserve an otherwise unused admission id so dropping this synthetic
    /// guard cannot retire an unrelated request that the fixture registered.
    ///
    /// `declared` is `BeginUpload`'s size, which ack validation checks
    /// against, so a test that means to send N bytes must declare at least
    /// N or its own acks become protocol violations.
    async fn register_upload(
        client: &Arc<SupervisorClient>,
        channel: u32,
        declared: u64,
    ) -> UploadGuard {
        let (progress_tx, progress_rx) = watch::channel(UploadProgress {
            declared,
            sent: 0,
            received: 0,
            ended: None,
        });
        client.uploads.lock().await.insert(channel, progress_tx);
        UploadGuard {
            client: Arc::clone(client),
            channel,
            admission_req_id: client.req_id(),
            progress: progress_rx,
            retired: false,
        }
    }

    /// Wait for `client` to have no upload bookkeeping left, or fail.
    ///
    /// Teardown after a cancellation is deliberately asynchronous — an
    /// `UploadGuard`'s destructor hands the work to its own task so the
    /// abort cannot be lost with whatever was cancelled — so "the entry is
    /// gone" is a property that becomes true shortly after the drop, not
    /// at it. Polling with a bound turns that into an assertion that fails
    /// loudly instead of a sleep long enough to be flaky.
    async fn await_no_uploads(client: &SupervisorClient) {
        timeout(Duration::from_secs(5), async {
            while !client.uploads.lock().await.is_empty() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("upload bookkeeping was never retired");
    }

    fn session(id: &str) -> SessionInfo {
        SessionInfo {
            persistent_hook_setup: Default::default(),
            tracking_skip: None,
            terminal_missing: false,
            unsaved_conversation: None,
            launch_order: Default::default(),
            screen_yolo: false,
            permission_summary: None,
            claude_trust_prompt: false,
            unknown_authoritative: false,
            workspace_trust_prompt: false,
            agent_instance: None,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
            agent_kind: farhelm_proto::AgentKind::Generic,
            id: id.into(),
            title: id.into(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_000,
            last_work_started_at: 0,
            creation_seq: None,
            cwd: format!("/{id}"),
            canonical_cwd: None,
            invocation: "agent".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("agent"),
            status: farhelm_proto::SessionStatus::Running,
            annotation: None,
            restart_offer: farhelm_proto::RestartOffer::default(),
            tabs: Vec::new(),
            github_repo: None,
            working_copy: None,
            notifications: Vec::new(),
        }
    }

    /// Dropping a socket handler's teardown future must not strand its upstream seat.
    ///
    /// Reserving every writer slot establishes backpressure without timing a
    /// slow peer. Polling detach once removes the local terminal, then dropping
    /// that future models cancellation at the old send boundary. The live peer
    /// must receive Detach after capacity is released, even though its original
    /// caller is gone. Holding the peer's writer preserves the connection.
    #[farhelm_testtrace::test]
    async fn cancelled_detach_still_releases_upstream_after_writer_backpressure() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("peer handshake");
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w)
            .await
            .expect("client handshake");
        let (mut peer_reader, _peer_writer) = peer.await.expect("live peer");
        let _stream = register_terminal(&client, 7, TEST_EVENT_QUEUE).await;
        let permits = client
            .writer_tx
            .reserve_many(SUPERVISOR_WRITER_QUEUE)
            .await
            .expect("writer queue is open");
        assert_eq!(
            client.writer_tx.capacity(),
            0,
            "writer must be backpressured"
        );
        assert!(!client.writer_tx.is_closed(), "writer must remain alive");

        let mut detach = Box::pin(client.detach(7));
        std::future::poll_fn(|cx| {
            let _ = std::future::Future::poll(detach.as_mut(), cx);
            Poll::Ready(())
        })
        .await;
        drop(detach);
        assert!(
            !client.terminals.lock().await.contains_key(&7),
            "the cancelled caller must already have revoked local delivery"
        );
        drop(permits);

        let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("live peer received no Detach after writer capacity returned")
            .expect("peer read failed")
            .expect("connection closed before Detach");
        assert!(matches!(
            parse_control(&frame).expect("control frame"),
            ControlMsg::Detach { channel: 7 }
        ));
    }

    /// Awaited detach must enqueue before a caller's subsequent traffic.
    ///
    /// Callers use later request replies as barriers for attachment cleanup.
    /// Handing the send to a task must not let a normal return move that
    /// barrier ahead of Detach. A resize stands in for any later message on
    /// the shared FIFO writer, without adding a response exchange.
    #[farhelm_testtrace::test]
    async fn awaited_detach_preserves_writer_ordering() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("peer handshake");
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w)
            .await
            .expect("client handshake");
        let (mut peer_reader, _peer_writer) = peer.await.expect("live peer");
        let _stream = register_terminal(&client, 7, TEST_EVENT_QUEUE).await;
        assert!(!client.writer_tx.is_closed(), "writer must remain alive");

        client.detach(7).await;
        client.resize("session", 8, 80, 24).await;

        let first = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("live peer received no frame")
            .expect("peer read failed")
            .expect("connection closed before Detach");
        assert!(matches!(
            parse_control(&first).expect("Detach must precede the later resize"),
            ControlMsg::Detach { channel: 7 }
        ));
    }

    /// A healthy connection must close when its final external client
    /// handle is dropped. Capturing a strong Arc in either background
    /// task creates a cycle that keeps the peer open forever.
    #[farhelm_testtrace::test]
    async fn dropping_the_last_client_handle_closes_the_transport() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            reader.read_frame().await.unwrap()
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        drop(client);

        assert!(
            timeout(Duration::from_secs(2), peer)
                .await
                .expect("peer did not observe EOF after client drop")
                .unwrap()
                .is_none()
        );
    }

    /// Final-owner shutdown must interrupt a frame already waiting on the peer.
    ///
    /// The ordinary no-progress timeout protects a live client's writes. It
    /// must not keep a retired connection open after ownership has ended.
    #[farhelm_testtrace::test]
    async fn dropping_the_last_client_interrupts_an_in_progress_write() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("peer handshake");
            reader.read_frame().await.expect("read after client drop")
        });
        let (r, w) = tokio::io::split(client_side);
        let park = Arc::new(AtomicBool::new(false));
        let entered = Arc::new(tokio::sync::Notify::new());
        let client = SupervisorClient::start(
            r,
            ParkableWriter {
                inner: w,
                park: Arc::clone(&park),
                entered: Arc::clone(&entered),
            },
        )
        .await
        .expect("client handshake");
        park.store(true, Ordering::SeqCst);
        client.resize("session", 1, 80, 24).await;
        timeout(Duration::from_secs(2), entered.notified())
            .await
            .expect("the writer never entered the blocked frame");

        drop(client);

        assert!(
            timeout(Duration::from_secs(2), peer)
                .await
                .expect("a blocked write kept the dropped client's transport open")
                .expect("peer task")
                .is_none()
        );
    }

    /// An `Error` carrying `req_id` 0 is tied to NO request
    /// (`ControlMsg::Error`'s own contract), and the demultiplexer's whole
    /// treatment of that case is one `.filter(|req_id| *req_id != 0)` —
    /// small enough to lose in a refactor, and invisible when lost. Without
    /// it the message is classified as a reply, looked up in a pending map
    /// that has no entry 0, and dropped in silence: the supervisor said
    /// something went wrong and nobody, not even the log, ever hears it.
    ///
    /// So the assertion is on the LOG, not just on the request. Both
    /// directions have to hold, and only together do they pin the guard:
    /// the unsolicited error must reach the unhandled-message arm and be
    /// warned about, and the real reply that follows it must still complete
    /// the waiting request. Ordering is deterministic rather than raced —
    /// one reader loop dispatches frames in the order the peer wrote them,
    /// so by the time the request resolves the error has already been
    /// handled one way or the other.
    ///
    /// The capture belongs to this test. The sentinel still pins the field
    /// value the unhandled-message arm must preserve.
    #[farhelm_testtrace::test]
    async fn an_unsolicited_error_is_logged_rather_than_routed_as_a_reply() {
        const SENTINEL: &str = "unsolicited-error-a41c7f";
        let events = crate::test_capture::current();

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::ListSessions { req_id, .. } = request else {
                panic!("expected a ListSessions, got {request:?}");
            };
            // The unsolicited error goes FIRST, so a demultiplexer that
            // mistook it for a reply would have consumed it before the real
            // one arrived — the order in which the bug does the most damage.
            writer
                .write_control(&ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id: 0,
                    message: SENTINEL.to_string(),
                    kind: ErrorKind::Internal,
                })
                .await
                .unwrap();
            writer
                .write_control(&ControlMsg::SessionList {
                    sealed: false,
                    req_id,
                    sessions: vec![session("s1")],
                    truncated: false,
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let reply = client
            .request(101, ControlMsg::ListSessions { req_id: 101 })
            .await
            .expect("the real reply must still complete the request");
        assert!(
            matches!(
                &reply,
                ControlMsg::SessionList { req_id: 101, sessions, .. } if sessions[0].id == "s1"
            ),
            "the request must be completed by its own reply, not by the unsolicited error: \
             {reply:?}"
        );
        peer.await.unwrap();

        let warned = crate::test_capture::matching(&events, "unexpected control message at helm")
            .into_iter()
            .any(|event| {
                event
                    .field("other")
                    .is_some_and(|other| other.contains(SENTINEL))
            });
        assert!(
            warned,
            "an error tied to no request must fall through to the unhandled arm and be logged, \
             not be swallowed by the reply lookup"
        );
    }

    /// A malformed frame from a supervisor is logged with its text escaped.
    ///
    /// Why: a parse error can quote the peer's own bytes, and the helm's log
    /// is read in a terminal. A host that sends a message name carrying an
    /// escape sequence must not be able to recolor, retitle or rewrite that
    /// log; the logged error has to show the bytes, not act on them.
    ///
    /// Spec: after a control frame whose message name holds ESC and BEL, the
    /// "invalid frame from supervisor" warning's `error` field contains
    /// neither raw byte but still names the escaped sequence. The pending
    /// request fails because the reader stops on that frame, which is also
    /// what orders the assertion after the warning without any wait.
    #[farhelm_testtrace::test]
    async fn a_malformed_frame_is_logged_with_its_text_escaped() {
        let events = crate::test_capture::current();
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let _request = reader.read_frame().await.unwrap().unwrap();
            writer
                .write_frame(&Frame {
                    kind: FrameKind::Control,
                    channel: 0,
                    body: br#"{"type":"\u001b]0;owned\u0007"}"#.to_vec(),
                })
                .await
                .unwrap();
            // Keep the pipe open until the client has read the frame.
            let _ = reader.read_frame().await;
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        client
            .request(102, ControlMsg::ListSessions { req_id: 102 })
            .await
            .expect_err("the reader stops on a malformed frame, failing the request");

        let logged: Vec<String> =
            crate::test_capture::matching(&events, "invalid frame from supervisor")
                .into_iter()
                .filter_map(|event| event.field("error").map(str::to_owned))
                .collect();
        assert_eq!(
            logged.len(),
            1,
            "exactly one malformed-frame warning: {logged:?}"
        );
        let error = &logged[0];
        assert!(
            !error.contains('\u{1b}') && !error.contains('\u{7}'),
            "the logged error must not carry raw control bytes: {error:?}"
        );
        assert!(
            error.contains("owned"),
            "the warning must still show what the peer sent: {error:?}"
        );
        drop(client);
        let _ = peer.await;
    }

    /// Request correlation is keyed by req_id, not arrival order. Two
    /// reversed replies must still complete the matching futures.
    #[farhelm_testtrace::test]
    async fn concurrent_requests_accept_replies_in_reverse_order() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let first = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let second = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let req_id = |message: ControlMsg| match message {
                ControlMsg::ListSessions { req_id, .. } => req_id,
                other => panic!("unexpected request: {other:?}"),
            };
            let first = req_id(first);
            let second = req_id(second);
            for req_id in [second, first] {
                writer
                    .write_control(&ControlMsg::SessionList {
                        sealed: false,
                        req_id,
                        sessions: vec![session(&req_id.to_string())],
                        truncated: false,
                    })
                    .await
                    .unwrap();
            }
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let first = client.request(101, ControlMsg::ListSessions { req_id: 101 });
        let second = client.request(202, ControlMsg::ListSessions { req_id: 202 });
        let (first, second) = tokio::join!(first, second);

        assert!(matches!(
            first.unwrap(),
            ControlMsg::SessionList { req_id: 101, sessions, .. }
                if sessions[0].id == "101"
        ));
        assert!(matches!(
            second.unwrap(),
            ControlMsg::SessionList { req_id: 202, sessions, .. }
                if sessions[0].id == "202"
        ));
        peer.await.unwrap();
    }

    /// The wire's `truncated` reaches the caller as it was sent, in both
    /// directions. Nothing is synthesized from counts any more (there is
    /// no `total` to compare against), so this pins that a cut a
    /// supervisor reports is neither dropped nor invented on the way to
    /// the REST body behind the cut-list notice (R-39S32).
    #[farhelm_testtrace::test]
    async fn list_sessions_passes_the_supervisors_truncated_flag_through() {
        for sent in [true, false] {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::ListSessions { req_id } = request else {
                    panic!("unexpected request: {request:?}");
                };
                writer
                    .write_control(&ControlMsg::SessionList {
                        sealed: false,
                        req_id,
                        sessions: vec![session("a")],
                        truncated: sent,
                    })
                    .await
                    .unwrap();
            });
            let (r, w) = tokio::io::split(client_side);
            let client = SupervisorClient::start(r, w).await.unwrap();

            let listing = client.list_sessions().await.unwrap();
            assert_eq!(listing.sessions.len(), 1);
            assert_eq!(
                listing.truncated, sent,
                "the flag must pass through unchanged"
            );
            peer.await.unwrap();
        }
    }

    /// A malformed listing reply must name only protocol variants: session
    /// invocations and working directories can contain secrets and are
    /// never appropriate in an agent-visible transport error.
    #[farhelm_testtrace::test]
    async fn list_sessions_redacts_session_details_from_wrong_reply_errors() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::ListSessions { req_id } = request else {
                panic!("unexpected request: {request:?}");
            };
            let mut wrong = session("s1");
            wrong.invocation = "agent --api-key super-secret".to_string();
            wrong.launch =
                farhelm_proto::SessionLaunch::plain_command("agent --api-key super-secret");
            wrong.cwd = "/private/secret-project".to_string();
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: wrong,
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = client
            .list_sessions()
            .await
            .expect_err("a wrong reply cannot succeed");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentWrongReply { request, reply })
                    if *request == "ListSessions" && *reply == "SessionRenamed"
            ),
            "the wrong reply must be named by variant: {error:#}"
        );
        let rendered = format!("{error:#}");
        assert!(!rendered.contains("super-secret"), "{rendered}");
        assert!(!rendered.contains("/private/secret-project"), "{rendered}");
        peer.await.expect("peer task");
    }

    /// Why this matters: delete, tab, attach, and upload calls used to fail
    /// a wrong reply with its whole `{:?}` rendering, which is unbounded (a
    /// near-limit listing) and carries session invocations and working
    /// directories into an error the HTTP layer shows verbatim.
    ///
    /// Specification: a wrong reply to `delete_session` fails as
    /// `SentWrongReply` naming both sides by variant only, and none of the
    /// wrong reply's session details appear in the rendered error.
    #[farhelm_testtrace::test]
    async fn delete_session_names_a_wrong_reply_by_variant_only() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::DeleteSession { req_id, .. } = request else {
                panic!("unexpected request: {request:?}");
            };
            let mut wrong = session("s1");
            wrong.invocation = "agent --api-key super-secret".to_string();
            wrong.launch =
                farhelm_proto::SessionLaunch::plain_command("agent --api-key super-secret");
            wrong.cwd = "/private/secret-project".to_string();
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: wrong,
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = client
            .delete_session("s1")
            .await
            .expect_err("a wrong reply cannot succeed");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentWrongReply { request, reply })
                    if *request == "DeleteSession" && *reply == "SessionRenamed"
            ),
            "the wrong reply must be named by variant: {error:#}"
        );
        let rendered = format!("{error:#}");
        assert!(!rendered.contains("super-secret"), "{rendered}");
        assert!(!rendered.contains("/private/secret-project"), "{rendered}");
        peer.await.expect("peer task");
    }

    /// A broken write half must fail pending requests and detach
    /// terminals even while the peer deliberately keeps its write half
    /// open. Read-side EOF cannot rescue this path.
    #[farhelm_testtrace::test]
    async fn writer_failure_fails_waiters_on_a_half_broken_transport() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let fail_writes = Arc::new(AtomicBool::new(false));
        let w = ToggleWriteFailure {
            inner: w,
            fail_writes: Arc::clone(&fail_writes),
        };
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, _peer_writer) = peer.await.unwrap();
        let mut term_rx = register_terminal(&client, 7, TEST_EVENT_QUEUE).await;

        fail_writes.store(true, Ordering::SeqCst);
        let request = timeout(Duration::from_secs(2), client.list_sessions())
            .await
            .expect("request hung after writer failure")
            .expect_err("request must fail after writer failure");
        assert!(request.to_string().contains("connection closed"));
        assert!(matches!(
            timeout(Duration::from_secs(2), term_rx.recv())
                .await
                .expect("terminal did not detach"),
            Some(TermEvent::Detached(detach)) if detach.reason.contains("connection lost")
        ));
        assert!(
            timeout(Duration::from_secs(2), peer_reader.read_frame())
                .await
                .expect("client demux survived writer failure")
                .unwrap()
                .is_none()
        );
    }

    /// Spec: a supervisor that READS a request and then dies without
    /// answering fails it as [`SupervisorTransportError::SentUnanswered`].
    ///
    /// The phase this records is the whole reason the error is typed. The
    /// verb driven here is a `StopSession`, which is what an agent's
    /// `farhelm agent stop` becomes on this leg: the target supervisor may
    /// have killed the agent and lost only the reply, so the failure that
    /// comes back must not read as "nothing happened". Everything above
    /// this client used to see one untyped string for both phases, which
    /// `error_kind` classifies as `Internal` — a kind that says nothing
    /// about retrying at all. `agent_requests::transport_outcome` is what
    /// turns this variant into the agent's outcome-unknown ending.
    ///
    /// The peer READING the frame is what makes the phase provable: the
    /// enqueue happened, observably, before the connection went.
    #[farhelm_testtrace::test]
    async fn a_peer_that_reads_a_request_and_dies_reports_it_as_sent() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let frame = reader
                .read_frame()
                .await
                .unwrap()
                .expect("the helm sent nothing to read");
            parse_control(&frame).expect("decode the request")
            // Both halves drop here: the supervisor dies holding a request
            // it has already taken off the wire.
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let stop = tokio::spawn({
            let client = Arc::clone(&client);
            async move { client.stop_session("s1").await }
        });
        let read_by_the_peer = timeout(Duration::from_secs(5), peer)
            .await
            .expect("the peer never read the request")
            .expect("peer task");
        assert!(matches!(read_by_the_peer, ControlMsg::StopSession { .. }));

        let error = timeout(Duration::from_secs(5), stop)
            .await
            .expect("the request hung after its peer died")
            .expect("request task")
            .expect_err("a peer that never answers cannot succeed");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentUnanswered)
            ),
            "a request the peer had already taken must be reported as sent: {error:#}"
        );
    }

    /// Spec: RETIRING a connection drains its pending requests exactly as a
    /// dead one does — [`SupervisorTransportError::SentUnanswered`] for a
    /// frame the writer queue had already taken — while a replacement
    /// connection to the same peer keeps working.
    ///
    /// Retirement is not a failure; it is the manager withdrawing a
    /// connection on a reconnect, a retarget, an adoption or a retired host
    /// row, and the peer on the other side is usually perfectly healthy.
    /// That is exactly what made the missing drain so quiet: the demux
    /// loop's cancellation arm used to RETURN, skipping the `fail_all` tail
    /// that every other ending of that loop goes through, so a request on
    /// the old connection sat on a `oneshot` nobody would ever complete
    /// while the fleet visibly recovered around it. For an agent's
    /// rename/stop/restart that is a supervisor-side delete fence held
    /// against the asking session for the life of the process — the far end
    /// of the chain this drain feeds, pinned in the supervisor's own crate
    /// by `agent_relay::tests::a_mutations_fence_outlives_the_answer_budget`
    /// (the `fail_all` half), since the fence is not observable from here.
    ///
    /// The second connection is what makes "stranded" the right word rather
    /// than "delayed": nothing about the retirement stops the host being
    /// served again immediately, which is why nothing else would ever have
    /// noticed the hung waiter.
    #[farhelm_testtrace::test]
    async fn retiring_a_connection_drains_a_request_the_queue_already_took() {
        /// One live client plus the peer's frame reader, with the hello
        /// already exchanged and the peer's writer parked in a task the
        /// caller can answer through.
        ///
        /// Returned rather than inlined twice because this test's whole
        /// point is the SECOND connection: a fixture written once cannot
        /// accidentally differ between the retired connection and its
        /// replacement.
        async fn connected() -> (
            Arc<SupervisorClient>,
            FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
            FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
        ) {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                (reader, writer)
            });
            let (r, w) = tokio::io::split(client_side);
            let client = SupervisorClient::start(r, w).await.unwrap();
            let (reader, writer) = peer.await.expect("peer task");
            (client, reader, writer)
        }

        let (retired, mut retired_reader, _retired_writer) = connected().await;
        let stop = tokio::spawn({
            let client = Arc::clone(&retired);
            async move { client.stop_session("s1").await }
        });
        // Read by the peer, which is what makes the phase provable: the
        // frame left the queue before anything was retired.
        let frame = timeout(Duration::from_secs(5), retired_reader.read_frame())
            .await
            .expect("the peer never saw the request")
            .unwrap()
            .expect("the helm sent nothing to read");
        assert!(matches!(
            parse_control(&frame).expect("decode the request"),
            ControlMsg::StopSession { .. }
        ));

        // The manager withdrawing the connection. The peer is untouched and
        // still perfectly able to answer — it simply never will, because
        // nothing is left listening for it.
        retired.retire();
        let error = timeout(Duration::from_secs(5), stop)
            .await
            .expect("a retired connection left its request hanging")
            .expect("request task")
            .expect_err("a retired connection cannot answer");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentUnanswered)
            ),
            "a retired connection's queued request must be reported as sent: {error:#}"
        );

        // And the replacement works, which is the state the fleet is really
        // in while a stranded waiter would still be waiting.
        let (replacement, mut reader, mut writer) = connected().await;
        let stop = tokio::spawn({
            let client = Arc::clone(&replacement);
            async move { client.stop_session("s1").await }
        });
        let frame = timeout(Duration::from_secs(5), reader.read_frame())
            .await
            .expect("the replacement peer never saw the request")
            .unwrap()
            .expect("the helm sent nothing to read");
        let ControlMsg::StopSession { req_id, .. } =
            parse_control(&frame).expect("decode the request")
        else {
            panic!("the replacement must send a StopSession");
        };
        writer
            .write_control(&ControlMsg::SessionStopped {
                agent_instance: None,
                req_id,
                notice: None,
            })
            .await
            .expect("answer the replacement");
        timeout(Duration::from_secs(5), stop)
            .await
            .expect("the replacement's request hung")
            .expect("request task")
            .expect("a healthy replacement connection answers");
    }

    /// Spec: a request made on a connection that is ALREADY dead fails as
    /// [`SupervisorTransportError::NotSent`].
    ///
    /// The other side of the phase split, and it needs its own test because
    /// nothing structural keeps the two apart: one `map_err` copied to the
    /// wrong side of the enqueue collapses them, and every message they
    /// produce still says the connection closed. Collapsed toward `NotSent`
    /// a lost mutation reply becomes `Unavailable` (inviting a duplicate
    /// mutation) — the exact lie the split exists to prevent; collapsed the
    /// other way, every request that never left the process starts telling its
    /// caller to go and inspect the fleet before trying again.
    #[farhelm_testtrace::test]
    async fn a_request_on_an_already_dead_connection_reports_that_nothing_was_sent() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            // And immediately goes away, before anything is asked of it.
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        peer.await.expect("peer task");
        // The connection is dead the moment the demux loop sees EOF, which
        // is a scheduling step away rather than instant; waiting for the
        // flag is what makes this test about the pre-enqueue path rather
        // than a race against it.
        timeout(Duration::from_secs(5), async {
            while !client.pending.lock().await.closed {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the client never noticed its peer was gone");

        let error = timeout(Duration::from_secs(5), client.stop_session("s1"))
            .await
            .expect("a request on a dead connection must fail fast")
            .expect_err("a dead connection cannot answer");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::NotSent)
            ),
            "nothing was queued, so the failure must say so: {error:#}"
        );
    }

    /// Spec: a LIFECYCLE request answered with a correlated reply of the
    /// wrong variant keeps the fact that it was sent, as
    /// [`SupervisorTransportError::SentWrongReply`].
    ///
    /// The phase, not the protocol violation, is what this pins. A peer
    /// that answers a `StopSession` with a `SessionRenamed` is broken or
    /// hostile either way, but the request still went out and the target may
    /// still have stopped the agent before answering nonsense — so an
    /// untyped "unexpected reply" error, which `error_kind` reads as
    /// `Internal`, tells an agent nothing about the one question it has.
    /// `agent_requests::transport_outcome` turns this variant into the same
    /// outcome-unknown ending a dead connection gets, pinned there beside
    /// the other phases.
    ///
    /// `stop` is the verb because it is the one whose repeat is destructive
    /// in the plainest way; the three lifecycle wrappers share the shape.
    #[farhelm_testtrace::test]
    async fn a_lifecycle_reply_of_the_wrong_variant_is_reported_as_sent() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let frame = reader
                .read_frame()
                .await
                .unwrap()
                .expect("the helm sent nothing to read");
            let ControlMsg::StopSession { req_id, .. } =
                parse_control(&frame).expect("decode the request")
            else {
                panic!("expected a StopSession");
            };
            // Correlated, well formed, and the answer to a question nobody
            // asked.
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: session("s1"),
                })
                .await
                .expect("answer with the wrong variant");
            // Held so the connection stays alive: the point is that this
            // failure is NOT a connection loss.
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = timeout(Duration::from_secs(5), client.stop_session("s1"))
            .await
            .expect("the request hung on a wrong reply")
            .expect_err("a wrong reply cannot succeed");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentWrongReply { request, .. })
                    if *request == "StopSession"
            ),
            "a correlated wrong reply must keep the request's own phase: {error:#}"
        );
        let _peer = peer.await.expect("peer task");
    }

    /// Spec: a wrong-variant reply is reported by VARIANT NAME, so a reply
    /// that legally fills most of a frame still produces a small error.
    ///
    /// The small `SessionRenamed` fixture above cannot see this, and the
    /// case it misses is the one that broke the vocabulary the sibling test
    /// pins. `SentWrongReply` used to carry the whole `{reply:?}` rendering,
    /// which for a near-limit `SessionList` is megabytes; that string
    /// travels into `agent_requests::transport_outcome`'s message, which is
    /// re-encoded into the agent's own `AgentResponse` frame, which then
    /// tripped `agent_response_frame`'s size backstop and was replaced
    /// wholesale — so the `Timeout`-plus-remedy answer a mutation is
    /// supposed to get arrived as a bare `Internal`. Size is not the only
    /// harm: the same rendering carries a `SessionInfo`'s raw invocation
    /// and cwd into an agent-facing error chain, which the agent surfaces
    /// deliberately redact.
    ///
    /// The reply is built near the frame limit rather than merely "big"
    /// because that is the legal shape a real supervisor can produce — a
    /// listing answering a `StopSession` — and because a bound that holds
    /// for a kilobyte and not for a megabyte is not a bound.
    #[farhelm_testtrace::test]
    async fn a_near_frame_limit_wrong_reply_still_reports_a_small_error() {
        // ~7 MiB of encoded sessions: comfortably under `MAX_FRAME_LEN` (so
        // the peer can actually send it) and comfortably over it once
        // Debug-rendered and re-encoded inside another frame, which is what
        // the old shape did.
        let sessions: Vec<SessionInfo> = (0..116)
            .map(|n| {
                let mut info = session(&format!("s{n}"));
                info.title = "t".repeat(60_000);
                info.invocation = "claude --dangerously-skip-permissions".to_string();
                info.cwd = "/home/someone/secret-project".to_string();
                info
            })
            .collect();
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let frame = reader
                .read_frame()
                .await
                .unwrap()
                .expect("the helm sent nothing to read");
            let ControlMsg::StopSession { req_id, .. } =
                parse_control(&frame).expect("decode the request")
            else {
                panic!("expected a StopSession");
            };
            writer
                .write_control(&ControlMsg::SessionList {
                    sealed: false,
                    req_id,
                    sessions,
                    truncated: false,
                })
                .await
                .expect("a near-limit listing is a legal frame");
            // Held so the connection stays alive; this failure is not a
            // connection loss.
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = timeout(Duration::from_secs(30), client.stop_session("s1"))
            .await
            .expect("the request hung on a wrong reply")
            .expect_err("a wrong reply cannot succeed");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentWrongReply { request, reply })
                    if *request == "StopSession" && *reply == "SessionList"
            ),
            "the wrong reply must be named by variant: {error:#}"
        );
        let rendered = format!("{error:#}");
        assert!(
            rendered.len() < 1024,
            "a megabyte reply must not produce a megabyte error ({} bytes)",
            rendered.len()
        );
        assert!(
            !rendered.contains("secret-project") && !rendered.contains("skip-permissions"),
            "the error must not carry fields the agent surfaces redact: {rendered}"
        );
        let _peer = peer.await.expect("peer task");
    }

    /// Spec: a CREATE answered with a correlated reply of the wrong variant
    /// keeps the fact that it was sent, as
    /// [`SupervisorTransportError::SentWrongReply`] naming `CreateSession`.
    ///
    /// The lifecycle sibling above pins the same shape, and this one is not
    /// redundant with it: a create is the mutation whose lost outcome is
    /// least recoverable. A stop that may or may not have landed can be
    /// settled by looking at the session; a create that may or may not have
    /// landed leaves a session running on some host under an id the asking
    /// agent was never told, and the only kind that says so is the
    /// outcome-unknown one `agent_requests::transport_outcome` derives from
    /// this variant. An untyped "unexpected reply" here reads as `Internal`
    /// and would invite the retry that starts the second session.
    ///
    /// Only an agent's Replace can get a retained replacement back.
    /// An ordinary create has no source against which to check that answer.
    #[farhelm_testtrace::test]
    async fn a_create_reply_of_the_wrong_variant_is_reported_as_sent() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let frame = reader
                .read_frame()
                .await
                .unwrap()
                .expect("the helm sent nothing to read");
            let ControlMsg::CreateSession {
                req_id,
                agent_replace: None,
                ..
            } = parse_control(&frame).expect("decode the request")
            else {
                panic!("expected a CreateSession");
            };
            writer
                .write_control(&ControlMsg::AgentReplacementRetained {
                    req_id,
                    session_id: "s1".into(),
                })
                .await
                .expect("answer with the wrong variant");
            // Held so the connection stays alive: this failure is not a
            // connection loss.
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = timeout(
            Duration::from_secs(5),
            client.create_session("/tmp", "claude", None, 80, 24),
        )
        .await
        .expect("the request hung on a wrong reply")
        .expect_err("a wrong reply cannot succeed");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentWrongReply { request, reply })
                    if *request == "CreateSession" && *reply == "AgentReplacementRetained"
            ),
            "a correlated wrong reply to a create must keep the request's own phase: {error:#}"
        );
        let _peer = peer.await.expect("peer task");
    }

    /// Spec: a reply under a `req_id` this connection never issued ends the
    /// connection, while one under an id it HAS issued is dropped in
    /// silence.
    ///
    /// [`SupervisorClient::request`] has no deadline on purpose, so a
    /// connection loss is its only terminal event. That makes a dropped
    /// correlation unsurvivable in one specific case: a peer that answers
    /// under an id nobody is waiting for, and never under the real one,
    /// leaves the waiter parked forever on a transport that stays healthy —
    /// and with it the connection's agent-answer permit and, one hop out,
    /// the asking session's delete fence. An id past this connection's own
    /// counter cannot be a late answer, so it is treated as the protocol
    /// violation it is.
    ///
    /// The benign half is asserted first and is not a formality: retiring
    /// on EVERY unrecognized id would tear the connection down on ordinary
    /// traffic, since a request whose caller went away leaves exactly such
    /// an id behind. Its evidence is that the second request still reaches
    /// the peer at all — a connection retired by the duplicate would have
    /// failed it as `NotSent` instead.
    #[farhelm_testtrace::test]
    async fn a_reply_under_a_never_issued_req_id_ends_the_connection() {
        /// The next `StopSession`'s `req_id`, since this fixture reads two.
        async fn next_stop<R: tokio::io::AsyncRead + Unpin>(reader: &mut FrameReader<R>) -> u64 {
            let frame = reader
                .read_frame()
                .await
                .unwrap()
                .expect("the helm sent nothing to read");
            match parse_control(&frame).expect("decode the request") {
                ControlMsg::StopSession { req_id, .. } => req_id,
                other => panic!("expected a StopSession, got {other:?}"),
            }
        }

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();

            let first = next_stop(&mut reader).await;
            writer
                .write_control(&ControlMsg::SessionStopped {
                    agent_instance: None,
                    req_id: first,
                    notice: None,
                })
                .await
                .expect("answer the first request");
            // The same id a second time: issued, no longer pending, and
            // indistinguishable from a late answer.
            writer
                .write_control(&ControlMsg::SessionStopped {
                    agent_instance: None,
                    req_id: first,
                    notice: None,
                })
                .await
                .expect("answer it again");

            let second = next_stop(&mut reader).await;
            // Correlated to nothing this connection ever sent.
            writer
                .write_control(&ControlMsg::SessionStopped {
                    agent_instance: None,
                    req_id: second + 1_000,
                    notice: None,
                })
                .await
                .expect("answer under an impossible id");
            writer
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        timeout(Duration::from_secs(5), client.stop_session("s1"))
            .await
            .expect("the first request hung")
            .expect("a healthy peer answers");

        let error = timeout(Duration::from_secs(5), client.stop_session("s2"))
            .await
            .expect("the request hung on an impossible correlation")
            .expect_err("an answer nobody can be waiting for is not an answer");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentUnanswered)
            ),
            "the request was queued before the violation, and a `NotSent` here would also mean \
             the harmless duplicate had wrongly killed the connection: {error:#}"
        );
        timeout(Duration::from_secs(5), client.closed())
            .await
            .expect("an impossible correlation must end the connection");
        let _peer = peer.await.expect("peer task");
    }

    /// Spec: the oversized-answer backstop keeps an outcome-unknown verdict
    /// outcome-unknown; only its prose is dropped.
    ///
    /// The backstop exists to stop one huge reply costing the whole
    /// connection, and the obvious implementation — replace anything that
    /// does not fit with a small `Internal` — quietly changes what the
    /// answer CLAIMS. `Timeout` on this path is the relay's
    /// "queued, outcome unknown" verdict on a rename/stop/restart (R-56C4C,
    /// R-HPPNW), built out of an error chain whose length this side does not
    /// control. Rewriting it to `Internal` tells the asking agent "this should
    /// not happen" about a mutation that may have taken effect, which is the
    /// exact substitution the mutation vocabulary exists to prevent —
    /// arrived at through a size check rather than through any judgement
    /// about the request.
    ///
    /// Both directions, because the fix is only correct if it is narrow: an
    /// oversized answer that was NOT outcome-unknown must still collapse to
    /// `Internal`, which is the honest reading when nothing durable is at
    /// stake and no retry changes anything.
    #[farhelm_testtrace::test]
    fn the_oversized_answer_backstop_preserves_an_unknown_outcome() {
        let huge = "x".repeat(farhelm_proto::MAX_FRAME_LEN as usize + 1);
        let decode = |frame: Frame| match parse_control(&frame).expect("decode the response") {
            ControlMsg::AgentResponse { outcome, .. } => outcome,
            other => panic!("expected an AgentResponse, got {other:?}"),
        };

        let replaced = agent_response_frame(
            7,
            farhelm_proto::AgentOutcome::Err {
                kind: farhelm_proto::ErrorKind::Timeout,
                message: huge.clone(),
            },
            None,
        );
        assert!(
            !replaced.exceeds_max_len(),
            "the replacement must be the thing that fits"
        );
        match decode(replaced) {
            farhelm_proto::AgentOutcome::Err { kind, message } => {
                assert_eq!(
                    kind,
                    farhelm_proto::ErrorKind::Timeout,
                    "a delivered-outcome-unknown verdict must survive its own size"
                );
                assert!(
                    message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
                    "and must keep telling the agent what to do before retrying: {message}"
                );
            }
            other => panic!("the backstop cannot turn a refusal into a success: {other:?}"),
        }

        let collapsed = agent_response_frame(
            8,
            farhelm_proto::AgentOutcome::Err {
                kind: farhelm_proto::ErrorKind::Internal,
                message: huge,
            },
            None,
        );
        match decode(collapsed) {
            farhelm_proto::AgentOutcome::Err { kind, message } => {
                assert_eq!(
                    kind,
                    farhelm_proto::ErrorKind::Internal,
                    "nothing durable was at stake, so the honest kind is unchanged"
                );
                assert!(
                    !message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
                    "and the mutation remedy must not be spread to a class that cannot need it: \
                     {message}"
                );
            }
            other => panic!("the backstop cannot turn a refusal into a success: {other:?}"),
        }
    }

    /// Read EOF must cancel the parked writer even while an external
    /// client handle keeps its sender alive. Otherwise a half-closed
    /// supervisor leaves the write task and transport descriptor parked
    /// for the lifetime of AppState.
    #[farhelm_testtrace::test]
    async fn reader_eof_cancels_the_writer_transport() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let _client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();

        peer_writer.shutdown().await.unwrap();

        assert!(
            timeout(Duration::from_secs(2), peer_reader.read_frame())
                .await
                .expect("client writer survived read EOF")
                .unwrap()
                .is_none()
        );
    }

    /// Malformed control JSON is a fatal protocol violation. Ignoring it
    /// loses the req_id and leaves the matching request parked forever.
    /// The peer retains both transport halves until the client closes, so
    /// an ordinary peer EOF cannot satisfy the pending-request assertion.
    #[farhelm_testtrace::test]
    async fn malformed_control_frame_fails_pending_requests() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let _request = reader.read_frame().await.unwrap().unwrap();
            writer
                .write_frame(&Frame {
                    kind: FrameKind::Control,
                    channel: 0,
                    body: b"{".to_vec(),
                })
                .await
                .unwrap();
            // Keep both halves alive: EOF from this peer must not be the
            // reason the pending request fails. Observe the client's close.
            assert!(
                timeout(Duration::from_secs(5), reader.read_frame())
                    .await
                    .expect("malformed input must close the client transport")
                    .unwrap()
                    .is_none()
            );
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        timeout(Duration::from_secs(2), client.list_sessions())
            .await
            .expect("request hung after malformed control frame")
            .expect_err("malformed control frame must fail the request");
        peer.await.unwrap();
    }

    /// The single most important test of the helm's bounded-queue rule:
    /// one terminal whose consumer has stopped draining must be detached,
    /// and must NOT stall the other terminals sharing the connection.
    ///
    /// This is the head-of-line failure PLAN_M2_5.md says this hop must
    /// never have. Every terminal, every request, and the control channel
    /// itself are multiplexed over one reader task, so the obvious
    /// implementation — await capacity on the per-terminal channel — turns
    /// a single wedged client terminal into a supervisor-wide outage for that
    /// helm. The assertion that catches it is the LAST one: a second,
    /// healthy terminal still receiving data after the first has
    /// overflowed. The first two assertions (a `Detach` reaches the
    /// supervisor, and the stalled terminal is told why with the shared
    /// [`farhelm_proto::DETACH_REASON_STALLED`] string) pin the rest of
    /// the contract: the wedged attachment is genuinely released rather
    /// than merely abandoned locally, and its user is told rather than
    /// left staring at a terminal that silently stopped.
    ///
    /// Drives the real demux loop through a scripted peer rather than
    /// calling `dispatch` directly, so the overflow is discovered exactly
    /// where production discovers it — inside the shared reader — and a
    /// refactor that moved the send off that path could not pass this
    /// while reintroducing the block.
    #[farhelm_testtrace::test]
    async fn a_full_terminal_queue_detaches_that_terminal_without_blocking_the_others() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();

        // Registered directly rather than through `attach`, which would
        // need the scripted peer to also play out an attach exchange for
        // two channels — irrelevant to what this test is about. Registered
        // BEFORE any frame is written, since the demux drops frames for
        // channels it does not know.
        let mut stalled_rx = register_terminal(&client, 1, TEST_EVENT_QUEUE).await;
        let mut healthy_rx = register_terminal(&client, 2, TEST_EVENT_QUEUE).await;

        // Flood the stalled channel well past its bound, then send a
        // single frame on the healthy one. The healthy frame goes LAST on
        // purpose: it can only arrive if the reader loop got past the
        // overflow without waiting.
        for _ in 0..(TEST_EVENT_QUEUE * 2) {
            peer_writer
                .write_frame(&Frame::data(1, b"flood".to_vec()))
                .await
                .unwrap();
        }
        peer_writer
            .write_frame(&Frame::data(2, b"healthy".to_vec()))
            .await
            .unwrap();

        // `stalled_rx` is deliberately never drained: it stands in for a
        // client that has stopped consuming entirely.
        let detach = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("the overflowing terminal never sent a Detach upstream")
            .unwrap()
            .expect("connection closed before the Detach arrived");
        assert!(
            matches!(
                parse_control(&detach).unwrap(),
                ControlMsg::Detach { channel: 1 }
            ),
            "the stalled terminal's attachment must be released upstream, not merely dropped \
             locally: {detach:?}"
        );

        assert!(
            matches!(
                timeout(Duration::from_secs(5), healthy_rx.recv()).await,
                Ok(Some(TermEvent::Data(bytes))) if bytes == b"healthy"
            ),
            "a terminal sharing the connection stopped receiving because another one \
             overflowed — this is the head-of-line block the detach-not-block rule exists to \
             prevent"
        );

        // Drain the backlog the stalled terminal did accumulate; its
        // final event must be the stall detach, which is delivered on its
        // own task precisely so it survives the queue having been full.
        let final_event = timeout(Duration::from_secs(5), async {
            loop {
                match stalled_rx.recv().await {
                    Some(TermEvent::Data(_)) => {}
                    other => return other,
                }
            }
        })
        .await
        .expect("the stalled terminal never received its detach notice");
        assert!(
            matches!(final_event, Some(TermEvent::Detached(detach))
                if detach.reason == farhelm_proto::DETACH_REASON_STALLED
                    && detach.code == farhelm_proto::DetachCode::Stalled),
            "the stalled terminal must be told why it stopped, using the same reason string \
             the supervisor's own stall detach emits"
        );
    }

    /// Enforce the grid message cap during the attach window itself.
    ///
    /// The helm registers an attachment before sending `Attach`, so a
    /// supervisor can deliver data before the `Attached` reply is processed.
    /// An oversized frame in that window must detach only that terminal with
    /// the ordinary stalled outcome; a frame exactly at the shared limit must
    /// still reach the stream. Running both cases through real attach
    /// exchanges prevents a test helper from accidentally skipping the race
    /// the bound is meant to close.
    #[farhelm_testtrace::test]
    async fn terminal_data_limit_applies_before_attach_and_accepts_the_limit() {
        let (client_side, peer_side) = tokio::io::duplex(256 * 1024);
        let (detach_seen_tx, detach_seen_rx) = oneshot::channel();
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();

            let first = parse_control(
                &reader
                    .read_frame()
                    .await
                    .unwrap()
                    .expect("the first attach request must arrive"),
            )
            .unwrap();
            let ControlMsg::Attach {
                req_id, channel, ..
            } = first
            else {
                panic!("expected the first Attach request, got {first:?}");
            };
            writer
                .write_frame(&Frame::data(
                    channel,
                    vec![b'x'; farhelm_proto::grid::GRID_MAX_MESSAGE + 1],
                ))
                .await
                .unwrap();
            writer
                .write_control(&ControlMsg::Attached {
                    agent_instance: None,
                    req_id,
                    channel,
                    stream: farhelm_proto::StreamKind::Grid,
                })
                .await
                .unwrap();

            let detach = timeout(Duration::from_secs(5), reader.read_frame())
                .await
                .expect("the oversized frame never triggered a detach")
                .unwrap()
                .expect("the peer closed before receiving the detach");
            assert!(
                matches!(parse_control(&detach).unwrap(), ControlMsg::Detach { channel: got } if got == channel),
                "oversized terminal data must release only its own attachment: {detach:?}"
            );
            detach_seen_tx
                .send(())
                .expect("the test must still be waiting for the detach");

            let second = parse_control(
                &reader
                    .read_frame()
                    .await
                    .unwrap()
                    .expect("the second attach request must arrive"),
            )
            .unwrap();
            let ControlMsg::Attach {
                req_id, channel, ..
            } = second
            else {
                panic!("expected the second Attach request, got {second:?}");
            };
            writer
                .write_frame(&Frame::data(
                    channel,
                    vec![b'y'; farhelm_proto::grid::GRID_MAX_MESSAGE],
                ))
                .await
                .unwrap();
            writer
                .write_control(&ControlMsg::Attached {
                    agent_instance: None,
                    req_id,
                    channel,
                    stream: farhelm_proto::StreamKind::Grid,
                })
                .await
                .unwrap();
        });

        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (_first_channel, mut first_stream) = client
            .attach_terminal("session", 80, 24, TerminalSelector::default(), "")
            .await
            .unwrap();
        assert!(
            matches!(
                timeout(Duration::from_secs(5), first_stream.recv())
                    .await
                    .expect("the first attachment never reported its detach"),
                Some(TermEvent::Detached(detach))
                    if detach.reason == farhelm_proto::DETACH_REASON_STALLED
                        && detach.code == farhelm_proto::DetachCode::Stalled
            ),
            "an oversized pre-Attached frame must use the stalled detach contract"
        );

        timeout(Duration::from_secs(5), detach_seen_rx)
            .await
            .expect("the peer never observed the first attachment's detach")
            .expect("the peer dropped its detach readiness signal");
        let (_second_channel, mut second_stream) = client
            .attach_terminal("session", 80, 24, TerminalSelector::default(), "")
            .await
            .unwrap();
        assert!(
            matches!(
                timeout(Duration::from_secs(5), second_stream.recv())
                    .await
                    .expect("the exact-limit frame never arrived"),
                Some(TermEvent::Data(bytes))
                    if bytes.len() == farhelm_proto::grid::GRID_MAX_MESSAGE
                        && bytes.iter().all(|byte| *byte == b'y')
            ),
            "a terminal frame exactly at the shared limit must still be delivered"
        );

        peer.await.unwrap();
    }

    /// An `Attached` echo naming the other stream kind is refused locally, and the channel the supervisor took is
    /// released upstream with a `Detach` for it. Why: the supervisor answered with a live attachment, so without the
    /// release it would keep streaming to a channel this client has already forgotten, and keep the session's
    /// attachment slot taken from every other viewer.
    #[farhelm_testtrace::test]
    async fn a_mismatched_attached_echo_releases_the_channel_upstream() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let attach = parse_control(
                &reader
                    .read_frame()
                    .await
                    .unwrap()
                    .expect("the attach request must arrive"),
            )
            .unwrap();
            let ControlMsg::Attach {
                req_id,
                channel,
                stream,
                ..
            } = attach
            else {
                panic!("expected an Attach request, got {attach:?}");
            };
            assert_eq!(
                stream,
                farhelm_proto::StreamKind::Grid,
                "the premise: the client asked for a grid"
            );
            writer
                .write_control(&ControlMsg::Attached {
                    agent_instance: None,
                    req_id,
                    channel,
                    stream: farhelm_proto::StreamKind::DirectAgent,
                })
                .await
                .unwrap();
            let detach = timeout(Duration::from_secs(5), reader.read_frame())
                .await
                .expect("the mismatched echo never released the channel")
                .unwrap()
                .expect("the peer closed before receiving the release");
            assert!(
                matches!(parse_control(&detach).unwrap(), ControlMsg::Detach { channel: got } if got == channel),
                "the release must name the attach's channel: {detach:?}"
            );
        });

        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let refused = client
            .attach_terminal("session", 80, 24, TerminalSelector::default(), "")
            .await;
        assert!(refused.is_err(), "a mismatched echo is not an attachment");
        peer.await.unwrap();
    }

    /// An attachment's queue gauge: the pause and resume marks with their
    /// gap, the event, byte and frame bounds, and no pause once the
    /// attachment has ended.
    ///
    /// Why: these numbers decide whether a client behind a slow link is
    /// paused (cheap, no output lost) or detached as stalled (a visible
    /// failure), how slow a reading client may be before the supervisor's
    /// stall deadline ends it, and how much of the helm's memory a hostile
    /// program's output can hold. The socket
    /// tests see only that a pause and a resume happen; this pins where.
    /// Spec: with grid flow started, the 512th queued event pauses; draining
    /// to 385 does not resume, to 384 does. 2 MiB of queued bytes pauses on
    /// its own; 1.5 MiB plus 1 KiB keeps it paused, 1.5 MiB resumes. A gauge
    /// already above a mark when the flow starts pauses at once. A gauge
    /// admits 4096 events and refuses the next, admits a 1 MiB frame and
    /// refuses one byte more, and refuses the frame that would take it past
    /// 16 MiB. Once the attachment's handle is
    /// dropped, a running flow decides nothing more and a new one does not
    /// start.
    #[farhelm_testtrace::test]
    fn the_grid_queue_gauge_pauses_resumes_and_bounds_at_its_marks() {
        let kib = |n: usize| TermEvent::Data(vec![0; n * 1024]);

        let gauge = QueueGauge::new();
        let decisions = gauge
            .start_grid_flow()
            .expect("a live attachment's flow starts");
        for queued in 1..GRID_PAUSE_EVENTS {
            assert!(gauge.admit(&kib(1)));
            assert!(!*decisions.borrow(), "paused early, at {queued} events");
        }
        assert!(gauge.admit(&kib(1)));
        assert!(
            *decisions.borrow(),
            "not paused at {GRID_PAUSE_EVENTS} events"
        );
        for _ in GRID_RESUME_EVENTS + 1..GRID_PAUSE_EVENTS {
            gauge.release(&kib(1));
        }
        assert!(
            *decisions.borrow(),
            "resumed above the resume mark, at {} events",
            GRID_RESUME_EVENTS + 1
        );
        gauge.release(&kib(1));
        assert!(
            !*decisions.borrow(),
            "not resumed at {GRID_RESUME_EVENTS} events"
        );

        let gauge = QueueGauge::new();
        let decisions = gauge.start_grid_flow().unwrap();
        for _ in 0..3 {
            assert!(gauge.admit(&kib(512)));
        }
        assert!(gauge.admit(&kib(511)));
        assert!(!*decisions.borrow(), "paused below the byte mark");
        assert!(gauge.admit(&kib(1)));
        assert!(*decisions.borrow(), "not paused at the byte mark");
        assert!(gauge.admit(&kib(1)));
        gauge.release(&kib(512));
        assert!(*decisions.borrow(), "resumed above the byte resume mark");
        gauge.release(&kib(1));
        assert!(!*decisions.borrow(), "not resumed at the byte resume mark");

        let gauge = QueueGauge::new();
        for _ in 0..GRID_PAUSE_EVENTS {
            assert!(gauge.admit(&kib(1)));
        }
        assert!(
            *gauge.start_grid_flow().unwrap().borrow(),
            "frames queued before the reply must count when the flow starts"
        );

        let gauge = QueueGauge::new();
        for _ in 0..GRID_EVENT_QUEUE {
            assert!(gauge.admit(&TermEvent::ReplayComplete));
        }
        assert!(
            !gauge.admit(&TermEvent::ReplayComplete),
            "the event bound must hold"
        );

        let at_most = farhelm_proto::grid::GRID_MAX_MESSAGE;
        let gauge = QueueGauge::new();
        assert!(!gauge.admit(&TermEvent::Data(vec![0; at_most + 1])));
        for _ in 0..TERM_QUEUE_BYTES / at_most {
            assert!(gauge.admit(&TermEvent::Data(vec![0; at_most])));
        }
        assert!(
            !gauge.admit(&TermEvent::Data(vec![0])),
            "the byte budget must hold however few events are queued"
        );

        let gauge = QueueGauge::new();
        let decisions = gauge.start_grid_flow().unwrap();
        let (events, _events_rx) = mpsc::channel(1);
        let (detach, _detach_rx) = watch::channel(None);
        drop(TerminalHandle {
            stream_kind: StreamKind::Grid,
            events,
            detach,
            gauge: Arc::clone(&gauge),
        });
        for _ in 0..GRID_PAUSE_EVENTS {
            assert!(gauge.admit(&kib(1)));
        }
        assert!(
            decisions.has_changed().is_err(),
            "an ended attachment's flow must decide nothing more"
        );
        assert!(
            gauge.start_grid_flow().is_none(),
            "a reply handled after the end must not start the pause again"
        );
    }

    /// Answer the next `Attach` a scripted peer reads, returning its
    /// channel.
    async fn answer_attach(
        reader: &mut FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        writer: &mut FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
    ) -> u32 {
        let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::Attach {
            req_id, channel, ..
        } = request
        else {
            panic!("expected an Attach, got {request:?}");
        };
        writer
            .write_control(&ControlMsg::Attached {
                agent_instance: None,
                req_id,
                channel,
                stream: farhelm_proto::StreamKind::Grid,
            })
            .await
            .unwrap();
        channel
    }

    /// The next frame the scripted peer reads, as a control message.
    async fn next_control(
        reader: &mut FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        what: &str,
    ) -> ControlMsg {
        let frame = timeout(Duration::from_secs(5), reader.read_frame())
            .await
            .unwrap_or_else(|_| panic!("the supervisor never received {what}"))
            .unwrap()
            .expect("connection closed");
        assert_eq!(
            frame.kind,
            FrameKind::Control,
            "expected {what}, got {frame:?}"
        );
        parse_control(&frame).unwrap()
    }

    /// A scripted supervisor connection with the client's handshake done.
    async fn scripted_connection() -> (
        Arc<SupervisorClient>,
        FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
    ) {
        let (client_side, peer_side) = tokio::io::duplex(4 * 1024 * 1024);
        let (r, w) = tokio::io::split(client_side);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (reader, writer) = peer.await.unwrap();
        (client, reader, writer)
    }

    /// The helm's credential delivery to an ordinary SSH host trusts this method's `Synced` to mean the supervisor
    /// installed the file, its `Behind` to carry the order to resend above, and its `Replaced` to mean only that a
    /// newer connection has delivered since, which a pass on an older lease then leaves to that lease without a
    /// warning (R-0FYHC). So only the matching reply may produce each, and every refusal must surface as the
    /// supervisor's own typed error, or a real failure would go unreported (R-26B5T).
    ///
    /// Specified: the request carries the slot, order and content as given; `CredentialFileSynced` yields
    /// `Synced`; `CredentialFileBehind` yields `Behind` with its `tried` order; `CredentialFileReplaced` yields
    /// `Replaced`; an `Error` reply, an `Unauthorized` one included, yields a `SupervisorError` with its kind and
    /// message; any other reply is a wrong-reply transport error naming both variants; and no error's rendering
    /// contains the content.
    #[farhelm_testtrace::test]
    async fn credential_file_sync_succeeds_only_on_its_own_reply() {
        let (client, mut reader, mut writer) = scripted_connection().await;
        let secret = "fictional-private-token";
        for outcome in [
            "synced",
            "behind",
            "replaced",
            "unauthorized",
            "refused",
            "wrong",
        ] {
            let call = tokio::spawn({
                let client = Arc::clone(&client);
                async move {
                    client
                        .sync_credential_file(
                            CredentialFileSlot::GithubToken,
                            41,
                            Some(SecretText(secret.into())),
                        )
                        .await
                }
            });
            let ControlMsg::SyncCredentialFile {
                req_id,
                slot,
                order,
                content,
            } = next_control(&mut reader, "the credential file request").await
            else {
                panic!("expected SyncCredentialFile");
            };
            assert_eq!(slot, CredentialFileSlot::GithubToken);
            assert_eq!(order, 41);
            assert_eq!(content, Some(SecretText(secret.into())));
            let reply = match outcome {
                "synced" => ControlMsg::CredentialFileSynced { req_id },
                "behind" => ControlMsg::CredentialFileBehind { req_id, tried: 97 },
                "replaced" => ControlMsg::CredentialFileReplaced { req_id },
                "unauthorized" => ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id,
                    kind: ErrorKind::Unauthorized,
                    message: "credential files are accepted only on a helm's host connection"
                        .into(),
                },
                "refused" => ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id,
                    kind: ErrorKind::InvalidRequest,
                    message: "the GitHub token content is invalid".into(),
                },
                _ => ControlMsg::BrowserForwardingSet { req_id },
            };
            writer.write_control(&reply).await.unwrap();
            let result = timeout(Duration::from_secs(5), call)
                .await
                .expect("the call must settle on the reply")
                .unwrap();
            match outcome {
                "synced" => assert_eq!(
                    result.expect("the matching reply is success"),
                    CredentialFileSync::Synced
                ),
                "behind" => assert_eq!(
                    result.expect("a Behind reply is an answer, not an error"),
                    CredentialFileSync::Behind { tried: 97 }
                ),
                "replaced" => assert_eq!(
                    result.expect("a Replaced reply is an answer, not an error"),
                    CredentialFileSync::Replaced
                ),
                "unauthorized" => {
                    let error = result.expect_err("an Unauthorized refusal is an error");
                    let refusal = error
                        .downcast_ref::<SupervisorError>()
                        .expect("the supervisor's refusal keeps its type");
                    assert_eq!(refusal.kind(), ErrorKind::Unauthorized);
                    assert!(!format!("{error:#} {error:?}").contains(secret));
                }
                "refused" => {
                    let error = result.expect_err("a refusal is an error");
                    let refusal = error
                        .downcast_ref::<SupervisorError>()
                        .expect("the supervisor's refusal keeps its type");
                    assert_eq!(refusal.kind(), ErrorKind::InvalidRequest);
                    assert_eq!(refusal.message(), "the GitHub token content is invalid");
                    assert!(!format!("{error:#} {error:?}").contains(secret));
                }
                _ => {
                    let error = result.expect_err("a wrong reply is an error");
                    let rendered = format!("{error:#} {error:?}");
                    assert!(
                        matches!(
                            error.downcast_ref::<SupervisorTransportError>(),
                            Some(SupervisorTransportError::SentWrongReply {
                                request: "SyncCredentialFile",
                                reply: "BrowserForwardingSet",
                            })
                        ),
                        "{rendered}"
                    );
                    assert!(!rendered.contains(secret));
                }
            }
        }
    }

    /// An attach the scripted peer accepts.
    async fn accepted_attach(
        client: &SupervisorClient,
        reader: &mut FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        writer: &mut FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
    ) -> (u32, TermStream) {
        let attach = client.attach_terminal("session", 80, 24, TerminalSelector::default(), "");
        let answer = answer_attach(reader, writer);
        let (attached, channel) = tokio::join!(attach, answer);
        let (_, stream) = attached.unwrap();
        (channel, stream)
    }

    /// An attachment admits grid-sized frames, is paused by the helm before
    /// its byte budget runs out, and is detached as stalled once it does.
    ///
    /// Why: the pause starts with the supervisor's reply, on the shared
    /// demultiplexer, and this drives that whole path rather than the gauge
    /// alone: a reply that did not start the helm's pause would pass the
    /// gauge's own test. Spec: once accepted, a 1 MiB frame reaches the
    /// stream whole; then, with the stream
    /// not drained, 17 more 1 MiB frames make the supervisor receive
    /// `PauseOutput` and then `Detach` for the channel, and the stream ends
    /// with the stalled detach.
    #[farhelm_testtrace::test]
    async fn a_grid_stream_is_paused_and_bounded_by_its_reply() {
        let (client, mut reader, mut writer) = scripted_connection().await;
        let most = farhelm_proto::grid::GRID_MAX_MESSAGE;
        let (channel, mut stream) = accepted_attach(&client, &mut reader, &mut writer).await;
        writer
            .write_frame(&Frame::data(channel, vec![b'g'; most]))
            .await
            .unwrap();
        assert!(
            matches!(
                timeout(Duration::from_secs(5), stream.recv()).await,
                Ok(Some(TermEvent::Data(bytes))) if bytes.len() == most
            ),
            "a grid frame of the grid bound must reach the stream whole"
        );
        for _ in 0..=TERM_QUEUE_BYTES / most {
            writer
                .write_frame(&Frame::data(channel, vec![b'g'; most]))
                .await
                .unwrap();
        }
        assert_eq!(
            next_control(&mut reader, "the pause").await,
            ControlMsg::PauseOutput { channel }
        );
        assert_eq!(
            next_control(&mut reader, "the overflow's detach").await,
            ControlMsg::Detach { channel }
        );
        let last = timeout(Duration::from_secs(5), async {
            loop {
                match stream.recv().await {
                    Some(TermEvent::Data(_)) => {}
                    other => return other,
                }
            }
        })
        .await
        .expect("the grid stream never ended");
        assert!(
            matches!(&last, Some(TermEvent::Detached(detach))
                if detach.code == farhelm_proto::DetachCode::Stalled),
            "{last:?}"
        );
    }

    /// Grid input is one frame per message, a message over the input bound
    /// ends the attachment, and nothing is forwarded after that, whoever
    /// sends it.
    ///
    /// The WebSocket test observes detach, socket close and no forwarding.
    /// This one calls the client directly after the refusal to establish
    /// that the client itself enforces the rule. Spec: a 40 KiB message reaches the
    /// supervisor as one identical data frame. One of 64 KiB + 1 fails
    /// with `InputFailed` and a reason beginning "terminal input was too large".
    /// The supervisor receives a `Detach` and the stream ends with that
    /// reason. A small message after it is refused too, so the next frame the supervisor
    /// receives is the `Resize` sent after both.
    #[farhelm_testtrace::test]
    async fn grid_input_after_an_oversized_message_is_never_forwarded() {
        let (client, mut reader, mut writer) = scripted_connection().await;
        let (channel, mut stream) = accepted_attach(&client, &mut reader, &mut writer).await;

        let message = vec![b'm'; 40 * 1024];
        client
            .send_grid_input(channel, message.clone())
            .await
            .expect("a message within the bound is forwarded");
        let frame = timeout(Duration::from_secs(5), reader.read_frame())
            .await
            .expect("the input never arrived")
            .unwrap()
            .expect("connection closed");
        assert_eq!(
            (frame.kind, frame.channel, frame.body == message),
            (FrameKind::Data, channel, true),
            "one message must be one identical data frame"
        );

        let refused = client
            .send_grid_input(
                channel,
                vec![b'x'; farhelm_proto::grid::GRID_MAX_INPUT_MESSAGE + 1],
            )
            .await
            .expect_err("a message over the bound must not be forwarded");
        assert_eq!(refused.code, farhelm_proto::DetachCode::InputFailed);
        assert!(
            refused.reason.starts_with("terminal input was too large"),
            "{refused:?}"
        );
        assert_eq!(
            next_control(&mut reader, "the refused attachment's detach").await,
            ControlMsg::Detach { channel }
        );
        assert!(
            client
                .send_grid_input(channel, br#"{"t":"text","data":"after"}"#.to_vec())
                .await
                .is_err(),
            "input after the attachment ended must be refused"
        );
        client.resize("session", channel, 90, 30).await;
        assert_eq!(
            next_control(&mut reader, "the resize").await,
            ControlMsg::Resize {
                session_id: "session".to_string(),
                channel,
                cols: 90,
                rows: 30,
            },
            "nothing may be forwarded between the refusal and the resize"
        );
        assert!(
            matches!(
                timeout(Duration::from_secs(5), stream.recv()).await,
                Ok(Some(TermEvent::Detached(detach))) if detach == refused
            ),
            "the stream must end with the refusal's reason"
        );
    }

    /// The marker shares `Data`'s bounded-queue pressure rule rather than
    /// a separate one (PLAN_M5.md item 4, `route_terminal_event`'s whole
    /// point): with the queue already at EXACT capacity from plain data,
    /// a `ReplayComplete` — not a `Data` frame — is what trips the
    /// overflow here, and it must produce the identical stall-detach/
    /// release contract the test above pins for `Data`, without
    /// disturbing a healthy terminal sharing the connection. A refactor
    /// that split the marker onto its own path — awaiting queue capacity,
    /// dropping it silently outside the detach rule, or bypassing the
    /// bound entirely — would still pass every OTHER marker test in this
    /// file (none of them fill the queue) and would only be caught here.
    #[farhelm_testtrace::test]
    async fn a_replay_complete_marker_against_a_full_queue_gets_the_same_stall_detach_as_data() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();

        let mut stalled_rx = register_terminal(&client, 1, TEST_EVENT_QUEUE).await;
        let mut healthy_rx = register_terminal(&client, 2, TEST_EVENT_QUEUE).await;

        // Fill the stalled channel's queue to EXACTLY capacity with plain
        // data — every one of these must be accepted, unlike the flood
        // test above which overshoots deliberately. The marker sent next
        // is then the one event that finds no capacity left, so it (and
        // not a `Data` frame) is what must trip the overflow.
        for _ in 0..TEST_EVENT_QUEUE {
            peer_writer
                .write_frame(&Frame::data(1, b"x".to_vec()))
                .await
                .unwrap();
        }
        peer_writer
            .write_control(&ControlMsg::ReplayComplete { channel: 1 })
            .await
            .unwrap();
        // Sent after the marker, on a different channel: it can only
        // arrive if the reader loop got past the marker's overflow
        // without ever waiting on the full queue's capacity.
        peer_writer
            .write_frame(&Frame::data(2, b"healthy".to_vec()))
            .await
            .unwrap();

        let detach = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("the overflowing marker never sent a Detach upstream")
            .unwrap()
            .expect("connection closed before the Detach arrived");
        assert!(
            matches!(
                parse_control(&detach).unwrap(),
                ControlMsg::Detach { channel: 1 }
            ),
            "a marker against a full queue must release the attachment upstream, not merely \
             drop it locally: {detach:?}"
        );

        assert!(
            matches!(
                timeout(Duration::from_secs(5), healthy_rx.recv()).await,
                Ok(Some(TermEvent::Data(bytes))) if bytes == b"healthy"
            ),
            "a healthy terminal sharing the connection must keep receiving even while another \
             one's marker is overflowing — the marker must never await queue capacity"
        );

        // Drain the capacity-filled backlog; the final event must be the
        // stall detach, delivered on its own task precisely so it
        // survives the queue having been full.
        let final_event = timeout(Duration::from_secs(5), async {
            loop {
                match stalled_rx.recv().await {
                    Some(TermEvent::Data(_)) => {}
                    other => return other,
                }
            }
        })
        .await
        .expect("the stalled terminal never received its detach notice");
        assert!(
            matches!(final_event, Some(TermEvent::Detached(detach))
                if detach.reason == farhelm_proto::DETACH_REASON_STALLED
                    && detach.code == farhelm_proto::DetachCode::Stalled),
            "a marker overflow must detach with the same shared reason a Data overflow uses, \
             not a different one that would let a client distinguish the two causes"
        );
    }

    /// The whole point of putting the marker on the DATA queue instead of
    /// the detach watch (PLAN_M5.md item 4, `TermEvent::ReplayComplete`'s
    /// own docs): a scripted peer plays out replay bytes, the marker, then
    /// live bytes, and the client must yield them back in that exact
    /// order. A marker delivered on its own out-of-band channel — the
    /// `Detached` shape — could race ahead of queued data and land before
    /// the replay it is supposed to follow; only sharing the queue rules
    /// that out structurally.
    #[farhelm_testtrace::test]
    async fn replay_complete_marker_is_ordered_between_replay_and_live_data_in_the_queue() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (_peer_reader, mut peer_writer) = peer.await.unwrap();

        let mut term_rx = register_terminal(&client, 5, TEST_EVENT_QUEUE).await;

        peer_writer
            .write_frame(&Frame::data(5, b"replay".to_vec()))
            .await
            .unwrap();
        peer_writer
            .write_control(&ControlMsg::ReplayComplete { channel: 5 })
            .await
            .unwrap();
        peer_writer
            .write_frame(&Frame::data(5, b"live".to_vec()))
            .await
            .unwrap();

        let replay = timeout(Duration::from_secs(5), term_rx.recv())
            .await
            .expect("never received the replay data");
        assert!(matches!(replay, Some(TermEvent::Data(bytes)) if bytes == b"replay"));

        let marker = timeout(Duration::from_secs(5), term_rx.recv())
            .await
            .expect("never received the marker");
        assert!(matches!(marker, Some(TermEvent::ReplayComplete)));

        let live = timeout(Duration::from_secs(5), term_rx.recv())
            .await
            .expect("never received the live data");
        assert!(
            matches!(live, Some(TermEvent::Data(bytes)) if bytes == b"live"),
            "live output must follow the marker, not race ahead of it"
        );
    }

    /// A marker for a channel this connection no longer knows about — the
    /// attachment already ended, or this was always a stale/foreign id —
    /// must be silently discarded, exactly like a stray `Data` frame for a
    /// dead terminal, and must not disturb any OTHER terminal multiplexed
    /// over the same connection. Pins `route_terminal_event`'s no-op path
    /// for `ReplayComplete` specifically, since it shares the helper with
    /// `Data` but is reached through a different `dispatch` arm
    /// (`ControlMsg::ReplayComplete`, not `FrameKind::Data`).
    #[farhelm_testtrace::test]
    async fn replay_complete_for_an_unknown_channel_is_discarded_without_disturbing_others() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (_peer_reader, mut peer_writer) = peer.await.unwrap();

        // Channel 9 is never registered, standing in for a marker that
        // arrived for an attachment already torn down locally.
        let mut healthy_rx = register_terminal(&client, 2, TEST_EVENT_QUEUE).await;

        peer_writer
            .write_control(&ControlMsg::ReplayComplete { channel: 9 })
            .await
            .unwrap();
        peer_writer
            .write_frame(&Frame::data(2, b"still healthy".to_vec()))
            .await
            .unwrap();

        assert!(
            matches!(
                timeout(Duration::from_secs(5), healthy_rx.recv()).await,
                Ok(Some(TermEvent::Data(bytes))) if bytes == b"still healthy"
            ),
            "a stray marker for an unknown channel must not disturb a healthy terminal sharing \
             the connection"
        );
    }

    /// `rename_session` must forward `title` VERBATIM — control characters,
    /// leading/trailing whitespace, all of it — because the supervisor is
    /// the sole authority on what a title may contain (PLAN_M5.md item 4)
    /// and any local trimming or rewriting would silently alter caller
    /// data the supervisor never asked this client to launder. The
    /// scripted peer asserts the exact bytes it received, not merely that
    /// SOME title arrived.
    ///
    /// This also pins `SessionRenamed`'s demux classification — the same
    /// concern `session_restarted_reply_resolves_the_pending_request` and
    /// `tab_opened_reply_resolves_the_pending_request` pin for their own
    /// messages: PLAN_M5.md item 1 added this variant to `ControlMsg`
    /// without adding it to `dispatch`'s req_id-classification match,
    /// exactly the miss the `TabOpened`/`TabClosed` precedent documents
    /// (PLAN_M4.md) — an unclassified reply falls into the `other =>
    /// warn!(...)` arm, leaving the pending caller's oneshot unresolved
    /// and this call hanging forever. Folded into this test rather than
    /// kept as its own low-level `.request()`-driven check: a missing arm
    /// hangs THIS public-method call exactly as it would a bare
    /// `.request()`, so a separate test pinned nothing this one does not.
    #[farhelm_testtrace::test]
    async fn rename_session_forwards_the_title_verbatim() {
        const TITLE: &str = "  weird \u{7}title\twith\ncontrol chars  ";

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::RenameSession {
                req_id,
                session_id,
                expected_title,
                title,
            } = request
            else {
                panic!("expected RenameSession, got {request:?}");
            };
            assert_eq!(session_id, "sess-1");
            assert_eq!(expected_title, None);
            assert_eq!(
                title, TITLE,
                "the title must reach the supervisor byte-for-byte unchanged"
            );
            writer
                .write_control(&ControlMsg::SessionRenamed {
                    req_id,
                    session: session("sess-1"),
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let session = client.rename_session("sess-1", TITLE, None).await.unwrap();
        assert_eq!(session.id, "sess-1");
        peer.await.unwrap();
    }

    /// A reconciled fresh-checkout reply is refused on the same id rules as
    /// a create reply.
    ///
    /// Why: a retried fresh-checkout create is answered by
    /// `GithubCheckoutReconciled`, whose session flows into the same cache,
    /// create history and REST reply as a `SessionCreated` one, but it used to
    /// skip the id checks, so a misbehaving host could hand back an id the UI
    /// cannot open. Spec: an id with a control character is refused as a
    /// typed invalid reply naming the reconcile exchange.
    #[farhelm_testtrace::test]
    async fn a_reconciled_checkout_with_a_malformed_id_is_refused() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::ReconcileGithubCheckout { req_id, .. } = request else {
                panic!("expected ReconcileGithubCheckout, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::GithubCheckoutReconciled {
                    req_id,
                    session: Some(session("forged\nline")),
                    snapshot: None,
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = client
            .reconcile_github_checkout("key".to_string(), "client".to_string(), 80, 24)
            .await
            .expect_err("a malformed reconciled id must be refused");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentInvalidReply {
                    request: "ReconcileGithubCheckout",
                    ..
                })
            ),
            "{error:#}"
        );
        peer.await.unwrap();
    }

    /// A rename or restart answered with a DIFFERENT session's details is
    /// refused, not recorded.
    ///
    /// Why: the helm writes these replies into its view and hands them to
    /// the caller (agents included), and nothing checked they described the
    /// session asked about, so a misbehaving host could answer "X renamed"
    /// with Y's details and plant Y's row. Spec: both verbs refuse such a
    /// reply as a typed invalid reply naming their own exchange.
    #[farhelm_testtrace::test]
    async fn a_rename_or_restart_reply_for_another_session_is_refused() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            for _ in 0..2 {
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let reply = match request {
                    ControlMsg::RenameSession { req_id, .. } => ControlMsg::SessionRenamed {
                        req_id,
                        session: session("someone-else"),
                    },
                    ControlMsg::RestartSession { req_id, .. } => ControlMsg::SessionRestarted {
                        req_id,
                        session: session("someone-else"),
                    },
                    other => panic!("unexpected request {other:?}"),
                };
                writer.write_control(&reply).await.unwrap();
            }
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let renamed = client
            .rename_session("sess-1", "new title", None)
            .await
            .expect_err("a rename reply for another session must be refused");
        assert!(
            matches!(
                renamed.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentInvalidReply {
                    request: "RenameSession",
                    ..
                })
            ),
            "{renamed:#}"
        );
        let restarted = client
            .restart_session_with("sess-1", false, None, None)
            .await
            .expect_err("a restart reply for another session must be refused");
        assert!(
            matches!(
                restarted.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentInvalidReply {
                    request: "RestartSession",
                    ..
                })
            ),
            "{restarted:#}"
        );
        peer.await.unwrap();
    }

    /// Push fire-and-forget messages until one blocks, returning the
    /// widths that were actually accepted.
    ///
    /// Counting rather than assuming a number: what fills first is the
    /// bounded queue PLUS whatever the transport buffer happens to
    /// absorb, and only the former is a constant. `resize` carries a
    /// distinguishable payload and needs no reply, so the accepted
    /// prefix is directly checkable against what the peer later reads.
    ///
    /// A cancelled `send` is not enqueued (tokio's `mpsc::Sender::send`
    /// is cancel-safe that way), so the returned widths are exactly the
    /// messages in flight — which is what makes the ordering assertion
    /// below exact rather than approximate.
    async fn saturate_outbound(client: &SupervisorClient) -> Vec<u16> {
        let mut accepted = Vec::new();
        for cols in 0..2000u16 {
            if timeout(Duration::from_millis(50), client.resize("s", 1, cols, 24))
                .await
                .is_err()
            {
                return accepted;
            }
            accepted.push(cols);
        }
        panic!(
            "2000 sends completed against a transport nobody is draining — the outbound queue \
             is not bounded at all"
        );
    }

    /// The outbound queue must behave as a BOUND: sends stop completing
    /// once it is full against a transport that is not draining, and
    /// everything accepted lands in order when capacity returns.
    ///
    /// Pins the bound itself rather than a symptom. Without this, swapping
    /// the bounded channel back to an unbounded one — the exact debt this
    /// milestone closed — passes every other test in this file, because
    /// nothing else can observe the difference until memory runs out.
    /// Order matters as much as the bound: a fix that dropped or reordered
    /// under pressure would still "not block".
    #[farhelm_testtrace::test]
    async fn the_outbound_queue_blocks_at_capacity_and_drains_in_order() {
        // A small transport so the writer task parks quickly instead of
        // absorbing the whole burst into a socket buffer.
        let (client_side, peer_side) = tokio::io::duplex(1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            reader
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let mut peer_reader = peer.await.unwrap();

        let accepted = saturate_outbound(&client).await;
        assert!(
            accepted.len() >= SUPERVISOR_WRITER_QUEUE,
            "sends stopped after only {} messages, fewer than the queue's own capacity — the \
             bound is tighter than it claims",
            accepted.len()
        );

        // Draining the peer releases the writer, and everything accepted
        // arrives in the order it was sent.
        let mut widths = Vec::new();
        while widths.len() < accepted.len() {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("peer read hung")
                .unwrap()
                .expect("connection closed mid-drain");
            if let ControlMsg::Resize { cols, .. } = parse_control(&frame).unwrap() {
                widths.push(cols);
            }
        }
        assert_eq!(
            widths, accepted,
            "queued messages must drain in send order once capacity returns"
        );
    }

    /// A request cancelled while parked on a full outbound queue must
    /// leave no pending entry behind.
    ///
    /// `request` registers its `req_id` so a reply can be correlated, and
    /// that entry is only ever removed by a reply arriving. Registering it
    /// BEFORE awaiting queue capacity means a cancellation in that window
    /// — an axum handler whose client disconnected, a `select!` losing a
    /// race — orphans it in a map nothing sweeps, for the life of the
    /// process. Reserving capacity first is what closes that, and this is
    /// the only test that can tell the two orderings apart.
    #[farhelm_testtrace::test]
    async fn a_request_cancelled_on_a_full_queue_leaks_no_pending_entry() {
        let (client_side, peer_side) = tokio::io::duplex(1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let _peer = peer.await.unwrap();

        saturate_outbound(&client).await;

        let cancelled = timeout(Duration::from_millis(300), client.list_sessions()).await;
        assert!(
            cancelled.is_err(),
            "test premise: the request must still be parked on the full queue when cancelled"
        );
        assert!(
            client.pending.lock().await.map.is_empty(),
            "a request cancelled while waiting for queue capacity left its pending entry \
             behind; it would never be reaped"
        );
    }

    /// Spec: a request whose frame would exceed the protocol's ceiling is
    /// refused as the helm's own invalid request. Nothing reaches the peer,
    /// no pending entry stays behind, and the next request on the same
    /// connection is answered.
    ///
    /// Why: the writer used to be the first to notice the size, and it treats
    /// any write failure as a dead connection. One launch with megabytes of
    /// options then dropped every open terminal on its host.
    #[farhelm_testtrace::test]
    async fn an_oversized_request_is_refused_and_the_connection_carries_on() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            // The first frame after the handshake: had any part of the
            // oversized request been sent, it would not be this listing.
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::ListSessions { req_id } = request else {
                panic!("expected only the listing to arrive, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::SessionList {
                    sealed: false,
                    req_id,
                    sessions: vec![session("still-here")],
                    truncated: false,
                })
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = timeout(
            Duration::from_secs(10),
            client.rename_session(
                "renamed",
                &"x".repeat(farhelm_proto::MAX_FRAME_LEN as usize),
                None,
            ),
        )
        .await
        .expect("the refusal must not wait for the peer")
        .expect_err("a request past the frame ceiling must be refused");
        let refusal = error
            .downcast_ref::<SupervisorError>()
            .expect("an ordinary typed refusal, not a transport failure");
        assert_eq!(refusal.origin(), ErrorOrigin::Helm);
        assert_eq!(refusal.kind(), ErrorKind::InvalidRequest);
        assert_eq!(
            refusal.to_string(),
            "Farhelm didn't send this request because it's too large for the connection to the host"
        );
        assert!(
            client.pending.lock().await.map.is_empty(),
            "a refused request must not leave a reply slot behind"
        );

        let listing = timeout(Duration::from_secs(10), client.list_sessions())
            .await
            .expect("the connection still answers")
            .unwrap();
        assert_eq!(listing.sessions.len(), 1);
        peer.await.unwrap();
    }

    /// An optional listing can expire after enqueue while the peer stays
    /// connected. The expiry releases its reply slot and a late answer must
    /// neither satisfy another waiter nor break the connection.
    #[farhelm_testtrace::test]
    async fn an_expired_description_listing_discards_only_its_late_reply() {
        let (client_side, peer_side) = tokio::io::duplex(1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut reader, mut writer) = peer.await.unwrap();
        tokio::time::pause();
        let budget = Duration::from_secs(2);

        let (optional, expired_id) =
            tokio::join!(client.list_sessions_for_description(budget), async {
                let frame = timeout(Duration::from_secs(5), reader.read_frame())
                    .await
                    .expect("description read dispatched")
                    .unwrap()
                    .unwrap();
                let ControlMsg::ListSessions { req_id } = parse_control(&frame).unwrap() else {
                    panic!("expected the optional listing request");
                };
                assert!(client.pending.lock().await.map.contains_key(&req_id));
                // Timing starts from the observed request, with its reply held back.
                tokio::time::advance(budget).await;
                req_id
            },);
        assert!(optional.is_none());
        assert!(!client.pending.lock().await.map.contains_key(&expired_id));

        let (current, ()) = tokio::join!(
            timeout(Duration::from_secs(5), client.list_sessions()),
            async {
                let frame = timeout(Duration::from_secs(5), reader.read_frame())
                    .await
                    .expect("next read dispatched on the same connection")
                    .unwrap()
                    .unwrap();
                let ControlMsg::ListSessions { req_id } = parse_control(&frame).unwrap() else {
                    panic!("expected a second listing request");
                };
                assert_ne!(req_id, expired_id);
                for (req_id, truncated) in [(expired_id, true), (req_id, false)] {
                    writer
                        .write_control(&ControlMsg::SessionList {
                            req_id,
                            sessions: Vec::new(),
                            truncated,
                            sealed: false,
                        })
                        .await
                        .unwrap();
                }
            },
        );
        assert!(
            !current
                .expect("reply arrived")
                .expect("usable connection")
                .truncated
        );
    }

    /// A terminal whose receiver was dropped must be released UPSTREAM,
    /// not merely forgotten locally.
    ///
    /// The consumer disappearing without detaching is ordinary — a task
    /// cancelled mid-flight, a handler that returned early — and the
    /// supervisor cannot see it. Left registered, the entry keeps routing
    /// frames nowhere while the supervisor holds a control client, an
    /// input client, and a forwarder open for the life of the connection.
    /// Nothing else in this file covers the closed (as opposed to full)
    /// case, and the two need different handling: there is no local notice
    /// to deliver here, because nobody is listening.
    #[farhelm_testtrace::test]
    async fn a_terminal_whose_receiver_was_dropped_is_released_upstream() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();

        let stream = register_terminal(&client, 3, TEST_EVENT_QUEUE).await;
        drop(stream);

        peer_writer
            .write_frame(&Frame::data(3, b"output for nobody".to_vec()))
            .await
            .unwrap();

        let detach = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("no Detach reached the supervisor for a dropped terminal")
            .unwrap()
            .expect("connection closed before the Detach arrived");
        assert!(
            matches!(
                parse_control(&detach).unwrap(),
                ControlMsg::Detach { channel: 3 }
            ),
            "a dropped receiver must release its attachment upstream: {detach:?}"
        );
        assert!(
            !client.terminals.lock().await.contains_key(&3),
            "the dead terminal must also be unregistered locally"
        );
    }

    /// The common case: allocation is a plain monotonic counter starting at
    /// 1 (0 is the control channel). This pins the never-recycle contract's
    /// happy half — each call hands out a new id and advances.
    #[farhelm_testtrace::test]
    fn allocate_channel_hands_out_sequential_ids() {
        let next_channel = AtomicU64::new(1);

        assert_eq!(allocate_channel(&next_channel).unwrap(), 1);
        assert_eq!(allocate_channel(&next_channel).unwrap(), 2);
    }

    /// The never-recycle contract's hard half: once the u32 wire range is
    /// spent, allocation must fail — permanently — rather than wrap back
    /// into ids that may still be referenced by detached-but-uncleaned
    /// callers or in-flight frames. Wrapping here is exactly the
    /// cross-attachment corruption bug this allocator exists to prevent.
    #[farhelm_testtrace::test]
    fn allocate_channel_fails_instead_of_recycling() {
        let next_channel = AtomicU64::new(u64::from(u32::MAX));

        // The last id in the wire range is still valid...
        assert_eq!(allocate_channel(&next_channel).unwrap(), u32::MAX);
        // ...and everything past it errors, on every subsequent call.
        assert!(allocate_channel(&next_channel).is_err());
        assert!(allocate_channel(&next_channel).is_err());
    }

    /// `attach()` must surface exhaustion as a clean error before touching
    /// any shared state or the wire: no Attach frame sent, no terminals
    /// entry leaked. This exercises exhaustion through the real attach path
    /// so a refactor that stops routing allocation through
    /// `allocate_channel` cannot silently reintroduce id reuse while the
    /// unit tests above stay green.
    ///
    /// The three assertions are ordered from cheapest to prove to
    /// strongest, and the last is the one with a prerequisite: proving
    /// nothing was WRITTEN requires closing the connection first, because
    /// only then does the peer's read resolve — to `None` if the attach
    /// was truly silent, or to the stray frame if it was not.
    #[farhelm_testtrace::test]
    async fn attach_fails_cleanly_when_channel_ids_exhausted() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            reader
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let mut peer_reader = peer.await.unwrap();

        client
            .next_channel
            .store(u64::from(u32::MAX) + 1, Ordering::Relaxed);

        let error = timeout(Duration::from_secs(2), client.attach("s", 80, 24))
            .await
            .expect("attach hung on exhausted channel ids")
            .expect_err("attach must fail once channel ids are exhausted");
        assert!(error.to_string().contains("exhausted"));
        assert!(client.terminals.lock().await.is_empty());

        // The failed attach must not have written anything: dropping the
        // client closes the connection, and the peer must see clean EOF
        // with no frames in between.
        drop(client);
        assert!(
            timeout(Duration::from_secs(2), peer_reader.read_frame())
                .await
                .expect("peer read hung")
                .unwrap()
                .is_none()
        );
    }

    /// `SessionRestarted` must resolve its `RestartSession` request through
    /// the demux exactly like every other req_id-bearing reply
    /// (`concurrent_requests_accept_replies_in_reverse_order` above pins the
    /// same mechanism for `SessionList`). PLAN_M3 review batch item 5: this
    /// message was added to `ControlMsg` alongside the reply-classification
    /// match in `run_reader`'s demux, and without that addition a scripted
    /// peer sending `SessionRestarted` would fall into the `other =>
    /// warn!(...)` arm — the pending caller's oneshot would never resolve,
    /// hanging forever, since unlike `Detached` this reply exists to answer
    /// a specific waiting request. Deliberately kept at the demux level
    /// even now that [`SupervisorClient::restart_session`] exists: what it
    /// pins is the reply CLASSIFICATION, which a refactor could break for
    /// this message alone while the public method's own tests stay green.
    #[farhelm_testtrace::test]
    async fn session_restarted_reply_resolves_the_pending_request() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::RestartSession { req_id, .. } = request else {
                panic!("expected RestartSession, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::SessionRestarted {
                    req_id,
                    session: session("restarted"),
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let reply = client
            .request(
                7,
                ControlMsg::RestartSession {
                    expected_agent_instance: None,
                    goal_consent: None,
                    extra_instructions: None,
                    setup_persistent_hooks: Default::default(),
                    named_start: None,
                    req_id: 7,
                    session_id: "restarted".to_string(),
                    bulk: false,
                    stop_if_running: false,
                    with: None,
                    expected_launch: None,
                },
            )
            .await
            .unwrap();
        assert!(matches!(
            reply,
            ControlMsg::SessionRestarted { req_id: 7, session } if session.id == "restarted"
        ));
        peer.await.unwrap();
    }

    /// `TabOpened` must resolve its `OpenTab` request through the demux
    /// exactly like every other req_id-bearing reply
    /// (`session_restarted_reply_resolves_the_pending_request` above pins
    /// the same mechanism for `RestartSession`). PLAN_M4.md item 1 added
    /// this variant to `ControlMsg` without adding it to `dispatch`'s
    /// reply-classification match, so a scripted peer sending it fell
    /// into the `other => warn!(...)` arm — the pending caller's oneshot
    /// would never resolve, hanging `request()` forever.
    #[farhelm_testtrace::test]
    async fn tab_opened_reply_resolves_the_pending_request() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::OpenTab { req_id, .. } = request else {
                panic!("expected OpenTab, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::TabOpened {
                    req_id,
                    tab: farhelm_proto::TabInfo {
                        id: "t1".to_string(),
                        number: None,
                    },
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let reply = client
            .request(
                20,
                ControlMsg::OpenTab {
                    req_id: 20,
                    session_id: "s1".to_string(),
                },
            )
            .await
            .unwrap();
        assert!(matches!(
            reply,
            ControlMsg::TabOpened { req_id: 20, ref tab } if tab.id == "t1"
        ));
        peer.await.unwrap();
    }

    /// `TabClosed`'s sibling case for `CloseTab` — see
    /// `tab_opened_reply_resolves_the_pending_request`'s doc comment for
    /// why this specific miss mattered.
    #[farhelm_testtrace::test]
    async fn tab_closed_reply_resolves_the_pending_request() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CloseTab { req_id, .. } = request else {
                panic!("expected CloseTab, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::TabClosed { req_id })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let reply = client
            .request(
                21,
                ControlMsg::CloseTab {
                    req_id: 21,
                    session_id: "s1".to_string(),
                    tab_id: "t1".to_string(),
                },
            )
            .await
            .unwrap();
        assert!(matches!(reply, ControlMsg::TabClosed { req_id: 21 }));
        peer.await.unwrap();
    }

    /// `UploadStarted`'s sibling case for `BeginUpload` — see
    /// `tab_opened_reply_resolves_the_pending_request`'s doc comment for
    /// why this specific miss mattered.
    #[farhelm_testtrace::test]
    async fn upload_started_reply_resolves_the_pending_request() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::BeginUpload {
                req_id, channel, ..
            } = request
            else {
                panic!("expected BeginUpload, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::UploadStarted { req_id, channel })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let reply = client
            .request(
                22,
                ControlMsg::BeginUpload {
                    req_id: 22,
                    session_id: "s1".to_string(),
                    channel: 4,
                    filename: "a.txt".to_string(),
                    size: 10,
                },
            )
            .await
            .unwrap();
        assert!(matches!(
            reply,
            ControlMsg::UploadStarted {
                req_id: 22,
                channel: 4
            }
        ));
        peer.await.unwrap();
    }

    /// `UploadCommitted`'s sibling case for `CommitUpload` — see
    /// `tab_opened_reply_resolves_the_pending_request`'s doc comment for
    /// why this specific miss mattered.
    #[farhelm_testtrace::test]
    async fn upload_committed_reply_resolves_the_pending_request() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::CommitUpload { req_id, .. } = request else {
                panic!("expected CommitUpload, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::UploadCommitted {
                    req_id,
                    path: "/tmp/a.txt".to_string(),
                })
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let reply = client
            .request(
                23,
                ControlMsg::CommitUpload {
                    req_id: 23,
                    channel: 4,
                },
            )
            .await
            .unwrap();
        assert!(matches!(
            reply,
            ControlMsg::UploadCommitted { req_id: 23, ref path } if path == "/tmp/a.txt"
        ));
        peer.await.unwrap();
    }

    /// `begin_upload` sends the caller's fields verbatim and, on a
    /// successful `UploadStarted`, hands back a guard whose channel is
    /// registered in `uploads` for the rest of the transfer to use — the
    /// register-before-request half of its own doc comment.
    ///
    /// The scripted peer returns its reader/writer instead of letting them
    /// drop at the end of its async block: dropping them here would close
    /// this side of the duplex right after the reply, which can race the
    /// demux loop into observing EOF and calling `fail_all` — clearing
    /// EVERY upload, including the one just registered — before this
    /// test's own assertion runs. Keeping the peer's halves alive (held,
    /// unused, in the joined result) until after the assertion is what
    /// makes the test observe begin_upload's OWN postcondition rather than
    /// an unrelated connection-teardown race.
    #[farhelm_testtrace::test]
    async fn begin_upload_sends_the_declared_fields_and_registers_the_channel() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::BeginUpload {
                req_id,
                session_id,
                channel,
                filename,
                size,
            } = request
            else {
                panic!("expected BeginUpload, got {request:?}");
            };
            assert_eq!(session_id, "s1");
            assert_eq!(filename, "screenshot.png");
            assert_eq!(size, 999);
            writer
                .write_control(&ControlMsg::UploadStarted { req_id, channel })
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let upload = client
            .begin_upload("s1", "screenshot.png", 999)
            .await
            .unwrap();
        assert!(
            client.uploads.lock().await.contains_key(&upload.channel()),
            "a successful begin_upload must leave the channel registered for later calls"
        );
        let _peer = peer.await.unwrap();
    }

    /// `send_upload_chunk` must rechunk a single caller-supplied buffer at
    /// exactly [`UPLOAD_CHUNK_BYTES`], never at whatever size the caller
    /// happened to pass in — the "one big body chunk => multiple
    /// UPLOAD_CHUNK_BYTES frames" contract the helm's HTTP relay depends
    /// on, since an HTTP body stream's own chunk boundaries have nothing
    /// to do with the protocol's frame-size discipline. The content itself
    /// (a byte pattern derived from position) is checked too, not just the
    /// lengths, so a rechunking bug that reordered or duplicated bytes
    /// would also fail this.
    #[farhelm_testtrace::test]
    async fn send_upload_chunk_rechunks_a_single_buffer_at_upload_chunk_bytes() {
        let (client_side, peer_side) = tokio::io::duplex(4 * 1024 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            reader
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let channel = 5;

        // Two full chunks plus a remainder — comfortably inside the
        // credit window, so this test is purely about rechunking, not
        // flow control.
        let remainder = 777usize;
        let total = UPLOAD_CHUNK_BYTES * 2 + remainder;
        let mut upload = register_upload(&client, channel, total as u64).await;
        let bytes: Vec<u8> = (0..total).map(|i| (i % 256) as u8).collect();
        upload.send_upload_chunk(&bytes).await.unwrap();

        let mut peer_reader = peer.await.unwrap();
        let mut reassembled = Vec::new();
        let mut got_lens = Vec::new();
        loop {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("timed out reading a rechunked upload frame")
                .unwrap();
            let Some(frame) = frame else { break };
            assert_eq!(frame.channel, channel);
            assert!(matches!(frame.kind, FrameKind::Data));
            got_lens.push(frame.body.len());
            reassembled.extend_from_slice(&frame.body);
            if reassembled.len() == total {
                break;
            }
        }
        assert_eq!(
            got_lens,
            vec![UPLOAD_CHUNK_BYTES, UPLOAD_CHUNK_BYTES, remainder],
            "rechunking must split at exactly UPLOAD_CHUNK_BYTES regardless of the caller's own \
             buffer size, with only the final piece short"
        );
        assert_eq!(
            reassembled, bytes,
            "rechunked frames must reassemble to exactly the original bytes, in order"
        );
    }

    /// The credit window bounds outstanding (unacknowledged) bytes at
    /// [`UPLOAD_WINDOW_BYTES`] — PLAN_M4.md item 1's flow control for the
    /// upload direction. A sender offered more than the window must stall
    /// after putting exactly the window's worth on the wire, and resume
    /// only once an `UploadAck` extends the credit baseline.
    #[farhelm_testtrace::test]
    async fn send_upload_chunk_stalls_at_the_credit_window_then_progresses_after_an_ack() {
        let (client_side, peer_side) = tokio::io::duplex(16 * 1024 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();
        let channel = 9;

        // UPLOAD_WINDOW_BYTES is an exact multiple of UPLOAD_CHUNK_BYTES
        // (4 MiB / 32 KiB = 128), so "one chunk past the window" lands on
        // a clean chunk boundary and the assertions below need no
        // rounding.
        let total = UPLOAD_WINDOW_BYTES as usize + UPLOAD_CHUNK_BYTES;
        let mut upload = register_upload(&client, channel, total as u64).await;
        let bytes = vec![7u8; total];
        let send = tokio::spawn(async move {
            let result = upload.send_upload_chunk(&bytes).await;
            // The guard is kept alive until the send is observed: dropping
            // it here would abort the very transfer the test is waiting to
            // see finish.
            (result, upload)
        });

        // Drain exactly the window's worth. The sender must not put more
        // than this on the wire before any ack — the property under test.
        let mut received = 0u64;
        while received < UPLOAD_WINDOW_BYTES {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("timed out waiting for the sender's initial window")
                .unwrap()
                .expect("connection closed mid-window");
            received += frame.body.len() as u64;
        }
        assert_eq!(received, UPLOAD_WINDOW_BYTES);

        // Now genuinely stalled: neither another frame nor the send's own
        // completion arrives within a short, generous bound.
        assert!(
            timeout(Duration::from_millis(300), peer_reader.read_frame())
                .await
                .is_err(),
            "the sender put more than UPLOAD_WINDOW_BYTES on the wire before any ack"
        );
        assert!(
            !send.is_finished(),
            "the send must still be parked on credit, not finished"
        );

        // Ack the whole window; credit reopens and the final chunk must
        // now arrive.
        peer_writer
            .write_control(&ControlMsg::UploadAck {
                channel,
                received: UPLOAD_WINDOW_BYTES,
            })
            .await
            .unwrap();

        let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("the final chunk never arrived after the ack")
            .unwrap()
            .expect("connection closed after the ack");
        assert_eq!(frame.body.len(), UPLOAD_CHUNK_BYTES);
        let (result, _upload) = send.await.expect("send task panicked");
        result.expect("send_upload_chunk must succeed once every chunk is delivered");
    }

    /// An `UploadAborted` arriving while a sender is parked waiting for
    /// credit must wake it immediately with the reason, rather than
    /// leaving it waiting for an ack that will now never come.
    #[farhelm_testtrace::test]
    async fn send_upload_chunk_reports_the_reason_when_aborted_while_waiting_for_credit() {
        let (client_side, peer_side) = tokio::io::duplex(16 * 1024 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();
        let channel = 11;

        let total = UPLOAD_WINDOW_BYTES as usize + 10;
        let mut upload = register_upload(&client, channel, total as u64).await;
        let bytes = vec![1u8; total];
        let send = tokio::spawn(async move { upload.send_upload_chunk(&bytes).await });

        let mut received = 0u64;
        while received < UPLOAD_WINDOW_BYTES {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("timed out waiting for the sender's initial window")
                .unwrap()
                .expect("connection closed mid-window");
            received += frame.body.len() as u64;
        }

        const SENTINEL: &str = "SENTINEL-abort-mid-wait";
        peer_writer
            .write_control(&ControlMsg::UploadAborted {
                channel,
                reason: SENTINEL.to_string(),
            })
            .await
            .unwrap();

        let result = timeout(Duration::from_secs(5), send)
            .await
            .expect("send_upload_chunk hung after an UploadAborted arrived")
            .expect("send task panicked");
        assert_eq!(result, Err(SENTINEL.to_string()));
    }

    /// The connection dying while a sender is parked on credit must also
    /// wake it — `fail_all`'s upload half, mirroring how it already wakes
    /// a parked terminal detach. Without this an upload whose supervisor
    /// vanished mid-transfer would hang its HTTP handler forever.
    #[farhelm_testtrace::test]
    async fn a_dead_connection_wakes_a_sender_parked_on_credit() {
        let (client_side, peer_side) = tokio::io::duplex(16 * 1024 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();
        let channel = 13;

        let total = UPLOAD_WINDOW_BYTES as usize + UPLOAD_CHUNK_BYTES;
        let mut upload = register_upload(&client, channel, total as u64).await;
        let bytes = vec![2u8; total];
        let send = tokio::spawn(async move { upload.send_upload_chunk(&bytes).await });

        let mut received = 0u64;
        while received < UPLOAD_WINDOW_BYTES {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("timed out waiting for the sender's initial window")
                .unwrap()
                .expect("connection closed mid-window");
            received += frame.body.len() as u64;
        }

        // Kill the connection instead of acking: shutting down the peer's
        // write half is what the reader-EOF tests elsewhere in this file
        // use to trigger `fail_all` from the demux side.
        peer_writer.shutdown().await.unwrap();

        let result = timeout(Duration::from_secs(5), send)
            .await
            .expect("send_upload_chunk hung after the connection died")
            .expect("send task panicked");
        assert!(
            result.is_err(),
            "a dead connection must fail a sender parked on credit, not hang it forever"
        );
    }

    /// `commit` clears the upload's local bookkeeping whichever way the
    /// supervisor answers — `channel` is spent once a commit has been
    /// ANSWERED, and both answers are terminal by `ControlMsg::
    /// CommitUpload`'s docs — and passes each outcome through unchanged:
    /// the published path on success, the supervisor's own
    /// [`SupervisorError`] (message, kind and supervisor origin) on a refusal, since a size
    /// mismatch has to reach the client as a 400 with the supervisor's
    /// words rather than a locally invented failure.
    ///
    /// Both arms keep the scripted peer's halves ALIVE past the
    /// assertions. Dropping them would close the connection, and
    /// `fail_all` clearing everything would make a leaked entry look
    /// cleaned up — the failure this test exists to catch.
    #[farhelm_testtrace::test]
    async fn commit_upload_passes_the_outcome_through_and_clears_bookkeeping_either_way() {
        const SENTINEL: &str = "SENTINEL-commit-mismatch-4f1b: declared 10 bytes, received 7";
        // (channel, what the peer answers, what the caller must see)
        enum Answer {
            Committed,
            Refused,
        }
        for (channel, answer) in [(6u32, Answer::Committed), (8u32, Answer::Refused)] {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::CommitUpload {
                    req_id,
                    channel: committed,
                } = request
                else {
                    panic!("expected CommitUpload, got {request:?}");
                };
                assert_eq!(committed, channel);
                let reply = match answer {
                    Answer::Committed => ControlMsg::UploadCommitted {
                        req_id,
                        path: "/tmp/pub.png".to_string(),
                    },
                    Answer::Refused => ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal: false,
                        req_id,
                        message: SENTINEL.to_string(),
                        kind: ErrorKind::InvalidRequest,
                    },
                };
                writer.write_control(&reply).await.unwrap();
                (reader, writer)
            });
            let (r, w) = tokio::io::split(client_side);
            let client = SupervisorClient::start(r, w).await.unwrap();
            let upload = register_upload(&client, channel, 10).await;

            match upload.commit().await {
                Ok(path) => assert_eq!(path, "/tmp/pub.png"),
                Err(e) => {
                    assert!(
                        !e.unpublished,
                        "without `UploadAborted` only the refusal's kind says what it means"
                    );
                    let supervisor = e
                        .error
                        .downcast_ref::<SupervisorError>()
                        .expect("a commit refusal must stay a SupervisorError, kind and all");
                    assert_eq!(supervisor.message(), SENTINEL);
                    assert_eq!(supervisor.origin(), ErrorOrigin::SupervisorReply);
                    assert_eq!(supervisor.kind(), ErrorKind::InvalidRequest);
                }
            }
            assert!(
                !client.uploads.lock().await.contains_key(&channel),
                "commit must clear the upload's local bookkeeping on every answered outcome"
            );
            let _peer = peer.await.unwrap();
        }
    }

    /// A commit that finds the connection gone was never sent, and the
    /// supervisor publishes on nothing else, so the user can be told that the
    /// file was not uploaded (R-632BV) instead of "couldn't confirm".
    ///
    /// The upload is registered after the connection closed, because the
    /// closing marks every upload it finds as ended, and an ended upload never
    /// gets as far as sending its commit.
    #[farhelm_testtrace::test]
    async fn a_commit_that_was_never_sent_published_nothing() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let (mut reader, mut writer) = (FrameReader::new(r), FrameWriter::new(w));
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        peer.await.expect("peer task");
        timeout(Duration::from_secs(5), async {
            while !client.pending.lock().await.closed {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the client never noticed its peer was gone");

        let upload = register_upload(&client, 6, 10).await;
        let failure = timeout(Duration::from_secs(5), upload.commit())
            .await
            .expect("a commit on a dead connection must fail fast")
            .expect_err("a dead connection cannot publish");
        assert!(failure.unpublished, "{:#}", failure.error);
        assert!(
            matches!(
                failure.error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::NotSent)
            ),
            "the commit itself must have failed: {:#}",
            failure.error
        );
    }

    /// `UploadGuard::abort` is fire-and-forget like `detach`: the local
    /// entry goes away and an `AbortUpload` reaches the supervisor.
    #[farhelm_testtrace::test]
    async fn abort_upload_sends_the_control_message_and_clears_local_bookkeeping() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            reader
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let mut upload = register_upload(&client, 7, 100).await;

        upload.abort("gave up".to_string()).await;
        assert!(!client.uploads.lock().await.contains_key(&7));

        let mut peer_reader = peer.await.unwrap();
        let frame = timeout(Duration::from_secs(2), peer_reader.read_frame())
            .await
            .expect("no AbortUpload reached the supervisor")
            .unwrap()
            .expect("connection closed before AbortUpload arrived");
        assert!(matches!(
            parse_control(&frame).unwrap(),
            ControlMsg::AbortUpload { channel: 7 }
        ));
    }

    /// A `BeginUpload` the supervisor REFUSES must leave nothing behind —
    /// no `uploads` entry, and the refusal preserved as a
    /// [`SupervisorError`] with its kind and supervisor origin intact.
    ///
    /// The peer is kept ALIVE past the assertions, which is the whole
    /// point of this test existing separately from the route-level
    /// refusal coverage: a peer dropped after replying closes the
    /// connection, and `fail_all` then clears every upload — so a leaked
    /// entry would look cleaned up and the test would pass over the bug.
    ///
    /// No `AbortUpload` may follow either. `UploadStarted`'s docs say a
    /// refused begin created nothing on disk, so aborting would name a
    /// transfer that never existed.
    #[farhelm_testtrace::test]
    async fn begin_upload_refusal_leaves_no_bookkeeping_and_sends_no_abort() {
        const SENTINEL: &str = "SENTINEL-begin-refused-91cd: no such session";

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::BeginUpload { req_id, .. } = request else {
                panic!("expected BeginUpload, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::Error {
                    create_unaccepted: false,
                    lasting_refusal: false,
                    req_id,
                    message: SENTINEL.to_string(),
                    kind: ErrorKind::NotFound,
                })
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = client
            .begin_upload("missing", "x.png", 5)
            .await
            .expect_err("a refused begin must not yield an upload");
        let supervisor = error
            .downcast_ref::<SupervisorError>()
            .expect("a begin refusal must stay a SupervisorError");
        assert_eq!(supervisor.message(), SENTINEL);
        assert_eq!(supervisor.kind(), ErrorKind::NotFound);
        assert_eq!(supervisor.origin(), ErrorOrigin::SupervisorReply);
        assert!(
            client.uploads.lock().await.is_empty(),
            "a refused begin must leave no upload bookkeeping behind"
        );

        let (mut peer_reader, _peer_writer) = peer.await.unwrap();
        assert!(
            timeout(Duration::from_millis(200), peer_reader.read_frame())
                .await
                .is_err(),
            "a refused begin must send nothing further, least of all an AbortUpload for a \
             transfer that was never accepted"
        );
    }

    /// An `UploadStarted` naming a DIFFERENT channel than the one
    /// `BeginUpload` asked for is a protocol error, not a channel
    /// reassignment: `UploadStarted` grants credit for the channel it
    /// names, so streaming onto the requested one would push bytes at a
    /// channel the supervisor never opened while the transfer it did open
    /// sat idle. The begin must fail, send no data, and leave no local
    /// bookkeeping — with an `AbortUpload` released for the channel this
    /// side asked for, since the supervisor did accept SOMETHING.
    #[farhelm_testtrace::test]
    async fn begin_upload_rejects_an_upload_started_for_another_channel() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::BeginUpload {
                req_id, channel, ..
            } = request
            else {
                panic!("expected BeginUpload, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::UploadStarted {
                    req_id,
                    channel: channel + 100,
                })
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();

        let error = client
            .begin_upload("s1", "x.png", 5)
            .await
            .expect_err("a mismatched UploadStarted channel must fail the begin");
        assert!(
            error.to_string().contains("not the requested"),
            "the error must name the mismatch: {error}"
        );
        await_no_uploads(&client).await;

        let (mut peer_reader, _peer_writer) = peer.await.unwrap();
        let frame = timeout(Duration::from_secs(2), peer_reader.read_frame())
            .await
            .expect("no frame followed the mismatched UploadStarted")
            .unwrap()
            .expect("connection closed before the abort arrived");
        assert!(
            matches!(
                parse_control(&frame).unwrap(),
                ControlMsg::AbortUpload { .. }
            ),
            "the only frame after a mismatch must be the abort — never upload data"
        );
    }

    /// Pending admission is retired asynchronously, independently of sending
    /// Abort. Waiting for this entry rather than the whole map preserves the
    /// unrelated request that the cancellation fixture deliberately keeps live.
    async fn await_no_upload_admission(client: &SupervisorClient, req_id: u64) {
        timeout(Duration::from_secs(5), async {
            while client.pending.lock().await.map.contains_key(&req_id) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("cancelled upload admission was never retired");
    }

    /// Admission can end without a reply when the supervisor cancels its
    /// response send. Cleanup must retire only that admission even while its
    /// Abort waits for writer capacity; unrelated and late replies still work.
    #[farhelm_testtrace::test]
    async fn cancelled_upload_admission_retires_only_its_pending_request() {
        use farhelm_proto::{DownloadFileInfo, DownloadFileStatus};
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            AgentPeer { reader, writer }
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let mut peer = peer.await.unwrap();
        let info = DownloadFileInfo {
            path: "/fixture/other.txt".into(),
            size: Some(1),
            status: DownloadFileStatus::Ready,
        };
        for _ in 0..3 {
            let admission = tokio::spawn({
                let client = Arc::clone(&client);
                async move { client.begin_upload("s1", "file.txt", 1).await }
            });
            let ControlMsg::BeginUpload {
                req_id, channel, ..
            } = peer.next_control().await
            else {
                panic!("expected upload admission");
            };
            assert!(client.uploads.lock().await.contains_key(&channel));
            let stat = tokio::spawn({
                let client = Arc::clone(&client);
                async move { client.stat_file("s1", "other.txt").await }
            });
            let ControlMsg::StatFile {
                req_id: stat_id, ..
            } = peer.next_control().await
            else {
                panic!("expected unrelated stat request");
            };
            {
                let pending = client.pending.lock().await;
                assert!(!pending.closed, "peer must stay live");
                assert_eq!(pending.map.len(), 2);
                assert!(pending.map.contains_key(&req_id));
                assert!(pending.map.contains_key(&stat_id));
            }
            // Admission reached the live peer. Reserve all remaining writer
            // capacity so local cleanup cannot depend on Abort being sent.
            let permits = client
                .writer_tx
                .reserve_many(SUPERVISOR_WRITER_QUEUE)
                .await
                .unwrap();
            assert_eq!(client.writer_tx.capacity(), 0);
            assert!(!client.writer_tx.is_closed());
            admission.abort();
            assert!(matches!(admission.await, Err(error) if error.is_cancelled()));
            await_no_upload_admission(&client, req_id).await;
            assert!(!client.uploads.lock().await.contains_key(&channel));
            {
                let pending = client.pending.lock().await;
                assert!(!pending.closed, "disconnect must not supply cleanup");
                assert!(!pending.map.contains_key(&req_id));
                assert_eq!(pending.map.len(), 1);
                assert!(pending.map.contains_key(&stat_id));
            }
            drop(permits);
            assert_eq!(
                peer.next_control().await,
                ControlMsg::AbortUpload { channel }
            );
            peer.writer
                .write_control(&ControlMsg::UploadStarted { req_id, channel })
                .await
                .unwrap();
            peer.writer
                .write_control(&ControlMsg::FileStat {
                    req_id: stat_id,
                    info: info.clone(),
                })
                .await
                .unwrap();
            assert_eq!(
                timeout(Duration::from_secs(5), stat)
                    .await
                    .expect("the live peer must answer stat after the late reply")
                    .unwrap()
                    .unwrap(),
                info
            );
            let pending = client.pending.lock().await;
            assert!(!pending.closed);
            assert!(pending.map.is_empty());
        }
    }

    /// Dropping the future that owns an upload — an HTTP handler cancelled
    /// by a client that reset its connection — must still release the
    /// supervisor's half. This is the failure no explicit branch can
    /// cover: a cancelled future runs none of them, so without ownership
    /// the supervisor holds a temp file and admission capacity until its
    /// own timeout fires.
    ///
    /// Cancelled at the hardest moment, parked on credit with the window
    /// closed, and both halves of the contract are asserted: EXACTLY one
    /// `AbortUpload` (a second would mean two teardown paths fired), and
    /// no local bookkeeping left behind.
    #[farhelm_testtrace::test]
    async fn dropping_an_upload_parked_on_credit_aborts_it_exactly_once() {
        let (client_side, peer_side) = tokio::io::duplex(16 * 1024 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, _peer_writer) = peer.await.unwrap();
        let channel = 21;

        let total = UPLOAD_WINDOW_BYTES as usize + UPLOAD_CHUNK_BYTES;
        let mut upload = register_upload(&client, channel, total as u64).await;
        let bytes = vec![8u8; total];
        let send = tokio::spawn(async move { upload.send_upload_chunk(&bytes).await });

        // Let the whole window reach the wire, so the task is genuinely
        // parked on credit rather than merely started.
        let mut received = 0u64;
        while received < UPLOAD_WINDOW_BYTES {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("timed out waiting for the sender's initial window")
                .unwrap()
                .expect("connection closed mid-window");
            received += frame.body.len() as u64;
        }

        send.abort();
        await_no_uploads(&client).await;

        let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("a cancelled upload never released the supervisor's half")
            .unwrap()
            .expect("connection closed before the abort arrived");
        assert!(matches!(
            parse_control(&frame).unwrap(),
            ControlMsg::AbortUpload { channel: c } if c == channel
        ));
        assert!(
            timeout(Duration::from_millis(200), peer_reader.read_frame())
                .await
                .is_err(),
            "a cancelled upload must abort exactly once"
        );
    }

    /// The same cancellation, one step later: dropped while awaiting the
    /// commit reply. `commit` consumes its guard precisely so this case
    /// behaves — the guard dies with the future, so the supervisor still
    /// hears about it and the local entry is still retired, instead of
    /// both sides waiting on a caller that no longer exists.
    #[farhelm_testtrace::test]
    async fn dropping_an_upload_awaiting_its_commit_reply_aborts_and_retires_it() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, _peer_writer) = peer.await.unwrap();
        let channel = 23;
        let upload = register_upload(&client, channel, 0).await;

        // Never answered: the commit request is left pending on purpose,
        // which is exactly the window this test cancels inside.
        let commit = tokio::spawn(async move { upload.commit().await });
        let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("the commit never reached the supervisor")
            .unwrap()
            .unwrap();
        assert!(matches!(
            parse_control(&frame).unwrap(),
            ControlMsg::CommitUpload { channel: c, .. } if c == channel
        ));

        commit.abort();
        await_no_uploads(&client).await;

        let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("a cancelled commit never released the supervisor's half")
            .unwrap()
            .expect("connection closed before the abort arrived");
        assert!(matches!(
            parse_control(&frame).unwrap(),
            ControlMsg::AbortUpload { channel: c } if c == channel
        ));
    }

    /// A supervisor that keeps the connection open but stops
    /// ACKNOWLEDGING must not park an upload forever: the credit wait has
    /// its own per-hop progress deadline (`UPLOAD_ACK_STALL_TIMEOUT`),
    /// whose expiry aborts the transfer and reports the shared
    /// `UPLOAD_ABORT_REASON_STALLED` string.
    ///
    /// The duplicate ack in the middle is the sharp edge, not decoration:
    /// a receiver repeating its last cumulative count reports NO progress,
    /// so an implementation that rearmed the deadline on any ack — or that
    /// woke the wait for one — would let a peer hold a transfer open
    /// indefinitely. The injected timeout is short so the give-up is
    /// observable, while the writer's own stall bound stays at its
    /// production value so it cannot be what fires.
    #[farhelm_testtrace::test]
    async fn a_supervisor_that_stops_acking_stalls_the_upload_and_aborts_it() {
        let (client_side, peer_side) = tokio::io::duplex(16 * 1024 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start_with_stall_timeouts(
            r,
            w,
            WRITER_STALL_TIMEOUT,
            Duration::from_millis(300),
        )
        .await
        .unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();
        let channel = 25;

        let total = UPLOAD_WINDOW_BYTES as usize + UPLOAD_CHUNK_BYTES;
        let mut upload = register_upload(&client, channel, total as u64).await;
        let bytes = vec![6u8; total];
        let send = tokio::spawn(async move { upload.send_upload_chunk(&bytes).await });

        let mut received = 0u64;
        while received < UPLOAD_WINDOW_BYTES {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("timed out waiting for the sender's initial window")
                .unwrap()
                .expect("connection closed mid-window");
            received += frame.body.len() as u64;
        }

        // A cumulative count of zero: perfectly valid, and by definition
        // no progress. These keep coming for far longer than the deadline
        // — an implementation that rearmed on any ack, rather than only
        // on an advancing one, would therefore never give up at all and
        // fail this test by timing out rather than by asserting.
        let acker = tokio::spawn(async move {
            loop {
                if peer_writer
                    .write_control(&ControlMsg::UploadAck {
                        channel,
                        received: 0,
                    })
                    .await
                    .is_err()
                {
                    return;
                }
                // sleep-ok: pace non-advancing acknowledgements intended to overlap the sender's stall deadline.
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        });

        let result = timeout(Duration::from_secs(5), send)
            .await
            .expect("the sender never gave up on a peer that stopped acking")
            .expect("send task panicked");
        assert_eq!(
            result,
            Err(farhelm_proto::UPLOAD_ABORT_REASON_STALLED.to_string())
        );

        let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("a stalled upload never released the supervisor's half")
            .unwrap()
            .expect("connection closed before the abort arrived");
        assert!(matches!(
            parse_control(&frame).unwrap(),
            ControlMsg::AbortUpload { channel: c } if c == channel
        ));
        acker.abort();
    }

    /// `UploadAck`'s validity rules are the protocol's, and a violation
    /// aborts the transfer rather than being clamped away: an ack that
    /// regresses, one past the bytes actually sent, or one past the
    /// declared size all mean the peer is not describing this transfer.
    /// Silently tolerating any of them would hand out credit that was
    /// never earned — the sender's only defence against a receiver
    /// claiming progress it did not make.
    ///
    /// The `u64::MAX` case additionally pins the arithmetic: the window
    /// comparison must not be reachable with a value that would overflow
    /// it, which is why the check is subtractive rather than
    /// `received + UPLOAD_WINDOW_BYTES`.
    #[farhelm_testtrace::test]
    async fn an_invalid_upload_ack_aborts_the_transfer() {
        // (label, declared size, the ack the peer sends after 1 KiB was sent)
        let cases: [(&str, u64, u64); 4] = [
            ("regressing", 4096, 0),
            ("ahead of sent", 4096, 2048),
            ("ahead of declared", 4096, 8192),
            ("near u64::MAX", u64::MAX, u64::MAX),
        ];
        for (label, declared, bad_ack) in cases {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                (reader, writer)
            });
            let (r, w) = tokio::io::split(client_side);
            let client = SupervisorClient::start(r, w).await.unwrap();
            let (mut peer_reader, mut peer_writer) = peer.await.unwrap();
            let channel = 31;
            let mut upload = register_upload(&client, channel, declared).await;

            // 1 KiB sent, then acked in full — so the regressing case has
            // something to regress FROM and the others have a sent
            // frontier to exceed.
            upload.send_upload_chunk(&vec![1u8; 1024]).await.unwrap();
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            assert_eq!(frame.body.len(), 1024, "{label}");
            peer_writer
                .write_control(&ControlMsg::UploadAck {
                    channel,
                    received: 1024,
                })
                .await
                .unwrap();

            peer_writer
                .write_control(&ControlMsg::UploadAck {
                    channel,
                    received: bad_ack,
                })
                .await
                .unwrap();

            let ended = timeout(Duration::from_secs(5), upload.ended())
                .await
                .unwrap_or_else(|_| panic!("an invalid ack ({label}) did not end the transfer"));
            assert!(
                ended.contains("acknowledged") || ended.contains("regressed"),
                "the recorded reason must name the ack violation ({label}): {ended}"
            );
            assert_eq!(
                upload.send_upload_chunk(&[9u8; 8]).await,
                Err(ended),
                "a transfer aborted for a protocol violation must not keep sending ({label})"
            );

            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .unwrap_or_else(|_| panic!("no abort followed an invalid ack ({label})"))
                .unwrap()
                .unwrap();
            assert!(
                matches!(
                    parse_control(&frame).unwrap(),
                    ControlMsg::AbortUpload { channel: c } if c == channel
                ),
                "an invalid ack ({label}) must abort the transfer",
            );
        }
    }

    /// An `UploadAborted` that arrives while NOBODY is watching must still
    /// be reported verbatim later.
    ///
    /// This is the normal case, not an exotic one: the relay spends most
    /// of a transfer awaiting its next HTTP body chunk, with no credit
    /// wait subscribed at all. An implementation that dropped the upload's
    /// entry when the abort landed would answer the next send with a
    /// generic "no longer active" and lose the supervisor's actual reason
    /// — the one thing the user needed to see.
    #[farhelm_testtrace::test]
    async fn an_abort_arriving_between_sends_is_retained_for_the_next_one() {
        const SENTINEL: &str = "SENTINEL-abort-between-sends: disk full";

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, mut peer_writer) = peer.await.unwrap();
        let channel = 33;
        let mut upload = register_upload(&client, channel, 4096).await;

        upload.send_upload_chunk(&[1u8; 512]).await.unwrap();
        timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .unwrap()
            .unwrap()
            .unwrap();

        peer_writer
            .write_control(&ControlMsg::UploadAborted {
                channel,
                reason: SENTINEL.to_string(),
            })
            .await
            .unwrap();
        // Observed through `ended()` first, which is how the relay learns
        // of an abort while parked on its body stream.
        let reason = timeout(Duration::from_secs(5), upload.ended())
            .await
            .expect("the abort was never observable");
        assert_eq!(reason, SENTINEL);

        assert_eq!(
            upload.send_upload_chunk(&[2u8; 512]).await,
            Err(SENTINEL.to_string()),
            "a send after an abort must report the supervisor's reason, not a generic failure"
        );
    }

    /// The same retention, at the other end of the transfer: an abort that
    /// lands just before `commit` must surface as the abort's reason, not
    /// as whatever correlated error the commit would collect for a channel
    /// the supervisor has already torn down. The user needs the cause
    /// ("disk full"), not the symptom ("commit failed").
    #[farhelm_testtrace::test]
    async fn an_abort_just_before_commit_surfaces_its_reason() {
        const SENTINEL: &str = "SENTINEL-abort-before-commit: session deleted mid-transfer";

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (peer_reader, mut peer_writer) = peer.await.unwrap();
        let channel = 35;
        let mut upload = register_upload(&client, channel, 0).await;

        peer_writer
            .write_control(&ControlMsg::UploadAborted {
                channel,
                reason: SENTINEL.to_string(),
            })
            .await
            .unwrap();
        timeout(Duration::from_secs(5), upload.ended())
            .await
            .expect("the abort was never observable");

        let failure = upload
            .commit()
            .await
            .expect_err("committing an aborted transfer must fail");
        assert!(failure.unpublished, "no commit was sent");
        let supervisor = failure
            .error
            .downcast_ref::<SupervisorError>()
            .expect("an abort must reach the caller as a mappable SupervisorError");
        assert_eq!(supervisor.message(), SENTINEL);
        assert_eq!(supervisor.origin(), ErrorOrigin::Helm);
        let _peer = (peer_reader, peer_writer);
    }

    /// A bulk upload must not push latency-sensitive traffic to the back
    /// of the shared writer queue.
    ///
    /// `UPLOAD_CHUNK_BYTES`'s docs are explicit that the credit window
    /// alone does not deliver this: a sender obeying only the window may
    /// hand the writer a whole 4 MiB — 128 frames — and everything
    /// enqueued afterwards waits behind all of it. With the enqueue
    /// allowance in place, a control frame sent DURING an upload burst
    /// finds at most [`UPLOAD_ENQUEUE_FRAMES`] of bulk data ahead of it.
    ///
    /// The peer is deliberately slow: a small duplex buffer parks the
    /// writer, which is what lets the queue fill at all. Reading one frame
    /// first proves the burst is genuinely underway before the control
    /// frame is sent, so the measured position is contention and not a
    /// race with a transfer that had not started.
    #[farhelm_testtrace::test]
    async fn a_control_frame_does_not_queue_behind_a_whole_upload_burst() {
        let (client_side, peer_side) = tokio::io::duplex(16 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            (reader, writer)
        });
        let (r, w) = tokio::io::split(client_side);
        let client = SupervisorClient::start(r, w).await.unwrap();
        let (mut peer_reader, _peer_writer) = peer.await.unwrap();
        let channel = 41;

        // A full window's worth: enough to fill the writer queue with bulk
        // frames if nothing bounded how many may be enqueued at once.
        let total = UPLOAD_WINDOW_BYTES as usize;
        let mut upload = register_upload(&client, channel, total as u64).await;
        let bytes = vec![4u8; total];
        let send = tokio::spawn(async move { upload.send_upload_chunk(&bytes).await });

        let first = timeout(Duration::from_secs(5), peer_reader.read_frame())
            .await
            .expect("the upload burst never started")
            .unwrap()
            .unwrap();
        assert!(matches!(first.kind, FrameKind::Data));

        timeout(Duration::from_secs(5), client.pause_output(7))
            .await
            .expect("a control frame could not even be enqueued during an upload burst");

        let mut bulk_ahead = 0usize;
        loop {
            let frame = timeout(Duration::from_secs(5), peer_reader.read_frame())
                .await
                .expect("the control frame never arrived")
                .unwrap()
                .expect("connection closed before the control frame arrived");
            if matches!(frame.kind, FrameKind::Control) {
                break;
            }
            bulk_ahead += 1;
        }
        // Two ceilings, deliberately. The first says the allowance was
        // honored; the second is an absolute number the allowance cannot
        // move, so raising `UPLOAD_ENQUEUE_FRAMES` to something that no
        // longer protects interactive traffic fails this test instead of
        // relaxing it along with the constant.
        let window_frames = (UPLOAD_WINDOW_BYTES as usize) / UPLOAD_CHUNK_BYTES;
        assert!(
            bulk_ahead <= UPLOAD_ENQUEUE_FRAMES + 2 && bulk_ahead < window_frames / 2,
            "a control frame waited behind {bulk_ahead} upload frames; the enqueue allowance is \
             {UPLOAD_ENQUEUE_FRAMES}, and with no bound at all a whole {window_frames}-frame \
             window sits ahead of it"
        );
        send.abort();
    }

    // ---------------------------------------------------------------
    // Agent upcalls: the one request that travels UP this connection.
    // ---------------------------------------------------------------

    /// A helm-side handler the test drives step by step: it announces every
    /// call on `entered` and then waits for a permit before answering.
    ///
    /// Both halves are needed to test the demultiplexer's behavior at all.
    /// The announcement is what lets a test know an upcall is genuinely
    /// IN the handler rather than still in flight, and the gate is what
    /// keeps it there while the test does something else on the same
    /// connection.
    struct GatedHandler {
        entered: mpsc::Sender<()>,
        gate: Arc<Semaphore>,
        reply: farhelm_proto::AgentReply,
    }

    impl GatedHandler {
        /// A handler parked until the test releases it, one call per
        /// [`Self::release`].
        fn parked() -> (Arc<GatedHandler>, mpsc::Receiver<()>, Arc<Semaphore>) {
            let (entered, calls) = mpsc::channel(8);
            let gate = Arc::new(Semaphore::new(0));
            (
                Arc::new(GatedHandler {
                    entered,
                    gate: Arc::clone(&gate),
                    reply: farhelm_proto::AgentReply::Hosts {
                        caller_host_id: "host-local".to_string(),
                        hosts: Vec::new(),
                        complete: true,
                    },
                }),
                calls,
                gate,
            )
        }

        /// A handler that answers immediately with `reply`.
        fn answering(reply: farhelm_proto::AgentReply) -> Arc<GatedHandler> {
            let (entered, _calls) = mpsc::channel(8);
            Arc::new(GatedHandler {
                entered,
                gate: Arc::new(Semaphore::new(Semaphore::MAX_PERMITS)),
                reply,
            })
        }
    }

    #[async_trait::async_trait]
    impl crate::agent_requests::AgentRequestHandler for GatedHandler {
        async fn handle(
            &self,
            origin: crate::agent_requests::AgentOrigin<'_>,
            _session_id: &str,
            _verb: farhelm_proto::AgentVerb,
        ) -> farhelm_proto::AgentOutcome {
            // A relay that drops either field can misattribute a card
            // even when the asking session and connection are correct.
            assert_eq!(origin.agent_instance, Some("second"));
            assert_eq!(origin.generation, 7);
            let _ = self.entered.send(()).await;
            let _permit = self.gate.acquire().await.expect("the gate is never closed");
            farhelm_proto::AgentOutcome::Ok {
                reply: self.reply.clone(),
            }
        }
    }

    /// The supervisor's end of a connection, with the hello already
    /// exchanged — frames written and read by hand, which is what these
    /// tests need: the shapes involved travel UP the connection, so there
    /// is no client method that sends them.
    struct AgentPeer {
        reader: FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        writer: FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
    }

    impl AgentPeer {
        async fn ask(&mut self, req_id: u64, verb: farhelm_proto::AgentVerb) {
            self.writer
                .write_control(&ControlMsg::AgentRequest {
                    agent_instance: Some("second".into()),
                    generation: 7,
                    req_id,
                    session_id: "s1".to_string(),
                    request: verb,
                })
                .await
                .expect("send the agent request");
        }

        /// The next control message, with a deadline so a regression that
        /// answers nothing fails instead of hanging the suite.
        async fn next_control(&mut self) -> ControlMsg {
            let frame = timeout(Duration::from_secs(5), self.reader.read_frame())
                .await
                .expect("the helm sent nothing")
                .expect("read a frame")
                .expect("the helm closed instead of answering");
            parse_control(&frame).expect("decode the helm's frame")
        }

        /// The outcome of the next message, insisting it is the response to
        /// `req_id`.
        async fn outcome(&mut self, req_id: u64) -> farhelm_proto::AgentOutcome {
            match self.next_control().await {
                ControlMsg::AgentResponse {
                    req_id: got,
                    outcome,
                } if got == req_id => outcome,
                other => panic!("expected an AgentResponse for {req_id}, got {other:?}"),
            }
        }
    }

    /// A connection wired for agent upcalls against `slot`, with the peer
    /// handed back so the test can play the supervisor.
    ///
    /// The peer's handshake runs in its own task because the client's
    /// constructor performs the other half of the same exchange and neither
    /// completes without the other.
    async fn agent_connection(
        slot: crate::agent_requests::AgentRequestSlot,
    ) -> (Arc<SupervisorClient>, AgentPeer) {
        agent_connection_buffered(slot, 1 << 20).await
    }

    /// [`agent_connection`] with an explicit transport buffer.
    ///
    /// A SMALL buffer is a fixture in its own right: it makes the writer
    /// task block partway through one frame as soon as the peer stops
    /// reading, which is the only way to hold answers in the writer's hands
    /// and in its queue long enough to observe what an admission slot
    /// covers. The generous default is what every other test wants, since
    /// nothing else here is about backpressure.
    ///
    /// It must still comfortably exceed a HELLO, in both directions: the
    /// two sides of the handshake each write before either reads, so a
    /// buffer too small to hold one hello deadlocks the connection before
    /// the test starts.
    async fn agent_connection_buffered(
        slot: crate::agent_requests::AgentRequestSlot,
        buffer: usize,
    ) -> (Arc<SupervisorClient>, AgentPeer) {
        let (client_side, peer_side) = tokio::io::duplex(buffer);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("peer handshake");
            AgentPeer { reader, writer }
        });
        let (r, w) = tokio::io::split(client_side);
        let helm = HelmHello {
            identity: farhelm_proto::HelmIdentity {
                id: "a".repeat(64),
                tag: "ab12".into(),
            },
            answers_agent_requests: true,
            expected_host_identity: None,
            take_over: None,
        };
        let client = SupervisorClient::start_for_host(r, w, slot, 1, helm)
            .await
            .expect("client handshake");
        (client, peer.await.expect("peer task"))
    }

    /// Dropping the last client must close even while an upcall cannot answer.
    ///
    /// The answer owner holds a writer sender while it awaits the handler.
    /// Unlike a busy terminal connection, this peer sends no later frames that
    /// could incidentally make the demultiplexer notice the client is gone.
    /// Closing must therefore follow ownership, not depend on more traffic.
    #[farhelm_testtrace::test]
    async fn dropping_the_last_client_with_a_pending_upcall_closes_the_transport() {
        let (handler, mut entered, _gate) = GatedHandler::parked();
        let handler_lifetime = Arc::downgrade(&handler);
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::from(
            handler as Arc<dyn crate::agent_requests::AgentRequestHandler>,
        ));
        let (client, mut peer) = agent_connection(slot).await;
        peer.ask(1, farhelm_proto::AgentVerb::Hosts {}).await;
        timeout(Duration::from_secs(2), entered.recv())
            .await
            .expect("the upcall handler did not start")
            .expect("the handler announcement channel closed");

        drop(client);

        assert!(
            timeout(Duration::from_secs(2), peer.reader.read_frame())
                .await
                .expect("a pending upcall kept the dropped client's transport open")
                .expect("read after dropping the client")
                .is_none()
        );
        timeout(Duration::from_secs(2), async {
            while handler_lifetime.strong_count() != 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("dropping the client left its unanswered handler running");
    }

    /// A connection that reaches "live" before the helm's `AppState` exists
    /// must refuse with "still starting up" and then start answering once
    /// the SAME slot is filled — without reconnecting.
    ///
    /// This is the whole reason the handler is a shared `OnceLock` read per
    /// request rather than a value captured at connection time. Production
    /// starts the connection manager before `AppState`, so a connection CAN
    /// become live while the slot is empty; an implementation that captured
    /// the empty state once would answer "not ready" for the rest of that
    /// connection's life, and every existing test that fills the slot first
    /// would still pass.
    #[farhelm_testtrace::test]
    async fn an_empty_handler_slot_refuses_and_then_answers_once_filled() {
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::new());
        let (_client, mut peer) = agent_connection(Arc::clone(&slot)).await;

        peer.ask(1, farhelm_proto::AgentVerb::Hosts {}).await;
        match peer.outcome(1).await {
            farhelm_proto::AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, farhelm_proto::ErrorKind::Unavailable);
                assert!(
                    message.contains("starting up"),
                    "the refusal must name the transient cause, got: {message}"
                );
            }
            other => panic!("an empty slot must refuse, got {other:?}"),
        }

        // The SAME slot, on the SAME connection: no reconnect happens here.
        slot.set(GatedHandler::answering(farhelm_proto::AgentReply::Hosts {
            caller_host_id: "host-local".to_string(),
            hosts: vec![farhelm_proto::AgentHost {
                id: "host-local".to_string(),
                name: "this machine".to_string(),
                kind: "local".to_string(),
                state: "connected".to_string(),
                current: true,
                tailscale: false,
            }],
            complete: true,
        }))
        .ok()
        .expect("a fresh slot is empty");

        peer.ask(2, farhelm_proto::AgentVerb::Hosts {}).await;
        match peer.outcome(2).await {
            farhelm_proto::AgentOutcome::Ok {
                reply: farhelm_proto::AgentReply::Hosts { hosts, .. },
            } => assert_eq!(hosts.len(), 1),
            other => panic!("a filled slot must answer, got {other:?}"),
        }
    }

    /// A handler that records whether it was ever entered and answers
    /// immediately.
    ///
    /// The flag is the whole fixture: the cancellation-boundary tests are
    /// about work that must NOT begin, and "the handler was never called" is
    /// the only observation that distinguishes an aborted task from one that
    /// ran and had its answer discarded.
    struct RecordingHandler {
        entered: Arc<AtomicBool>,
    }

    #[async_trait::async_trait]
    impl crate::agent_requests::AgentRequestHandler for RecordingHandler {
        async fn handle(
            &self,
            _origin: crate::agent_requests::AgentOrigin<'_>,
            _session_id: &str,
            _verb: farhelm_proto::AgentVerb,
        ) -> farhelm_proto::AgentOutcome {
            self.entered.store(true, Ordering::SeqCst);
            farhelm_proto::AgentOutcome::Ok {
                reply: farhelm_proto::AgentReply::Stopped {},
            }
        }
    }

    /// Spec: an answer whose connection is retired between spawning its work
    /// task and registering it never runs the handler at all.
    ///
    /// The interval is real and used to be unowned. A spawned task starts
    /// when the runtime says so, so on a multithreaded runtime the work
    /// could begin — and `abort_agent_tasks` could drain an empty list and
    /// return — before the abort handle was stored. The handle then landed
    /// in a torn-down connection's list, and the escaped task kept walking
    /// the database for a peer nobody would accept an answer from; worse,
    /// a mutation could START routing a `stop` to its target on the
    /// authority of a connection the manager had already withdrawn. (A
    /// mutation that started BEFORE the withdrawal is a different case and
    /// runs on; see
    /// `a_started_mutation_finishes_after_its_connection_is_retired`.) The
    /// start gate is what makes "nothing starts after retirement" structural
    /// rather than a statement about scheduling luck.
    ///
    /// The seam fires precisely between the spawn and the registration,
    /// which is the only place the race was ever reachable from; a refactor
    /// that reorders those two must move the seam with it or this test stops
    /// pinning anything. Both kinds of verb are driven because each pins a
    /// different half: `Stop`, because a mutation escaping the boundary is
    /// the consequential case, and `Hosts`, because only a read-only answer
    /// is ever registered for abort, so only it can show that nothing was
    /// registered after the drain.
    #[farhelm_testtrace::test]
    async fn an_answer_spawned_into_a_retirement_never_runs() {
        an_answer_spawned_into_a_retirement(farhelm_proto::AgentVerb::Stop { session_id: None })
            .await;
        an_answer_spawned_into_a_retirement(farhelm_proto::AgentVerb::Hosts {}).await;
    }

    /// One connection, retired by the spawn seam while answering `verb`;
    /// asserts the handler never ran, nothing was registered, and the peer
    /// saw the connection end without an answer.
    async fn an_answer_spawned_into_a_retirement(verb: farhelm_proto::AgentVerb) {
        let entered = Arc::new(AtomicBool::new(false));
        let slot: crate::agent_requests::AgentRequestSlot =
            Arc::new(std::sync::OnceLock::from(Arc::new(RecordingHandler {
                entered: Arc::clone(&entered),
            })
                as Arc<dyn crate::agent_requests::AgentRequestHandler>));
        let (client, mut peer) = agent_connection(slot).await;

        // A `Weak`, so the seam cannot keep the client alive past the test.
        let retiring = Arc::downgrade(&client);
        *client
            .agent_spawn_seam
            .lock()
            .expect("agent spawn seam poisoned") = Some(Box::new(move || {
            if let Some(client) = retiring.upgrade() {
                client.retire();
            }
        }));

        peer.ask(1, verb.clone()).await;
        timeout(Duration::from_secs(5), client.closed())
            .await
            .expect("the seam's retirement never took effect");

        assert!(
            !entered.load(Ordering::SeqCst),
            "the handler ran for a connection that had already been retired: {verb:?}"
        );
        assert!(
            client
                .agent_tasks
                .lock()
                .expect("agent task list poisoned")
                .handles
                .is_empty(),
            "a retired connection must register nothing after its drain: {verb:?}"
        );
        // Silence is the contract for a cancelled answer (see
        // `spawn_agent_answer`), so the peer sees the connection end rather
        // than an `AgentResponse`.
        let ending = timeout(Duration::from_secs(5), peer.reader.read_frame())
            .await
            .expect("the connection neither answered nor closed")
            .expect("read the connection's ending");
        assert!(
            ending.is_none(),
            "a cancelled answer must send nothing: {:?}",
            ending.map(|frame| parse_control(&frame))
        );
    }

    /// A handler that parks inside the call, as a mutation awaiting its
    /// target host would, and announces when it has run to the end.
    ///
    /// `finished` is sent on only past the park point, so an abort while
    /// parked means it never arrives; that is what lets a test tell "the work
    /// was stopped" from "the work finished but its answer had nowhere to
    /// go".
    struct ParkedMutation {
        entered: mpsc::Sender<()>,
        release: Arc<Semaphore>,
        finished: mpsc::Sender<()>,
    }

    #[async_trait::async_trait]
    impl crate::agent_requests::AgentRequestHandler for ParkedMutation {
        async fn handle(
            &self,
            _origin: crate::agent_requests::AgentOrigin<'_>,
            _session_id: &str,
            _verb: farhelm_proto::AgentVerb,
        ) -> farhelm_proto::AgentOutcome {
            let _ = self.entered.send(()).await;
            let _permit = self
                .release
                .acquire()
                .await
                .expect("the gate is never closed");
            let _ = self.finished.send(()).await;
            farhelm_proto::AgentOutcome::Ok {
                reply: farhelm_proto::AgentReply::Stopped {},
            }
        }
    }

    /// Spec: a mutating agent request that has started runs to completion
    /// even when the connection it arrived on is retired midway; only its
    /// answer is lost.
    ///
    /// R-S6GA7: the helm owns an action it
    /// accepted, and the asking connection's handler only waits for the result.
    /// A create, clone, rename, stop or restart is several steps across the
    /// database and a TARGET host, so cancelling it when the asking
    /// supervisor's connection is withdrawn (an ordinary reconnect, retarget or
    /// adoption) used to leave it half done — a launched session missing from
    /// the list until the next refresh, say. Retirement is the teardown this
    /// pins because it is the one the manager triggers on its own; the
    /// connection dying (`fail_all`) and the last handle dropping go through
    /// the same abort list.
    ///
    /// The ending is checked before the handler is released, so the answer
    /// cannot race onto the wire: the peer must see the connection end, and
    /// only then does the parked work get to finish.
    #[farhelm_testtrace::test]
    async fn a_started_mutation_finishes_after_its_connection_is_retired() {
        let (entered, mut calls) = mpsc::channel(8);
        let release = Arc::new(Semaphore::new(0));
        let (finished, mut completions) = mpsc::channel(8);
        let slot: crate::agent_requests::AgentRequestSlot =
            Arc::new(std::sync::OnceLock::from(Arc::new(ParkedMutation {
                entered,
                release: Arc::clone(&release),
                finished,
            })
                as Arc<dyn crate::agent_requests::AgentRequestHandler>));
        let (client, mut peer) = agent_connection(slot).await;

        peer.ask(1, farhelm_proto::AgentVerb::Stop { session_id: None })
            .await;
        timeout(Duration::from_secs(5), calls.recv())
            .await
            .expect("the mutation's handler did not start")
            .expect("the handler announcement channel closed");

        client.retire();
        let ending = timeout(Duration::from_secs(5), peer.reader.read_frame())
            .await
            .expect("the retired connection stayed open")
            .expect("read the connection's ending");
        assert!(
            ending.is_none(),
            "the retired connection must end, not answer: {:?}",
            ending.map(|frame| parse_control(&frame))
        );

        release.add_permits(1);
        timeout(Duration::from_secs(5), completions.recv())
            .await
            .expect("retiring the connection stopped a mutation that had already started")
            .expect("the completion channel closed");
    }

    /// A handler whose ENTRY check would pass but whose EXIT check always
    /// says the connection is no longer current — the exact shape
    /// `spawn_agent_answer`'s second `origin_is_live` call exists to catch,
    /// isolated from any real retarget/adoption race so it can be produced
    /// on demand.
    struct StaleExitHandler {
        reply: farhelm_proto::AgentReply,
    }

    #[async_trait::async_trait]
    impl crate::agent_requests::AgentRequestHandler for StaleExitHandler {
        async fn handle(
            &self,
            _origin: crate::agent_requests::AgentOrigin<'_>,
            _session_id: &str,
            _verb: farhelm_proto::AgentVerb,
        ) -> farhelm_proto::AgentOutcome {
            farhelm_proto::AgentOutcome::Ok {
                reply: self.reply.clone(),
            }
        }

        fn origin_is_live(&self, _origin: crate::agent_requests::AgentOrigin<'_>) -> bool {
            false
        }
    }

    /// Spec: a completed READ-ONLY listing whose origin has gone stale by
    /// the time the answer is ready is downgraded to `Unavailable` — the
    /// exit re-check `spawn_agent_answer`'s docs describe, still armed for
    /// the two verbs it protects.
    ///
    /// This is the control for
    /// [`a_stale_origin_does_not_downgrade_a_completed_mutation`]: without
    /// it, a mutating verb skipping the check would be indistinguishable
    /// from BOTH verb classes never being checked at all.
    #[farhelm_testtrace::test]
    async fn a_stale_origin_downgrades_a_completed_listing_to_unavailable() {
        let handler = Arc::new(StaleExitHandler {
            reply: farhelm_proto::AgentReply::Hosts {
                caller_host_id: "host-local".to_string(),
                hosts: Vec::new(),
                complete: true,
            },
        });
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::from(
            handler as Arc<dyn crate::agent_requests::AgentRequestHandler>,
        ));
        let (_client, mut peer) = agent_connection(slot).await;

        peer.ask(1, farhelm_proto::AgentVerb::Hosts {}).await;
        match peer.outcome(1).await {
            farhelm_proto::AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, farhelm_proto::ErrorKind::Unavailable);
                assert!(
                    message.contains("replaced"),
                    "the refusal must name the cause, got: {message}"
                );
            }
            other => panic!("a stale-origin listing must be downgraded, got {other:?}"),
        }
    }

    /// The asking session is s1. Replace must name a different session even when
    /// the stand-in handler skips target validation.
    fn replace_request() -> farhelm_proto::AgentVerb {
        farhelm_proto::AgentVerb::Replace {
            session_id: Some("00000000-0000-4000-8000-000000000001:s2".into()),
            stop_if_running: false,
            templates: vec![],
            edits: Default::default(),
        }
    }

    /// A lost Replace answer needs the same advice whether the handler died
    /// or its answer didn't fit. Checking only the original could miss a new
    /// session already running in its folder.
    #[farhelm_testtrace::test]
    async fn lost_replace_answers_warn_about_a_second_session() {
        use farhelm_proto::{AGENT_REPLACE_UNKNOWN_REMEDY, AgentOutcome, AgentReply, ErrorKind};

        let assert_unknown = |outcome| match outcome {
            AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, ErrorKind::Timeout);
                assert!(message.contains(AGENT_REPLACE_UNKNOWN_REMEDY), "{message}");
            }
            AgentOutcome::Ok { .. } => panic!("expected a lost reply"),
        };
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::from(
            Arc::new(PanickingHandler) as Arc<dyn crate::agent_requests::AgentRequestHandler>,
        ));
        let (_client, mut peer) = agent_connection(slot).await;
        peer.ask(1, replace_request()).await;
        assert_unknown(peer.outcome(1).await);

        // The two pieces of a success can each fit separately even though
        // we can't send both. A timeout can instead be too long on its own.
        let large = "x".repeat(farhelm_proto::MAX_FRAME_LEN as usize / 2);
        let mut session = mutation_session("new");
        session.cwd = large.clone();
        for outcome in [
            AgentOutcome::Ok {
                reply: AgentReply::Replaced {
                    session,
                    outcome: farhelm_proto::SessionDeleteOutcome {
                        notice: Some(large.clone()),
                        ..Default::default()
                    },
                },
            },
            AgentOutcome::Err {
                kind: ErrorKind::Timeout,
                message: large.repeat(2),
            },
        ] {
            let frame =
                agent_response_frame(2, outcome, replace_request().mutation_unknown_remedy());
            assert!(!frame.exceeds_max_len());
            let ControlMsg::AgentResponse { outcome, .. } = parse_control(&frame).unwrap() else {
                panic!("expected an agent response");
            };
            assert_unknown(outcome);
        }
    }

    /// Give each mutation reply a distinct session so a dropped or substituted ID is visible.
    fn mutation_session(id: &str) -> farhelm_proto::AgentSession {
        farhelm_proto::AgentSession {
            agent_instance: None,
            id: id.to_string(),
            host_id: "1".to_string(),
            host: Some("this machine".to_string()),
            title: "t".to_string(),
            cwd: "/w".to_string(),
            agent: "claude".to_string(),
            launch: None,
            status: "running".to_string(),
            current: false,
            restart_offer: Default::default(),
            stale: false,
        }
    }

    /// Spec: a completed MUTATING verb is reported EXACTLY as the handler
    /// returned it even when the origin has gone stale by the time the
    /// answer is ready.
    ///
    /// This is the regression test for the bug fixed alongside it: before
    /// the fix, `spawn_agent_answer` downgraded ANY `Ok` outcome whose
    /// origin had gone stale to `Unavailable` — a kind callers read as
    /// "never happened, safe to retry". A completed stop, rename, or restart
    /// could therefore be reported as though it had not happened, inviting
    /// a retry that re-applies an action already taken.
    ///
    /// Each verb depends on its own classification in
    /// [`farhelm_proto::AgentVerb::is_mutating`]. Include Create, Clone and
    /// Replace, since those are the costliest cases to get wrong.
    /// Downgrading a completed create to `Unavailable` tells the caller no
    /// session was made while one is already running on some host, and the
    /// id it would have needed to find it was in the answer that was
    /// thrown away.
    #[farhelm_testtrace::test]
    async fn a_stale_origin_does_not_downgrade_a_completed_mutation() {
        let cases = [
            (
                farhelm_proto::AgentVerb::Stop { session_id: None },
                farhelm_proto::AgentReply::Stopped {},
            ),
            (
                farhelm_proto::AgentVerb::Rename {
                    session_id: Some("s1".to_string()),
                    expected_title: Some("old".to_string()),
                    title: "t".to_string(),
                },
                farhelm_proto::AgentReply::Session {
                    session: mutation_session("s1"),
                },
            ),
            (
                crate::agent_requests::command_create("this machine", "/w", "sh", None, None),
                farhelm_proto::AgentReply::Created {
                    session: mutation_session("created-1"),
                },
            ),
            (
                farhelm_proto::AgentVerb::Clone {
                    source_session_id: Some("s1".to_string()),
                    host: Some("this machine".to_string()),
                    cwd: None,
                    title: None,
                    intent_key: None,
                    confirm_yolo: false,
                },
                farhelm_proto::AgentReply::Created {
                    session: mutation_session("created-2"),
                },
            ),
            (
                replace_request(),
                farhelm_proto::AgentReply::Replaced {
                    session: mutation_session("replacement"),
                    outcome: Default::default(),
                },
            ),
        ];

        for (verb, reply) in cases {
            let handler = Arc::new(StaleExitHandler {
                reply: reply.clone(),
            });
            let slot: crate::agent_requests::AgentRequestSlot =
                Arc::new(std::sync::OnceLock::from(
                    handler as Arc<dyn crate::agent_requests::AgentRequestHandler>,
                ));
            let (_client, mut peer) = agent_connection(slot).await;

            peer.ask(1, verb.clone()).await;
            match peer.outcome(1).await {
                farhelm_proto::AgentOutcome::Ok { reply: got } => assert_eq!(
                    got, reply,
                    "{verb:?} must be reported exactly as the handler answered it"
                ),
                other => panic!(
                    "a completed {verb:?} must be reported truthfully even with a stale origin, \
                     got {other:?}"
                ),
            }
        }
    }

    /// A handler that panics on every call, which is the one ending an
    /// answer task can reach that produces no outcome of its own.
    struct PanickingHandler;

    #[async_trait::async_trait]
    impl crate::agent_requests::AgentRequestHandler for PanickingHandler {
        async fn handle(
            &self,
            _origin: crate::agent_requests::AgentOrigin<'_>,
            _session_id: &str,
            _verb: farhelm_proto::AgentVerb,
        ) -> farhelm_proto::AgentOutcome {
            panic!("the agent handler blew up");
        }
    }

    /// Spec: a panicking handler still produces an `AgentResponse` — the
    /// outcome-unknown ending for a mutation, a retry-safe refusal for a
    /// listing — while the connection stays alive and its admission slots
    /// come back.
    ///
    /// This is the ending nothing else in the relay can see, and the reason
    /// the answer task is supervised rather than merely spawned. A panic
    /// leaves the connection HEALTHY, so no teardown runs and the
    /// supervisor's `fail_all` never fires; its pending entry waits out the
    /// answer budget in a live link's map, and for a mutation the delete
    /// fence that budget retains is then held against the asking session
    /// until the connection eventually dies — blocking every later mutation
    /// from that agent and any delete of it, on a link that looks perfectly
    /// well. A response arriving is exactly what releases that fence, which
    /// is why the assertion is "something came back", asserted from the
    /// supervisor's own side of the wire.
    ///
    /// More requests are driven than there are admission slots, and that is
    /// the second half of the claim: the permit rides in the supervising
    /// task, so a dead work task cannot take a slot with it. Were the slot
    /// leaked, the run past [`AGENT_ANSWER_SLOTS`] would come back as "too
    /// many agent requests" instead of as the fallback — a connection
    /// permanently unable to answer any agent at all after four panics.
    #[farhelm_testtrace::test]
    async fn a_panicking_handler_still_answers_and_leaves_the_connection_alive() {
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::from(
            Arc::new(PanickingHandler) as Arc<dyn crate::agent_requests::AgentRequestHandler>,
        ));
        let (client, mut peer) = agent_connection(slot).await;

        for req_id in 1..=(AGENT_ANSWER_SLOTS as u64 + 1) {
            peer.ask(req_id, farhelm_proto::AgentVerb::Stop { session_id: None })
                .await;
            match peer.outcome(req_id).await {
                farhelm_proto::AgentOutcome::Err { kind, message } => {
                    assert_eq!(
                        kind,
                        farhelm_proto::ErrorKind::Timeout,
                        "a mutation whose handler died may already have taken effect: {message}"
                    );
                    assert!(
                        message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
                        "and must say what to do about it: {message}"
                    );
                }
                other => panic!("a dead answer task must still answer, got {other:?}"),
            }
        }

        // A listing has changed nothing, so it gets the retry-safe refusal
        // rather than the mutation vocabulary.
        let listing_id = AGENT_ANSWER_SLOTS as u64 + 2;
        peer.ask(listing_id, farhelm_proto::AgentVerb::Hosts {})
            .await;
        match peer.outcome(listing_id).await {
            farhelm_proto::AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, farhelm_proto::ErrorKind::Unavailable);
                assert!(
                    !message.contains(farhelm_proto::AGENT_MUTATION_UNKNOWN_REMEDY),
                    "a listing has nothing to check before retrying: {message}"
                );
            }
            other => panic!("a dead answer task must still answer, got {other:?}"),
        }

        // The connection is the other thing being claimed: a panicking
        // handler must not take the host's terminals and requests with it.
        let sessions = tokio::spawn({
            let client = Arc::clone(&client);
            async move { client.list_sessions().await }
        });
        let req_id = match peer.next_control().await {
            ControlMsg::ListSessions { req_id, .. } => req_id,
            other => panic!("the connection died with the panicking handler: {other:?}"),
        };
        peer.writer
            .write_control(&ControlMsg::SessionList {
                sealed: false,
                req_id,
                sessions: Vec::new(),
                truncated: false,
            })
            .await
            .expect("answer the ordinary request");
        timeout(Duration::from_secs(5), sessions)
            .await
            .expect("the connection stopped serving after a handler panic")
            .expect("listing task")
            .expect("listing");
    }

    /// A slow agent handler must not sit on the demultiplexer: ordinary
    /// traffic on the same connection has to keep flowing while one is
    /// parked.
    ///
    /// The property is why `spawn_agent_answer` spawns at all, and no other
    /// test establishes it. The relay's own timeout test looks identical
    /// from the outside whether the handler is awaited inline or not — it
    /// waits out a supervisor-side budget either way — so an implementation
    /// that answered upcalls on the reader loop would freeze every
    /// terminal, upload and reply on the connection and still pass. Here
    /// the ordinary request must complete BEFORE the handler is released,
    /// which is only possible if the two are on different tasks.
    #[farhelm_testtrace::test]
    async fn a_parked_agent_handler_does_not_stall_the_connection() {
        let (handler, mut calls, gate) = GatedHandler::parked();
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::from(
            handler as Arc<dyn crate::agent_requests::AgentRequestHandler>,
        ));
        let (client, mut peer) = agent_connection(slot).await;

        peer.ask(1, farhelm_proto::AgentVerb::Sessions {}).await;
        timeout(Duration::from_secs(5), calls.recv())
            .await
            .expect("the handler was never called")
            .expect("the handler's announcement channel is open");

        // With the handler parked, an ordinary request must still get out
        // and its reply must still be routed back.
        let listing = tokio::spawn({
            let client = Arc::clone(&client);
            async move { client.list_sessions().await }
        });
        let req_id = match peer.next_control().await {
            ControlMsg::ListSessions { req_id, .. } => req_id,
            other => panic!("expected the ordinary request to reach the peer, got {other:?}"),
        };
        peer.writer
            .write_control(&ControlMsg::SessionList {
                sealed: false,
                req_id,
                sessions: vec![session("a")],
                truncated: false,
            })
            .await
            .expect("answer the ordinary request");
        let listing = timeout(Duration::from_secs(5), listing)
            .await
            .expect("the ordinary request never completed while an upcall was parked")
            .expect("listing task")
            .expect("listing");
        assert_eq!(listing.sessions.len(), 1);

        // Only now is the upcall allowed to finish, which proves the
        // ordering above was not an accident of scheduling.
        gate.add_permits(1);
        assert!(matches!(
            peer.outcome(1).await,
            farhelm_proto::AgentOutcome::Ok { .. }
        ));
    }

    /// A reply too large for a frame must fail its own request and leave
    /// the connection alive.
    ///
    /// The writer task encodes frames long after the sender has moved on,
    /// and an oversized body reaches it as an unattributable write error —
    /// which it treats exactly like a broken transport, tearing down the
    /// connection that carries every terminal, upload and request for this
    /// host. So one pathological listing would cost the whole host. The
    /// pre-enqueue size check is a backstop behind the handler's own byte
    /// allowance (that allowance is on the other side of a trait object,
    /// which is precisely why a backstop exists), and this pins both
    /// halves: the request fails, and the next one still succeeds.
    #[farhelm_testtrace::test]
    async fn an_oversized_agent_reply_fails_its_request_and_spares_the_connection() {
        let huge = farhelm_proto::AgentReply::Sessions {
            caller_host_id: "host-local".to_string(),
            sessions: vec![farhelm_proto::AgentSession {
                agent_instance: None,
                id: "s1".to_string(),
                host_id: "1".to_string(),
                host: Some("this machine".to_string()),
                title: "x".repeat(farhelm_proto::MAX_FRAME_LEN as usize + 1),
                cwd: "/w".to_string(),
                agent: "claude".to_string(),
                launch: None,
                status: "running".to_string(),
                current: true,
                restart_offer: Default::default(),
                stale: false,
            }],
            truncated: false,
        };
        let slot: crate::agent_requests::AgentRequestSlot =
            Arc::new(std::sync::OnceLock::from(GatedHandler::answering(huge)
                as Arc<dyn crate::agent_requests::AgentRequestHandler>));
        let (client, mut peer) = agent_connection(slot).await;

        peer.ask(1, farhelm_proto::AgentVerb::Sessions {}).await;
        match peer.outcome(1).await {
            farhelm_proto::AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, farhelm_proto::ErrorKind::Internal);
                assert!(
                    message.contains("too large"),
                    "the refusal must say what was wrong, got: {message}"
                );
            }
            other => panic!("an unsendable reply must be refused, got {other:?}"),
        }

        // The connection is the thing being protected: it must still carry
        // ordinary traffic afterwards.
        let listing = tokio::spawn({
            let client = Arc::clone(&client);
            async move { client.list_sessions().await }
        });
        let req_id = match peer.next_control().await {
            ControlMsg::ListSessions { req_id, .. } => req_id,
            other => panic!("the connection died with the oversized reply: {other:?}"),
        };
        peer.writer
            .write_control(&ControlMsg::SessionList {
                sealed: false,
                req_id,
                sessions: Vec::new(),
                truncated: false,
            })
            .await
            .expect("answer the ordinary request");
        timeout(Duration::from_secs(5), listing)
            .await
            .expect("the connection stopped serving after the oversized reply")
            .expect("listing task")
            .expect("listing");
    }

    /// Past [`AGENT_ANSWER_SLOTS`] concurrent upcalls, the next one is
    /// refused immediately rather than queued.
    ///
    /// Admission has to happen before the answering task starts, because
    /// what needs bounding is what the task allocates: a merged fleet
    /// listing and a reply that can reach megabytes. One host forwarding
    /// requests for every session it runs must not be able to conscript the
    /// helm's runtime and memory on the fleet's behalf, and a queue would
    /// only convert that pressure into upcall timeouts for everyone.
    #[farhelm_testtrace::test]
    async fn concurrent_agent_answers_are_capped_per_connection() {
        let (handler, mut calls, gate) = GatedHandler::parked();
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::from(
            handler as Arc<dyn crate::agent_requests::AgentRequestHandler>,
        ));
        let (_client, mut peer) = agent_connection(slot).await;

        for req_id in 1..=AGENT_ANSWER_SLOTS as u64 {
            peer.ask(req_id, farhelm_proto::AgentVerb::Hosts {}).await;
            timeout(Duration::from_secs(5), calls.recv())
                .await
                .expect("an admitted upcall never reached the handler")
                .expect("the handler's announcement channel is open");
        }

        let overflow = AGENT_ANSWER_SLOTS as u64 + 1;
        peer.ask(overflow, farhelm_proto::AgentVerb::Hosts {}).await;
        match peer.outcome(overflow).await {
            farhelm_proto::AgentOutcome::Err { kind, message } => {
                assert_eq!(kind, farhelm_proto::ErrorKind::Unavailable);
                assert!(
                    message.contains("too many"),
                    "the refusal must name the cause, got: {message}"
                );
            }
            other => panic!("the overflow request must be refused, got {other:?}"),
        }

        gate.add_permits(AGENT_ANSWER_SLOTS);
    }

    /// Spec: a refusal that cannot be enqueued RETIRES the connection —
    /// without ever awaiting, and without a task of its own — so the
    /// request it was the sole answer to still gets an ending, and the
    /// connection's pending requests are drained rather than stranded.
    ///
    /// Two properties in one fixture, because each is unsound without the
    /// other. The refusal must not block or spawn: it is issued from the
    /// demultiplexer, where an await stalls every terminal, upload and reply
    /// on the connection, and it exists precisely because admission was
    /// DENIED, so a task carrying one holds no permit and a peer sending
    /// faster than it reads could spawn one per request. But it must also
    /// not simply vanish, which is what this used to do: the supervisor's
    /// answer budget expiring does not END a mutation, so it RETAINS the
    /// asking session's delete fence until the request resolves or the link
    /// dies (`service::agent_relay::HelmLink::upcall`). A queue that later
    /// drains on a connection that never closes supplies neither, and the
    /// asker's every later mutation blocks behind a fence nothing will
    /// release. Retiring converts a request with no possible answer into a
    /// connection loss, which is an ending the whole relay already knows how
    /// to report.
    ///
    /// The pending `stop_session` is what proves the second half locally:
    /// its drain to `SentUnanswered` is exactly the event that, one hop out,
    /// makes the supervisor's `fail_all` resolve the upcall and drop the
    /// retained fence (pinned there by
    /// `agent_relay::tests::a_mutations_fence_outlives_the_answer_budget`).
    /// The fence itself lives in another crate and cannot be observed from
    /// here.
    #[farhelm_testtrace::test]
    async fn an_undeliverable_refusal_retires_the_connection() {
        let slot: crate::agent_requests::AgentRequestSlot = Arc::new(std::sync::OnceLock::new());
        let (client, _peer) = agent_connection(slot).await;

        // A request the writer queue has already accepted, so the drain has
        // something to prove. Its peer never answers it.
        let stop = tokio::spawn({
            let client = Arc::clone(&client);
            async move { client.stop_session("s1").await }
        });
        timeout(Duration::from_secs(5), async {
            while client.pending.lock().await.map.is_empty() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the stop never reached the pending registry");

        // Fills to the brim, and the writer cannot empty it while this
        // runs: a `try_send` loop never awaits, so on the test runtime's
        // single thread the writer task is not polled between iterations.
        while client
            .writer_tx
            .try_send(Frame::control(&ControlMsg::Detach { channel: 1 }).into())
            .is_ok()
        {}

        // Returns rather than parking, which is the whole contract: this is
        // called from the demultiplexer, where an await would stall every
        // terminal, upload and reply on the connection.
        client.refuse_agent_request(1, "too many agent requests in flight on this host; retry");
        assert!(
            client.refusal_undeliverable_logged.load(Ordering::Relaxed),
            "an undeliverable refusal must be recorded, so the connection logs it exactly once"
        );

        timeout(Duration::from_secs(5), client.closed())
            .await
            .expect("an undeliverable refusal must end the connection");
        let error = timeout(Duration::from_secs(5), stop)
            .await
            .expect("the queued request hung after the connection was retired")
            .expect("request task")
            .expect_err("a retired connection cannot answer");
        assert!(
            matches!(
                error.downcast_ref::<SupervisorTransportError>(),
                Some(SupervisorTransportError::SentUnanswered)
            ),
            "the request was already queued, so its ending must say so: {error:#}"
        );
    }

    /// An answer's admission slot is held until the writer has SENT it, not
    /// merely until the writer queue accepted it.
    ///
    /// The distinction is what makes [`AGENT_ANSWER_SLOTS`] a bound on
    /// queued bytes rather than only on concurrent work. A reply may
    /// legally approach the frame limit; the writer queue counts messages,
    /// not bytes; so with the slot released at enqueue time a peer that
    /// reads slowly — slowly enough to fill the queue, fast enough to avoid
    /// the no-progress timeout — could stack dozens of near-limit replies
    /// ahead of every keystroke on the connection. Holding the permit on
    /// the queued frame caps that at the slots' worth.
    ///
    /// The fixture pins it from the outside: with the peer not reading, the
    /// four admitted answers can get no further than the queue, and the
    /// fifth request must therefore still be refused. Release-at-enqueue
    /// answers it instead, which is exactly the regression.
    #[farhelm_testtrace::test]
    async fn an_answers_slot_is_held_until_the_writer_sends_it() {
        // Several times the transport buffer below, so the writer blocks
        // partway through the first answer it writes and every later one
        // stays in the queue where this test can see it.
        let reply = farhelm_proto::AgentReply::Hosts {
            caller_host_id: "host-local".to_string(),
            hosts: (0..128)
                .map(|n| farhelm_proto::AgentHost {
                    id: format!("host-id-{n}"),
                    name: format!("host-{n}"),
                    kind: "ssh".to_string(),
                    state: "connected".to_string(),
                    current: false,
                    tailscale: false,
                })
                .collect(),
            complete: true,
        };
        let slot: crate::agent_requests::AgentRequestSlot =
            Arc::new(std::sync::OnceLock::from(GatedHandler::answering(reply)
                as Arc<dyn crate::agent_requests::AgentRequestHandler>));
        let (client, mut peer) = agent_connection_buffered(slot, 4096).await;

        for req_id in 1..=AGENT_ANSWER_SLOTS as u64 {
            peer.ask(req_id, farhelm_proto::AgentVerb::Hosts {}).await;
        }
        // Wait for the answers to reach the queue — as far as they can get
        // with nothing reading — so the overflow request below lands after
        // the moment a release-at-enqueue implementation would have freed
        // their slots, rather than racing it.
        timeout(Duration::from_secs(5), async {
            while SUPERVISOR_WRITER_QUEUE - client.writer_tx.capacity() < AGENT_ANSWER_SLOTS - 1 {
                // sleep-ok: poll queued answers within the outer timeout before testing overflow.
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("the admitted answers never reached the writer queue");

        let overflow = AGENT_ANSWER_SLOTS as u64 + 1;
        peer.ask(overflow, farhelm_proto::AgentVerb::Hosts {}).await;

        // Only now does anything drain, which is what lets the queued
        // answers and the refusal be read at all. Collected by req_id
        // rather than in order: the four answers race each other onto the
        // queue.
        let mut outcomes = std::collections::HashMap::new();
        for _ in 0..=AGENT_ANSWER_SLOTS {
            match peer.next_control().await {
                ControlMsg::AgentResponse { req_id, outcome } => {
                    outcomes.insert(req_id, outcome);
                }
                other => panic!("expected an AgentResponse, got {other:?}"),
            }
        }
        for req_id in 1..=AGENT_ANSWER_SLOTS as u64 {
            assert!(
                matches!(
                    outcomes.get(&req_id),
                    Some(farhelm_proto::AgentOutcome::Ok { .. })
                ),
                "the admitted answers must still be delivered: {outcomes:?}"
            );
        }
        match outcomes.get(&overflow) {
            Some(farhelm_proto::AgentOutcome::Err { kind, message }) => {
                assert_eq!(*kind, farhelm_proto::ErrorKind::Unavailable);
                assert!(
                    message.contains("too many"),
                    "the refusal must name the cause, got: {message}"
                );
            }
            other => panic!(
                "a request arriving while four answers sit in the queue must be refused, got \
                 {other:?}"
            ),
        }
    }
}
