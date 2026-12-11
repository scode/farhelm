//! A directly integrated agent's attachments: the sender that streams the
//! session's events to one viewer, and the path that viewer's input takes
//! back to the agent.
//!
//! A direct-agent session (`farhelm_proto::StreamKind::DirectAgent`) has no
//! terminal for its agent. Its runtime (`crate::direct_agent`) speaks the
//! agent's protocol and keeps the transcript; a viewer gets the stream that
//! `farhelm_proto::direct_agent` defines. Everything around the stream is
//! the same attachment machinery a grid attachment uses (takeover, detach,
//! the pause watch, the stall detach, the detach verdicts in
//! `super::terminals` and `super::connection`), so the two kinds of
//! attachment differ only in their output task and their input side.
//!
//! # Attach
//!
//! The attach handler takes the runtime's catch-up
//! (`DirectAgentHandle::attach`) before it takes anything over, so an attach
//! the runtime cannot serve (its host still being adopted, or unreadable)
//! is refused without costing the current viewer anything. The catch-up is
//! a snapshot and a receiver of every event after it, paired under the
//! runtime's lock, so nothing falls between them. The [`DirectSender`] then
//! sends the snapshot, the `ReplayComplete` marker every attachment sends,
//! and the live events.
//!
//! The stream has no tail of replayed events beyond the snapshot: the
//! snapshot carries the most recent transcript that fits one message, and
//! everything after it arrives live.
//!
//! # Ends
//!
//! A viewer that falls more than the runtime's backlog behind, or whose
//! runtime re-adopts its host (which rebuilds the session's state from the
//! host's checkpoint and ends every receiver), is detached with a stream
//! failure and attaches again to get a fresh snapshot. The agent exiting
//! ends nothing: its transcript stays viewable, and the exit arrives as an
//! ordinary event.
//!
//! # Input
//!
//! Each data frame is one `DirectAgentInput` message. A message that does
//! not decode ends the attachment, as a grid attachment's broken input
//! does: the client sent something no viewer may send. A message the
//! runtime refuses (the host reconnecting, a full prompt queue, a
//! permission request already answered) is shown to this viewer as a
//! warning notice, and the attachment goes on: the refusal is about the
//! session's state right now, not about the viewer. Refusals are held for
//! the sender up to [`REFUSAL_BACKLOG`]; while that many wait to be
//! shown, later ones are dropped, whatever their reason (R-1RGP7).

use std::sync::Arc;
use std::time::Duration;

use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput, NoticeKind};
use farhelm_proto::{ControlMsg, DetachCode, Frame};
use tokio::sync::{broadcast, mpsc, watch};
use tracing::warn;

use super::connection::{
    ForwarderEnd, notify_detached, park_while_paused, report_forwarder_end, stalled_past_deadline,
};
use super::core::Supervisor;
use super::terminals::{AttachInput, AttachmentKey, InputRoute, join_forwarder};
use crate::direct_agent::DirectAgentHandle;

/// How many refusal notices one attachment holds for its sender before
/// dropping more (R-1RGP7). A refusal answers one input message; a viewer
/// that sends faster than its sender can show them loses the later ones,
/// whatever their reason, while it already has warnings waiting.
const REFUSAL_BACKLOG: usize = 16;

// ---- Output ----------------------------------------------------------------------

/// One direct-agent attachment's output task (module docs, "Attach"): the
/// catch-up, then live events until the attachment ends, then the verdict
/// reported through the shared attachment machinery, as a grid sender does.
///
/// It never takes `Supervisor::attachments`, so teardown can signal it and
/// await it with that lock held.
pub(crate) struct DirectSender {
    pub(crate) sup: Arc<Supervisor>,
    pub(crate) key: AttachmentKey,
    pub(crate) channel: u32,
    pub(crate) tx: mpsc::Sender<Frame>,
    /// The runtime's snapshot, taken with `events`.
    pub(crate) snapshot: DirectAgentOutput,
    /// Every event after `snapshot`.
    pub(crate) events: broadcast::Receiver<DirectAgentOutput>,
    /// Refusals of this viewer's own input ([`DirectInput`]).
    pub(crate) refusals: mpsc::Receiver<String>,
    /// The attachment's pause (`ActiveAttach::pause`).
    pub(crate) pause_rx: watch::Receiver<Option<tokio::time::Instant>>,
    pub(crate) stall_timeout: Duration,
}

impl DirectSender {
    /// The whole task: stream, then report the end.
    pub(crate) async fn run(mut self, mut shutdown: watch::Receiver<bool>) {
        let end = {
            let streaming = self.stream();
            tokio::pin!(streaming);
            tokio::select! {
                biased;
                _ = shutdown.changed() => ForwarderEnd::Requested,
                end = &mut streaming => end,
            }
        };
        // A teardown that won after the stream ended on its own owns the
        // detach reason.
        let end = if *shutdown.borrow_and_update() {
            ForwarderEnd::Requested
        } else {
            end
        };
        report_forwarder_end(
            &self.sup,
            self.key.clone(),
            self.channel,
            self.tx.clone(),
            end,
            self.stall_timeout,
        );
    }

    /// The catch-up and the live events, until something ends the
    /// attachment.
    async fn stream(&mut self) -> ForwarderEnd {
        let snapshot = std::mem::replace(
            &mut self.snapshot,
            DirectAgentOutput::OutputGap { omitted: None },
        );
        if let Err(end) = self.send(&snapshot).await {
            return end;
        }
        drop(snapshot);
        if let Err(end) = self.send_replay_complete().await {
            return end;
        }
        loop {
            let next = tokio::select! {
                event = self.events.recv() => Next::Event(event),
                Some(reason) = self.refusals.recv() => Next::Refusal(reason),
            };
            let sent = match next {
                Next::Event(Ok(event)) => self.send(&event).await,
                Next::Event(Err(broadcast::error::RecvError::Lagged(missed))) => {
                    return ForwarderEnd::StreamFailed(format!(
                        "this viewer fell {missed} events behind the agent; attach again"
                    ));
                }
                Next::Event(Err(broadcast::error::RecvError::Closed)) => {
                    return ForwarderEnd::StreamFailed(
                        "the agent's runtime re-adopted its host, replaced its transcript or \
                         was closed; attach again"
                            .to_string(),
                    );
                }
                Next::Refusal(reason) => {
                    self.send(&DirectAgentOutput::Notice {
                        kind: NoticeKind::Warning,
                        text: reason,
                    })
                    .await
                }
            };
            if let Err(end) = sent {
                return end;
            }
        }
    }

    /// Enqueue one message on the attachment's channel, after any pause,
    /// both raced against the stall deadline. A message that does not
    /// encode is a runtime bug, and ends the attachment rather than reach a
    /// viewer that would refuse it.
    async fn send(&mut self, message: &DirectAgentOutput) -> Result<(), ForwarderEnd> {
        let bytes = message.encode().map_err(|error| {
            ForwarderEnd::StreamFailed(format!(
                "a direct-agent message could not be encoded: {error}"
            ))
        })?;
        park_while_paused(&mut self.pause_rx, self.stall_timeout).await?;
        tokio::select! {
            sent = self.tx.send(Frame::data(self.channel, bytes)) => {
                sent.map_err(|_| ForwarderEnd::ClientGone)
            }
            () = stalled_past_deadline(self.pause_rx.clone(), self.stall_timeout) => {
                Err(ForwarderEnd::Stalled)
            }
        }
    }

    /// The `ReplayComplete` marker that ends every attachment's catch-up:
    /// not held back by a pause, but raced against the stall deadline.
    async fn send_replay_complete(&mut self) -> Result<(), ForwarderEnd> {
        let frame = Frame::control(&ControlMsg::ReplayComplete {
            channel: self.channel,
        });
        tokio::select! {
            sent = self.tx.send(frame) => sent.map_err(|_| ForwarderEnd::ClientGone),
            () = stalled_past_deadline(self.pause_rx.clone(), self.stall_timeout) => {
                Err(ForwarderEnd::Stalled)
            }
        }
    }
}

/// What woke the sender's loop.
///
/// One value lives on the stack for one turn of the loop and moves straight
/// into a send, so the event variant's size (a whole `DirectAgentOutput`,
/// over clippy's threshold) costs nothing a box would save.
#[allow(
    clippy::large_enum_variant,
    reason = "a short-lived local, moved once; boxing would add an allocation per event"
)]
enum Next {
    Event(Result<DirectAgentOutput, broadcast::error::RecvError>),
    Refusal(String),
}

// ---- Input -----------------------------------------------------------------------

/// A direct-agent attachment's input side (module docs, "Input"): the
/// runtime the viewer drives, and the way back to its own sender for a
/// refusal.
pub(crate) struct DirectInput {
    handle: DirectAgentHandle,
    refusals: mpsc::Sender<String>,
}

impl DirectInput {
    /// An input side for `handle`, and the receiver its [`DirectSender`]
    /// shows refusals from.
    pub(crate) fn new(handle: DirectAgentHandle) -> (DirectInput, mpsc::Receiver<String>) {
        let (refusals, receiver) = mpsc::channel(REFUSAL_BACKLOG);
        (DirectInput { handle, refusals }, receiver)
    }

    /// Hand one data frame to the runtime. `Err` is a frame no viewer may
    /// send, which ends the attachment; a refusal by the runtime is the
    /// viewer's to see and is not an error here.
    fn send(&self, body: &[u8]) -> Result<(), String> {
        let input = DirectAgentInput::decode(body).map_err(|error| error.to_string())?;
        if let Err(reason) = self.handle.input(input) {
            // Full means this viewer already has a backlog of warnings
            // waiting to be shown, so this refusal is dropped, whatever
            // its reason (R-1RGP7); closed means the attachment is ending
            // and nobody is left to show it. The input itself was refused
            // either way.
            let _ = self.refusals.try_send(reason);
        }
        Ok(())
    }
}

/// Route one data frame from a direct-agent attachment's channel, under
/// the same ownership check a grid attachment's input passes (the data-frame
/// arm in `super::connection` explains it). Returns whether the route is
/// stale: its channel no longer holds the attachment, because something
/// else ended it or because this frame did.
pub(crate) async fn route_input(
    sup: &Arc<Supervisor>,
    tx: &mpsc::Sender<Frame>,
    route: &InputRoute,
    channel: u32,
    body: &[u8],
) -> bool {
    // The check and the delivery run under one hold of the attachments
    // lock, so a viewer that a takeover just displaced cannot answer the
    // winner's permission request in the gap between them.
    let mut attachments = sup.attachments.lock().await;
    let sent = match attachments.get(&route.key) {
        Some(a) if a.channel == channel && a.notify.same_channel(tx) => match &a.input {
            AttachInput::Direct(input) => Some(input.send(body)),
            AttachInput::Grid(_) => None,
        },
        _ => None,
    };
    match sent {
        Some(Ok(())) => false,
        Some(Err(error)) => {
            warn!(session = %route.key.session, %error, "direct-agent input refused");
            if let Some(old) = attachments.remove(&route.key) {
                old.request_forwarder_shutdown();
                join_forwarder(&route.key, old.forwarder).await;
                notify_detached(
                    &old.notify,
                    old.channel,
                    format!("agent input failed: {error}"),
                    DetachCode::Other,
                );
            }
            true
        }
        None => true,
    }
}
