//! Attachment upload transfer machinery (PLAN_M4.md items 1 and 4).
//!
//! Each accepted `BeginUpload` gets a task (`run_upload`/`upload_transfer`)
//! that owns one transfer end to end: staging the bytes, crediting the
//! sender, and publishing on `CommitUpload` — because some of the ways a
//! transfer can end (a client disconnecting, a session being deleted, a
//! sender that simply stops) happen where no request handler is present
//! to clean up. `UploadRoute` is the connection-local map entry every other
//! upload control message looks up by channel.

use super::core::{RequestError, Supervisor, truncate_for_error};
use farhelm_proto::tcp_relay::TcpRelayState;
use farhelm_proto::{ControlMsg, ErrorKind, Frame};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tracing::{info, warn};

/// How many attachment uploads one connection may have in flight at once
/// — `BeginUpload`'s admission decision (that variant's own docs name it
/// as the receiver's, not the protocol's, to make).
///
/// What it bounds is aggregate cost that [`farhelm_proto::UPLOAD_WINDOW_BYTES`]
/// deliberately does not: that constant bounds ONE transfer's in-flight
/// bytes, so N concurrent transfers cost N windows of queued chunks, N
/// staged temp files, and N tasks. Per CONNECTION rather than
/// supervisor-wide because a connection is what a client is, and a
/// generous per-client bound is more useful than a global one that one
/// busy client could exhaust for everybody. Eight is far beyond dropping
/// a handful of files at once and still a real bound against a client
/// that opens transfers without ever finishing them.
pub(crate) const MAX_UPLOADS_PER_CONNECTION: usize = 8;

/// Depth of a connection's bulk writer queue, which carries download and
/// tunnel data behind everything else the connection sends (R-YRG4X).
///
/// It holds one credit window of full-size chunks, `+ 1` for the chunk being
/// handed over (R-WNJAK). An upload's own receiving queue is not sized this
/// way: it is bounded by bytes, not frames ([`UploadRoute::receive`]).
pub(crate) const UPLOAD_CHUNK_QUEUE: usize =
    (farhelm_proto::UPLOAD_WINDOW_BYTES as usize).div_ceil(farhelm_proto::UPLOAD_CHUNK_BYTES) + 1;

/// Depth of one upload's commit queue.
///
/// A client gets one terminal message per transfer
/// ([`UploadRoute::answered`]), so there is never a second commit to queue.
pub(crate) const UPLOAD_COMMIT_QUEUE: usize = 1;

/// What a sender is told when its unwritten data goes past the credit window.
const PAST_THE_WINDOW: &str =
    "this connection queued more upload data than it could be credited for";

/// Depth of one upload's out-of-band signal queue.
///
/// Signals are cancellations, and a transfer needs exactly one to end;
/// the slack is for the honest races (a client abort arriving as a delete
/// fires, two deletes) where a second send must not block its sender. Every
/// send is a `try_send` precisely so no signal path can ever wait on a
/// transfer — a full queue already means a cancellation is pending, which
/// is what the sender wanted.
pub(crate) const UPLOAD_SIGNAL_QUEUE: usize = 4;

/// Depth of a connection's prioritized writer queue — see the queue's own
/// comment in `handle_connection` for why uploads do not share the main
/// one.
///
/// Small on purpose: it carries an ack per chunk plus a handful of replies
/// per transfer, all tiny and all latency-sensitive, and its bound is
/// reached only by a client that has stopped reading its socket entirely
/// (which `WRITER_STALL_TIMEOUT` already ends). A deep queue here would
/// buy nothing but a longer line of stale acks.
pub(crate) const UPLOAD_PRIORITY_QUEUE: usize = 32;

/// How many FINISHED transfers' routes one connection keeps as tombstones
/// (see [`UploadRoute::outcome`]).
///
/// A tombstone answers one question — "your commit lost to a session
/// delete" versus "you never had an upload here" — and only until the
/// client reuses that channel. Kept bounded because a client that never
/// reuses a channel number would otherwise accumulate one entry per
/// upload for the life of the connection; the oldest are evicted first,
/// and an evicted tombstone degrades the answer to the generic one rather
/// than breaking anything.
const MAX_UPLOAD_TOMBSTONES: usize = 32;

/// Where a transfer stands, shared between the transfer's own task and
/// the connection that admitted it.
///
/// The connection needs three states, not two, and needs them without
/// taking a lock on the read-loop path: LIVE (the channel is in use and
/// its admission slot is held), ENDED, and ENDED-BY-A-DELETE — the last of
/// which is what lets a commit that lost a race with `DeleteSession` be
/// told the truth instead of "no upload is in flight" (PLAN_M4.md item 4: a
/// commit racing deletion fails with the session-gone error).
///
/// "Session gone" in this module names that ending, not a fact about the
/// session. A Delete cancels its session's transfers before the steps that
/// can still fail, so the session may stay (R-1N89H). Text for the client
/// therefore says that the session is, or was, being deleted; only a check
/// that found the session missing says that it was deleted.
#[derive(Clone)]
pub(crate) struct UploadOutcome(Arc<AtomicU8>);

/// [`UploadOutcome`]'s codes. A plain atomic rather than an enum behind a
/// mutex: the read loop consults this for every begin and commit, and it
/// is never read together with anything else that would need consistency.
const UPLOAD_LIVE: u8 = 0;
const UPLOAD_ENDED: u8 = 1;
const UPLOAD_ENDED_SESSION_GONE: u8 = 2;

impl UploadOutcome {
    pub(crate) fn live() -> UploadOutcome {
        UploadOutcome(Arc::new(AtomicU8::new(UPLOAD_LIVE)))
    }

    /// Publish this transfer's ending. Called by the task as its LAST
    /// act — after the temp file is cleaned and the client's terminal
    /// event is enqueued — because it is what releases the channel and
    /// the admission slot, and neither may be released while work
    /// attributable to this transfer can still happen.
    fn end(&self, session_gone: bool) {
        self.0.store(
            if session_gone {
                UPLOAD_ENDED_SESSION_GONE
            } else {
                UPLOAD_ENDED
            },
            Ordering::Release,
        );
    }

    fn is_live(&self) -> bool {
        self.0.load(Ordering::Acquire) == UPLOAD_LIVE
    }

    fn session_gone(&self) -> bool {
        self.0.load(Ordering::Acquire) == UPLOAD_ENDED_SESSION_GONE
    }
}

/// One connection's routing entry for a data channel carrying an upload —
/// the upload counterpart of [`InputRoute`], and connection-local for the
/// identical reason: channel ids are unique only within a connection,
/// since every client numbers its channels from 1.
///
/// Outlives its transfer deliberately, in two stages. While the transfer
/// runs, the entry is what routes chunks to it and what holds its channel
/// number and its admission slot. Once it ends, the entry becomes a
/// TOMBSTONE — no longer live, still answering for the channel — until
/// the client reuses that channel or [`MAX_UPLOAD_TOMBSTONES`] evicts it.
pub(crate) struct UploadRoute {
    /// The transfer this channel feeds, for the diagnostic trail and for
    /// naming the entry in `Supervisor::uploads`.
    pub(crate) transfer: u64,
    /// Which session the upload is for, so a commit arriving after the
    /// transfer is already gone can be answered in that session's terms.
    pub(crate) session: String,
    /// The received bytes the transfer has not written yet, bounded by one
    /// credit window ([`Self::receive`]).
    ///
    /// Weak because the transfer's task owns it. This entry outlives the task
    /// as a tombstone, and must not keep up to a window of data for a transfer
    /// that failed.
    pub(crate) inbox: Weak<TcpRelayState>,
    /// The client's commit, taken once the inbox has been drained.
    pub(crate) commits: mpsc::Sender<UploadCommit>,
    /// Cancellation, out of band from the data and the commit above.
    ///
    /// Separate because a cancellation must be able to OVERTAKE a queue
    /// full of chunks: a client that aborts (or a connection that dies)
    /// while its own chunks are still queued must stop the transfer now,
    /// not after every buffered byte has been written to a file nobody
    /// will publish.
    pub(crate) signals: mpsc::Sender<UploadSignal>,
    /// Whether the transfer is still running — see [`UploadOutcome`]. The
    /// route stays in the map either way; this is what distinguishes a
    /// live entry from a tombstone.
    pub(crate) outcome: UploadOutcome,
    /// Whether the client has already sent the one terminal message it
    /// gets per transfer (a commit or an abort).
    ///
    /// Connection-local because it is about what the CLIENT did, not
    /// about what the transfer is doing: a second commit on the same
    /// channel is answered immediately here rather than queued behind
    /// the first one's publication, which is also what stops a pipelined
    /// flood of commits from being admitted as if each freed a slot.
    pub(crate) answered: bool,
    /// Insertion order, for tombstone eviction.
    pub(crate) admitted: u64,
}

/// Dropping the route ends the inbox: no more data and no commit can come.
///
/// The transfer waits on its inbox first and looks at the commit channel only
/// once the inbox has ended. Without this, a transfer whose route went away
/// without a signal reaching it would wait out its progress timeout.
impl Drop for UploadRoute {
    fn drop(&mut self) {
        if let Some(inbox) = self.inbox.upgrade() {
            inbox.eof();
        }
    }
}

impl UploadRoute {
    /// Whether this entry still stands for a running transfer (rather
    /// than being a tombstone).
    pub(crate) fn is_live(&self) -> bool {
        self.outcome.is_live()
    }

    /// Hand one data frame's payload to the transfer, without waiting.
    ///
    /// Called from the connection's read loop, which must stay free: it is the
    /// only thing that can deliver the `AbortUpload` or `Detach` that would end
    /// a stuck transfer (R-PG6P2).
    ///
    /// The queue is the tunnels' byte inbox, so what counts is bytes. A sender
    /// may fill its window with frames as short as it likes, and a queue that
    /// counted frames ended such uploads. Data past the window ends the
    /// transfer: the inbox drops it and fails, which the transfer reads and
    /// reports once the write in progress is done.
    ///
    /// A frame over the chunk limit is refused here, before it is queued, with
    /// words that name the limit. It is reported on the channel rather than as
    /// an `Error`, since a data frame has no `req_id` to answer
    /// (`UPLOAD_CHUNK_BYTES`'s own contract).
    pub(crate) fn receive(&self, bytes: &[u8]) {
        if bytes.len() > farhelm_proto::UPLOAD_CHUNK_BYTES {
            let _ = self.signals.try_send(UploadSignal {
                reason: format!(
                    "an upload chunk of {} bytes exceeds the {}-byte chunk limit",
                    bytes.len(),
                    farhelm_proto::UPLOAD_CHUNK_BYTES
                ),
                tell_client: true,
                session_gone: false,
            });
            return;
        }
        // No inbox means the transfer has just ended, so the bytes belong to
        // nothing.
        if let Some(inbox) = self.inbox.upgrade() {
            inbox.push(bytes);
        }
    }

    /// Hand the client's commit to the transfer, without waiting. False when
    /// the transfer has already ended.
    ///
    /// The end of the data is marked first: the transfer takes the commit only
    /// after it has written everything up to that mark.
    pub(crate) fn commit(&self, req_id: u64) -> bool {
        if let Some(inbox) = self.inbox.upgrade() {
            inbox.eof();
        }
        self.commits.try_send(UploadCommit { req_id }).is_ok()
    }
}

/// The transfer's ends of what its [`UploadRoute`] feeds.
pub(crate) struct UploadIntake {
    pub(crate) inbox: Arc<TcpRelayState>,
    pub(crate) commits: mpsc::Receiver<UploadCommit>,
    pub(crate) signals: mpsc::Receiver<UploadSignal>,
}

/// The client's word that the bytes are all sent; verify and publish.
/// `req_id` is what the eventual `UploadCommitted` or `Error` correlates to.
///
/// Data travels by [`UploadRoute::inbox`] and cancellation by
/// [`UploadSignal`].
pub(crate) struct UploadCommit {
    pub(crate) req_id: u64,
}

/// What a transfer does next, once no cancellation or deadline has come first.
enum UploadStep {
    /// Received bytes to write, at most one chunk of them. Pieces that arrived
    /// shorter are merged.
    Write(Vec<u8>),
    /// All the data is written, and the client asks for publication.
    Commit(UploadCommit),
    /// The sender went past its credit window.
    PastTheWindow,
    /// The connection went away after the data ended.
    Gone,
}

/// Wait for a transfer's next step. Safe to cancel at any point: bytes leave
/// the inbox only in the poll that returns them.
async fn next_step(
    inbox: &TcpRelayState,
    commits: &mut mpsc::Receiver<UploadCommit>,
) -> UploadStep {
    match inbox.next().await {
        Ok(Some(bytes)) => UploadStep::Write(bytes),
        Ok(None) => match commits.recv().await {
            Some(commit) => UploadStep::Commit(commit),
            None => UploadStep::Gone,
        },
        // `UploadRoute::receive` checks the chunk limit, so the window is the
        // only bound of the inbox that a sender can break here.
        Err(_) => UploadStep::PastTheWindow,
    }
}

/// An out-of-band instruction to end a transfer now.
///
/// Three senders, one shape: the client (`AbortUpload`), the connection
/// (its read loop ending), and `DeleteSession` (which holds no route at
/// all and reaches transfers through `Supervisor::uploads`). This ends
/// the transfer's wait, not a blocking publication already in progress.
pub(crate) struct UploadSignal {
    /// User-legible, rendered verbatim if `tell_client` is set.
    pub(crate) reason: String,
    /// Whether the client is told with an `UploadAborted`. False when the
    /// client is the one who asked (it knows) or is gone (nobody to
    /// tell); true for a supervisor-side end like a session delete.
    pub(crate) tell_client: bool,
    /// Whether a session Delete caused this ending, which the channel's
    /// tombstone records so a later commit gets the session-gone error
    /// rather than a generic one. The Delete may still fail and keep the
    /// session ([`UploadOutcome`]).
    pub(crate) session_gone: bool,
}

/// The supervisor-wide registry entry for one in-flight upload — what
/// `DeleteSession` needs to find a transfer it must stop (see
/// [`Supervisor::uploads`]).
pub(crate) struct UploadHandle {
    /// The session whose attachments directory this transfer is writing
    /// into; the key delete selects by.
    pub(crate) session: String,
    /// The same cancellation path the connection uses (see
    /// [`UploadRoute::signals`]), so a delete-driven end and a
    /// client-driven one are the same code inside the task.
    pub(crate) signals: mpsc::Sender<UploadSignal>,
    /// Resolves — with an error, because the task drops the sender — once
    /// the transfer's task has fully finished, including removing its
    /// staging file.
    ///
    /// A completion signal rather than a `JoinHandle` so it can be
    /// registered BEFORE the task is spawned: a handle registered
    /// afterwards leaves a window where a delete sees no transfer in
    /// flight while one is already staging a file into the directory
    /// that delete is about to detach.
    pub(crate) finished: oneshot::Receiver<std::convert::Infallible>,
}

/// Everything one transfer is fixed at `BeginUpload` time.
pub(crate) struct UploadRequest {
    /// The begin's own request id: what `UploadStarted` — or a refusal —
    /// correlates to.
    pub(crate) req_id: u64,
    pub(crate) session_id: String,
    pub(crate) channel: u32,
    /// The RESOLVED, shell-safe publish name — sanitized once at
    /// admission (`crate::attachments::publish_name`), never re-derived.
    ///
    /// Two reasons it is resolved this early rather than at publication.
    /// A proposal that sanitizes to nothing gets a GENERATED name, and
    /// generating it twice would produce two different names, so the
    /// diagnostics would name a file that does not exist. And the raw
    /// proposal is caller-controlled and can be megabytes; keeping only
    /// the bounded result means an in-flight transfer retains a name, not
    /// a frame.
    pub(crate) name: String,
    /// The declared size the commit verifies byte-for-byte.
    pub(crate) size: u64,
    /// This supervisor's own id for the transfer: the key in
    /// [`Supervisor::uploads`] and the identifier every one of this
    /// transfer's diagnostic events carries, so begin, publish, and abort
    /// can be followed as one story in a log.
    pub(crate) transfer: u64,
}

/// Enqueue an upload's control message on the connection's PRIORITY
/// queue.
///
/// Uploads use a separate queue from terminal output for a reason the ack
/// contract states directly: acks must advance promptly and "must not
/// queue behind bulk frames", or a healthy transfer stalls on credit
/// while a busy terminal drains ahead of it. On the shared FIFO an ack
/// enqueued behind a screenful of terminal output waits for all of it —
/// megabytes, on a slow link — which is exactly the condition the
/// sender's own progress timeout would then call a stall.
///
/// Every message of the upload family goes this way, replies included, so
/// their relative order is preserved among themselves; only their order
/// against unrelated terminal traffic changes, and no contract exists
/// between two different channels' frames.
///
/// Separate from [`send_reply`] also because that helper routes through
/// [`reply_frame`], which needs a `req_id` and panics for a message that
/// has none — `UploadAck` and `UploadAborted` correlate by channel.
///
/// The send gives way to a cancellation: it enqueues `m` unless a signal
/// arrives first, and returns that signal if it does. The priority queue is
/// bounded, and a client that stops reading fills it, after which a bare
/// send waits until the connection's writer-stall timeout tears the
/// connection down. Every other wait in a transfer observes its signal; a
/// send that did not left a Delete parked on this
/// transfer's `finished` for that whole timeout. When the queue is full,
/// the signal is checked first, as everywhere else in the transfer; the
/// caller then ends through [`end_cancelled`], whose own messages never
/// wait for room (see [`reply`]). A message dropped that way may have been
/// a reply to a request the client is waiting on; a client that is not
/// reading cannot take it anyway, and its connection's own teardown ends
/// that wait.
async fn send_upload_unless_cancelled(
    priority: &mpsc::Sender<Frame>,
    m: &ControlMsg,
    signals: &mut mpsc::Receiver<UploadSignal>,
) -> Option<UploadSignal> {
    // Room first: a reply that can be queued is queued, even with a
    // cancellation pending. Many of these replies answer a request the
    // client is still waiting on (its begin, its commit), and one dropped
    // while the queue had room would leave that request unanswered on a
    // healthy connection. Only a full queue races the signal.
    match priority.try_send(Frame::control(m)) {
        Ok(()) | Err(mpsc::error::TrySendError::Closed(_)) => return None,
        Err(mpsc::error::TrySendError::Full(_)) => {}
    }
    tokio::select! {
        biased;
        signal = signals.recv() => Some(signal.unwrap_or_else(cancelled_without_a_reason)),
        _ = priority.send(Frame::control(m)) => None,
    }
}

/// Queue a reply a transfer owes its client without letting it stall a
/// Delete.
///
/// The priority queue is bounded, and a client that stops reading fills
/// it. A Delete signals every transfer of its session and then waits on
/// each one's `finished`, so a transfer parked on a full queue parks the
/// Delete too, until the connection's writer-stall timeout. Hence two
/// modes. While the transfer can still be cancelled (`signals` is `Some`),
/// the reply waits for room but gives way to a cancellation, which is
/// returned and the reply dropped. Once a cancellation has already been
/// taken (`None`), nothing else will interrupt a wait, so the reply is
/// queued only if there is room: a client that is not reading could not
/// receive it anyway, and one that is still reading loses only a reply
/// about a transfer that was cancelled.
async fn reply(
    priority: &mpsc::Sender<Frame>,
    m: &ControlMsg,
    signals: Option<&mut mpsc::Receiver<UploadSignal>>,
) -> Option<UploadSignal> {
    match signals {
        Some(signals) => send_upload_unless_cancelled(priority, m, signals).await,
        None => {
            let _ = priority.try_send(Frame::control(m));
            None
        }
    }
}

/// Run one attachment upload from `BeginUpload` to its end, then
/// deregister it.
///
/// Owns the whole transfer — its staged temp file, its progress
/// accounting, its replies — because every one of those has to end
/// correctly on paths no request handler is present for: a client
/// disconnecting mid-stream, a session being deleted underneath it, a
/// sender that simply stops. A task per transfer is what makes those
/// endings ordinary control flow rather than cleanup somebody has to
/// remember.
///
/// Deliberately NOT run through [`spawn_admitted`]: the admission
/// semaphore bounds concurrent SLOW REQUESTS (kill sweeps, terminal
/// round trips) at eight supervisor-wide, and a transfer lives as long as the
/// user's file takes to arrive — holding a permit for that would let eight
/// pasted screenshots starve every management request and every delete on
/// the host for as long as they took to arrive. The
/// bound that applies here is [`MAX_UPLOADS_PER_CONNECTION`] instead, and
/// every exit path of this task is bounded by either the client, the
/// progress timeout, or a delete.
pub(crate) async fn run_upload(
    sup: Arc<Supervisor>,
    priority: mpsc::Sender<Frame>,
    request: UploadRequest,
    intake: UploadIntake,
    finished: oneshot::Sender<std::convert::Infallible>,
    outcome: UploadOutcome,
) {
    let transfer = request.transfer;
    let UploadIntake {
        inbox,
        mut commits,
        mut signals,
    } = intake;
    let session_gone = upload_transfer(
        &sup,
        &priority,
        &request,
        &inbox,
        &mut commits,
        &mut signals,
    )
    .await;
    // Whatever a failed transfer left unwritten goes before its slot does.
    drop(inbox);
    // Deregistration happens LAST, after every disk operation this
    // transfer will ever perform: an entry removed earlier would let a
    // concurrent delete conclude that nothing was in flight while this
    // task still held an open staging file in the directory it is about
    // to detach.
    sup.uploads.lock().await.remove(&transfer);
    // And the channel's own release is last of all. Until this store, the
    // connection still counts this transfer against its admission bound
    // and still refuses its channel number — which is the point: a client
    // that pipelines commits, or reuses a channel the instant it sees a
    // terminal event, must not find a slot freed while this task is still
    // enqueueing that very event (its ack or abort would otherwise land on
    // the NEXT transfer's channel).
    outcome.end(session_gone);
    // Dropping the sender is the completion signal a waiting delete is
    // parked on; it must outlive everything above for the same reason.
    drop(finished);
}

/// [`run_upload`]'s body: stage, stream, and finish one transfer.
/// Returns whether a Delete of its SESSION ended the transfer, or its
/// session was already gone, which is what the channel's tombstone records.
///
/// Split out so `run_upload`'s deregistration and channel release cannot
/// be skipped by an early return — every `return` below is inside this
/// function, and the caller's tail always runs.
async fn upload_transfer(
    sup: &Arc<Supervisor>,
    priority: &mpsc::Sender<Frame>,
    request: &UploadRequest,
    inbox: &TcpRelayState,
    commits: &mut mpsc::Receiver<UploadCommit>,
    signals: &mut mpsc::Receiver<UploadSignal>,
) -> bool {
    let UploadRequest {
        req_id,
        session_id,
        channel,
        name,
        size,
        transfer,
    } = request;
    let (channel, size, transfer) = (*channel, *size, *transfer);

    let mut staged = match stage_upload(sup, request, signals).await {
        Ok(staged) => staged,
        Err(failure) => {
            let (e, cancelled) = match failure {
                StageFailure::Cancelled(e) => (e, true),
                StageFailure::Refused(e) => (e, false),
            };
            // Nothing exists yet, so a refused begin is an ordinary
            // correlated error and the channel simply never carried an
            // upload. It is still part of the transfer trail: a paste that
            // failed before its first byte is exactly as visible to the
            // user as one that failed at commit, and an operator reading
            // the log needs the same identifiers either way.
            warn!(
                session = %session_id, transfer, channel, name = %name,
                declared_bytes = size, received_bytes = 0, reason = %e.message,
                "attachment upload could not be staged"
            );
            let session_gone = e.kind == ErrorKind::NotFound;
            let overtaken = reply(
                priority,
                &ControlMsg::Error {
                    lasting_refusal: false,
                    create_unaccepted: false,
                    req_id: *req_id,
                    message: e.message,
                    kind: e.kind,
                },
                (!cancelled).then_some(&mut *signals),
            )
            .await;
            return session_gone || overtaken.is_some_and(|signal| signal.session_gone);
        }
    };
    info!(
        session = %session_id, transfer, channel, name = %name, declared_bytes = size,
        "attachment upload started"
    );
    // This reply IS the sender's initial credit (`UploadStarted`'s own
    // contract), so nothing may be sent before the staging above
    // succeeded: a client granted a window against a transfer that does
    // not exist would stream bytes into a channel with no receiver.
    if let Some(signal) = send_upload_unless_cancelled(
        priority,
        &ControlMsg::UploadStarted {
            req_id: *req_id,
            channel,
        },
        signals,
    )
    .await
    {
        return end_cancelled(sup, priority, request, staged, commits, signal, 0).await;
    }

    let mut received: u64 = 0;
    let mut deadline = tokio::time::Instant::now() + sup.timeouts.upload_progress;
    loop {
        let step = tokio::select! {
            // The order of these three branches is the stall contract, not
            // a style choice. A cancellation wins over everything: the
            // session is going away (or the client has left) either way,
            // and writing more bytes first is pure waste. The DEADLINE
            // then wins over the sender's next step, so that nothing a
            // sender keeps ready can hide an expired deadline.
            biased;
            signal = signals.recv() => {
                let signal = signal.unwrap_or_else(cancelled_without_a_reason);
                return end_cancelled(sup, priority, request, staged, commits, signal, received)
                    .await;
            }
            _ = tokio::time::sleep_until(deadline) => {
                // The forever-pending upload this timeout exists for: the
                // connection is fine, the client simply stopped sending.
                return fail_upload(
                    sup, priority, request, staged, commits,
                    UploadFailure {
                        reason: farhelm_proto::UPLOAD_ABORT_REASON_STALLED.to_string(),
                        kind: ErrorKind::Internal,
                        received,
                    },
                    Some(signals),
                )
                .await;
            }
            step = next_step(inbox, commits) => step,
        };
        match step {
            // The connection's read loop is gone without having signalled
            // — its own teardown always signals first, so this is the
            // shutdown-ordering tail rather than a case with its own
            // meaning. Treated exactly like a client abort: stop, clean
            // up, tell nobody.
            UploadStep::Gone => {
                abandon_upload(sup, staged).await;
                info!(
                    session = %session_id, transfer, channel, received_bytes = received,
                    "attachment upload ended with its connection"
                );
                return false;
            }
            UploadStep::PastTheWindow => {
                return fail_upload(
                    sup,
                    priority,
                    request,
                    staged,
                    commits,
                    UploadFailure {
                        reason: PAST_THE_WINDOW.to_string(),
                        kind: ErrorKind::InvalidRequest,
                        received,
                    },
                    Some(signals),
                )
                .await;
            }
            UploadStep::Write(bytes) => {
                // Chunk SIZE was checked on arrival
                // (`UploadRoute::receive`). What is checked here is the
                // DECLARATION: a
                // chunk that would carry the transfer past the size it
                // declared is refused BEFORE it is written, which is what
                // keeps `received` — and therefore every ack — truthful
                // rather than capped, and keeps a sender from growing a
                // file that can never publish (the commit's size check is
                // exact).
                let would_be = received.saturating_add(bytes.len() as u64);
                if would_be > size {
                    return fail_upload(
                        sup,
                        priority,
                        request,
                        staged,
                        commits,
                        UploadFailure {
                            reason: format!(
                                "this upload declared {size} bytes and the sender is past that \
                                 ({would_be} and counting)"
                            ),
                            kind: ErrorKind::InvalidRequest,
                            received,
                        },
                        Some(signals),
                    )
                    .await;
                }
                let written = bytes.len();
                staged = match write_upload_chunk(sup, staged, bytes, signals).await {
                    DiskStage::Done(staged) => staged,
                    DiskStage::Cancelled(signal) => {
                        // The stream went with the blocking task; see
                        // `write_upload_chunk` for why that is the safe
                        // way to leave a write that may still be running.
                        return end_cancelled(
                            sup,
                            priority,
                            request,
                            UploadStorage::AlreadyCleaned,
                            commits,
                            signal,
                            received,
                        )
                        .await;
                    }
                    DiskStage::Failed(reason) => {
                        // A full disk lands here (R-61HN9's no-cap
                        // policy: ENOSPC is a failed upload with nothing
                        // published, never a truncated file), and so does
                        // a write that outlived its bound.
                        return fail_upload(
                            sup,
                            priority,
                            request,
                            UploadStorage::AlreadyCleaned,
                            commits,
                            UploadFailure {
                                reason: format!("could not write this upload to disk: {reason}"),
                                kind: ErrorKind::Internal,
                                received,
                            },
                            Some(signals),
                        )
                        .await;
                    }
                };
                received = inbox.written(written);
                // Written bytes re-arm the progress window. An empty frame
                // is not progress, and never gets here: the inbox has
                // nothing to hand over for it.
                deadline = tokio::time::Instant::now() + sup.timeouts.upload_progress;
                // Acked per write, after the write returned: the ack is
                // both the sender's credit and the evidence its own
                // progress timeout watches, and `received` is defined as
                // bytes SAFELY WRITTEN — never a count of bytes merely
                // accepted, and never past the declaration, which the
                // check above already refused.
                if let Some(signal) = send_upload_unless_cancelled(
                    priority,
                    &ControlMsg::UploadAck { channel, received },
                    signals,
                )
                .await
                {
                    return end_cancelled(
                        sup, priority, request, staged, commits, signal, received,
                    )
                    .await;
                }
            }
            UploadStep::Commit(UploadCommit { req_id }) => {
                return commit_upload(sup, priority, request, staged, received, req_id, signals)
                    .await;
            }
        }
    }
}

/// The cancellation a transfer assumes when its signal channel closes
/// without one — a shutdown-ordering tail rather than a real case, since
/// every teardown path signals before dropping its sender.
fn cancelled_without_a_reason() -> UploadSignal {
    UploadSignal {
        reason: "the upload was cancelled".to_string(),
        tell_client: false,
        session_gone: false,
    }
}

/// End a transfer because something cancelled it: clean up, tell the
/// client if the signal says to, and report whether this was a session
/// deletion (which the channel's tombstone records).
///
/// The `tell_client` split is the whole reason cancellation carries a flag
/// rather than always emitting `UploadAborted`. A client that asked for
/// the abort already knows; one whose connection died cannot be told; a
/// session delete is the case where the client is present, healthy, and
/// owed an explanation.
async fn end_cancelled(
    sup: &Arc<Supervisor>,
    priority: &mpsc::Sender<Frame>,
    request: &UploadRequest,
    storage: impl Into<UploadStorage>,
    commits: &mut mpsc::Receiver<UploadCommit>,
    signal: UploadSignal,
    received: u64,
) -> bool {
    if signal.tell_client {
        fail_upload(
            sup,
            priority,
            request,
            storage,
            commits,
            UploadFailure {
                reason: signal.reason,
                kind: if signal.session_gone {
                    ErrorKind::NotFound
                } else {
                    ErrorKind::Internal
                },
                received,
            },
            None,
        )
        .await;
        return signal.session_gone;
    }
    if let UploadStorage::Staged(staged) = storage.into() {
        abandon_upload(sup, staged).await;
    }
    info!(
        session = %request.session_id, transfer = request.transfer, channel = request.channel,
        received_bytes = received, reason = %signal.reason,
        "attachment upload cancelled"
    );
    // A commit the client managed to send before abandoning still has a
    // `req_id` outstanding; answering it is what keeps its paste from
    // hanging on a transfer nobody is going to finish.
    answer_queued_commits(
        priority,
        commits,
        &format!("this upload was cancelled: {}", signal.reason),
        ErrorKind::InvalidRequest,
        None,
    )
    .await;
    signal.session_gone
}

/// What a failure path still has to clean up: either a live staged stream
/// or nothing, because the write itself already cleaned up after itself.
///
/// A named two-state value rather than an `Option<StagedStream>` so the
/// call sites read as the distinction they are making — "the temp file is
/// still there" versus "the failing write already removed it" — instead
/// of as an absence that could equally mean a bug.
enum UploadStorage {
    Staged(crate::files::StagedStream),
    AlreadyCleaned,
}

impl From<crate::files::StagedStream> for UploadStorage {
    fn from(staged: crate::files::StagedStream) -> UploadStorage {
        UploadStorage::Staged(staged)
    }
}

/// How a transfer ended badly, gathered into one value so [`fail_upload`]
/// does not grow a parameter per detail.
struct UploadFailure {
    /// The user-legible cause, rendered verbatim by clients
    /// (`UploadAborted`'s contract).
    reason: String,
    /// The classification a commit that was ALREADY QUEUED behind this
    /// failure gets. The abort itself carries no `ErrorKind` — deliberately,
    /// per `UploadAborted` — but a commit is a request with a `req_id`
    /// waiting on it, and its answer is an ordinary `Error` that an
    /// HTTP-facing caller still has to map to a status.
    kind: ErrorKind,
    /// Bytes safely written before the failure, for the diagnostic trail.
    received: u64,
}

/// End a transfer that failed after `UploadStarted`: clean up, tell the
/// client on its channel, answer any commit that was already in the
/// queue, and log the abort.
///
/// `UploadAborted` rather than an `Error` for the failure itself, because
/// by this point the begin's `req_id` is already answered and `channel` is
/// the only identity that can name one of several concurrent transfers
/// (`UploadAborted`'s own contract). Cleanup is ATTEMPTED before the
/// notice goes out — see [`abandon_upload`] for what happens when it does
/// not succeed — so a client that reacts by retrying is not racing this
/// transfer's own staging file in the ordinary case.
async fn fail_upload(
    sup: &Arc<Supervisor>,
    priority: &mpsc::Sender<Frame>,
    request: &UploadRequest,
    storage: impl Into<UploadStorage>,
    commits: &mut mpsc::Receiver<UploadCommit>,
    failure: UploadFailure,
    mut signals: Option<&mut mpsc::Receiver<UploadSignal>>,
) -> bool {
    if let UploadStorage::Staged(staged) = storage.into() {
        abandon_upload(sup, staged).await;
    }
    let UploadFailure {
        reason,
        kind,
        received,
    } = failure;
    warn!(
        session = %request.session_id, transfer = request.transfer, channel = request.channel,
        received_bytes = received, declared_bytes = request.size, reason = %reason,
        "attachment upload aborted"
    );
    let overtaken = reply(
        priority,
        &ControlMsg::UploadAborted {
            channel: request.channel,
            reason: reason.clone(),
        },
        signals.as_deref_mut(),
    )
    .await;
    if overtaken.is_some() {
        signals = None;
    }
    let overtaken = overtaken.or(answer_queued_commits(
        priority,
        commits,
        &format!("this upload was aborted before its commit could run: {reason}"),
        kind,
        signals,
    )
    .await);
    // A cancellation that overtook the goodbye still says whether the
    // session is going away, which the channel's tombstone records.
    overtaken.is_some_and(|signal| signal.session_gone)
}

/// Answer a commit still waiting in a dying transfer's queue.
///
/// Not tidiness: a client that sent its chunks and its commit back to back
/// has a `req_id` outstanding, and a transfer that ended with that commit
/// still queued would leave the request unanswered forever — its paste
/// would hang rather than fail, which is the one outcome R-EDBS2's
/// "upload failures must be visible" rules out.
///
/// The receiver is CLOSED first, and that ordering is load-bearing rather
/// than tidy: `close` stops new sends and lets the queue be drained to
/// empty, while a bare drain races the connection's read loop, which may
/// be enqueueing that very commit as the loop below sees an empty queue
/// and stops.
async fn answer_queued_commits(
    priority: &mpsc::Sender<Frame>,
    commits: &mut mpsc::Receiver<UploadCommit>,
    message: &str,
    kind: ErrorKind,
    mut signals: Option<&mut mpsc::Receiver<UploadSignal>>,
) -> Option<UploadSignal> {
    commits.close();
    let mut overtaken = None;
    while let Some(UploadCommit { req_id }) = commits.recv().await {
        let cancelled = reply(
            priority,
            &ControlMsg::Error {
                lasting_refusal: false,
                create_unaccepted: false,
                req_id,
                message: message.to_string(),
                kind,
            },
            signals.as_deref_mut(),
        )
        .await;
        if cancelled.is_some() {
            signals = None;
            overtaken = cancelled;
        }
    }
    overtaken
}

/// Stage one upload's file: the whole of `BeginUpload`'s side-effecting
/// half.
///
/// Runs under the session's LIFECYCLE claim (`Supervisor::lifecycle_locks`)
/// and that is what makes "nothing recreates the attachments directory
/// after a delete removed it" true rather than merely likely. Delete holds
/// the same claim for its entire run, so this either happens wholly before
/// a delete (and is then cancelled and swept by it) or wholly after (and
/// finds no session at all). Without the claim there is an interleaving
/// where this creates the directory in the gap between the delete
/// detaching it and the delete removing the session's row. Staging rechecks
/// the row under the claim, so a begin admitted after delete drained the
/// transfer table must not start writing when the claim is released.
///
/// The claim is released the moment the staging file exists: a transfer
/// holds no lifecycle claim while it streams, or a large upload would
/// block that session's stop, restart, and delete for its entire duration.
///
/// ## The publish directory is canonicalized here, once
///
/// `UploadCommitted::path` is a binding promise of the RAW ABSOLUTE
/// host-side path, and the state directory is whatever the operator
/// passed — `--state-dir ./state` is a perfectly ordinary invocation, and
/// resolving it lazily would hand the client a path that is only correct
/// relative to a working directory it knows nothing about. Canonicalizing
/// the directory (which exists by this point) resolves that, plus any
/// symlinks in it, once per transfer rather than per commit.
async fn stage_upload(
    sup: &Arc<Supervisor>,
    request: &UploadRequest,
    signals: &mut mpsc::Receiver<UploadSignal>,
) -> Result<crate::files::StagedStream, StageFailure> {
    let session_id = &request.session_id;
    // Waiting for the claim is interruptible, and must be: a delete that
    // is already running holds it and waits for THIS transfer to finish,
    // so a plain await here would deadlock the two against each other.
    let lifecycle = tokio::select! {
        biased;
        signal = signals.recv() => {
            let session_gone = signal.is_some_and(|signal| signal.session_gone);
            return Err(StageFailure::Cancelled(if session_gone {
                RequestError::new(
                    ErrorKind::NotFound,
                    format!(
                        "session {} is being deleted, so this upload did not start",
                        truncate_for_error(session_id)
                    ),
                )
            } else {
                RequestError::new(
                    ErrorKind::InvalidRequest,
                    "this upload was cancelled before it could start".to_string(),
                )
            }));
        }
        claim = sup.lifecycle_locks.claim(session_id) => claim,
    };
    stage_claimed(sup, request, lifecycle)
        .await
        .map_err(StageFailure::Refused)
}

/// Why staging produced no file. The two need different replies:
/// a refusal waits for room like any other reply (and still gives way to a
/// later cancellation), while a cancellation was already taken, so its
/// reply must not wait at all (see [`reply`]).
enum StageFailure {
    Cancelled(RequestError),
    Refused(RequestError),
}

/// [`stage_upload`] once the session's lifecycle claim is held, which it
/// keeps until the staging file exists. Recheck retirement under that claim:
/// admission must grant no filesystem authority from an old container row.
async fn stage_claimed(
    sup: &Arc<Supervisor>,
    request: &UploadRequest,
    _lifecycle: super::core::KeyedGuard,
) -> Result<crate::files::StagedStream, RequestError> {
    let session_id = &request.session_id;
    let entry = sup
        .sessions
        .lock()
        .await
        .get(session_id)
        .cloned()
        .ok_or_else(|| {
            RequestError::new(
                ErrorKind::NotFound,
                format!("no such session: {}", truncate_for_error(session_id)),
            )
        })?;
    super::core::require_active_launch(&entry.info.launch)?;
    let dir = crate::attachments::session_dir(&sup.state_dir, session_id);
    crate::attachments::ensure_session_dirs(&sup.state_dir, session_id)
        .await
        .map_err(|e| {
            RequestError::new(
                ErrorKind::Internal,
                format!(
                    "could not prepare this session's attachments directory ({}): {e}",
                    dir.display()
                ),
            )
        })?;
    let publish_dir = tokio::fs::canonicalize(&dir).await.map_err(|e| {
        RequestError::new(
            ErrorKind::Internal,
            format!(
                "could not resolve this session's attachments directory ({}): {e}",
                dir.display()
            ),
        )
    })?;
    // Checked once the real path is known, because the published path is
    // the PRODUCT here: `UploadCommitted::path` is UTF-8 by the protocol's
    // own path contract, and a path that merely resembles the real one is
    // worse than a refusal. It fails BEFORE any file is created.
    //
    // Defence in depth, and known to be: the only way here is a non-UTF-8
    // state directory, and supervisor startup refuses one, so no session on
    // such a directory exists to upload into — pinned by
    // `a_non_utf8_state_directory_is_refused_before_a_supervisor_starts`.
    // Kept anyway because this check is one line and the alternative, if
    // that ever changes, is a client inserting a path to a file that is
    // not there.
    if publish_dir.to_str().is_none() {
        return Err(RequestError::new(
            ErrorKind::Internal,
            format!(
                "this supervisor's attachments directory ({}) is not valid UTF-8, so an \
                 uploaded file's path could not be reported; nothing was stored",
                publish_dir.display()
            ),
        ));
    }
    let staging = publish_dir.join(
        crate::attachments::staging_dir(&sup.state_dir, session_id)
            .file_name()
            .expect("the staging directory always has a final component"),
    );
    let seam = Arc::clone(&sup.seams.upload_fs);
    let name = request.name.clone();
    let publish_for_task = publish_dir.clone();
    tokio::task::spawn_blocking(move || {
        crate::files::StagedStream::create(&staging, &publish_for_task, &name, &*seam)
    })
    .await
    .unwrap_or_else(|join| Err(std::io::Error::other(join)))
    .map_err(|e| {
        RequestError::new(
            ErrorKind::Internal,
            format!(
                "could not stage this upload under {}: {e}",
                publish_dir.display()
            ),
        )
    })
}

/// Why a commit published nothing it can name.
struct PublishFailure {
    message: String,
    /// The attachment is certainly not on the disk, rather than possibly there
    /// although its path isn't known.
    nothing_stored: bool,
}

/// How a bounded, cancellable disk stage ended.
///
/// `Cancelled` and `Failed` both mean the caller no longer holds the
/// stream: see [`await_disk_stage`] for why abandoning it is the only
/// safe answer to a blocking operation that has outlived its bound.
enum DiskStage<T> {
    Done(T),
    Cancelled(UploadSignal),
    Failed(String),
}

/// Await one blocking disk operation under BOTH a cancellation signal and
/// a time bound.
///
/// Neither guard is optional. Without the signal, a `write` on a wedged
/// filesystem is a window in which a session delete cannot proceed — it
/// waits for this transfer, which waits for the disk. Without the bound, a
/// transfer that is neither cancelled nor progressing sits in the same
/// window forever, invisible to the progress timeout (which only runs
/// between steps, not inside one).
///
/// What "cancel" can honestly mean here is the subtle part: a blocking
/// thread cannot be interrupted, so this ABANDONS the operation rather
/// than stopping it. Dropping the join handle leaves the closure to finish
/// in the blocking pool and drop the [`crate::files::StagedStream`] it
/// owns. Before publication, `Drop` attempts to remove only the staging
/// file, and no later caller can publish that stream. During publication,
/// however, the closure may already have linked the complete attachment,
/// or may still do so. Neither dropping the handle nor the stream rolls
/// that back. The caller must report an unknown publication outcome, not
/// infer that nothing was stored from an interrupted wait.
async fn await_disk_stage<T>(
    bound: Duration,
    signals: &mut mpsc::Receiver<UploadSignal>,
    handle: tokio::task::JoinHandle<T>,
) -> DiskStage<T> {
    let mut handle = handle;
    tokio::select! {
        biased;
        signal = signals.recv() => {
            DiskStage::Cancelled(signal.unwrap_or_else(cancelled_without_a_reason))
        }
        joined = &mut handle => match joined {
            Ok(value) => DiskStage::Done(value),
            // A panic does not establish whether publication happened.
            // The stream's `Drop` attempts staging cleanup, not rollback.
            Err(join) => DiskStage::Failed(format!("{join}")),
        },
        _ = tokio::time::sleep(bound) => DiskStage::Failed(format!(
            "the filesystem did not answer within {bound:?}"
        )),
    }
}

/// Write one chunk, off the async runtime's worker threads and under
/// [`await_disk_stage`]'s two guards.
///
/// `spawn_blocking` per chunk rather than once per transfer because the
/// stream is driven by messages, not by a blocking read loop: the file
/// write is the only blocking part, and a slow or stalled disk must not
/// occupy a runtime worker that other sessions' terminals are sharing. The
/// stream is moved in and back out (rather than borrowed) because
/// `spawn_blocking` needs a `'static` closure; every non-`Done` outcome
/// keeps it — `StagedStream::write_chunk` has already cleaned up after a
/// failure, and an abandoned closure cleans up when it finally drops — so
/// the caller can never publish a stream whose content has a hole in it.
async fn write_upload_chunk(
    sup: &Arc<Supervisor>,
    mut staged: crate::files::StagedStream,
    bytes: Vec<u8>,
    signals: &mut mpsc::Receiver<UploadSignal>,
) -> DiskStage<crate::files::StagedStream> {
    let seam = Arc::clone(&sup.seams.upload_fs);
    let handle = tokio::task::spawn_blocking(move || {
        let result = staged.write_chunk(&*seam, &bytes);
        (staged, result)
    });
    match await_disk_stage(sup.timeouts.upload_disk_stage, signals, handle).await {
        DiskStage::Done((staged, Ok(()))) => DiskStage::Done(staged),
        DiskStage::Done((_, Err(e))) => DiskStage::Failed(format!("{e}")),
        DiskStage::Cancelled(signal) => DiskStage::Cancelled(signal),
        DiskStage::Failed(reason) => DiskStage::Failed(reason),
    }
}

/// Verify and publish a finished transfer — `CommitUpload`'s whole
/// contract.
///
/// Definite refusals publish nothing and attempt staging cleanup:
///
/// 1. **The session was deleted underneath the transfer.** Taken under the
///    session's lifecycle claim, so a delete and a commit racing resolve to
///    one honest winner rather than a file published into a directory
///    that is being removed.
/// 2. **The declared size does not match what arrived.** Short or long,
///    both are a mismatch (`BeginUpload`'s `size` is a declaration the
///    commit verifies byte-for-byte), never a published file.
/// 3. **The publication itself failed** — a full disk at the fsync, a
///    vanished directory, or a candidate list exhausted by collisions. The
///    client gets `UploadAborted` before this commit's `Error`: the `Error`
///    has the same kind as an unconfirmed publication's, and the helm needs
///    to know which one it was (R-69QAJ).
///
/// Cancellation or failure of the wait after publication starts is
/// different: the blocking operation may still publish a complete file.
/// No path is acknowledged, and retrying may create another copy.
async fn commit_upload(
    sup: &Arc<Supervisor>,
    priority: &mpsc::Sender<Frame>,
    request: &UploadRequest,
    staged: crate::files::StagedStream,
    received: u64,
    req_id: u64,
    signals: &mut mpsc::Receiver<UploadSignal>,
) -> bool {
    let session_id = &request.session_id;
    // Interruptible for `stage_upload`'s reason: a delete already holding
    // this claim is waiting for this very transfer to end.
    let lifecycle = tokio::select! {
        biased;
        signal = signals.recv() => {
            let signal = signal.unwrap_or_else(cancelled_without_a_reason);
            abandon_upload(sup, staged).await;
            warn!(
                session = %session_id, transfer = request.transfer, channel = request.channel,
                received_bytes = received, reason = %signal.reason,
                "attachment upload lost its commit to a cancellation"
            );
            // A correlated `Error`, not an `UploadAborted`: the commit is
            // a request with a `req_id` waiting on it, and answering that
            // is what tells the client its paste failed. Queued only if
            // there is room, as every cancelled transfer's goodbye is
            // (see `reply`).
            reply(
                priority,
                &ControlMsg::Error {
                    req_id,
                    lasting_refusal: false,
                    create_unaccepted: false,
                    message: if signal.session_gone {
                        format!(
                            "session {} was being deleted while this upload was in flight; \
                             nothing was published",
                            truncate_for_error(session_id)
                        )
                    } else {
                        format!("this upload was cancelled: {}", signal.reason)
                    },
                    kind: if signal.session_gone {
                        ErrorKind::NotFound
                    } else {
                        ErrorKind::InvalidRequest
                    },
                },
                None,
            )
            .await;
            return signal.session_gone;
        }
        claim = sup.lifecycle_locks.claim(session_id) => claim,
    };
    let refusal = if !sup.sessions.lock().await.contains_key(session_id) {
        Some(RequestError::new(
            ErrorKind::NotFound,
            format!(
                "session {} was deleted while this upload was in flight; nothing was published",
                truncate_for_error(session_id)
            ),
        ))
    } else if received != request.size {
        Some(RequestError::new(
            ErrorKind::InvalidRequest,
            format!(
                "this upload declared {} bytes but {received} arrived; nothing was published",
                request.size
            ),
        ))
    } else {
        None
    };
    if let Some(refusal) = refusal {
        let session_gone = refusal.kind == ErrorKind::NotFound;
        abandon_upload(sup, staged).await;
        // Released before the reply, as on the publication path: a Delete
        // must take this claim before it can signal this transfer, so a
        // reply waiting for room under it could never be interrupted.
        drop(lifecycle);
        warn!(
            session = %session_id, transfer = request.transfer, channel = request.channel,
            received_bytes = received, declared_bytes = request.size,
            reason = %refusal.message, "attachment upload failed at commit"
        );
        let overtaken = reply(
            priority,
            &ControlMsg::Error {
                lasting_refusal: false,
                create_unaccepted: false,
                req_id,
                message: refusal.message,
                kind: refusal.kind,
            },
            Some(signals),
        )
        .await;
        return session_gone || overtaken.is_some_and(|signal| signal.session_gone);
    }

    // The publication itself is bounded, and the claim is what makes the
    // bound matter: fsync and link are blocking calls on a filesystem that
    // can wedge, and every one of this session's lifecycle operations —
    // stop, restart, delete — is queued behind this claim while they run.
    // An unbounded hold would let one stuck disk make a session
    // unmanageable. Past the bound the wait ends, but the abandoned
    // operation may still publish a complete attachment. Staging cleanup
    // does not undo its hard link (`await_disk_stage`).
    let seam = Arc::clone(&sup.seams.upload_fs);
    let name = request.name.clone();
    let handle = tokio::task::spawn_blocking(move || {
        staged.publish_no_clobber(&*seam, crate::attachments::name_candidates(&name))
    });
    // `publish_no_clobber` fails only before the final name exists, so its own
    // error settles that nothing was stored. A wait that ended first does not.
    let published = match await_disk_stage(sup.timeouts.upload_disk_stage, signals, handle).await {
        DiskStage::Done(result) => result.map_err(|e| PublishFailure {
            message: format!("could not publish this upload: {e}; nothing was stored"),
            nothing_stored: true,
        }),
        DiskStage::Cancelled(signal) => {
            drop(lifecycle);
            warn!(
                session = %session_id, transfer = request.transfer, channel = request.channel,
                received_bytes = received, reason = %signal.reason,
                "attachment upload was cancelled mid-publication"
            );
            reply(
                priority,
                &ControlMsg::Error {
                    lasting_refusal: false,
                    create_unaccepted: false,
                    req_id,
                    message: if signal.session_gone {
                        format!(
                            "session {} was being deleted while this upload was publishing; \
                             publication completion is unknown",
                            truncate_for_error(session_id)
                        )
                    } else {
                        format!(
                            "this upload was cancelled: {}; publication completion is unknown; \
                             a complete attachment may remain until session deletion, and \
                             retrying may create another copy",
                            signal.reason
                        )
                    },
                    // The disk task can still publish while the session is
                    // being deleted. Internal keeps the outcome unknown to
                    // clients.
                    kind: ErrorKind::Internal,
                },
                None,
            )
            .await;
            return signal.session_gone;
        }
        DiskStage::Failed(reason) => Err(PublishFailure {
            message: format!(
                "could not confirm publication of this upload: {reason}; a complete attachment \
                 may remain until session deletion, and retrying may create another copy"
            ),
            nothing_stored: false,
        }),
    };
    // Released before the reply: nothing below touches the session, and
    // the claim is contended by every lifecycle operation on it.
    drop(lifecycle);
    let path = match published {
        Ok(path) => path,
        Err(PublishFailure {
            message,
            nothing_stored,
        }) => {
            warn!(
                session = %session_id, transfer = request.transfer, channel = request.channel,
                received_bytes = received, error = %message,
                "attachment upload commit was not acknowledged"
            );
            let mut signals = Some(signals);
            let mut overtaken = None;
            // The commit's `Error` has the same kind either way, so
            // `UploadAborted` is what tells the helm that nothing was stored
            // (R-69QAJ). First, because the helm looks for it when the
            // `Error` arrives, and with the same words, because the helm may
            // show either.
            if nothing_stored {
                overtaken = reply(
                    priority,
                    &ControlMsg::UploadAborted {
                        channel: request.channel,
                        reason: message.clone(),
                    },
                    signals.as_deref_mut(),
                )
                .await;
                if overtaken.is_some() {
                    signals = None;
                }
            }
            let overtaken = overtaken.or(reply(
                priority,
                &ControlMsg::Error {
                    lasting_refusal: false,
                    create_unaccepted: false,
                    req_id,
                    message,
                    kind: ErrorKind::Internal,
                },
                signals,
            )
            .await);
            return overtaken.is_some_and(|signal| signal.session_gone);
        }
    };
    // UTF-8 by construction — `stage_upload` refused a non-UTF-8
    // directory before anything was created, and every published name is
    // ASCII by sanitizing — so this cannot fail. Handled rather than
    // unwrapped anyway: an `expect` here would turn a future change to
    // either of those two properties into a supervisor panic instead of a
    // failed paste.
    let Some(path) = path.to_str().map(str::to_string) else {
        warn!(
            session = %session_id, transfer = request.transfer,
            "attachment published under a non-UTF-8 path"
        );
        return reply(
            priority,
            &ControlMsg::Error {
                lasting_refusal: false,
                create_unaccepted: false,
                req_id,
                message: format!(
                    "this upload published under a path that is not valid UTF-8 ({}), which \
                     cannot be reported over this protocol",
                    path.display()
                ),
                kind: ErrorKind::Internal,
            },
            Some(signals),
        )
        .await
        .is_some_and(|signal| signal.session_gone);
    };
    info!(
        session = %session_id, transfer = request.transfer, channel = request.channel,
        bytes = received, name = %request.name, path = %path,
        "attachment upload published"
    );
    // Published: a cancellation that overtakes this reply cannot undo that,
    // it only ends the wait for room so a Delete is not held up by it.
    reply(
        priority,
        &ControlMsg::UploadCommitted { req_id, path },
        Some(signals),
    )
    .await
    .is_some_and(|signal| signal.session_gone)
}

/// How many times [`abandon_upload`] retries a removal that failed.
///
/// Cleanup failures on a local state directory are transient or
/// permanent, and a couple of immediate retries separate the two cheaply:
/// a momentary error clears, while a read-only mount or a vanished
/// directory does not, and nothing here can fix the latter. Small and
/// unspaced on purpose — this runs on the path that is about to tell a
/// client its upload failed, and a client waiting out a backoff schedule
/// for debris cleanup would be a worse bargain than the debris.
const ABANDON_ATTEMPTS: usize = 3;

/// Remove a transfer's staging file, off the runtime's worker threads.
///
/// Retried a few times and then LOGGED rather than propagated: every
/// caller is already ending the transfer for some other reason, and there
/// is no answer a client could act on ("your upload failed, and also we
/// left a file somewhere you cannot see" is not one). The honest contract
/// is therefore cleanup-attempt-plus-backstop, and it is stated as such
/// wherever it is promised — `StagedStream`'s docs, `ControlMsg::
/// UploadAborted`'s, and here — rather than claimed as a guarantee: what
/// survives a removal this cannot perform is a file in the reserved
/// staging directory, which `attachments::reconcile_at_startup` removes.
async fn abandon_upload(sup: &Arc<Supervisor>, staged: crate::files::StagedStream) {
    // Captured before the stream is consumed: every retry below works on
    // the path, since `abandon` takes the stream by value and there is no
    // second one to hand back.
    let path = staged.temp_path().to_path_buf();
    let seam = Arc::clone(&sup.seams.upload_fs);
    match tokio::task::spawn_blocking(move || staged.abandon(&*seam)).await {
        Ok(Ok(())) => return,
        Ok(Err(_)) => {}
        Err(join) => {
            // The blocking task panicked, taking the stream with it — its
            // own `Drop` already attempted the removal.
            warn!(error = %join, "the staging-file cleanup task failed");
            return;
        }
    }
    for attempt in 2..=ABANDON_ATTEMPTS {
        let seam = Arc::clone(&sup.seams.upload_fs);
        let retry_path = path.clone();
        let removed = tokio::task::spawn_blocking(move || {
            crate::files::FaultSeam::remove_temp(&*seam, &retry_path)
        })
        .await;
        match removed {
            Ok(Ok(())) => return,
            // Somebody else got there first (a concurrent reconciliation,
            // or the stream's own `Drop`), which is the outcome this
            // wanted.
            Ok(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => return,
            Ok(Err(e)) if attempt == ABANDON_ATTEMPTS => {
                warn!(
                    path = %path.display(), error = %e, attempts = attempt,
                    "could not remove an abandoned upload's staging file; the next startup will \
                     reconcile it"
                );
                return;
            }
            Ok(Err(_)) => continue,
            Err(join) => {
                warn!(error = %join, "the staging-file cleanup task failed");
                return;
            }
        }
    }
}

/// Cancel every upload in flight for `session_id` and wait for each to
/// finish cleaning up.
///
/// The cancellation step after a whole-session teardown's refusal-prone
/// read-only preflights and before destructive cleanup. Once this returns,
/// the async transfer tasks have ended. Blocking disk operations abandoned by those
/// tasks may still finish, including publication; this wait does not join
/// them or undo a completed attachment. Delete removes attachments through
/// its ordinary directory teardown. A late commit is told about the Delete
/// rather than receiving a generic transfer failure.
///
/// `reason` reaches the client before the Delete's outcome is known, so it
/// must be true whether or not the Delete succeeds.
///
/// Callers must hold the session's lifecycle claim, which is what keeps a
/// NEW transfer from staging into the directory between this call and the
/// delete that follows it (see `stage_upload`).
pub(crate) async fn abort_session_uploads(sup: &Supervisor, session_id: &str, reason: &str) {
    let doomed: Vec<UploadHandle> = {
        let mut uploads = sup.uploads.lock().await;
        uploads
            .extract_if(|_, handle| handle.session == session_id)
            .map(|(_, handle)| handle)
            .collect()
    };
    // Signalled for ALL of them before ANY is waited on, like the
    // attachment teardown: the waits are sequential, so signalling inside
    // the same loop would leave the later transfers still writing while
    // the earlier ones are already gone.
    for handle in &doomed {
        // `try_send` never blocks and never needs to: a full signal queue
        // already holds a cancellation, which is all this call wanted.
        let _ = handle.signals.try_send(UploadSignal {
            reason: reason.to_string(),
            tell_client: true,
            session_gone: true,
        });
    }
    for handle in doomed {
        // The task signals completion by DROPPING its sender, so the
        // error is the expected outcome; a value can never arrive
        // (`Infallible`).
        let _ = handle.finished.await;
    }
}

/// Retire this connection's finished upload routes.
///
/// Called once per read-loop iteration, like [`reap_finished_tasks`]. What
/// it does NOT do is remove a finished route outright: a tombstone is what
/// lets a commit that arrives after its transfer died be told WHY (a
/// session delete, rather than a generic "no upload here" — PLAN_M4.md
/// item 4), and the channel is legitimately reusable the moment the
/// transfer ends, which `BeginUpload` handles by replacing the tombstone.
///
/// So this only bounds them: the oldest tombstones past
/// [`MAX_UPLOAD_TOMBSTONES`] are evicted, since a client that never reuses
/// a channel number would otherwise accumulate one entry per upload for
/// the life of the connection. An evicted tombstone costs a less specific
/// error message, nothing more.
pub(crate) fn prune_finished_uploads(routes: &mut HashMap<u32, UploadRoute>) {
    let mut tombstones: Vec<(u64, u32)> = routes
        .iter()
        .filter(|(_, route)| !route.is_live())
        .map(|(channel, route)| (route.admitted, *channel))
        .collect();
    if tombstones.len() <= MAX_UPLOAD_TOMBSTONES {
        return;
    }
    // Live routes hold active transfers, not retained receipts. They must not
    // make an otherwise in-bounds tombstone set evict extra client diagnostics.
    let excess = tombstones.len() - MAX_UPLOAD_TOMBSTONES;
    tombstones.sort_unstable();
    for (_, channel) in tombstones.into_iter().take(excess) {
        routes.remove(&channel);
    }
}

/// The `Error` a `CommitUpload` gets when its channel carries no live
/// transfer.
///
/// Two genuinely different situations, and the distinction is the whole
/// reason this is not one flat message: a commit that raced a session
/// DELETE must say so (PLAN_M4.md item 4 — a commit racing deletion fails
/// with the session-gone error), because the client's paste failed for a
/// reason it can explain to the user, while a commit for a channel that
/// never carried an upload is an ordinary client bug.
///
/// The answer comes from the channel's own TOMBSTONE rather than from the
/// session map, which is what makes it stable: by the time a client's
/// commit arrives, the session it names may have been deleted, or kept by a
/// Delete that failed, and asking "does this session exist now?" would
/// answer a different question than "what happened to this transfer?".
///
/// A deletion tombstone does not record whether publication had started,
/// so it cannot promise that the transfer never published a file. Nor does
/// it record how the Delete ended, so the message says only that one was
/// under way.
pub(crate) fn commit_without_upload(
    route: Option<&UploadRoute>,
    channel: u32,
) -> (String, ErrorKind) {
    match route {
        Some(route) if route.outcome.session_gone() => (
            format!(
                "session {} was being deleted while this upload was in flight",
                truncate_for_error(&route.session)
            ),
            ErrorKind::NotFound,
        ),
        _ => (
            format!("no upload is in flight on channel {channel}"),
            ErrorKind::InvalidRequest,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A route for the tests below, live unless `ended` says otherwise.
    ///
    /// Built by hand rather than through a real transfer because what
    /// these tests are about is the CONNECTION's bookkeeping — which
    /// entries linger, which answer a commit, which count against
    /// admission — and a real transfer would drag a session, a
    /// filesystem, and a task in to prove none of it.
    fn test_route(channel: u32, ended: Option<bool>) -> UploadRoute {
        let (commits, _commits_rx) = mpsc::channel::<UploadCommit>(1);
        let (signals, _signals_rx) = mpsc::channel::<UploadSignal>(1);
        // The receivers are dropped with this call, which is exactly what
        // a finished transfer leaves behind.
        let outcome = UploadOutcome::live();
        if let Some(session_gone) = ended {
            outcome.end(session_gone);
        }
        UploadRoute {
            transfer: u64::from(channel),
            session: "session-1".to_string(),
            inbox: Weak::new(),
            commits,
            signals,
            outcome,
            answered: false,
            admitted: u64::from(channel),
        }
    }

    /// A send stuck behind a full queue gives way to a cancellation.
    ///
    /// Why it matters: this is the one wait inside a streaming transfer that
    /// used to ignore its signal (the per-chunk ack), and a Delete parked on
    /// the transfer inherited it until the connection's stall timeout.
    /// Specified, without any scheduling race: against a full one-slot queue
    /// the send is pending after a poll; once a signal is queued, the same
    /// send resolves to that signal, and the queue still holds only what was
    /// there before.
    #[farhelm_testtrace::test]
    async fn a_send_stuck_behind_a_full_queue_yields_to_a_cancellation() {
        let (priority, queued) = mpsc::channel::<Frame>(1);
        priority
            .try_send(Frame::control(&ControlMsg::UploadAck {
                channel: 1,
                received: 0,
            }))
            .unwrap();
        let (signals_tx, mut signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let ack = ControlMsg::UploadAck {
            channel: 1,
            received: 1,
        };
        let mut send = std::pin::pin!(send_upload_unless_cancelled(&priority, &ack, &mut signals));
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(send.as_mut().poll(cx).is_pending()))
                .await,
            "fixture premise: the send is waiting for room"
        );

        signals_tx
            .send(UploadSignal {
                reason: "the session is being deleted".to_string(),
                tell_client: true,
                session_gone: true,
            })
            .await
            .unwrap();
        let signal = tokio::time::timeout(Duration::from_secs(10), send)
            .await
            .expect("the send must give way to the cancellation, not wait for room")
            .expect("the cancellation must win");
        assert!(signal.session_gone);
        assert_eq!(
            queued.len(),
            1,
            "the stuck message must not have been queued"
        );
    }

    /// A commit waiting for its session's lifecycle claim ends on a
    /// cancellation even when its reply cannot be queued.
    ///
    /// Why it matters: Delete holds that claim while it waits for the
    /// transfer to finish. The commit's cancellation reply used to wait for
    /// room on the priority queue, so with a client that stopped reading,
    /// Delete sat out the connection's stall timeout. Specified: an empty
    /// upload whose `UploadStarted` fills a one-slot queue, with its commit
    /// parked on a claim the test holds, finishes promptly once a deletion
    /// signal arrives, and nothing more is queued.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_commit_waiting_for_the_claim_ends_on_cancellation_with_a_full_queue() {
        use super::super::core::tests::{StateDir, dummy_exe, entry_with};
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let mut entry = entry_with(None, crate::store::LastOutcome::Running);
        entry.info.id = "session-1".to_string();
        sup.sessions
            .lock()
            .await
            .insert("session-1".to_string(), Arc::new(entry));

        let (priority, queued) = mpsc::channel::<Frame>(1);
        let inbox = Arc::new(TcpRelayState::default());
        let (commits_tx, commits) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
        let (signals_tx, signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let (finished, mut finished_rx) = oneshot::channel();
        let transfer = tokio::spawn(run_upload(
            Arc::clone(&sup),
            priority,
            UploadRequest {
                req_id: 1,
                session_id: "session-1".to_string(),
                channel: 5,
                name: "empty.txt".to_string(),
                size: 0,
                transfer: 1,
            },
            UploadIntake {
                inbox: Arc::clone(&inbox),
                commits,
                signals,
            },
            finished,
            UploadOutcome::live(),
        ));

        // `UploadStarted` fills the only slot; staging has released the
        // claim by then, so the test can take it and park the commit.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        while queued.is_empty() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the transfer never started"
            );
            // sleep-ok: the transfer stages asynchronously; poll for its first frame inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let claim = sup.lifecycle_locks.claim("session-1").await;
        inbox.eof();
        commits_tx.send(UploadCommit { req_id: 2 }).await.unwrap();
        // Signal only after the transfer took the commit, so the
        // cancellation reaches the commit's wait for the claim rather than
        // the streaming loop.
        while commits_tx.capacity() < UPLOAD_COMMIT_QUEUE {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the transfer never took the commit"
            );
            // sleep-ok: the transfer receives the commit asynchronously; poll the queue's capacity inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        signals_tx
            .send(UploadSignal {
                reason: "the session is being deleted".to_string(),
                tell_client: true,
                session_gone: true,
            })
            .await
            .unwrap();

        let ended = tokio::time::timeout(Duration::from_secs(10), &mut finished_rx).await;
        drop(claim);
        assert!(
            ended.is_ok(),
            "the commit must end on the cancellation, not wait for the queue"
        );
        transfer.await.unwrap();
        assert_eq!(
            queued.len(),
            1,
            "nothing may be queued after the cancellation"
        );
    }

    /// A supervisor with one session, for the transfer tests below.
    async fn upload_fixture() -> (super::super::core::tests::StateDir, Arc<Supervisor>) {
        upload_fixture_with_seams(super::super::core::SupervisorSeams::default()).await
    }

    /// Keep the same session setup when a test needs to hold the disk work.
    async fn upload_fixture_with_seams(
        seams: super::super::core::SupervisorSeams,
    ) -> (super::super::core::tests::StateDir, Arc<Supervisor>) {
        use super::super::core::tests::{StateDir, dummy_exe, entry_with};
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(state.path(), dummy_exe(), Default::default(), seams)
            .await
            .expect("supervisor");
        let mut entry = entry_with(None, crate::store::LastOutcome::Running);
        entry.info.id = "session-1".to_string();
        sup.sessions
            .lock()
            .await
            .insert("session-1".to_string(), Arc::new(entry));
        (state, sup)
    }

    /// Ending a session's uploads signals all of them at once, returns only
    /// once every one has ended, and leaves other sessions' uploads alone.
    ///
    /// Why it matters: a Delete goes on to remove the session's attachments,
    /// so returning early would leave a transfer staging into a directory
    /// that is going away. The end-to-end test of a Delete doesn't show the
    /// difference, since its uploads end shortly after either way.
    ///
    /// Specified, without any scheduling race: of two uploads of one session
    /// and one of another, the call is pending after one poll with both of
    /// the first session's signalled; it stays pending when one of them
    /// ends, and returns when the other does. Whichever ends first, because
    /// a call that waited for only one of them would pass in one of the two
    /// orders. Both rounds register the two in the same order, so that the
    /// call goes through them in the same order too. The third upload keeps its entry and has no signal. "Ended"
    /// is the transfer's end, which the test stands in for by dropping its
    /// completion sender; a disk write that the transfer abandoned may still
    /// finish later.
    #[farhelm_testtrace::test]
    async fn a_sessions_uploads_are_all_cancelled_and_all_waited_for() {
        async fn register(
            sup: &Supervisor,
            transfer: u64,
            session: &str,
        ) -> (
            oneshot::Sender<std::convert::Infallible>,
            mpsc::Receiver<UploadSignal>,
        ) {
            let (signals, received) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
            let (running, finished) = oneshot::channel();
            sup.uploads.lock().await.insert(
                transfer,
                UploadHandle {
                    session: session.to_string(),
                    signals,
                    finished,
                },
            );
            (running, received)
        }

        let (_state, sup) = upload_fixture().await;
        let (_other_running, mut other_signals) = register(&sup, 3, "session-2").await;
        for ends_first in [1, 2] {
            let (one, mut one_signals) = register(&sup, 1, "session-1").await;
            let (two, mut two_signals) = register(&sup, 2, "session-1").await;
            let (first, second) = if ends_first == 1 {
                (one, two)
            } else {
                (two, one)
            };

            let mut abort = std::pin::pin!(abort_session_uploads(&sup, "session-1", "deleted"));
            assert!(
                std::future::poll_fn(|cx| std::task::Poll::Ready(
                    abort.as_mut().poll(cx).is_pending()
                ))
                .await,
                "both uploads still run"
            );
            for signals in [&mut one_signals, &mut two_signals] {
                let signal = signals
                    .try_recv()
                    .expect("each upload is told before any is waited for");
                assert!(signal.session_gone);
            }

            drop(first);
            assert!(
                std::future::poll_fn(|cx| std::task::Poll::Ready(
                    abort.as_mut().poll(cx).is_pending()
                ))
                .await,
                "one upload still runs after transfer {ends_first} ended"
            );
            drop(second);
            tokio::time::timeout(Duration::from_secs(10), abort)
                .await
                .expect("both uploads have ended");
        }

        assert!(
            sup.uploads.lock().await.keys().eq([&3]),
            "only the other session's upload is still registered"
        );
        assert!(
            other_signals.try_recv().is_err(),
            "the other session's upload is not cancelled"
        );
    }

    /// The complete attachment can already exist while its publication task
    /// is still running. Cancellation at that boundary must tell the caller
    /// the result is unknown, so it can account for the risk of a duplicate.
    #[farhelm_testtrace::test]
    async fn cancellation_during_publication_reports_an_unknown_outcome() {
        use super::super::core::SupervisorSeams;
        use std::path::Path;
        use std::sync::{Mutex, mpsc as blocking};

        /// Hold staging cleanup after the link has made the file visible.
        struct HoldCleanup {
            reached: mpsc::Sender<()>,
            release: Mutex<blocking::Receiver<()>>,
            cleaned: mpsc::Sender<()>,
        }
        impl crate::files::FaultSeam for HoldCleanup {
            fn remove_temp(&self, path: &Path) -> std::io::Result<()> {
                self.reached.try_send(()).unwrap();
                self.release
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(30))
                    .map_err(std::io::Error::other)?;
                std::fs::remove_file(path)?;
                self.cleaned.try_send(()).unwrap();
                Ok(())
            }
        }

        let (reached, mut held) = mpsc::channel(1);
        let (release, resume) = blocking::channel();
        let (cleaned, mut cleanup_done) = mpsc::channel(1);
        let (_state, sup) = upload_fixture_with_seams(SupervisorSeams {
            upload_fs: Arc::new(HoldCleanup {
                reached,
                release: Mutex::new(resume),
                cleaned,
            }),
            ..Default::default()
        })
        .await;
        let request = UploadRequest {
            req_id: 1,
            session_id: "session-1".to_string(),
            channel: 5,
            name: "empty.txt".to_string(),
            size: 0,
            transfer: 1,
        };
        let (priority, mut replies) = mpsc::channel(1);
        let (cancel, mut signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let staged = stage_upload(&sup, &request, &mut signals)
            .await
            .unwrap_or_else(|_| panic!("fixture must stage the upload"));
        let commit = commit_upload(&sup, &priority, &request, staged, 0, 2, &mut signals);
        tokio::pin!(commit);
        let published =
            crate::attachments::session_dir(&sup.state_dir, "session-1").join("empty.txt");
        tokio::time::timeout(Duration::from_secs(10), async {
            tokio::select! {
                reached = held.recv() => assert_eq!(reached, Some(())),
                _ = &mut commit => panic!("commit finished before the publication hold"),
            }
            assert!(published.is_file(), "premise: the hard link already exists");
            cancel.send(UploadSignal {
                reason: "the client cancelled".to_string(),
                tell_client: false,
                session_gone: false,
            }).await.unwrap();
            assert!(!commit.await, "a client cancellation leaves the session live");
            let reply: ControlMsg = serde_json::from_slice(&replies.try_recv().unwrap().body).unwrap();
            assert!(matches!(reply, ControlMsg::Error { req_id: 2, kind: ErrorKind::Internal, message, .. }
                if message.contains("publication completion is unknown")));
            release.send(()).unwrap();
            assert_eq!(cleanup_done.recv().await, Some(()));
            assert!(published.is_file(), "staging cleanup leaves the attachment");
        }).await.expect("the upload replies while publication is still held and then cleans up");
    }

    /// The deletion signal every test below sends.
    fn deletion() -> UploadSignal {
        UploadSignal {
            reason: "the session is being deleted".to_string(),
            tell_client: true,
            session_gone: true,
        }
    }

    /// A transfer cancelled while it waits to start ends at once even when
    /// its refusal cannot be queued.
    ///
    /// Why it matters: a Delete holds the session's lifecycle claim, which a
    /// new transfer needs to stage its file, and then waits for that
    /// transfer to finish. The transfer took the cancellation while waiting
    /// for the claim and then waited for room to report it, so with a full
    /// queue the Delete sat out the connection's stall timeout. Specified:
    /// with the claim held and the one-slot queue already full, a deletion
    /// signal ends the transfer promptly and nothing is queued.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_transfer_cancelled_before_staging_ends_with_a_full_queue() {
        let (_state, sup) = upload_fixture().await;
        let claim = sup.lifecycle_locks.claim("session-1").await;
        let (priority, queued) = mpsc::channel::<Frame>(1);
        priority
            .try_send(Frame::control(&ControlMsg::UploadAck {
                channel: 9,
                received: 0,
            }))
            .unwrap();
        let (_commits_tx, commits) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
        let (signals_tx, signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let (finished, mut finished_rx) = oneshot::channel();
        let transfer = tokio::spawn(run_upload(
            Arc::clone(&sup),
            priority,
            UploadRequest {
                req_id: 1,
                session_id: "session-1".to_string(),
                channel: 5,
                name: "file.txt".to_string(),
                size: 4,
                transfer: 1,
            },
            UploadIntake {
                inbox: Arc::default(),
                commits,
                signals,
            },
            finished,
            UploadOutcome::live(),
        ));
        signals_tx.send(deletion()).await.unwrap();

        let ended = tokio::time::timeout(Duration::from_secs(10), &mut finished_rx).await;
        drop(claim);
        assert!(
            ended.is_ok(),
            "the transfer must end on the cancellation, not wait for the queue"
        );
        transfer.await.unwrap();
        assert_eq!(
            queued.len(),
            1,
            "nothing may be queued after the cancellation"
        );
    }

    /// A published upload whose success reply is stuck behind a full queue
    /// still ends on a cancellation, and its file stays published.
    ///
    /// Why it matters: publication releases the session's claim, so a Delete
    /// can start while the reply waits for room, and it then waits for this
    /// transfer to finish. Specified: an empty upload whose `UploadStarted`
    /// fills a one-slot queue commits and publishes its file; a deletion
    /// signal then ends the transfer promptly, nothing more is queued, and
    /// the published file is still there (a cancellation cannot undo it).
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_published_upload_ends_on_cancellation_while_its_reply_waits() {
        let (_state, sup) = upload_fixture().await;
        let (priority, queued) = mpsc::channel::<Frame>(1);
        let inbox = Arc::new(TcpRelayState::default());
        let (commits_tx, commits) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
        let (signals_tx, signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let (finished, mut finished_rx) = oneshot::channel();
        let transfer = tokio::spawn(run_upload(
            Arc::clone(&sup),
            priority,
            UploadRequest {
                req_id: 1,
                session_id: "session-1".to_string(),
                channel: 5,
                name: "empty.txt".to_string(),
                size: 0,
                transfer: 1,
            },
            UploadIntake {
                inbox: Arc::clone(&inbox),
                commits,
                signals,
            },
            finished,
            UploadOutcome::live(),
        ));
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        while queued.is_empty() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the transfer never started"
            );
            // sleep-ok: the transfer stages asynchronously; poll for its first frame inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        inbox.eof();
        commits_tx.send(UploadCommit { req_id: 2 }).await.unwrap();
        let published =
            crate::attachments::session_dir(&sup.state_dir, "session-1").join("empty.txt");
        while !published.exists() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the upload never published"
            );
            // sleep-ok: publication runs on a blocking task; poll for the published file inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        // Publication releases the session's claim before its reply, so
        // holding the claim proves the transfer is past publishing and on
        // its success reply, exactly as a Delete finds it.
        let claim = tokio::time::timeout(
            Duration::from_secs(10),
            sup.lifecycle_locks.claim("session-1"),
        )
        .await
        .expect("publication must release the session's claim before replying");

        signals_tx.send(deletion()).await.unwrap();
        let ended = tokio::time::timeout(Duration::from_secs(10), &mut finished_rx).await;
        drop(claim);
        assert!(
            ended.is_ok(),
            "the transfer must end on the cancellation, not wait for the queue"
        );
        transfer.await.unwrap();
        assert_eq!(
            queued.len(),
            1,
            "nothing may be queued after the cancellation"
        );
        assert!(
            published.exists(),
            "a cancellation must not undo a publication"
        );
    }

    /// A refused commit gives up the session's claim before its reply, so a
    /// Delete can take the claim and cancel a reply stuck behind a full
    /// queue.
    ///
    /// Why it matters: Delete takes the session's lifecycle claim before it
    /// signals the session's transfers. A commit refused for a short upload
    /// used to reply while still holding that claim, so with a full queue
    /// the Delete could neither get the claim nor send the signal that would
    /// end the wait. Specified: a four-byte upload committed with nothing
    /// sent, its `UploadStarted` filling a one-slot queue, lets the test take
    /// the claim, and a deletion signal then ends the transfer promptly with
    /// nothing more queued.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_refused_commit_releases_the_claim_before_its_reply() {
        let (_state, sup) = upload_fixture().await;
        let (priority, queued) = mpsc::channel::<Frame>(1);
        let inbox = Arc::new(TcpRelayState::default());
        let (commits_tx, commits) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
        let (signals_tx, signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let (finished, mut finished_rx) = oneshot::channel();
        let transfer = tokio::spawn(run_upload(
            Arc::clone(&sup),
            priority,
            UploadRequest {
                req_id: 1,
                session_id: "session-1".to_string(),
                channel: 5,
                name: "short.txt".to_string(),
                size: 4,
                transfer: 1,
            },
            UploadIntake {
                inbox: Arc::clone(&inbox),
                commits,
                signals,
            },
            finished,
            UploadOutcome::live(),
        ));
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        while queued.is_empty() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the transfer never started"
            );
            // sleep-ok: the transfer stages asynchronously; poll for its first frame inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        // The staged file exists now; the refusal removes it while it still
        // holds the claim, so its disappearance proves the refusal ran and
        // that only the reply is left.
        let staging = crate::attachments::staging_dir(&sup.state_dir, "session-1");
        let staged_files = || std::fs::read_dir(&staging).map_or(0, |entries| entries.count());
        assert_eq!(
            staged_files(),
            1,
            "fixture premise: the upload staged a file"
        );
        inbox.eof();
        commits_tx.send(UploadCommit { req_id: 2 }).await.unwrap();
        while staged_files() != 0 {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the commit never refused the short upload"
            );
            // sleep-ok: the refusal runs on the transfer's task; poll for its cleanup inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let claim = tokio::time::timeout(
            Duration::from_secs(10),
            sup.lifecycle_locks.claim("session-1"),
        )
        .await
        .expect("a refused commit must not hold the claim while it waits to reply");

        signals_tx.send(deletion()).await.unwrap();
        let ended = tokio::time::timeout(Duration::from_secs(10), &mut finished_rx).await;
        drop(claim);
        assert!(
            ended.is_ok(),
            "the transfer must end on the cancellation, not wait for the queue"
        );
        transfer.await.unwrap();
        assert_eq!(
            queued.len(),
            1,
            "nothing may be queued after the cancellation"
        );
    }

    /// A reply that has room is sent even with a cancellation pending.
    ///
    /// Why it matters: many replies answer a request the client is still
    /// waiting on, its begin or its commit, and the client does not time
    /// that wait out. Dropping one while the queue had room would leave the
    /// request unanswered on a healthy connection. Specified: with room in
    /// the queue and a signal already waiting, the send queues the message
    /// and leaves the signal for the transfer's next wait.
    #[farhelm_testtrace::test]
    async fn a_reply_with_room_is_sent_despite_a_pending_cancellation() {
        let (priority, queued) = mpsc::channel::<Frame>(1);
        let (signals_tx, mut signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        signals_tx.send(deletion()).await.unwrap();
        let committed = ControlMsg::UploadCommitted {
            req_id: 2,
            path: "/tmp/x".to_string(),
        };
        assert!(
            send_upload_unless_cancelled(&priority, &committed, &mut signals)
                .await
                .is_none()
        );
        assert_eq!(queued.len(), 1, "the reply must be queued");
        assert!(
            signals.try_recv().is_ok(),
            "the signal must still be waiting"
        );
    }

    /// A cancellation ends a transfer whose acknowledgement is stuck behind
    /// a full queue, promptly and without sending anything.
    ///
    /// Why it matters: the connection's priority queue is bounded, and a
    /// viewer that stops reading fills it. The per-chunk ack used to be a
    /// bare send, the one wait in a transfer that ignored its signal, so a
    /// Delete of that session sat on the transfer's `finished` until the
    /// connection's writer-stall timeout. Specified: with a one-slot queue
    /// already holding `UploadStarted` and nobody reading, a chunk's ack
    /// cannot be sent; a session-deletion signal then ends the transfer
    /// well within a bound far shorter than that timeout (with no writer
    /// here, the unfixed transfer never ends at all), and no further frame
    /// is queued. The signal may land while the chunk is still being
    /// written rather than at the ack; that path ends through the same
    /// cancellation, whose goodbye must not wait for room either, so the
    /// assertion holds for both interleavings.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn a_cancellation_overtakes_an_ack_stuck_behind_a_full_queue() {
        use super::super::core::tests::{StateDir, dummy_exe, entry_with};
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        let mut entry = entry_with(None, crate::store::LastOutcome::Running);
        entry.info.id = "session-1".to_string();
        sup.sessions
            .lock()
            .await
            .insert("session-1".to_string(), Arc::new(entry));

        let (priority, queued) = mpsc::channel::<Frame>(1);
        let inbox = Arc::new(TcpRelayState::default());
        let (_commits_tx, commits) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
        let (signals_tx, signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let (finished, mut finished_rx) = oneshot::channel();
        let transfer = tokio::spawn(run_upload(
            Arc::clone(&sup),
            priority,
            UploadRequest {
                req_id: 1,
                session_id: "session-1".to_string(),
                channel: 5,
                name: "file.txt".to_string(),
                size: 4,
                transfer: 1,
            },
            UploadIntake {
                inbox: Arc::clone(&inbox),
                commits,
                signals,
            },
            finished,
            UploadOutcome::live(),
        ));

        // `UploadStarted` takes the only slot; nothing reads it.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        while queued.is_empty() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the transfer never started"
            );
            // sleep-ok: the transfer stages asynchronously; poll for its first frame inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        inbox.push(b"ab");
        // Once the bytes are in the staged file, the transfer is finishing
        // that write or stuck on the ack, for which there is no room.
        let staging = crate::attachments::staging_dir(&sup.state_dir, "session-1");
        let written = || {
            std::fs::read_dir(&staging)
                .into_iter()
                .flatten()
                .filter_map(|entry| entry.ok()?.metadata().ok())
                .map(|metadata| metadata.len())
                .sum::<u64>()
        };
        while written() < 2 {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the transfer never wrote the chunk"
            );
            // sleep-ok: the transfer writes the chunk asynchronously; poll the staged file inside the deadline.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        signals_tx
            .send(UploadSignal {
                reason: "the session is being deleted".to_string(),
                tell_client: true,
                session_gone: true,
            })
            .await
            .unwrap();
        let ended = tokio::time::timeout(Duration::from_secs(10), &mut finished_rx).await;
        assert!(
            ended.is_ok(),
            "the transfer must end promptly once cancelled, not wait for the queue"
        );
        transfer.await.unwrap();
        assert_eq!(
            queued.len(),
            1,
            "nothing may be queued after the cancellation"
        );
    }

    /// Hold a transfer's first disk write, so that what arrives meanwhile has
    /// to wait in the upload's receiving queue.
    struct HoldFirstWrite {
        reached: mpsc::Sender<()>,
        release: std::sync::Mutex<Option<std::sync::mpsc::Receiver<()>>>,
    }

    impl crate::files::FaultSeam for HoldFirstWrite {
        fn write(&self, file: &mut std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
            let held = self.release.lock().unwrap().take();
            if let Some(release) = held {
                self.reached.try_send(()).unwrap();
                release
                    .recv_timeout(Duration::from_secs(30))
                    .map_err(std::io::Error::other)?;
            }
            std::io::Write::write_all(file, bytes)
        }
    }

    /// One running upload whose first write is held, reached through the same
    /// route as a connection's.
    struct HeldUpload {
        _state: super::super::core::tests::StateDir,
        sup: Arc<Supervisor>,
        route: UploadRoute,
        replies: mpsc::Receiver<Frame>,
        release: std::sync::mpsc::Sender<()>,
        transfer: tokio::task::JoinHandle<()>,
    }

    /// Start an upload of `size` bytes, send its first byte, and return once
    /// the write of that byte is held.
    async fn held_upload(size: u64) -> HeldUpload {
        use super::super::core::SupervisorSeams;
        let (reached, mut held) = mpsc::channel(1);
        let (release, resume) = std::sync::mpsc::channel();
        let (state, sup) = upload_fixture_with_seams(SupervisorSeams {
            upload_fs: Arc::new(HoldFirstWrite {
                reached,
                release: std::sync::Mutex::new(Some(resume)),
            }),
            ..Default::default()
        })
        .await;
        let inbox = Arc::new(TcpRelayState::default());
        let (commits_tx, commits) = mpsc::channel(UPLOAD_COMMIT_QUEUE);
        let (signals_tx, signals) = mpsc::channel(UPLOAD_SIGNAL_QUEUE);
        let (finished, _) = oneshot::channel();
        // Roomy enough that no reply of these tests ever waits.
        let (priority, mut replies) = mpsc::channel(4096);
        let outcome = UploadOutcome::live();
        let route = UploadRoute {
            transfer: 1,
            session: "session-1".to_string(),
            inbox: Arc::downgrade(&inbox),
            commits: commits_tx,
            signals: signals_tx,
            outcome: outcome.clone(),
            answered: false,
            admitted: 1,
        };
        let transfer = tokio::spawn(run_upload(
            Arc::clone(&sup),
            priority,
            UploadRequest {
                req_id: 1,
                session_id: "session-1".to_string(),
                channel: 5,
                name: "pieces.bin".to_string(),
                size,
                transfer: 1,
            },
            UploadIntake {
                inbox,
                commits,
                signals,
            },
            finished,
            outcome,
        ));
        assert!(matches!(
            next_reply(&mut replies).await,
            ControlMsg::UploadStarted { req_id: 1, .. }
        ));
        route.receive(b"0");
        tokio::time::timeout(Duration::from_secs(10), held.recv())
            .await
            .expect("the first byte must reach the disk write")
            .unwrap();
        HeldUpload {
            _state: state,
            sup,
            route,
            replies,
            release,
            transfer,
        }
    }

    /// The transfer's next message to its client.
    async fn next_reply(replies: &mut mpsc::Receiver<Frame>) -> ControlMsg {
        let frame = tokio::time::timeout(Duration::from_secs(10), replies.recv())
            .await
            .expect("the transfer must answer")
            .expect("the transfer must not end without an answer");
        farhelm_proto::io::parse_control(&frame).unwrap()
    }

    /// Spec: with one write held, far more short pieces than one window's
    /// worth of full-size chunks, all within the credit window, and then the
    /// commit, publish the whole file. The last acknowledgement covers all of
    /// it.
    ///
    /// Why: a sender may fill its window with frames of any size. The queue
    /// used to hold a number of frames, so an upload that arrived in short
    /// pieces failed as soon as the disk fell a moment behind (R-00NAE).
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn short_pieces_within_the_window_never_overflow_the_queue() {
        const PIECES: usize = 10 * UPLOAD_CHUNK_QUEUE;
        let mut expected = b"0".to_vec();
        for n in 0..PIECES {
            expected.extend(format!("{n:05},").bytes());
        }
        let mut upload = held_upload(expected.len() as u64).await;
        for n in 0..PIECES {
            upload.route.receive(format!("{n:05},").as_bytes());
        }
        assert!(upload.route.commit(2), "the transfer takes the commit");
        upload.release.send(()).unwrap();

        let mut acked = 0;
        let path = loop {
            match next_reply(&mut upload.replies).await {
                ControlMsg::UploadAck { received, .. } => acked = received,
                ControlMsg::UploadCommitted { req_id: 2, path } => break path,
                other => panic!("the upload must publish: {other:?}"),
            }
        };
        assert_eq!(acked, expected.len() as u64);
        assert_eq!(std::fs::read(path).unwrap(), expected);
        upload.transfer.await.unwrap();
    }

    /// Spec: an upload whose route is dropped without a signal ends by itself
    /// and removes its staging file, long before its progress timeout.
    ///
    /// Why: the route is the only source of data and of the commit. The
    /// supervisor keeps a sender for cancellation of its own (a session's
    /// deletion uses it), so the dropped route alone does not close that
    /// channel and the transfer would wait for bytes nobody can send.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn an_upload_whose_route_is_dropped_ends_at_once() {
        let upload = held_upload(2).await;
        let staging = crate::attachments::staging_dir(&upload.sup.state_dir, "session-1");
        let staged = || std::fs::read_dir(&staging).map_or(0, |entries| entries.count());
        assert_eq!(staged(), 1, "premise: the upload is staged");
        let _cancellation = upload.route.signals.clone();
        drop(upload.route);
        upload.release.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(20), upload.transfer)
            .await
            .expect("the transfer must not wait for its progress timeout")
            .unwrap();
        assert_eq!(staged(), 0);
    }

    /// Spec: data past the credit window ends that upload. The client hears
    /// why on its channel, a commit that was already on its way is refused for
    /// the same reason, and nothing is published.
    ///
    /// Why: the window is what bounds the memory one upload can take, and the
    /// connection's reader never waits, so a sender that ignores its credit
    /// has to be stopped here.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn data_beyond_the_window_ends_the_upload() {
        let window = farhelm_proto::UPLOAD_WINDOW_BYTES;
        let mut upload = held_upload(2 * window).await;
        let chunk = vec![1; farhelm_proto::UPLOAD_CHUNK_BYTES];
        // The held byte still counts against the window, so the last of these
        // chunks is the one that goes past it.
        for _ in 0..window.div_ceil(chunk.len() as u64) {
            upload.route.receive(&chunk);
        }
        assert!(upload.route.commit(2), "the transfer takes the commit");
        upload.release.send(()).unwrap();

        let ControlMsg::UploadAck { received: 1, .. } = next_reply(&mut upload.replies).await
        else {
            panic!("the held byte is written and acknowledged first");
        };
        let ControlMsg::UploadAborted { channel: 5, reason } =
            next_reply(&mut upload.replies).await
        else {
            panic!("the upload must end on its channel");
        };
        assert_eq!(reason, PAST_THE_WINDOW);
        let ControlMsg::Error {
            req_id: 2,
            kind: ErrorKind::InvalidRequest,
            message,
            ..
        } = next_reply(&mut upload.replies).await
        else {
            panic!("the commit must be refused");
        };
        assert!(message.contains(PAST_THE_WINDOW), "{message}");
        upload.transfer.await.unwrap();
        let dir = crate::attachments::session_dir(&upload.sup.state_dir, "session-1");
        assert!(!dir.join("pieces.bin").exists());
    }

    /// Tombstones are bounded, and only tombstones are evicted.
    ///
    /// Both halves matter. A finished transfer's entry has to LINGER —
    /// it is what tells a late commit that a Delete ended it rather
    /// than that it never had an upload — but a client that never reuses
    /// a channel number would otherwise accumulate one entry per upload
    /// for the life of the connection, which is a leak nothing else in
    /// the suite would notice. A LIVE transfer's entry is never evicted at
    /// any count: it holds that transfer's channel and its admission slot.
    #[farhelm_testtrace::test]
    async fn finished_upload_routes_are_bounded_and_live_ones_are_never_evicted() {
        let mut routes = HashMap::new();
        for channel in 1..=(MAX_UPLOAD_TOMBSTONES as u32 + 1) {
            routes.insert(channel, test_route(channel, Some(false)));
        }
        let live: Vec<u32> =
            ((MAX_UPLOAD_TOMBSTONES as u32 + 2)..=(MAX_UPLOAD_TOMBSTONES as u32 + 9)).collect();
        for channel in &live {
            routes.insert(*channel, test_route(*channel, None));
        }

        prune_finished_uploads(&mut routes);

        assert!(
            live.iter().all(|channel| routes.contains_key(channel)),
            "live transfers must never affect tombstone eviction"
        );
        assert_eq!(
            routes.values().filter(|route| !route.is_live()).count(),
            MAX_UPLOAD_TOMBSTONES,
            "the finished-route bound is independent of live transfers"
        );
        // Oldest first: the survivors are the most recent tombstones,
        // which are the ones a client is plausibly about to ask about.
        assert!(
            !routes.contains_key(&1),
            "the oldest tombstone must be the first evicted"
        );
        assert!(
            routes.contains_key(&(MAX_UPLOAD_TOMBSTONES as u32 + 1)),
            "the newest tombstone must survive"
        );
    }

    /// A commit for a channel whose transfer a session Delete ended is
    /// told so; every other late commit gets the generic answer.
    ///
    /// This is the distinction PLAN_M4.md item 4 requires — a commit
    /// racing deletion fails with the session-gone error — and the reason
    /// the answer comes from the channel's tombstone rather than from the
    /// session map: the map says whether the session is there now, not why
    /// this transfer ended. The tombstone does not know whether that Delete
    /// succeeded, so the answer must not claim that the session was deleted.
    #[farhelm_testtrace::test]
    async fn a_late_commit_is_answered_from_its_channels_tombstone() {
        let deleted = test_route(1, Some(true));
        let (message, kind) = commit_without_upload(Some(&deleted), 1);
        assert_eq!(kind, ErrorKind::NotFound);
        assert!(
            message.contains("was being deleted") && message.contains("session-1"),
            "a commit that lost to a delete must say so, got: {message}"
        );

        let ended = test_route(2, Some(false));
        let (message, kind) = commit_without_upload(Some(&ended), 2);
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(message.contains("no upload"), "got: {message}");

        let (message, kind) = commit_without_upload(None, 7);
        assert_eq!(kind, ErrorKind::InvalidRequest);
        assert!(message.contains("channel 7"), "got: {message}");
    }
}
