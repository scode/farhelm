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
//! the runtime cannot serve (its host still being adopted, or unreadable,
//! or a cleared conversation not yet saved on it) is refused without
//! costing the current viewer anything. It holds the attachments lock
//! from that point through replacement, so the old connection cannot
//! deliver input after the snapshot (R-ZE9PQ). The runtime takes the
//! snapshot, the prompt record and the receiver of every event after
//! them together. The [`DirectSender`] sends the snapshot and every
//! part of the record before `ReplayComplete` or any live event. A
//! viewer needs the whole record to tell which messages arrived.
//!
//! Live events arrive in batches, one or more whole runtime steps each
//! (`crate::direct_agent::runtime::DirectEventBatch`). The sender writes a
//! whole batch before it looks at anything else, so a refusal (see
//! "Input") never lands inside one step's events: a prompt's `UserPrompt`
//! stays directly followed by its `TurnStarted` when both arrive in
//! that order (R-6A50T). A driver can also report acceptance later,
//! after the turn started. The sender flushes earlier queue updates
//! before a private refusal of that prompt. Each event is still its
//! own data frame. Batches exist only inside the supervisor.
//!
//! # Ends
//!
//! A viewer that falls more than the runtime's backlog behind, or whose
//! runtime re-adopts its host or replaces the transcript, is detached
//! with a stream failure and attaches again to get a
//! fresh snapshot (R-ZE9PQ). An agent's exit arrives as an ordinary
//! event, leaving the transcript viewable.
//!
//! # Input
//!
//! Each data frame is one `DirectAgentInput` message. A message that does
//! not decode ends the attachment, as a grid attachment's broken input
//! does: the client sent something no viewer may send. A message the
//! runtime refuses (the host reconnecting, a full prompt queue, a
//! permission request already answered) is told to this viewer alone, and
//! the attachment goes on: the refusal is about the session's state right
//! now, not about the viewer. A refused prompt is named by the ID it was
//! sent with (`DirectAgentOutput::PromptRefused`), so the app can hand back
//! exactly that prompt. A refused answer to a question is named by the
//! question and the submission (`DirectAgentOutput::QuestionResponseRefused`),
//! so the app can unlock exactly the form that sent it. A refused `/clear`
//! has no ID but an event of its own (`DirectAgentOutput::ClearRefused`), so
//! the app can give the command back. A refused Compact names the request
//! (`DirectAgentOutput::CompactRefused`) so the app can settle that attempt
//! without changing another viewer's draft. Any other refused
//! input is a notice of its own kind (`NoticeKind::InputRefused`), so the
//! app can tell it from the warnings the conversation keeps.
//!
//! The runtime refuses input from before a rebuild or a conversation
//! switch, since the viewer acted on what the earlier
//! state showed (R-HCKBW). Such an attachment is ending ("Ends"), but a
//! sender parked for a paused viewer notices that only when the pause ends,
//! so its input can still arrive. [`DirectInput`] keeps which state its
//! snapshot came from for this.
//!
//! If a refusal cannot reach its viewer, end the attachment. Another
//! snapshot settles the prompts a viewer would otherwise wait for
//! indefinitely (R-1RGP7).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_QUEUED_PROMPTS, DirectAgentError, DirectAgentInput, DirectAgentOutput,
    HeldPrompt, NoticeKind, clear_refused,
};
use farhelm_proto::{ControlMsg, DetachCode, Frame};
use tokio::sync::{broadcast, mpsc, watch};
use tracing::warn;

use super::connection::{
    ForwarderEnd, notify_detached, park_while_paused, report_forwarder_end, stalled_past_deadline,
};
use super::core::Supervisor;
use super::terminals::{AttachInput, AttachmentKey, InputRoute, join_forwarder};
use crate::direct_agent::{CoreInstall, DirectAgentHandle, DirectEventBatch};

/// A burst of refusals can wait for the sender. Past that, detach so
/// the viewer can settle its prompts by ID on a new attachment.
const REFUSAL_BACKLOG: usize = 16;

/// One refused input, on its way from [`DirectInput`] to the
/// [`DirectSender`] of the same attachment.
#[derive(Debug)]
struct Refusal {
    /// Why the runtime refused it, for the user.
    reason: String,
    of: Refused,
}

/// Which input a [`Refusal`] is about, as the viewer that sent it knows it.
#[derive(Debug)]
enum Refused {
    /// A prompt, by the ID it was sent with.
    Prompt { prompt_id: String },
    /// An answer to a question. The question alone would not do: a late
    /// refusal could then unlock a second attempt that is still on its way.
    QuestionResponse {
        request_id: String,
        submission_id: String,
    },
    /// A `/clear`. The kind alone names it: only one can be under way, and
    /// giving the command back twice harms nothing.
    Clear,
    /// A preflight refusal belongs to this attempt alone. The operation
    /// never started, so no shared session update will resolve it.
    Compact { request_id: String },
    /// Any other input. None has a name to give.
    Other,
}

impl Refused {
    /// What `input` will be known by if it is refused.
    fn naming(input: &DirectAgentInput) -> Refused {
        match input {
            DirectAgentInput::SendPrompt { prompt_id, .. }
            | DirectAgentInput::HoldPrompt {
                prompt: HeldPrompt { prompt_id, .. },
            } => Refused::Prompt {
                prompt_id: prompt_id.clone(),
            },
            DirectAgentInput::RespondQuestion {
                request_id,
                submission_id,
                ..
            } => Refused::QuestionResponse {
                request_id: request_id.clone(),
                submission_id: submission_id.clone(),
            },
            DirectAgentInput::Stop { .. }
            | DirectAgentInput::RespondPermission { .. }
            | DirectAgentInput::SetConfigOption { .. }
            | DirectAgentInput::SetMode { .. } => Refused::Other,
            DirectAgentInput::NewConversation => Refused::Clear,
            DirectAgentInput::Compact { request_id, .. } => Refused::Compact {
                request_id: request_id.clone(),
            },
        }
    }
}

impl Refusal {
    /// What the viewer is told: the refused input by its own ID, a refused
    /// `/clear` as such, or a notice that some input was refused when it has
    /// no name. A clear's reason comes in one sentence saying that nothing
    /// was cleared, whether the driver refused it or it never got that far.
    fn into_output(self) -> DirectAgentOutput {
        let text = self.reason;
        match self.of {
            Refused::Prompt { prompt_id } => DirectAgentOutput::PromptRefused { prompt_id, text },
            Refused::QuestionResponse {
                request_id,
                submission_id,
            } => DirectAgentOutput::QuestionResponseRefused {
                request_id,
                submission_id,
                text,
            },
            Refused::Clear => DirectAgentOutput::ClearRefused {
                text: clear_refused(&text),
            },
            Refused::Compact { request_id } => {
                DirectAgentOutput::CompactRefused { request_id, text }
            }
            Refused::Other => DirectAgentOutput::Notice {
                kind: NoticeKind::InputRefused,
                text,
            },
        }
    }
}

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
    /// The snapshot and its last prompt message delimit the catch-up.
    pub(crate) prompts: Vec<DirectAgentOutput>,
    /// Every event after `snapshot`, one batch per publish of whole runtime
    /// steps.
    pub(crate) events: broadcast::Receiver<DirectEventBatch>,
    /// Refusals of this viewer's own input ([`DirectInput`]).
    pub(crate) refusals: mpsc::Receiver<DirectAgentOutput>,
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
        let prompts = std::mem::take(&mut self.prompts);
        if let Err(end) = self.send_batch(&prompts).await {
            return end;
        }
        drop(prompts);
        if let Err(end) = self.send_replay_complete().await {
            return end;
        }
        loop {
            let sent = tokio::select! {
                event = self.events.recv() => self.send_step(event).await,
                Some(refusal) = self.refusals.recv() => {
                    // A private refusal can follow a public queue
                    // update about the same prompt. Flush the steps
                    // already published so the app sees them in order.
                    // Sampling once bounds the wait even under a
                    // continuous stream of new output.
                    for _ in 0..self.events.len() {
                        let event = self.events.recv().await;
                        if let Err(end) = self.send_step(event).await {
                            return end;
                        }
                    }
                    self.send(&refusal).await
                }
            };
            if let Err(end) = sent {
                return end;
            }
        }
    }

    /// Only a whole step can precede a refusal. A gap or a replaced
    /// stream requires another snapshot to settle outstanding sends.
    async fn send_step(
        &mut self,
        event: Result<DirectEventBatch, broadcast::error::RecvError>,
    ) -> Result<(), ForwarderEnd> {
        match event {
            Ok(batch) => self.send_batch(&batch).await,
            Err(broadcast::error::RecvError::Lagged(missed)) => Err(ForwarderEnd::StreamFailed(
                format!("this viewer fell {missed} updates behind the agent; attach again"),
            )),
            Err(broadcast::error::RecvError::Closed) => Err(ForwarderEnd::StreamFailed(
                "Farhelm reconnected to the agent process, replaced the transcript \
                 or closed the session's connection. Attach again."
                    .to_string(),
            )),
        }
    }

    /// Send every event of one batch, in order, each as its own frame.
    async fn send_batch(&mut self, batch: &[DirectAgentOutput]) -> Result<(), ForwarderEnd> {
        for event in batch {
            self.send(event).await?;
        }
        Ok(())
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

// ---- Input -----------------------------------------------------------------------

/// A direct-agent attachment's input side (module docs, "Input"): the
/// runtime the viewer drives, which of its cores the viewer was shown, and
/// the way back to its own sender for a refusal.
pub(crate) struct DirectInput {
    handle: DirectAgentHandle,
    /// The core this attachment's snapshot came from. Every input carries
    /// it, so the runtime can refuse one made before it rebuilt its state.
    core: CoreInstall,
    viewer: Option<[u8; 16]>,
    // The runtime keeps a weak sender for a prompt the agent may
    // refuse later. Dropping this input ends the return path, even
    // if the output task is still winding down.
    refusals: mpsc::Sender<DirectAgentOutput>,
    /// The start of a group whose last prompt hasn't arrived
    /// ([`DirectAgentInput::HoldPrompt`]). The runtime knows nothing of
    /// these yet. They end with the attachment, and a viewer that attaches
    /// again learns from the prompt record that they never arrived.
    held: Mutex<Vec<HeldPrompt>>,
}

impl Drop for DirectInput {
    fn drop(&mut self) {
        if let Some(viewer) = self.viewer {
            self.handle.detach_viewer(viewer);
        }
    }
}

impl DirectInput {
    /// An input side for `handle` over the core `core` that the
    /// attachment's snapshot came from ([`DirectAgentHandle::attach`]), and
    /// the receiver its [`DirectSender`] shows refusals from.
    pub(crate) fn new(
        handle: DirectAgentHandle,
        core: CoreInstall,
    ) -> (DirectInput, mpsc::Receiver<DirectAgentOutput>) {
        let (refusals, receiver) = mpsc::channel(REFUSAL_BACKLOG);
        (
            DirectInput {
                viewer: handle.permission_viewer(core),
                handle,
                core,
                refusals,
                held: Mutex::default(),
            },
            receiver,
        )
    }

    /// Both checks run while the service still holds the attachment
    /// lock. The checkpoint receipt, unlike admission, can wait for I/O.
    pub(super) fn permission_offer(
        &self,
        binding: farhelm_proto::direct_agent::permissions::PermissionBinding,
    ) -> Result<Box<farhelm_proto::direct_agent::permissions::PermissionOffer>, String> {
        self.handle.permission_offer(self.core, binding)
    }

    pub(super) fn change_permission(
        &self,
        change: farhelm_proto::direct_agent::permissions::PermissionChange,
    ) -> Result<tokio::sync::oneshot::Receiver<()>, String> {
        self.handle.change_permission(self.core, change)
    }

    /// Bad input and an undeliverable refusal both end the attachment.
    /// A refusal that fits in the backlog goes only to its sender.
    fn send(&self, body: &[u8]) -> Result<(), String> {
        let input = DirectAgentInput::decode(body).map_err(|error| match error {
            // The reader's own words quote the value it could not take,
            // which in an answer to a question is what the user typed. This
            // is logged, so only the place is kept (R-FW5K0).
            DirectAgentError::Json(error) => format!(
                "message is malformed at line {} column {}",
                error.line(),
                error.column()
            ),
            error @ (DirectAgentError::TooLarge { .. } | DirectAgentError::Bound(_)) => {
                error.to_string()
            }
        })?;
        let mut held = self.held.lock().expect("held prompts lock");
        if let DirectAgentInput::HoldPrompt { prompt } = input {
            // A group never outgrows the queue it is bound for, so a viewer
            // can't make this side keep more than the runtime would.
            if held.len() + 1 >= DIRECT_AGENT_MAX_QUEUED_PROMPTS {
                return Err("too many prompts in one group".to_string());
            }
            held.push(prompt);
            return Ok(());
        }
        let group = std::mem::take(&mut *held);
        drop(held);
        if group.is_empty() {
            // Taken before the runtime consumes the input: a refusal has
            // only the reason to give.
            let of = Refused::naming(&input);
            let result =
                self.handle
                    .viewer_input_with_refusals(self.core, input, self.refusals.downgrade());
            return self.answer(of, result);
        }
        let mut prompts: Vec<DirectAgentInput> = group.into_iter().map(Into::into).collect();
        if !matches!(input, DirectAgentInput::SendPrompt { .. }) {
            return Err("a group of prompts was cut short by another request".to_string());
        }
        prompts.push(input);
        let named: Vec<_> = prompts.iter().map(Refused::naming).collect();
        let results = self
            .handle
            .viewer_prompts(self.core, prompts, &self.refusals.downgrade());
        named
            .into_iter()
            .zip(results)
            .try_for_each(|(of, result)| self.answer(of, result))
    }

    /// Tell the viewer if the runtime refused its input.
    fn answer(&self, of: Refused, result: Result<(), String>) -> Result<(), String> {
        let Err(reason) = result else {
            return Ok(());
        };
        // A closed receiver is already detaching. On overflow use
        // the same teardown as malformed input, including Other so
        // the app can reattach without waiting for the user.
        match self.refusals.try_send(Refusal { reason, of }.into_output()) {
            Err(mpsc::error::TrySendError::Full(_)) => {
                Err("too many rejected requests are waiting to be shown".to_string())
            }
            _ => Ok(()),
        }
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
    // winner's permission request in the gap between them. Owning the
    // attachment is not enough on its own: the runtime may have rebuilt its
    // state since the attachment was made, which it checks under its own
    // lock (`DirectAgentHandle::viewer_input_with_refusals`).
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

// ---- Tests -----------------------------------------------------------------------

#[cfg(test)]
mod tests {
    //! The sender's ordering of the runtime's batches against this viewer's
    //! own refusals, what a refusal tells the viewer, and the sender's
    //! teardown mid-batch.
    //!
    //! Each test drives a real [`DirectSender::run`] against channels it
    //! owns: a broadcast standing in for the runtime's viewers, the refusal
    //! channel of a real [`DirectInput`] whose runtime refuses everything,
    //! and a writer queue of one frame, so the sender is held mid-batch
    //! whenever the test stops reading. One harness serves a whole test, trials included: between trials
    //! the test has read everything, so the sender is idle again and its
    //! channels are empty.

    use farhelm_proto::FrameKind;
    use farhelm_proto::direct_agent::{
        DirectAgentPhase, QuestionAction, QuestionAnswer, QuestionValue, StopReason, StopTarget,
    };
    use tokio::task::JoinHandle;

    use super::*;
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::Link;
    use crate::service::core::tests::{StateDir, dummy_exe};
    use crate::service::terminals::TerminalId;

    /// Bound on every wait for the sender.
    const WAIT: Duration = Duration::from_secs(10);
    /// A stall deadline no test reaches.
    const NO_STALL: Duration = Duration::from_secs(3600);
    /// Trials per batch shape: the sender's `select!` picks among ready
    /// branches at random, so each shape runs often enough for a sender
    /// that interleaved to be caught.
    const TRIALS: usize = 64;

    /// One running sender and the ends of its channels the test holds.
    struct Harness {
        /// The supervisor's state directory, kept for as long as the
        /// harness lives. The sender reaches the supervisor only to report
        /// its end, which a test that ends it awaits.
        _state: StateDir,
        frames: mpsc::Receiver<Frame>,
        batches: broadcast::Sender<DirectEventBatch>,
        /// The attachment's input side, over a runtime with no agent host
        /// adopted, which refuses every input for that reason.
        input: DirectInput,
        shutdown: watch::Sender<bool>,
        task: JoinHandle<()>,
    }

    impl Harness {
        /// Start a sender whose writer queue holds one frame and read its
        /// snapshot, leaving the `ReplayComplete` marker in the queue: the
        /// next data frame the sender writes waits until the test reads.
        async fn start() -> Harness {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .expect("supervisor");
            let (tx, frames) = mpsc::channel(1);
            let (batches, events) = broadcast::channel(16);
            let (input, refusals) = DirectInput::new(
                DirectAgentHandle::reporting(DirectStatus {
                    link: Link::Connected,
                    core: None,
                    refused_before: false,
                }),
                CoreInstall::default(),
            );
            let (_pause, pause_rx) = watch::channel(None);
            let (shutdown, shutdown_rx) = watch::channel(false);
            let sender = DirectSender {
                sup,
                key: AttachmentKey::new("session", TerminalId::Agent),
                channel: 1,
                tx,
                snapshot: DirectAgentOutput::OutputGap { omitted: None },
                prompts: Vec::new(),
                events,
                refusals,
                pause_rx,
                stall_timeout: NO_STALL,
            };
            let task = tokio::spawn(sender.run(shutdown_rx));
            let mut harness = Harness {
                _state: state,
                frames,
                batches,
                input,
                shutdown,
                task,
            };
            let snapshot = harness.next_frame().await;
            assert_eq!(
                decode(&snapshot),
                Some(DirectAgentOutput::OutputGap { omitted: None }),
                "the stream opens with the snapshot"
            );
            harness
        }

        /// Put a refusal that names no prompt in the sender's channel.
        fn refuse(&self, reason: &str) {
            self.input
                .refusals
                .try_send(
                    Refusal {
                        reason: reason.to_string(),
                        of: Refused::Other,
                    }
                    .into_output(),
                )
                .expect("room for a refusal");
        }

        async fn next_frame(&mut self) -> Frame {
            tokio::time::timeout(WAIT, self.frames.recv())
                .await
                .expect("the sender writes a frame")
                .expect("the sender is still running")
        }

        /// Publish `batch` and return once the sender is held inside it:
        /// it has taken the batch and the one-frame writer queue is full,
        /// so at least one of the batch's events is still unwritten and the
        /// sender cannot look at anything else until the test reads.
        ///
        /// The queue is full either with a frame the test left unread (the
        /// `ReplayComplete` marker after [`Harness::start`]) or with the
        /// batch's own first event, which is why a batch needs two events
        /// to be sure of holding the sender.
        async fn publish_and_hold(&mut self, batch: &[DirectAgentOutput]) {
            assert!(batch.len() >= 2, "a one-event batch can finish unread");
            self.batches
                .send(DirectEventBatch::from(batch))
                .expect("the sender is subscribed");
            tokio::time::timeout(WAIT, async {
                // A broadcast keeps a value queued until every receiver
                // has taken it, and the sender is the only one. Neither
                // channel offers a wait for these conditions.
                while !self.batches.is_empty() || self.frames.is_empty() {
                    tokio::time::sleep(Duration::from_millis(1)).await; // sleep-ok: polling the broadcast's and the writer queue's lengths, which offer no wait for a receiver taking a value
                }
            })
            .await
            .expect("the sender takes the batch and fills the writer queue");
        }

        /// Read `count` data messages, skipping the control frames.
        async fn read_events(&mut self, count: usize) -> Vec<DirectAgentOutput> {
            let mut events = Vec::new();
            while events.len() < count {
                let frame = self.next_frame().await;
                if let Some(event) = decode(&frame) {
                    events.push(event);
                }
            }
            events
        }
    }

    impl Drop for Harness {
        fn drop(&mut self) {
            self.task.abort();
        }
    }

    /// The data message a frame carries, or `None` for a control frame.
    fn decode(frame: &Frame) -> Option<DirectAgentOutput> {
        match frame.kind {
            FrameKind::Control => None,
            FrameKind::Data => {
                assert_eq!(frame.channel, 1);
                Some(DirectAgentOutput::decode(&frame.body).expect("one message per data frame"))
            }
        }
    }

    /// Agent text, standing for any event of a step the test does not
    /// care about.
    fn text(text: &str) -> DirectAgentOutput {
        DirectAgentOutput::AssistantTextDelta {
            item_id: "prior".into(),
            revision: 1,
            replace: false,
            observed_at_ms: Some(10),
            text: text.to_string(),
        }
    }

    /// The refusal of an input that has no ID to name.
    fn refused(text: &str) -> DirectAgentOutput {
        DirectAgentOutput::Notice {
            kind: NoticeKind::InputRefused,
            text: text.to_string(),
        }
    }

    fn prompt() -> DirectAgentOutput {
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "hello".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        }
    }

    fn turn_started() -> DirectAgentOutput {
        DirectAgentOutput::TurnStarted {
            turn: 2,
            started_at_ms: 20,
        }
    }

    /// The three step shapes whose events a viewer must see adjacent
    /// (R-6A50T): a prompt and its turn's start; a startup step's prompt,
    /// turn start and deferred `Ready`; and a turn's end in the step that
    /// sends the next prompt, as a held prompt released or a prompt sent
    /// mid-turn produces (R-S4ME6).
    fn shapes() -> Vec<Vec<DirectAgentOutput>> {
        vec![
            vec![prompt(), turn_started()],
            vec![
                prompt(),
                turn_started(),
                DirectAgentOutput::PhaseChanged {
                    phase: DirectAgentPhase::Ready,
                },
            ],
            vec![
                DirectAgentOutput::TurnFinished {
                    turn: 1,
                    stop_reason: StopReason::EndTurn,
                    finished_at_ms: Some(10),
                },
                prompt(),
                turn_started(),
            ],
        ]
    }

    /// Why: a refusal written between a prompt's `UserPrompt` and
    /// its `TurnStarted` made the desktop app read a held startup prompt as
    /// still waiting, or drop an early Escape (`trailing-startup-prompt-order`
    /// in `TRIAGE_OUTCOMES_ARCHIVE.md`). Writing one event per wake of the
    /// sender's `select!` let a waiting refusal win any of those wakes.
    ///
    /// Specified, for each step shape and repeatedly (the sender picks among
    /// ready branches at random):
    /// - a refusal that arrives while the sender is inside a batch, held
    ///   there by backpressure, is written only after the whole batch;
    /// - a refusal and a batch that are both waiting when the sender looks
    ///   again (both queued while it was held inside an earlier batch) are
    ///   written batch first, so a queue listing cannot revive a refusal;
    /// - each event is still its own data frame, in the step's order.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_refusal_never_splits_a_step_on_the_viewer_stream() {
        let mut harness = Harness::start().await;
        // Two events, so they hold the sender with the queue empty.
        let filler = [text("filler one"), text("filler two")];
        for shape in shapes() {
            for trial in 0..TRIALS {
                harness.publish_and_hold(&shape).await;
                harness.refuse("mid-batch");
                let mut expected = shape.clone();
                expected.push(refused("mid-batch"));
                assert_eq!(
                    harness.read_events(expected.len()).await,
                    expected,
                    "trial {trial}: a refusal waiting mid-batch follows the whole batch"
                );

                harness.publish_and_hold(&filler).await;
                harness
                    .batches
                    .send(DirectEventBatch::from(shape.as_slice()))
                    .expect("the sender is subscribed");
                harness.refuse("alongside");
                assert_eq!(
                    harness.read_events(filler.len()).await,
                    filler,
                    "trial {trial}: the filler batch goes out first, whole"
                );
                let events = harness.read_events(shape.len() + 1).await;
                let refusal = events
                    .iter()
                    .position(|event| *event == refused("alongside"))
                    .unwrap_or_else(|| panic!("trial {trial}: the refusal is shown: {events:?}"));
                let mut batch = events.clone();
                batch.remove(refusal);
                assert_eq!(
                    batch, shape,
                    "trial {trial}: the batch arrives in order: {events:?}"
                );
                assert_eq!(refusal, shape.len(), "trial {trial}: {events:?}");
            }
        }
    }

    /// Why: the app hands a refused prompt back by the ID the refusal names
    /// (R-A70GF, R-HCKBW). A refusal that lost the ID would leave the prompt
    /// on `sending…`, and one given to the wrong kind of input would settle a
    /// prompt nobody refused.
    ///
    /// Specified: when the runtime refuses a prompt, its viewer gets one
    /// `PromptRefused` with that prompt's ID and the reason. A refused
    /// `/clear` comes back as one `ClearRefused` that says so before the
    /// reason, or the app would not know to give the command back. A refused
    /// Stop gives an `InputRefused` notice. None ends the attachment.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_refused_prompt_is_named_and_other_refused_input_is_a_notice() {
        let mut harness = Harness::start().await;
        let send = |harness: &Harness, input: DirectAgentInput| {
            harness
                .input
                .send(&input.encode().expect("valid input"))
                .expect("a refusal is not an error of the attachment");
        };
        let reason = "The agent process isn't ready yet. Try again shortly.";
        for id in ["prompt-1", "prompt-2"] {
            send(
                &harness,
                DirectAgentInput::SendPrompt {
                    intent: Default::default(),
                    steer_turn: None,
                    synthetic: false,
                    text: "the same words".to_string(),
                    attachments: Vec::new(),
                    recordings: Vec::new(),
                    prompt_id: id.to_string(),
                },
            );
            assert_eq!(
                harness.read_events(1).await,
                [DirectAgentOutput::PromptRefused {
                    prompt_id: id.to_string(),
                    text: reason.to_string(),
                }]
            );
        }
        send(&harness, DirectAgentInput::NewConversation);
        assert_eq!(
            harness.read_events(1).await,
            [DirectAgentOutput::ClearRefused {
                text: format!("The conversation was not cleared: {reason}"),
            }]
        );
        send(
            &harness,
            DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: 1 },
            },
        );
        assert_eq!(harness.read_events(1).await, [refused(reason)]);
        assert!(!harness.task.is_finished());
    }

    /// One prompt of a group, which the app holds until the rest is there.
    fn held(id: &str) -> DirectAgentInput {
        DirectAgentInput::HoldPrompt {
            prompt: HeldPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "the same words".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: id.to_string(),
            },
        }
    }

    /// The prompt that completes a group.
    fn last(id: &str) -> DirectAgentInput {
        let DirectAgentInput::HoldPrompt { prompt } = held(id) else {
            unreachable!()
        };
        prompt.into()
    }

    /// Why: the app sends what it held for a `/clear` as one group, so the
    /// new conversation opens with all of it (R-ACCKR). Each message in it
    /// is still the user's own, and one that can't go has to come back by
    /// its ID.
    ///
    /// Specified: nothing happens to a group until its last prompt arrives.
    /// A runtime that refuses prompts then refuses each by its ID, in the
    /// order they were sent, and the attachment stays up.
    #[tokio::test]
    async fn a_group_reaches_the_runtime_with_its_last_prompt() {
        let (input, mut replies) = DirectInput::new(
            DirectAgentHandle::reporting(DirectStatus {
                link: Link::Connected,
                core: None,
                refused_before: false,
            }),
            CoreInstall::default(),
        );
        for id in ["one", "two"] {
            input.send(&held(id).encode().unwrap()).unwrap();
        }
        // The refusal of a prompt is queued before `send` returns.
        assert_eq!(replies.try_recv(), Err(mpsc::error::TryRecvError::Empty));
        input.send(&last("three").encode().unwrap()).unwrap();
        for id in ["one", "two", "three"] {
            assert_eq!(
                replies.try_recv(),
                Ok(DirectAgentOutput::PromptRefused {
                    prompt_id: id.to_string(),
                    text: "The agent process isn't ready yet. Try again shortly.".to_string(),
                })
            );
        }
        assert_eq!(replies.try_recv(), Err(mpsc::error::TryRecvError::Empty));
    }

    /// Why: until a group is complete only this attachment knows of it. A
    /// viewer that never completes one must not make the supervisor keep
    /// more than the prompt queue could hold, and an input in the middle of
    /// one means that the two sides disagree about what was sent.
    ///
    /// Specified: a group of sixteen, the queue's own limit, is accepted. One
    /// more, or any other input before the last prompt, is an error that
    /// ends the attachment, without handing the runtime any of the group.
    #[tokio::test]
    async fn a_group_is_bounded_and_uninterrupted() {
        let start = || {
            DirectInput::new(
                DirectAgentHandle::reporting(DirectStatus {
                    link: Link::Connected,
                    core: None,
                    refused_before: false,
                }),
                CoreInstall::default(),
            )
        };
        let fill = |input: &DirectInput| {
            for index in 1..DIRECT_AGENT_MAX_QUEUED_PROMPTS {
                let prompt = held(&format!("prompt-{index}")).encode().unwrap();
                input.send(&prompt).unwrap();
            }
        };
        let (input, mut replies) = start();
        fill(&input);
        input.send(&last("last").encode().unwrap()).unwrap();
        let refused = std::iter::from_fn(|| replies.try_recv().ok()).count();
        assert_eq!(refused, DIRECT_AGENT_MAX_QUEUED_PROMPTS);

        let (input, mut replies) = start();
        fill(&input);
        assert!(input.send(&held("over").encode().unwrap()).is_err());
        assert!(replies.try_recv().is_err(), "the runtime saw none of it");

        let (input, mut replies) = start();
        input.send(&held("one").encode().unwrap()).unwrap();
        let clear = DirectAgentInput::NewConversation.encode().unwrap();
        assert!(input.send(&clear).is_err());
        assert!(replies.try_recv().is_err(), "the runtime saw none of it");
    }

    /// A preflight refusal must settle only the draft that asked for
    /// compaction. Two viewers of the same runtime get their own request
    /// IDs and reason, and the first viewer stays attached for another try.
    #[tokio::test]
    async fn a_refused_compact_names_its_request_only_to_its_viewer() {
        let mut harness = Harness::start().await;
        let (other, mut replies) =
            DirectInput::new(harness.input.handle.clone(), harness.input.core);
        let send = |input: &DirectInput, id: &str| {
            let request = DirectAgentInput::Compact {
                request_id: id.into(),
                run: farhelm_proto::FailedRun::Id([1; 16]),
                conversation: 1,
            };
            input.send(&request.encode().unwrap()).unwrap();
        };
        let expected = |id: &str| DirectAgentOutput::CompactRefused {
            request_id: id.into(),
            text: "The agent process isn't ready yet. Try again shortly.".into(),
        };
        send(&harness.input, "first");
        send(&other, "other");
        send(&harness.input, "second");
        assert_eq!(
            harness.read_events(2).await,
            [expected("first"), expected("second")]
        );
        // Preflight refusal queues the reply before send returns.
        assert_eq!(replies.try_recv().unwrap(), expected("other"));
        assert_eq!(replies.try_recv(), Err(mpsc::error::TryRecvError::Empty));
        assert!(!harness.task.is_finished());
    }

    /// Why: an attachment can outlive the runtime state its viewer was shown
    /// by up to a minute, when the viewer is paused. Its answer to a
    /// permission request must then be refused, since the number it names can
    /// belong to another request by now, and the refusal goes to the viewer
    /// that sent it (R-HCKBW). A take-back must stay silent, as one that
    /// finds nothing always is: a refusal would report a problem the user
    /// does not have.
    ///
    /// Specified: with an input side made over another core than the
    /// runtime has now, a take-back shows the viewer nothing, a prompt comes
    /// back refused by its ID, a `/clear` as a refused clear, and an Allow and
    /// a stop each say the session changed. The attachment stays up. The
    /// refusals arriving in that order, with none before the prompt's, is
    /// what shows that the take-back gave none.
    #[tokio::test]
    async fn input_over_an_earlier_core_is_refused_and_a_take_back_is_silent() {
        let mut harness = Harness::start().await;
        harness.input.core = CoreInstall(CoreInstall::default().0 + 1);
        let stale = "The session changed before your view updated, so nothing was \
                     sent. Check what the session shows now and try again.";
        for input in [
            crate::direct_agent::take_back("first"),
            DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "go on".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "prompt-1".to_string(),
            },
            DirectAgentInput::NewConversation,
            DirectAgentInput::RespondPermission {
                request_id: "p0".to_string(),
                option_id: "o0".to_string(),
            },
            DirectAgentInput::Stop {
                target: StopTarget::Turn { turn: 1 },
            },
        ] {
            harness
                .input
                .send(&input.encode().expect("valid input"))
                .expect("a refusal is not an error of the attachment");
        }
        assert_eq!(
            harness.read_events(4).await,
            [
                DirectAgentOutput::PromptRefused {
                    prompt_id: "prompt-1".to_string(),
                    text: stale.to_string(),
                },
                DirectAgentOutput::ClearRefused {
                    text: format!("The conversation was not cleared: {stale}"),
                },
                refused(stale),
                refused(stale),
            ]
        );
        assert!(!harness.task.is_finished());
    }

    /// Why: while an answer to a question is on its way the app locks the
    /// form, and only a refusal that names both the form and that attempt
    /// may unlock it. A plain notice would leave it locked, and one that
    /// named the form alone could unlock a second attempt still on its way
    /// (R-HCKBW).
    ///
    /// Specified: each refused answer, decline or cancel comes back as one
    /// refusal carrying its own request and submission IDs and the runtime's
    /// reason, with no notice beside it, and the attachment stays up.
    #[tokio::test]
    async fn a_refused_question_response_names_its_form_and_its_attempt() {
        let mut harness = Harness::start().await;
        for (action, submission) in [
            (QuestionAction::Submit, "try-1"),
            (QuestionAction::Submit, "try-2"),
            (QuestionAction::Decline, "try-3"),
            (QuestionAction::Cancel, "try-4"),
        ] {
            let content = match action {
                QuestionAction::Submit => vec![QuestionAnswer {
                    field: "f1".to_string(),
                    value: QuestionValue::Boolean { value: true },
                }],
                QuestionAction::Decline | QuestionAction::Cancel => Vec::new(),
            };
            let input = DirectAgentInput::RespondQuestion {
                request_id: "q-1".to_string(),
                submission_id: submission.to_string(),
                action,
                content,
            };
            harness
                .input
                .send(&input.encode().expect("valid input"))
                .expect("a refusal is not an error of the attachment");
            assert_eq!(
                harness.read_events(1).await,
                [DirectAgentOutput::QuestionResponseRefused {
                    request_id: "q-1".to_string(),
                    submission_id: submission.to_string(),
                    text: "The agent process isn't ready yet. Try again shortly.".to_string(),
                }]
            );
        }
        assert!(!harness.task.is_finished());
    }

    /// Why: what ends an attachment over a broken frame is logged and sent
    /// back, and the JSON reader quotes the value it could not take. In an
    /// answer to a question that value is what the user typed (R-FW5K0).
    ///
    /// Specified: a frame whose value has the wrong type is refused with
    /// where it broke and without the value.
    #[tokio::test]
    async fn a_broken_frame_is_refused_without_quoting_it() {
        let harness = Harness::start().await;
        let why = harness
            .input
            .send(
                br#"{"t":"respond_question","request_id":"q-1","submission_id":"s","action":"submit",
                    "content":[{"field":"f1","value":{"t":"integer","value":"hunter2"}}]}"#,
            )
            .expect_err("not a message");
        assert!(!why.contains("hunter2"), "{why}");
        assert!(why.contains("malformed") && why.contains("column"), "{why}");
    }

    /// Why: writing a whole batch must not make teardown wait for a viewer
    /// that stopped reading; a takeover or detach ends the sender while it
    /// is held mid-batch, and the attachments lock is held while it waits
    /// for that (`DirectSender` docs).
    ///
    /// Specified: a sender held by backpressure inside a batch ends
    /// promptly when shutdown is requested, while the test still reads
    /// nothing. (Whether it writes the rest afterwards is not a question:
    /// the full one-frame queue leaves it no room to.)
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn shutdown_interrupts_a_sender_held_mid_batch() {
        let mut harness = Harness::start().await;
        harness.publish_and_hold(&shapes().swap_remove(1)).await;
        harness.shutdown.send(true).expect("the sender listens");
        let task = &mut harness.task;
        tokio::time::timeout(WAIT, task)
            .await
            .expect("the sender ends promptly")
            .expect("the sender does not panic");
    }
}
