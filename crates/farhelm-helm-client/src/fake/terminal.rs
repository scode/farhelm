//! A stand-in terminal stream for GUI tests: the helm's side of one attached terminal, driven by the test.
//!
//! The GUI is written against `TerminalHandle` and `TerminalEvents`; a [`FakeTerminal`] hands out the same pair,
//! so the GUI's terminal code runs unchanged with no socket, runtime or timer. A [`FakeDirectAgent`] does the same
//! for a directly integrated agent's view: one generic fake ([`FakeStream`]), as the real stream is one state machine
//! over two codecs, with direct-agent messages in place of grid ones and no size. The test plays the helm: it opens the
//! attachment's socket, sends grid output and the end of the replay, detaches it with any code, drops the link,
//! refuses the attach, and reads back what the GUI sent (input, resizes, take-control and reconnect-now requests,
//! close). Nothing happens unless the test does it, which keeps the fake safe under GPUI's deterministic test executor:
//! the GUI only ever polls channels the test fills, and never parks on anything outside GPUI's dispatcher.
//!
//! The states the GUI sees follow the real stream's rules ([`crate::terminal`]): `Attaching` first; `Attached` only
//! ahead of an attachment's first output or end of replay, not when its socket opens; `Reconnecting` when each
//! reconnect wait begins and again when its attempt starts, numbered on the default ladder, with the cause of the
//! disconnect or refusal. A detach that stops the stream waits in `Detached`. The GUI gets `Closed` on close
//! from every state; each `Attached` carries the next stamp, counted from 1; input sent while not attached, or stamped
//! for another attachment than the live one, is dropped rather than delivered later; and a group with any part that
//! does not encode is dropped whole. The fake shares the real stream's code for replay markers (`Replay::take_marker`),
//! which detach codes stop the stream (`detach_stops`), how to interpret a disconnect (`DropCause`, `ReconnectOrigin`),
//! the ladder's numbers (`crate::reconnect::Ladder`), and whether an input encodes (the stream's
//! codec). Everything else is restated here rather than shared, so the real stream's parity test
//! (`terminal/tests/parity.rs`) plays one script against both and fails when they part. Change a rule in either place
//! and that test says whether the other still agrees.
//!
//! NOTE: Like the channel fake, this models outcomes, not mechanics: there is no ping, watchdog or timer here. A
//! dropped link shows the GUI the next reconnect wait, the test ends that wait when it likes
//! ([`FakeTerminal::end_wait`], or [`FakeTerminal::attach`] for an attempt whose socket opens), and the GUI's
//! "Reconnect now" ends it as in the real stream. An undecodable message ends the stream instead
//! ([`FakeTerminal::protocol_fault`]). A link that proved itself (it answered a ping), which the real stream
//! reconnects without a wait, is the test's to declare with [`FakeTerminal::drop_proven_link`]. The real stream's own
//! tests cover the timing. The feed is not bounded the way the real one is: a slow GUI slowing the stream is the real
//! stream's behavior to test, and a bound here would stall a GUI test until the test next called the fake.

use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput};
use farhelm_proto::grid::{GridInput, GridOutput};
use farhelm_proto::{DetachCode, StreamKind};
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::{TryRecvError, TrySendError};

use crate::reconnect::Ladder;
use crate::terminal::{
    Attachment, Codec, DirectAgent, DirectAgentAttach, DropCause, Grid, ReconnectOrigin,
    ReconnectStatus, Replay, Request, StreamEvent, StreamEvents, StreamHandle, StreamState,
    TerminalAttach, TerminalLadder, detach_stops, retried_refusal, stream_channels,
};

/// The fake feed's capacity: far more events than any test sends, so sending never waits on the GUI. Tokio allocates
/// a bounded channel's storage as it fills, so the number costs nothing up front.
const FEED_CAPACITY: usize = 1 << 20;

/// Something the GUI sent through its [`StreamHandle`], as the fake received it; `I` is the stream's input message.
#[derive(Debug, Clone, PartialEq)]
pub enum FakeStreamRequest<I> {
    /// Input, and whether the stream delivered it: attached, to the attachment it was stamped for, in a group whose
    /// every part encodes. Undelivered input is what the real stream drops. A group sent as one request is recorded as
    /// one entry per part, in order, all delivered or none.
    Input { input: I, delivered: bool },
    /// A new size for the terminal (a grid stream only). Recording it does not mean the helm got it yet. The real
    /// stream sends a resize on the socket at once only while one is open (`Open` or `Attached`). While an attach is
    /// connecting, it sends the size as the socket's first message once that socket opens
    /// ([`FakeAttach::resize_on_open`]). At any other time (waiting for the user, between reconnect attempts) it only
    /// stores the size for the next attach's query.
    Resize { cols: u16, rows: u16 },
    /// A take-control request (the GUI's Reconnect on the terminal's status line). It attaches again only from
    /// `Detached` or `Refused`; anywhere else the real stream ignores it.
    TakeControl,
    /// A request to end a reconnect's wait early. During a wait the fake starts the attempt, as the real stream does;
    /// anywhere else it is ignored.
    ReconnectNow,
    /// The GUI closed the stream; the fake is `Closed` from here on.
    Close,
}

/// What a fake terminal's GUI sent.
pub type FakeTerminalRequest = FakeStreamRequest<GridInput>;
/// What a fake direct-agent stream's GUI sent.
pub type FakeDirectAgentRequest = FakeStreamRequest<DirectAgentInput>;

/// What one attach asked the helm for: the size, as the real stream would have put it in the attach request, and the
/// resize it sends first on the socket, if any. There is no route to report: every attach is the ordinary one.
///
/// The size is the one the stream held when the attempt started, because the real stream builds the request then: on
/// entering `Attaching` (at open or take-control), when a reconnect's wait ended ([`FakeStream::end_wait`], a
/// "Reconnect now", or [`FakeTerminal::attach`] ending it), or when a proven link dropped
/// ([`FakeStream::drop_proven_link`]), whose attempt starts at once. A resize after that, while the attempt
/// connects, comes as `resize_on_open`; resizes during a wait apply to the attempt that follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FakeAttach {
    /// The terminal width, in columns, that the attach's query asked for.
    pub cols: u16,
    /// The terminal height, in rows, that the attach's query asked for.
    pub rows: u16,
    /// The size (columns, rows) the stream sends as the socket's first message, because the GUI resized after the
    /// query was built. `None` when the query's size is still the latest, including a resize there and back.
    pub resize_on_open: Option<(u16, u16)>,
}

/// Where the stream is, from the test's side. Only some of these are states the GUI sees: `Open` shows nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakePhase {
    /// Connecting for the first time, or again after a take-control.
    Attaching,
    /// An attach's socket is open but nothing has arrived on it: the GUI still sees the previous state and its input
    /// is dropped. The first output or end of replay, or [`FakeStream::announce`], makes it `Attached`.
    Open,
    /// The attachment is live; input is delivered.
    Attached,
    /// The link is gone and the stream is coming back by itself, waiting for its next attempt or with one in flight.
    Reconnecting,
    /// Stopped by a detach that waits for the user; only take-control attaches again.
    Detached,
    /// The helm refused the attach; only take-control tries again.
    Refused,
    /// Closed, by the GUI or by its dropping every handle or its feed. Final.
    Closed,
}

/// The test's side of one fake stream: it plays the helm and reads back what the GUI sent. `I` and `O` are the
/// stream's input and output messages; [`FakeTerminal`] and [`FakeDirectAgent`] name the two streams.
///
/// Every method first acts on what the GUI has sent so far, in order, so a take-control or close the GUI sent counts
/// before the test's next step. Methods that model a helm event panic when the stream is in a state where the helm
/// could not produce it (output before any socket opens, say): that is a broken test, not GUI behavior to test.
pub struct FakeStream<I, O> {
    requests: mpsc::UnboundedReceiver<Request<I>>,
    events: mpsc::Sender<StreamEvent<O>>,
    phase: FakePhase,
    /// Only a stream targeting a shell tab can get the manual-only tab refusal.
    shell_tab: bool,
    /// The outage's position on the ladder, reset as the real stream resets it: when an attachment that went live
    /// ends, and at take-control.
    ladder: Ladder,
    /// Keep the last result until the attempt starts so both events describe the same refusal, even if the
    /// user skips the wait. Only the wait reports an input failure.
    waiting: Option<(ReconnectStatus, ReconnectOrigin, DropCause)>,
    /// The size held when the current attempt started (entering `Attaching`, a reconnect's wait ending, or a proven
    /// link's drop, whose attempt starts at once), which its attach asks for. A direct-agent stream has no size and
    /// keeps (0, 0) here, which nothing reads: its handle cannot resize and its attach reports no size.
    attempt_size: (u16, u16),
    /// The latest size the GUI asked for.
    size: (u16, u16),
    /// How many attachments have gone live: the live one's stamp, 0 before the first.
    attachments: u64,
    /// Use the real stream's rule for a marker that comes after idle.
    replay: Replay<()>,
    stream: StreamKind,
    received: Vec<FakeStreamRequest<I>>,
    /// Whether one input encodes, by the real stream's codec for `I`. The real stream drops a whole group when any
    /// part fails to encode, so a GUI that sends an over-long prompt or a bad attachment path must see it undelivered
    /// here too. A plain function rather than a `Codec` bound keeps the codec trait private to the crate and the fake
    /// generic over the stream's messages, as its public aliases name it.
    encodes: fn(&I) -> bool,
}

/// A fake terminal (an agent's terminal or a shell tab): grid messages each way.
pub type FakeTerminal = FakeStream<GridInput, GridOutput>;
/// A fake directly integrated agent's stream: direct-agent messages each way, and no size.
pub type FakeDirectAgent = FakeStream<DirectAgentInput, DirectAgentOutput>;

impl FakeStream<GridInput, GridOutput> {
    /// A stream for `attach` that has just started attaching, with the handle and feed the GUI under test should get.
    /// Its reconnects are numbered on the app's default ladder.
    pub fn open(
        attach: &TerminalAttach,
    ) -> (
        FakeTerminal,
        StreamHandle<GridInput>,
        StreamEvents<GridOutput>,
    ) {
        FakeStream::open_on::<Grid>(
            (attach.cols, attach.rows),
            attach.tab.is_some(),
            TerminalLadder::default(),
        )
    }

    /// [`FakeTerminal::open`] on another ladder, for the parity test, whose real stream climbs a short one.
    #[cfg(test)]
    pub(crate) fn open_with_ladder(
        attach: &TerminalAttach,
        ladder: TerminalLadder,
    ) -> (
        FakeTerminal,
        StreamHandle<GridInput>,
        StreamEvents<GridOutput>,
    ) {
        FakeStream::open_on::<Grid>((attach.cols, attach.rows), attach.tab.is_some(), ladder)
    }

    /// The attach's socket opens. The GUI sees nothing yet: `Attached` comes with the first [`FakeStream::output`]
    /// or [`FakeStream::replay_complete`], as a real attachment goes live with its replay. Returns what this attach
    /// asked for. During a reconnect wait the wait ends first, so the GUI sees the attempt start. Panics unless the
    /// stream is attaching or reconnecting.
    pub fn attach(&mut self) -> FakeAttach {
        self.open_socket();
        let (cols, rows) = self.attempt_size;
        FakeAttach {
            cols,
            rows,
            resize_on_open: (self.size != (cols, rows)).then_some(self.size),
        }
    }
}

impl FakeStream<DirectAgentInput, DirectAgentOutput> {
    /// A direct-agent stream for `attach` that has just started attaching, with the handle and feed the GUI under
    /// test should get. Its reconnects are numbered on the app's default ladder.
    pub fn open(
        _attach: &DirectAgentAttach,
    ) -> (
        FakeDirectAgent,
        StreamHandle<DirectAgentInput>,
        StreamEvents<DirectAgentOutput>,
    ) {
        FakeStream::open_on::<DirectAgent>((0, 0), false, TerminalLadder::default())
    }

    /// The attach's socket opens; as [`FakeTerminal::attach`], with no size to report.
    pub fn attach(&mut self) {
        self.open_socket();
    }
}

impl<I, O> FakeStream<I, O> {
    /// The one constructor behind every `open`: the stream starts `Attaching`, with its reconnects numbered on
    /// `ladder` and its input and replay marker checked with the same codec as the real stream.
    fn open_on<C: Codec<Input = I, Output = O>>(
        size: (u16, u16),
        shell_tab: bool,
        ladder: TerminalLadder,
    ) -> (FakeStream<I, O>, StreamHandle<I>, StreamEvents<O>) {
        let (handle, feed, requests, events) = stream_channels(FEED_CAPACITY);
        let mut fake = FakeStream {
            requests,
            events,
            phase: FakePhase::Attaching,
            shell_tab,
            ladder: Ladder::new(ladder),
            waiting: None,
            attempt_size: size,
            size,
            attachments: 0,
            replay: Replay::Waiting(()),
            stream: C::STREAM,
            received: Vec::new(),
            encodes: |input| C::encode(input).is_ok(),
        };
        fake.emit(StreamEvent::State(StreamState::Attaching));
        (fake, handle, feed)
    }

    /// Both `attach`es: open the socket, ending a running wait first.
    fn open_socket(&mut self) {
        self.settle();
        assert!(
            matches!(self.phase, FakePhase::Attaching | FakePhase::Reconnecting),
            "the fake stream attaches only while attaching or reconnecting, not {:?}",
            self.phase
        );
        self.start_attempt();
        self.phase = FakePhase::Open;
    }

    /// Announce the attachment on its own, ahead of its first output. The real stream queues `Attached` and that output
    /// together but hands them to the caller one event at a time, so a caller can take the announcement in one batch
    /// and the output in a later one, drawing a frame between them; [`FakeStream::output`] alone always delivers both
    /// before the caller reads. Panics unless a socket is open and not yet announced, since a second announcement
    /// would silently do nothing and leave a test drawing the frame it meant to draw before the announcement. The
    /// output that follows announces nothing again.
    pub fn announce(&mut self) {
        self.settle();
        assert_eq!(
            self.phase,
            FakePhase::Open,
            "the fake stream announces an attachment only on an open socket not yet announced"
        );
        self.go_live();
    }

    /// One output message from the supervisor (replay or live). Panics unless a socket is open.
    pub fn output(&mut self, output: O) {
        self.require_socket();
        self.go_live();
        self.emit(StreamEvent::Output(output));
    }

    /// Deliver the supervisor's first replay marker, even after [`FakeStream::replay_idle`] for direct agents.
    /// Panics unless a socket is open.
    pub fn replay_complete(&mut self) {
        self.require_socket();
        // Going live comes before the check because it starts a new attachment, whose replay has not ended.
        self.go_live();
        if self.replay.take_marker(self.stream) {
            self.emit(StreamEvent::ReplayComplete);
        }
    }

    /// Report silence before the marker (`StreamEvent::ReplayIdle`). The fake keeps no clock, so the test says
    /// when the bound ran out.
    /// Panics unless the attachment is live (some output arrived: an attach that sent nothing fails instead, as
    /// [`FakeTerminal::drop_link`] plays it) and its replay has not ended yet.
    pub fn replay_idle(&mut self) {
        self.settle();
        assert!(
            self.phase == FakePhase::Attached && matches!(self.replay, Replay::Waiting(())),
            "the idle bound ends only a catch-up that has output and no end yet, not one in {:?} ({:?})",
            self.phase,
            self.replay
        );
        self.replay = Replay::Idle;
        self.emit(StreamEvent::ReplayIdle);
    }

    /// The helm detached this viewer. `tab_closed` and `stalled` stop the stream in `Detached` until the GUI takes
    /// control. Other codes reconnect, so the GUI sees `Reconnecting` with any supplied reason. A grid
    /// `input_failed` also reports the input failure once. Panics unless a socket is open.
    pub fn detach(&mut self, code: Option<DetachCode>, reason: &str) {
        self.require_socket();
        if detach_stops(code, false) {
            self.finish_detach(code, reason, false);
        } else {
            self.lose_link(DropCause::detached(
                self.stream,
                code,
                reason.to_owned(),
                false,
            ));
        }
    }

    /// The host needs a repair before this socket can attach. A shell tab still waits for manual retry.
    /// A main terminal or chat keeps probing so a test can play the repair on the next attempt.
    pub fn refuse_lasting_attach(&mut self, reason: &str) {
        if self.shell_tab {
            self.refuse_tab_attach(reason);
            return;
        }
        self.require_socket();
        assert_eq!(
            self.phase,
            FakePhase::Open,
            "only an initial attach can be refused"
        );
        self.lose_link(DropCause::detached(
            self.stream,
            Some(DetachCode::Other),
            reason.to_owned(),
            true,
        ));
    }

    /// The supervisor refused the selected shell tab before the attach went live. The GUI gets the reason and
    /// a stopped stream, just as it would from a marked detach notice on the real socket.
    pub fn refuse_tab_attach(&mut self, reason: &str) {
        self.require_socket();
        assert!(
            self.shell_tab,
            "the main terminal cannot get a marked tab refusal"
        );
        assert_eq!(
            self.phase,
            FakePhase::Open,
            "only an initial attach can be refused"
        );
        self.finish_detach(Some(DetachCode::Other), reason, true);
    }

    /// Enter the state that waits for Take control and retain the initial-tab marker for the GUI.
    fn finish_detach(&mut self, code: Option<DetachCode>, reason: &str, tab_unavailable: bool) {
        self.phase = FakePhase::Detached;
        self.emit(StreamEvent::State(StreamState::Detached {
            code,
            reason: reason.to_owned(),
            tab_unavailable,
        }));
    }

    /// The attach failed, or the socket dropped or its watchdog fired: the GUI sees the next reconnect wait, a
    /// `Reconnecting` numbered on the ladder (which starts over when the socket had gone live). During a wait, the
    /// attempt starts and fails, so the GUI sees it start and then the next wait. Call [`FakeTerminal::end_wait`] or
    /// [`FakeTerminal::attach`] to move on.
    pub fn drop_link(&mut self) {
        self.settle();
        assert!(
            matches!(
                self.phase,
                FakePhase::Attaching
                    | FakePhase::Open
                    | FakePhase::Attached
                    | FakePhase::Reconnecting
            ),
            "the fake terminal drops its link only while connecting or connected, not {:?}",
            self.phase
        );
        self.lose_link(DropCause::default());
    }

    /// A live attachment whose link had proven itself (it answered a ping) drops: the real stream reconnects at once,
    /// so the GUI sees attempt 1 in flight with no wait shown before it, the common outage of a healthy link that
    /// blips or a helm that restarts. If that attempt fails ([`FakeTerminal::drop_link`]), attempt 2 waits its rung.
    /// Panics unless the attachment is live, since only a live attachment can answer a ping.
    pub fn drop_proven_link(&mut self) {
        self.settle();
        assert_eq!(
            self.phase,
            FakePhase::Attached,
            "only a live attachment proves its link"
        );
        self.ladder.reset();
        self.phase = FakePhase::Reconnecting;
        self.attempt_size = self.size;
        let status = self.ladder.schedule(true);
        self.emit(StreamEvent::State(StreamState::Reconnecting {
            status,
            origin: ReconnectOrigin::LiveDisconnect,
            input_failed: false,
            lasting_refusal: false,
            reason: None,
        }));
    }

    /// A binary message the stream cannot decode, before or after the attachment went live. As the real stream does
    /// (R-6TMK4), the GUI sees [`StreamEvent::ProtocolFault`] and then `Closed`, and nothing reconnects: restarting is
    /// the GUI's call. Input sent after it is dropped, as on any closed stream. Panics unless a socket is open.
    pub fn protocol_fault(&mut self) {
        self.require_socket();
        self.emit(StreamEvent::ProtocolFault);
        self.close();
    }

    /// The helm refused the upgrade with `status`. A 5xx is a failed attempt, retried on the ladder like
    /// [`FakeTerminal::drop_link`]. Any other status (401 credential, 404 session gone, ...) stops the stream in
    /// `Refused` until the GUI takes control. During a wait, the attempt it refuses starts first. Panics unless the
    /// stream is attaching or reconnecting.
    pub fn refuse(&mut self, status: u16) {
        self.settle();
        assert!(
            matches!(self.phase, FakePhase::Attaching | FakePhase::Reconnecting),
            "the fake terminal is refused only while attaching or reconnecting, not {:?}",
            self.phase
        );
        self.start_attempt();
        if retried_refusal(status) {
            self.lose_link(DropCause::default());
            return;
        }
        self.phase = FakePhase::Refused;
        self.emit(StreamEvent::State(StreamState::Refused { status }));
    }

    /// The reconnect wait the GUI was shown runs out: the GUI sees its attempt start (`Reconnecting` with no wait),
    /// and the attach that follows asks for the size held now. Panics unless a wait is running.
    pub fn end_wait(&mut self) {
        self.settle();
        assert!(
            self.waiting.is_some(),
            "the fake terminal ends a wait only while one runs, not in {:?}",
            self.phase
        );
        self.start_attempt();
    }

    /// Everything the GUI sent since the last call, in order.
    pub fn received(&mut self) -> Vec<FakeStreamRequest<I>> {
        self.settle();
        std::mem::take(&mut self.received)
    }

    /// The stream's phase after acting on what the GUI has sent so far.
    pub fn phase(&mut self) -> FakePhase {
        self.settle();
        self.phase
    }

    /// Catch up with the GUI: notice a dropped feed, then act on its requests in order.
    fn settle(&mut self) {
        // The real stream watches its feed in every wait and ends, silently, once the GUI drops it.
        if self.events.is_closed() {
            self.phase = FakePhase::Closed;
        }
        loop {
            match self.requests.try_recv() {
                Ok(request) => self.act(request),
                Err(TryRecvError::Empty) => break,
                // Every handle is gone, which closes the real stream.
                Err(TryRecvError::Disconnected) => {
                    self.close();
                    break;
                }
            }
        }
    }

    fn act(&mut self, request: Request<I>) {
        let received = match request {
            Request::Input { attachment, group } => {
                // The real stream encodes the whole group before it writes any of it, and drops all of it when a
                // part does not encode.
                let delivered = self.phase == FakePhase::Attached
                    && attachment == Attachment(self.attachments)
                    && group.iter().all(self.encodes);
                self.received.extend(
                    group
                        .into_iter()
                        .map(|input| FakeStreamRequest::Input { input, delivered }),
                );
                return;
            }
            Request::Resize { cols, rows } => {
                self.size = (cols, rows);
                FakeStreamRequest::Resize { cols, rows }
            }
            Request::TakeControl => {
                if matches!(self.phase, FakePhase::Detached | FakePhase::Refused) {
                    self.phase = FakePhase::Attaching;
                    self.attempt_size = self.size;
                    self.ladder.reset();
                    self.emit(StreamEvent::State(StreamState::Attaching));
                }
                FakeStreamRequest::TakeControl
            }
            Request::ReconnectNow => {
                self.start_attempt();
                FakeStreamRequest::ReconnectNow
            }
            Request::Close => {
                self.close();
                FakeStreamRequest::Close
            }
        };
        self.received.push(received);
    }

    fn close(&mut self) {
        if self.phase != FakePhase::Closed {
            self.phase = FakePhase::Closed;
            self.waiting = None;
            self.emit(StreamEvent::State(StreamState::Closed));
        }
    }

    /// Show `Attached` ahead of an open socket's first event, as the real stream's `mark_attached` does.
    fn go_live(&mut self) {
        if self.phase == FakePhase::Open {
            self.phase = FakePhase::Attached;
            self.attachments += 1;
            self.replay = Replay::Waiting(());
            self.emit(StreamEvent::State(StreamState::Attached(Attachment(
                self.attachments,
            ))));
        }
    }

    /// The link, or the attempt in flight, is gone: schedule the next attempt and show its wait. A live attachment
    /// ending starts the ladder over, as the real stream's does. This path never proves a link, so its attempt always
    /// waits. [`FakeTerminal::drop_proven_link`] is the one that reconnects at once. The card keeps the cause
    /// through the next attempt. The input warning belongs to the failure itself.
    fn lose_link(&mut self, cause: DropCause) {
        self.start_attempt();
        let attached = self.phase == FakePhase::Attached;
        if attached {
            self.ladder.reset();
        }
        self.phase = FakePhase::Reconnecting;
        let status = self.ladder.schedule(false);
        let origin = ReconnectOrigin::after(attached, status);
        self.waiting = Some((status, origin, cause.clone()));
        self.emit(StreamEvent::State(StreamState::Reconnecting {
            status,
            origin,
            reason: cause.reason,
            lasting_refusal: cause.lasting_refusal,
            input_failed: cause.input_failed,
        }));
    }

    /// End the running wait, if any, as the real stream does just before it dials: the GUI sees the attempt start,
    /// and the attempt's request takes the size held now.
    fn start_attempt(&mut self) {
        if let Some((status, origin, cause)) = self.waiting.take() {
            self.attempt_size = self.size;
            let in_flight = ReconnectStatus {
                next_attempt_in: None,
                ..status
            };
            self.emit(StreamEvent::State(StreamState::Reconnecting {
                status: in_flight,
                origin,
                input_failed: false,
                reason: cause.reason,
                lasting_refusal: cause.lasting_refusal,
            }));
        }
    }

    /// Panics unless an attach's socket is open (live or not), the only time the helm can send on it.
    fn require_socket(&mut self) {
        self.settle();
        assert!(
            matches!(self.phase, FakePhase::Open | FakePhase::Attached),
            "the fake terminal needs an open socket for this, not {:?}",
            self.phase
        );
    }

    fn emit(&mut self, event: StreamEvent<O>) {
        match self.events.try_send(event) {
            Ok(()) => {}
            // The GUI dropped its feed: the real stream ends, and nothing will read this.
            Err(TrySendError::Closed(_)) => self.phase = FakePhase::Closed,
            Err(TrySendError::Full(_)) => {
                panic!(
                    "the fake terminal's feed holds {FEED_CAPACITY} events; the test sent more unread"
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::{AttachmentLease, ReconnectPhase, TerminalEvent};
    use ReconnectPhase::{Probing, Retrying};

    fn attach() -> TerminalAttach {
        TerminalAttach {
            agent_instance: None,
            session: "s1".into(),
            tab: None,
            lease: AttachmentLease::new(),
            cols: 80,
            rows: 24,
        }
    }

    /// The default ladder after a working stream dropped without a reason. Only the first rung follows the
    /// disconnect itself. Later rungs follow failed attempts.
    fn reconnecting(attempt: u32, phase: ReconnectPhase, ms: Option<u64>) -> StreamState {
        StreamState::Reconnecting {
            status: ReconnectStatus {
                attempt,
                of: 6,
                phase,
                next_attempt_in: ms.map(std::time::Duration::from_millis),
            },
            origin: if attempt == 1 {
                ReconnectOrigin::LiveDisconnect
            } else {
                ReconnectOrigin::FailedRetry
            },
            input_failed: false,
            lasting_refusal: false,
            reason: None,
        }
    }

    /// A connection that never went live starts at the same rung but has no live disconnect to report.
    fn initial_failure(ms: Option<u64>) -> StreamState {
        let mut expected = reconnecting(1, Retrying, ms);
        if let StreamState::Reconnecting { origin, .. } = &mut expected {
            *origin = ReconnectOrigin::InitialRefusal;
        }
        expected
    }

    fn state(event: Option<TerminalEvent>) -> StreamState {
        match event {
            Some(TerminalEvent::State(state)) => state,
            other => panic!("expected a state event, got {other:?}"),
        }
    }

    fn text(data: &str) -> GridInput {
        GridInput::Text { data: data.into() }
    }

    /// GUI tests trust this fake in place of a real terminal stream, so it must keep the stream's contract: the state
    /// sequence of an attachment, a reconnect and a detach that stops the stream, and `Closed` on close. All of it
    /// with no runtime.
    #[test]
    fn the_fake_keeps_the_streams_states() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        assert_eq!(state(events.try_recv()), StreamState::Attaching);

        fake.attach();
        fake.output(GridOutput::HistoryReset { origin: None });
        fake.replay_complete();
        assert_eq!(
            state(events.try_recv()),
            StreamState::Attached(Attachment(1))
        );
        assert_eq!(
            events.try_recv(),
            Some(TerminalEvent::Output(GridOutput::HistoryReset {
                origin: None
            }))
        );
        assert_eq!(events.try_recv(), Some(TerminalEvent::ReplayComplete));

        // Each wait and each attempt is shown, numbered on the ladder.
        fake.drop_link();
        fake.drop_link();
        assert_eq!(
            state(events.try_recv()),
            reconnecting(1, Retrying, Some(500))
        );
        assert_eq!(state(events.try_recv()), reconnecting(1, Retrying, None));
        assert_eq!(
            state(events.try_recv()),
            reconnecting(2, Retrying, Some(1_000))
        );
        assert_eq!(events.try_recv(), None);
        fake.attach();
        assert_eq!(state(events.try_recv()), reconnecting(2, Retrying, None));
        fake.replay_complete();
        assert_eq!(
            state(events.try_recv()),
            StreamState::Attached(Attachment(2))
        );
        assert_eq!(events.try_recv(), Some(TerminalEvent::ReplayComplete));

        // A stall waits for the user; take-control attaches again.
        fake.detach(Some(DetachCode::Stalled), "stalled");
        assert_eq!(
            state(events.try_recv()),
            StreamState::Detached {
                code: Some(DetachCode::Stalled),
                reason: "stalled".into(),
                tab_unavailable: false,
            }
        );
        handle.take_control();
        assert_eq!(fake.phase(), FakePhase::Attaching);
        assert_eq!(state(events.try_recv()), StreamState::Attaching);
        fake.attach();

        handle.close();
        assert_eq!(fake.phase(), FakePhase::Closed);
        assert_eq!(state(events.try_recv()), StreamState::Closed);
    }

    /// The real stream builds its attach request the moment it starts attaching, so a GUI that opens at one size and
    /// fits while the attach connects asks (and gets its replay started) at the first size, and the fitted size
    /// follows as the socket's first resize. A fake that reported the fitted size in the query would let a GUI test
    /// pass whose replay the real app draws at another size; one that reported no resize would hide that the helm
    /// does learn the fitted size, which is what the GUI relies on instead of resending it. A reconnect asks for the
    /// latest size in its query and sends no resize.
    #[test]
    fn an_attach_asks_for_the_size_it_started_with() {
        let (mut fake, handle, _events) = FakeTerminal::open(&attach());
        handle.resize(100, 30);
        assert_eq!(
            fake.attach(),
            FakeAttach {
                cols: 80,
                rows: 24,
                resize_on_open: Some((100, 30)),
            }
        );
        fake.replay_complete();

        fake.drop_link();
        assert_eq!(
            fake.attach(),
            FakeAttach {
                cols: 100,
                rows: 30,
                resize_on_open: None,
            }
        );
        fake.replay_complete();

        // The size at take-control goes in the query; one sent after it follows on the socket.
        fake.detach(Some(DetachCode::Stalled), "stalled");
        handle.resize(120, 40);
        handle.take_control();
        handle.resize(90, 20);
        assert_eq!(
            fake.attach(),
            FakeAttach {
                cols: 120,
                rows: 40,
                resize_on_open: Some((90, 20)),
            }
        );
        fake.replay_complete();

        // A resize there and back while connecting leaves the query's size current, so nothing follows it.
        fake.detach(Some(DetachCode::Stalled), "stalled");
        handle.take_control();
        handle.resize(70, 20);
        handle.resize(90, 20);
        assert_eq!(
            fake.attach(),
            FakeAttach {
                cols: 90,
                rows: 20,
                resize_on_open: None,
            }
        );
    }

    /// An attach that fails before its socket opens is retried by the real stream as an ordinary reconnect at the
    /// latest size. A fake that retried at the failed attach's size would tell a GUI test the retry asks for the size
    /// from before the GUI's resize, when the app does not. Pins both the first attach after open and the one after a
    /// take-control.
    #[test]
    fn a_failed_attach_retries_at_the_latest_size() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        assert_eq!(state(events.try_recv()), StreamState::Attaching);
        handle.resize(100, 30);
        fake.drop_link();
        assert_eq!(state(events.try_recv()), initial_failure(Some(500)));
        assert_eq!(
            fake.attach(),
            FakeAttach {
                cols: 100,
                rows: 30,
                resize_on_open: None,
            }
        );
        fake.replay_complete();

        // The same after take-control: its first attempt fails, and the retry asks for the size held since.
        fake.detach(Some(DetachCode::Stalled), "stalled");
        handle.take_control();
        assert_eq!(fake.phase(), FakePhase::Attaching);
        handle.resize(120, 40);
        fake.drop_link();
        assert_eq!(
            fake.attach(),
            FakeAttach {
                cols: 120,
                rows: 40,
                resize_on_open: None,
            }
        );
    }

    /// An attachment goes live on its first output or end of replay, not when its socket opens, and the GUI's
    /// keystrokes in between are dropped by the real stream (its own test pins that window on the wire). A fake that
    /// went live on open would deliver that input, show `Attached` for an attach that never went live, and end an
    /// outage the real stream still shows.
    #[test]
    fn an_attachment_goes_live_on_its_first_output() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        assert_eq!(state(events.try_recv()), StreamState::Attaching);

        fake.attach();
        handle.input(Attachment(0), vec![text("too soon")]);
        assert_eq!(fake.phase(), FakePhase::Open);
        assert_eq!(events.try_recv(), None);

        // An attempt that opened but never went live is a failed attempt: the ladder climbs on, not over.
        fake.drop_link();
        assert_eq!(state(events.try_recv()), initial_failure(Some(500)));
        fake.attach();
        assert_eq!(state(events.try_recv()), initial_failure(None));
        fake.drop_link();
        assert_eq!(
            state(events.try_recv()),
            reconnecting(2, Retrying, Some(1_000))
        );

        fake.attach();
        fake.replay_complete();
        assert_eq!(state(events.try_recv()), reconnecting(2, Retrying, None));
        assert_eq!(
            state(events.try_recv()),
            StreamState::Attached(Attachment(1))
        );
        assert_eq!(events.try_recv(), Some(TerminalEvent::ReplayComplete));
        handle.input(Attachment(1), vec![text("ls\r")]);
        assert_eq!(
            fake.received(),
            [
                FakeTerminalRequest::Input {
                    input: text("too soon"),
                    delivered: false
                },
                FakeTerminalRequest::Input {
                    input: text("ls\r"),
                    delivered: true
                },
            ]
        );
    }

    /// The fake decides which detach codes stop the stream by calling the real stream's own `detach_stops`, so the
    /// two cannot disagree on a code. This test pins a stopping code (`stalled`), `replaced` and `taken_over`, the last
    /// of which reconnects exactly as `replaced` does (in the single-UI app its only source is a window that was just
    /// displaced reconnecting a terminal before its Displaced notice arrived, and the window holding the seat attaches
    /// again), and that the fake acts on both answers: a stopping code waits in `Detached`, any other reconnects on the
    /// ladder's first rung. Every reconnect keeps its reason. Only a reported input failure sets the warning flag.
    #[test]
    fn a_detach_stops_or_reconnects_by_the_real_streams_rule() {
        for (code, stops) in [
            (Some(DetachCode::Stalled), true),
            (Some(DetachCode::Replaced), false),
            (Some(DetachCode::TakenOver), false),
            (Some(DetachCode::InputFailed), false),
        ] {
            let (mut fake, _handle, mut events) = FakeTerminal::open(&attach());
            fake.attach();
            fake.replay_complete();
            let _ = [events.try_recv(), events.try_recv(), events.try_recv()];
            fake.detach(code, "why");
            let expected = if stops {
                StreamState::Detached {
                    code,
                    reason: "why".into(),
                    tab_unavailable: false,
                }
            } else {
                StreamState::Reconnecting {
                    status: ReconnectStatus {
                        attempt: 1,
                        of: 6,
                        phase: Retrying,
                        next_attempt_in: Some(std::time::Duration::from_millis(500)),
                    },
                    origin: ReconnectOrigin::LiveDisconnect,
                    reason: Some("why".into()),
                    lasting_refusal: false,
                    input_failed: code == Some(DetachCode::InputFailed),
                }
            };
            assert_eq!(state(events.try_recv()), expected, "detach code {code:?}");
        }
    }

    /// A refusal (a revoked credential, a session that is gone) is the one state besides a detach that only the user
    /// ends, so the GUI's take-control request (its Reconnect) must work from it: input meanwhile is dropped,
    /// take-control attaches again, and closing still reports `Closed`.
    #[test]
    fn a_refusal_waits_for_take_control() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        assert_eq!(state(events.try_recv()), StreamState::Attaching);
        fake.refuse(401);
        assert_eq!(
            state(events.try_recv()),
            StreamState::Refused { status: 401 }
        );
        handle.input(Attachment(0), vec![text("x")]);
        handle.take_control();
        assert_eq!(fake.phase(), FakePhase::Attaching);
        assert_eq!(state(events.try_recv()), StreamState::Attaching);
        fake.attach();

        // A reconnect can be refused too: the refusal answers the attempt, which starts first.
        fake.drop_link();
        fake.refuse(404);
        assert_eq!(state(events.try_recv()), initial_failure(Some(500)));
        assert_eq!(state(events.try_recv()), initial_failure(None));
        assert_eq!(
            state(events.try_recv()),
            StreamState::Refused { status: 404 }
        );
        handle.close();
        assert_eq!(fake.phase(), FakePhase::Closed);
        assert_eq!(state(events.try_recv()), StreamState::Closed);
        assert_eq!(
            fake.received()[0],
            FakeTerminalRequest::Input {
                input: text("x"),
                delivered: false
            }
        );
    }

    /// GUI tests reach the GUI's fault ladder through this fake, so it must end the stream the way the real one does
    /// (R-6TMK4) rather than reconnect, which would let a GUI that never counts decode faults pass. Specified: on a live
    /// attachment, a protocol fault shows `ProtocolFault` then `Closed` and nothing after; the fake is `Closed`; input
    /// stamped for the attachment that faulted is not delivered.
    #[test]
    fn a_protocol_fault_ends_the_stream() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        fake.attach();
        fake.replay_complete();
        let _ = [events.try_recv(), events.try_recv(), events.try_recv()];
        fake.protocol_fault();
        assert_eq!(events.try_recv(), Some(StreamEvent::ProtocolFault));
        assert_eq!(state(events.try_recv()), StreamState::Closed);
        assert_eq!(events.try_recv(), None);
        assert_eq!(fake.phase(), FakePhase::Closed);
        handle.input(Attachment(1), vec![text("x")]);
        assert_eq!(
            fake.received(),
            [FakeTerminalRequest::Input {
                input: text("x"),
                delivered: false
            }]
        );
    }

    /// A group typed for an attachment that has since been replaced is dropped whole, even though the stream is live
    /// again by the time it reads it, while a group stamped for the live attachment arrives whole and in order. This
    /// is the fence GUI tests rely on to show that a keystroke typed at one screen never reaches the next one.
    #[test]
    fn input_reaches_only_the_attachment_it_was_stamped_for() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        fake.attach();
        fake.replay_complete();
        let _ = [events.try_recv(), events.try_recv(), events.try_recv()];
        fake.drop_link();
        fake.attach();
        fake.replay_complete();
        assert_eq!(
            state(events.try_recv()),
            reconnecting(1, Retrying, Some(500))
        );
        assert_eq!(state(events.try_recv()), reconnecting(1, Retrying, None));
        assert_eq!(
            state(events.try_recv()),
            StreamState::Attached(Attachment(2))
        );
        handle.input(Attachment(1), vec![text("a"), text("b")]);
        handle.input(Attachment(2), vec![text("c"), text("d")]);
        handle.input(Attachment(2), Vec::new());
        let input = |data, delivered| FakeTerminalRequest::Input {
            input: text(data),
            delivered,
        };
        assert_eq!(
            fake.received(),
            [
                input("a", false),
                input("b", false),
                input("c", true),
                input("d", true)
            ]
        );
    }

    /// GUI tests drive the terminal's outage card through this fake, so it must show every phase the real stream
    /// shows and number it the same way: each wait and each attempt start, the six retries and then the probes that
    /// keep counting, a 5xx refusal retried like any failed attempt, "Reconnect now" starting the waiting attempt
    /// (probing included) with its number kept, and an attachment that went live starting the next outage at the
    /// bottom of the ladder. A lasting refusal keeps its reason and marker through the next probe.
    /// A wait the test ends with `end_wait` asks for the size held then.
    #[test]
    fn the_fake_shows_each_wait_and_attempt_on_the_ladder() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        fake.attach();
        fake.replay_complete();
        let _ = [events.try_recv(), events.try_recv(), events.try_recv()];

        // Six retries, the third answered with a 5xx, then the first probe.
        let waits = [500, 1_000, 2_000, 4_000, 8_000, 15_000];
        fake.drop_link();
        for (attempt, wait) in (1..).zip(waits) {
            assert_eq!(
                state(events.try_recv()),
                reconnecting(attempt, Retrying, Some(wait))
            );
            fake.end_wait();
            assert_eq!(
                state(events.try_recv()),
                reconnecting(attempt, Retrying, None)
            );
            if attempt == 3 {
                fake.refuse(503);
            } else {
                fake.drop_link();
            }
        }
        assert_eq!(
            state(events.try_recv()),
            reconnecting(7, Probing, Some(30_000))
        );

        // Reconnect now starts the probe at once, keeping its number; its request takes the size held then.
        handle.resize(100, 30);
        handle.reconnect_now();
        assert_eq!(fake.phase(), FakePhase::Reconnecting);
        assert_eq!(state(events.try_recv()), reconnecting(7, Probing, None));
        handle.resize(120, 40);
        assert_eq!(fake.attach().resize_on_open, Some((120, 40)));
        // A refusal that needs intervention still gets every probe. The card sees the same evidence
        // during the whole wait and while that probe is in flight.
        fake.refuse_lasting_attach("repair needed");
        for wait in [Some(30_000), None] {
            if wait.is_none() {
                fake.end_wait();
            }
            assert_eq!(
                state(events.try_recv()),
                StreamState::Reconnecting {
                    status: ReconnectStatus {
                        attempt: 8,
                        of: 6,
                        phase: Probing,
                        next_attempt_in: wait.map(std::time::Duration::from_millis),
                    },
                    origin: ReconnectOrigin::FailedRetry,
                    input_failed: false,
                    reason: Some("repair needed".into()),
                    lasting_refusal: true,
                }
            );
        }

        // An attachment that goes live ends the outage: the next one starts at the first rung.
        fake.attach();
        fake.replay_complete();
        assert_eq!(
            state(events.try_recv()),
            StreamState::Attached(Attachment(2))
        );
        assert_eq!(events.try_recv(), Some(TerminalEvent::ReplayComplete));
        fake.drop_link();
        assert_eq!(
            state(events.try_recv()),
            reconnecting(1, Retrying, Some(500))
        );
    }

    /// A healthy link that blips is the common outage, and the card shows it in an order only the fake can give a GUI
    /// test: no wait before the first attempt, then, if it fails, the ladder's second rung, as the real stream does
    /// after a link that answered a ping. On the real side,
    /// `only_an_attachment_that_answered_a_ping_reconnects_at_once` pins the first half (attempt 1 in flight with no
    /// wait); the second rung after it follows from the shared `Ladder::schedule`. The proven link drops after an
    /// earlier outage, whose count going live does not clear, so the drop itself must start the ladder over. The
    /// attempt asks for the size held when the link dropped.
    #[test]
    fn a_proven_link_reconnects_at_once_and_then_climbs_from_the_second_rung() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        fake.attach();
        fake.replay_complete();
        // One ordinary outage first, which leaves the ladder's count at attempt 1 once the attachment is live again.
        fake.drop_link();
        fake.attach();
        fake.replay_complete();
        assert_eq!(fake.phase(), FakePhase::Attached);
        while events.try_recv().is_some() {}
        handle.resize(100, 30);
        fake.drop_proven_link();
        assert_eq!(state(events.try_recv()), reconnecting(1, Retrying, None));
        assert_eq!(events.try_recv(), None);
        assert_eq!(
            fake.attach(),
            FakeAttach {
                cols: 100,
                rows: 30,
                resize_on_open: None,
            }
        );
        fake.drop_link();
        assert_eq!(
            state(events.try_recv()),
            reconnecting(2, Retrying, Some(1_000))
        );
    }

    /// The real stream ends when every handle is dropped; the fake must show `Closed` too, or a GUI test could keep
    /// driving a terminal the app had let go of.
    #[test]
    fn dropping_every_handle_closes_the_stream() {
        let (mut fake, handle, mut events) = FakeTerminal::open(&attach());
        drop(handle);
        assert_eq!(fake.phase(), FakePhase::Closed);
        assert_eq!(state(events.try_recv()), StreamState::Attaching);
        assert_eq!(state(events.try_recv()), StreamState::Closed);
    }

    /// The real stream also ends when the GUI drops its feed, with nothing left to tell; the fake must notice even when
    /// it has nothing to send, or a test could keep feeding a terminal view that is gone.
    #[test]
    fn dropping_the_event_feed_ends_the_stream() {
        let (mut fake, _handle, events) = FakeTerminal::open(&attach());
        fake.attach();
        fake.replay_complete();
        drop(events);
        assert_eq!(fake.phase(), FakePhase::Closed);
    }

    /// GUI tests of the direct surface trust [`FakeDirectAgent`] in place of a real direct-agent stream, and it shares
    /// all of [`FakeTerminal`]'s state keeping, so this pins only what the codec changes: it carries direct-agent
    /// messages each way, keeps the same states and stamps, and has no size to report.
    ///
    /// Spec: a direct-agent fake attaches, relays the snapshot and record, delivers a prompt stamped for the live attachment
    /// and records one stamped for an earlier attachment as undelivered, records a live group with one part the
    /// direct-agent codec refuses (an attachment that is not an absolute path) as undelivered whole, and closes on
    /// close. The refused group pins that the fake checks the direct-agent codec, not the grid one: a grid stream has
    /// no attachments to refuse.
    #[test]
    fn the_direct_agent_fake_carries_its_codec_on_the_same_states() {
        use crate::terminal::{DirectAgentAttach, DirectAgentEvent};
        use farhelm_proto::direct_agent::{DirectAgentPhase, DirectAgentSnapshot};
        let attach = DirectAgentAttach {
            agent_instance: None,
            session: "s1".into(),
            lease: AttachmentLease::new(),
        };
        let (mut fake, handle, mut events) = FakeDirectAgent::open(&attach);
        let snapshot = DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            conversation: 0,
            unexpected_reset: false,
            phase: DirectAgentPhase::Ready,
            run: farhelm_proto::FailedRun::Unknown,
            meta: Default::default(),
            plan: Vec::new(),
            turn: None,
            pending_permissions: Vec::new(),
            pending_questions: Vec::new(),
            subagents: Default::default(),
            unread_prompts: Vec::new(),
            queued_prompts: Vec::new(),
            pending: None,
            transcript: Vec::new(),
            earlier_omitted: false,
        }));
        let record = DirectAgentOutput::Prompts {
            ledger: "session".into(),
            accepted: 0,
            record: Vec::new(),
            undelivered: Vec::new(),
            last: true,
        };
        let prompt = |text: &str| DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: text.into(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        };
        let agent_state = |event: Option<DirectAgentEvent>| match event {
            Some(DirectAgentEvent::State(state)) => state,
            other => panic!("expected a state event, got {other:?}"),
        };

        assert_eq!(agent_state(events.try_recv()), StreamState::Attaching);
        fake.attach();
        fake.output(snapshot.clone());
        fake.output(record.clone());
        fake.replay_complete();
        assert_eq!(
            agent_state(events.try_recv()),
            StreamState::Attached(Attachment(1))
        );
        assert_eq!(
            events.try_recv(),
            Some(DirectAgentEvent::Output(snapshot.clone()))
        );
        assert_eq!(
            events.try_recv(),
            Some(DirectAgentEvent::Output(record.clone()))
        );
        assert_eq!(events.try_recv(), Some(DirectAgentEvent::ReplayComplete));

        fake.drop_link();
        fake.attach();
        fake.output(snapshot);
        fake.output(record);
        handle.input(Attachment(1), vec![prompt("stale")]);
        handle.input(Attachment(2), vec![prompt("live")]);
        assert_eq!(
            fake.received(),
            [
                FakeDirectAgentRequest::Input {
                    input: prompt("stale"),
                    delivered: false,
                },
                FakeDirectAgentRequest::Input {
                    input: prompt("live"),
                    delivered: true,
                },
            ]
        );

        let unencodable = DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "see the file".into(),
            attachments: vec!["relative/notes.md".into()],
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        };
        assert!(
            unencodable.encode().is_err(),
            "the premise: the codec refuses a relative attachment path"
        );
        handle.input(
            Attachment(2),
            vec![prompt("beside it"), unencodable.clone()],
        );
        assert_eq!(
            fake.received(),
            [
                FakeDirectAgentRequest::Input {
                    input: prompt("beside it"),
                    delivered: false,
                },
                FakeDirectAgentRequest::Input {
                    input: unencodable,
                    delivered: false,
                },
            ]
        );

        handle.close();
        assert_eq!(fake.phase(), FakePhase::Closed);
    }
}
