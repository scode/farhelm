//! Terminal streams: one WebSocket per attached terminal (a session's agent terminal or one of its tabs), carrying
//! grid messages both ways. The caller renders; this module only moves messages and keeps the stream attached.
//!
//! ## Two codecs, one state machine
//!
//! A directly integrated agent's session (experimental, `CONTRACT/direct-agents.md`) has no terminal as its main
//! surface: its attachment carries the direct-agent stream ([`farhelm_proto::direct_agent`]) instead of the grid, over
//! the same route with `?stream=direct_agent` (R-4DZA6). Everything this module promises about attaching, the lease,
//! stamps, the ladder, detach codes, refusals, the bounded feed and the catch-up's idle bound holds for that stream
//! too, so it is the same state machine run over a second codec rather than a copy of it: [`StreamEvent`],
//! [`StreamHandle`] and [`StreamEvents`] are generic over the messages each way, and the codec (the private `Codec`
//! trait, with the two markers `Grid` and `DirectAgent`) only decodes output, encodes input, bounds the frame, and says
//! which stream the attach asks for and how long its first message may take. [`TerminalEvent`], [`TerminalHandle`] and
//! [`TerminalEvents`] are the grid's names for them, unchanged for every caller; [`DirectAgentEvent`],
//! [`DirectAgentHandle`] and [`DirectAgentEvents`] are the direct agent's.
//!
//! The two differ in two ways. A direct-agent stream has no size, so its handle has no `resize` and its attach asks for
//! none (the helm defaults one the supervisor ignores). And its replay starts with a
//! [`farhelm_proto::direct_agent::DirectAgentOutput::Snapshot`] instead of a screen, one message holding the whole
//! retained transcript, so an attach waits longer for it than for a terminal's first message ("The catch-up's idle
//! bound"). Keep forwarding record parts after `ReplayIdle` (R-48NJ4). In what follows, "grid message" reads
//! "direct-agent message" for that stream.
//!
//! Each stream reconnects on its own, independently of the UI channel and of other streams. The rules come from how
//! the helm and supervisor decide who holds a terminal (R-CQ5K5, R-A2QJ0):
//!
//! - Every attach is the ordinary one under the stream's [`AttachmentLease`]: the first, every automatic reconnect,
//!   "Reconnect now" and take-control alike. It takes the terminal from whatever holds it. There is no non-displacing
//!   attach: the app is single-UI (R-A2QJ0), so there is no other viewer to leave alone.
//! - A dropped socket, an unanswered ping, a failed attempt (an attach that sends nothing included; see "The catch-up's
//!   idle bound" below) or a 5xx answer to the upgrade reconnects, climbing the terminal's own [`TerminalLadder`] (0.5
//!   to 15 s over six retries, then a probe every 30 s forever). It reconnects at once only if the attachment had
//!   answered a ping, which shows the link worked; otherwise it waits its rung, so a path that attaches, replays and
//!   drops again cannot loop on full replays. A successful attachment starts the ladder over, so a terminal that
//!   recovered retries promptly the next time. Each wait and each attempt is a [`StreamState::Reconnecting`] carrying
//!   the card's facts ([`ReconnectStatus`], what ended and any reason the helm or host supplied).
//! - An `input_failed` detach retries the attachment. The first reconnect event flags the failure so a terminal can
//!   warn about lost input even when the outage is too short for the card to appear. We never retry the input.
//! - A 5xx answer is retried because a helm restarting usually gives one for a moment (the migration's orchestrator
//!   decided this on 2026-11-15). Any other status the helm answers the upgrade with (401 credential, 404 session or
//!   tab gone, 400, 403, 409, a 3xx) cannot fix itself and stops the stream in [`StreamState::Refused`].
//! - A `replaced`, `taken_over` or `other` detach waits its rung and tries again, except for an unavailable tab
//!   (R-2VD3M). `other` covers both transport trouble and refusals requiring a repair. The latter change what the
//!   card says while we keep trying (R-GRV1B). `replaced` means a newer attachment with this
//!   stream's own lease took the terminal; the supervisor lets a same-lease attach replace the incumbent rather than
//!   defer to it, so the reattach takes the terminal back. Two live streams of one lease on one terminal would
//!   therefore keep replacing each other, each time with a full replay.
//! - `taken_over` goes through exactly that path. It means an attach under another lease took the terminal, and in the
//!   single-UI app its only source is a window that was just displaced reconnecting a terminal before its Displaced
//!   notice arrives (R-PG5C8). Attaching again gives the terminal back to the window that holds the seat; the
//!   migration's orchestrator decided on 2026-11-15 that it does so through the `replaced` path, with nothing of its
//!   own. The displaced window's stream is then taken over in turn and would do the same a rung later, until its
//!   Displaced notice arrives and the window tears its terminals down. Two live streams for one terminal under
//!   different leases would do the same forever, so a caller keeps at most one live stream per terminal, under any
//!   lease (see [`AttachmentLease`]).
//! - A closed tab, a stall, or an explicit refusal to attach an unavailable tab stops the stream in
//!   [`StreamState::Detached`]. [`TerminalHandle::take_control`] attaches again.
//! - A binary message the stream's codec cannot decode is a protocol fault, not a lost link (R-6TMK4): the stream
//!   hands over what arrived before it, reports [`StreamEvent::ProtocolFault`] and ends in [`StreamState::Closed`].
//!   It does not reconnect, because a fresh attach would replay the same broken message, and a stream that reconnected
//!   by itself would hide each fault from the caller, which is what bounds them (R-13JEK): the GUI restarts a faulted
//!   stream on its own fault ladder (R-MGAHC, R-48NJ4). When the message had followed an attachment's
//!   output, a reconnect would also have started the ladder over every time, replaying the screen every half second
//!   forever. Text control frames keep their tolerance: an unknown or unreadable one is skipped, so a newer helm's
//!   notices never end a stream.
//! - [`TerminalHandle::reconnect_now`] skips a running wait (the "Reconnect now" button), retrying or probing.
//!
//! Every attachment starts with a full replay of the screen and history, ended by [`TerminalEvent::ReplayComplete`]
//! or, when it goes quiet, [`TerminalEvent::ReplayIdle`]. A [`StreamState::Attached`] event precedes each attachment's
//! first output, and the caller must reset its grid model there: the replay rebuilds it from nothing.
//!
//! The list and stream can see a replacement in either order. A socket for a different agent
//! never gets as far as [`StreamState::Attached`]. This also applies on reconnect, when a view
//! can still have the previous conversation's input queued.
//!
//! Input is stamped with the [`Attachment`] that event named, and a group of inputs travels as one request
//! ([`TerminalHandle::input`]). The stream writes a group only to the attachment it was stamped for and drops it whole
//! otherwise. Without the stamp, input the caller sent for an attachment that had just been lost could still be
//! written to the next one, if the stream read it after that attachment's first output: keystrokes typed at one
//! screen would land in a replay of another.
//!
//! The event queue to the caller is bounded. When the caller falls behind, the stream stops reading its socket, and
//! the supervisor's flow control sees a slow viewer (eventually a `stalled` detach) instead of this process buffering
//! output without limit. While the stream waits on the caller its own watchdog is paused, because the delay is ours,
//! not the link's. The stream task ends when it is closed, when every [`TerminalHandle`] is gone, when its
//! [`TerminalEvents`] is dropped (a stream nobody reads is a reconnect worker nobody owns), or by itself after a
//! protocol fault.
//!
//! ## The catch-up's idle bound
//!
//! An attach can open its socket and then send nothing, or stop partway through its replay, while the link stays
//! healthy: once the supervisor has answered the attach, the helm answers pings, so the watchdog never fires. Without a
//! bound the caller would keep its reconnect card up, or its screen hidden, until the connection happened to drop. The
//! old browser app bounded this with a catch-up idle watchdog (`REPLAY_IDLE_TIMEOUT_MS` and `armIdleTimer` in
//! terminal.js at the reference commit), and the stream keeps its rule and its 5 s ([`ChannelConfig::replay_idle`]):
//!
//! - **What it measures.** Silence, not elapsed time: it starts when the socket opens and starts again as the caller
//!   takes each grid message, so a slow replay whose messages keep arriving is never cut off. Only whole messages show:
//!   one still on its way looks like silence, and a first one that alone takes longer than its bound never gets
//!   through. Nothing else counts. A pong, a control message this client does not know or a WebSocket ping is no
//!   evidence of a replay, and letting one count would hand a broken or hostile peer a way to keep a terminal hidden
//!   for free (the old app excluded empty frames for the same reason; here an empty binary message does not decode,
//!   which ends the stream as a protocol fault). The bound is paused while the stream waits on its caller, as the
//!   watchdog is, because that delay is ours.
//! - **The first message gets longer.** An attach shares the host's link with everything already queued on it. Behind
//!   an upload on a slow uplink, the attach waits for the upload data sent before it, and 5 s of silence then says
//!   nothing about the attach. Giving up at that point also starts the same wait over, so such a session could stay
//!   closed for as long as the upload ran. A terminal therefore gets the watchdog's period for its first message
//!   ([`ChannelConfig::watchdog`], 30 s by default). A direct agent's first message is its whole snapshot, so it gets
//!   longer still ([`ChannelConfig::first_snapshot`], 60 s). That covers a snapshot on its way: until the supervisor
//!   has answered the attach, the helm answers no pings, so an unanswered one ends a direct agent's attempt after about
//!   35 s. The cost is that an attach that was answered and never sends anything is retried only after that wait.
//! - **No grid message at all.** The attach failed: the socket ends as a failed attempt that never attached, so the
//!   ladder climbs a rung instead of starting over. This is the old app's rule for a reconnect that produced nothing.
//!   A first attach goes the same way, which differs from the old app where its socket had opened: that one revealed
//!   an empty, live terminal. There is nothing to reveal here, since an attachment is announced only with its first
//!   output, and a terminal no attachment stands behind could take no input.
//! - **Some grid messages, then silence.** The stream ends the catch-up itself with [`TerminalEvent::ReplayIdle`], as
//!   the old app ended its catch-up as "idle" and revealed what had arrived, live. It is a separate event because it
//!   vouches for nothing: what arrived may be less than a whole screen, and a caller that checked it as it checks the
//!   supervisor's marker would blame the peer's format for a stall. Drop a late marker on the grid. Forward it on
//!   the direct-agent stream so the viewer can check its order against the prompt record (R-48NJ4).
//!
//! The bound lives here rather than in the GUI because only the stream sees a socket open: an attachment is announced
//! with its first output, so the GUI cannot tell an attach that sent nothing from one still connecting, and it has no
//! way to end a socket as a failed attempt short of closing the whole stream. Unlike the old app's, the bound does not
//! cover the connect: the handshake has its own, the watchdog ([`ChannelConfig::watchdog`], 30 s by default).

use std::collections::VecDeque;
use std::time::Duration;

use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_OUTPUT_MESSAGE, DirectAgentError, DirectAgentInput, DirectAgentOutput,
};
use farhelm_proto::grid::{GRID_MAX_MESSAGE, GridError, GridInput, GridOutput};
use farhelm_proto::terminal_socket::{TerminalClientMessage, TerminalServerMessage};
use farhelm_proto::{DetachCode, StreamKind};
use futures_util::future::BoxFuture;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until, timeout};
use tokio_tungstenite::tungstenite::Message;

use crate::ChannelConfig;
use crate::reconnect::Ladder;
pub use crate::reconnect::{ReconnectPhase, ReconnectStatus, TerminalLadder};
use crate::ws::{ConnectError, HelmEndpoint, Socket, open_socket};
use farhelm_proto::ui_channel::ApiPath;

/// How many events may wait for the caller before the stream stops reading its socket. A grid output message is
/// usually a few lines of changes, so this is a few screens of backlog; the number is a judgment, not a measurement.
const EVENT_QUEUE: usize = 256;

/// The identity every terminal of one session view shares, so the supervisor can tell this view's own reconnect
/// (which replaces quietly) from an attach under another lease, which it reports as a takeover. Mint one per session
/// view and reuse it for its agent terminal, tabs and reconnects: the supervisor detaches every terminal held under
/// any other lease when one attaches, so a view whose terminals did not share one would detach its own.
///
/// Keep at most one live stream per terminal, under any lease: close or drop the old stream before opening another for
/// the same terminal. A same-lease attachment replaces the incumbent and an other-lease one takes it over, and both
/// reattach, so two such streams take the terminal from each other on every reconnect, each time with a full replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentLease(String);

impl AttachmentLease {
    pub fn new() -> AttachmentLease {
        AttachmentLease(uuid::Uuid::new_v4().to_string())
    }
}

impl Default for AttachmentLease {
    fn default() -> AttachmentLease {
        AttachmentLease::new()
    }
}

/// Which terminal to attach, and at what size.
#[derive(Debug, Clone)]
pub struct TerminalAttach {
    /// Expected on every reconnect. None for the first agent or a shell tab.
    pub agent_instance: Option<String>,
    /// The session's served id, as the sessions collection keys it.
    pub session: String,
    /// `None` is the agent terminal; `Some` is exactly that tab, as the session's tab list names it.
    pub tab: Option<String>,
    pub lease: AttachmentLease,
    pub cols: u16,
    pub rows: u16,
}

/// Which directly integrated agent's main surface to attach. There is no tab (a session's tabs are shell terminals,
/// attached with [`TerminalAttach`]) and no size: the transcript is laid out by the viewer, not the agent.
#[derive(Debug, Clone)]
pub struct DirectAgentAttach {
    /// Expected on every reconnect. None for the first agent or a shell tab.
    pub agent_instance: Option<String>,
    /// The session's served id, as the sessions collection keys it.
    pub session: String,
    /// The session view's lease, shared with its shell tabs' streams (see [`AttachmentLease`]).
    pub lease: AttachmentLease,
}

/// What one attach asks the helm for, whichever stream it is: the codec-free part of [`TerminalAttach`] or
/// [`DirectAgentAttach`]. `size` is `None` for a stream that has none, and then no resize ever changes it.
#[derive(Debug, Clone)]
struct Target {
    agent_instance: Option<String>,
    session: String,
    tab: Option<String>,
    lease: AttachmentLease,
    size: Option<(u16, u16)>,
}

impl From<TerminalAttach> for Target {
    fn from(attach: TerminalAttach) -> Target {
        Target {
            agent_instance: attach.agent_instance,
            session: attach.session,
            tab: attach.tab,
            lease: attach.lease,
            size: Some((attach.cols, attach.rows)),
        }
    }
}

impl From<DirectAgentAttach> for Target {
    fn from(attach: DirectAgentAttach) -> Target {
        Target {
            agent_instance: attach.agent_instance,
            session: attach.session,
            tab: None,
            lease: attach.lease,
            size: None,
        }
    }
}

/// One attachment of a stream, as its [`StreamState::Attached`] announced it: the stamp input carries so that it
/// reaches only the attachment it was typed for. Stamps count up from 1 per stream, in the order the attachments
/// began, so one stream never hands out the same stamp twice. A stamp means nothing to another stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attachment(pub(crate) u64);

/// What ended just before this reconnect. The first rung alone can't say whether a live attachment ended or the
/// initial attach failed. Only the second and later rungs follow failed retries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReconnectOrigin {
    LiveDisconnect,
    InitialRefusal,
    FailedRetry,
}

impl ReconnectOrigin {
    /// The ladder resets when a live attachment ends. Otherwise the attempt number includes every retry so far,
    /// even one the user started early.
    pub(crate) fn after(attached: bool, status: ReconnectStatus) -> Self {
        if attached {
            Self::LiveDisconnect
        } else if status.attempt == 1 {
            Self::InitialRefusal
        } else {
            Self::FailedRetry
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamState {
    Attaching,
    /// A new attachment began; reset the grid model (or the direct agent's transcript), a full replay follows. Input
    /// for it is stamped with this [`Attachment`]. The agent matches the one the caller asked for.
    Attached(Attachment),
    /// The stream is trying to attach again. Report each wait and the start of its attempt,
    /// so the status is always the current one. The outage ends at the next `Attached`, or when the stream stops.
    Reconnecting {
        status: ReconnectStatus,
        origin: ReconnectOrigin,
        /// The last disconnect or refusal in the helm's or host's words. Each attempt replaces or clears it
        /// (R-GRV1B). Escape peer text before displaying it.
        reason: Option<String>,
        /// The host says waiting alone cannot resolve this refusal. The indication lasts exactly as long as
        /// its reason. Keep trying so a repair takes effect without reopening the session.
        lasting_refusal: bool,
        /// True once per reported terminal input failure, even with a blank reason. Repeating this flag when the
        /// wait ends could bring back a warning the user already dismissed.
        input_failed: bool,
    },
    /// Stopped by a detach that needs user action. Waits for [`TerminalHandle::take_control`].
    Detached {
        code: Option<DetachCode>,
        reason: String,
        /// The supervisor reported the requested shell tab unavailable before the attach could go live.
        tab_unavailable: bool,
    },
    /// The helm refused the upgrade with a status that is not 5xx (401 credential, 404 session gone, ...). Waits for
    /// `take_control`. A 5xx is retried instead, as `Reconnecting`.
    Refused {
        status: u16,
    },
    /// [`TerminalHandle::close`] was called, every handle was dropped, the stream ended itself after a
    /// [`StreamEvent::ProtocolFault`], or the stream was handed out already over ([`closed_terminal`]). Final.
    Closed,
}

/// One event of a stream's feed, `O` being its output message ([`GridOutput`] or [`DirectAgentOutput`]).
#[derive(Debug, Clone, PartialEq)]
pub enum StreamEvent<O> {
    State(StreamState),
    Output(O),
    /// The supervisor marked the replay complete. At most once per attachment. Only a direct-agent stream can
    /// deliver this after [`StreamEvent::ReplayIdle`], since the marker still needs checking against the record.
    ReplayComplete,
    /// The attachment's replay went quiet before its end, past the catch-up's idle bound (see the module docs): the
    /// grid goes live on what arrived, which may be less than a whole screen. A direct-agent record may still be
    /// on its way. Only the supervisor's marker warrants checking that the replay is complete. At most once per
    /// attachment, and never after [`StreamEvent::ReplayComplete`].
    ReplayIdle,
    /// The peer sent a binary message this stream's codec cannot decode (R-6TMK4). Last but for the `Closed` that
    /// follows it: the stream does not reconnect, and the caller decides whether to open another and when, counting
    /// the fault as it counts a message its own model refuses (R-13JEK). The events the socket delivered before the
    /// bad message come first.
    ///
    /// It carries no error text on purpose: the decoder's words can quote what the peer sent, and the caller's fault
    /// text must not carry peer bytes (the GUI's band, R-MGAHC and R-48NJ4, shows only the app's own words). The stream
    /// logs the decoder's error instead.
    ProtocolFault,
}

/// A terminal's grid stream event.
pub type TerminalEvent = StreamEvent<GridOutput>;
/// A directly integrated agent's stream event.
pub type DirectAgentEvent = StreamEvent<DirectAgentOutput>;

/// What a caller asks of its stream, `I` being its input message.
pub(crate) enum Request<I> {
    /// A group of inputs typed for one attachment, admitted or dropped as a whole.
    Input {
        attachment: Attachment,
        group: Vec<I>,
    },
    /// Only a grid stream's handle sends this ([`TerminalHandle::resize`]).
    Resize {
        cols: u16,
        rows: u16,
    },
    TakeControl,
    ReconnectNow,
    Close,
}

/// The caller's side of one stream, `I` being its input message. Cheap to clone.
pub struct StreamHandle<I> {
    requests: mpsc::UnboundedSender<Request<I>>,
}

/// A terminal's grid stream handle.
pub type TerminalHandle = StreamHandle<GridInput>;
/// A directly integrated agent's stream handle. It has no `resize`: the stream has no size.
pub type DirectAgentHandle = StreamHandle<DirectAgentInput>;

// Written out rather than derived: a derive would ask `I: Clone`, and a handle is cloned without cloning any input.
impl<I> Clone for StreamHandle<I> {
    fn clone(&self) -> StreamHandle<I> {
        StreamHandle {
            requests: self.requests.clone(),
        }
    }
}

impl<I> StreamHandle<I> {
    /// Send `group`, typed for `attachment`, as one request: its parts go out in order, one message each, and only
    /// while that attachment is the stream's live one. Otherwise the whole group is dropped, not replayed later:
    /// keystrokes typed into a dead terminal must not land in whatever it reconnects to. So is a group with a part
    /// that does not encode, so that no group arrives with a gap in it.
    ///
    /// NOTE: Admission is all or nothing; delivery is not. A socket that fails partway through a group's writes
    /// loses the rest of it, as it would lose any write, and nothing of it is resent on the next attachment.
    pub fn input(&self, attachment: Attachment, group: Vec<I>) {
        if !group.is_empty() {
            let _ = self.requests.send(Request::Input { attachment, group });
        }
    }

    /// Attach again, taking control from whoever holds the terminal. Only meaningful when detached or refused.
    pub fn take_control(&self) {
        let _ = self.requests.send(Request::TakeControl);
    }

    /// Skip the current reconnect wait, retrying or probing, and attach now. The attempt keeps its number on the
    /// ladder. Ignored in every other state, where there is no wait to skip.
    pub fn reconnect_now(&self) {
        let _ = self.requests.send(Request::ReconnectNow);
    }

    pub fn close(&self) {
        let _ = self.requests.send(Request::Close);
    }
}

impl StreamHandle<GridInput> {
    /// Fit the terminal to a new size; also the size every later attach asks for. Sent at once while a socket is
    /// open; while an attach is still connecting, sent as the first message once its socket opens (its query already
    /// asked for the old size); at any other time kept for the next attach's query.
    pub fn resize(&self, cols: u16, rows: u16) {
        let _ = self.requests.send(Request::Resize { cols, rows });
    }
}

/// One attachment's replay. Only the real stream needs a deadline. The fake uses `()` and drives idle explicitly.
#[derive(Debug)]
pub(crate) enum Replay<T> {
    Waiting(T),
    Idle,
    Complete,
}

impl<T> Replay<T> {
    /// Forward the first marker even after idle on a direct-agent stream. Otherwise the viewer can't tell a slow
    /// prompt record from one that the supervisor wrongly declared complete (R-48NJ4).
    pub(crate) fn take_marker(&mut self, stream: StreamKind) -> bool {
        let forward = match self {
            Self::Waiting(_) => true,
            Self::Idle => stream == StreamKind::DirectAgent,
            Self::Complete => false,
        };
        *self = Self::Complete;
        forward
    }
}

/// The stream's ordered event feed. Bounded: a caller that stops reading stops the stream reading its socket, and
/// dropping this ends the stream.
pub struct StreamEvents<O> {
    events: mpsc::Receiver<StreamEvent<O>>,
}

/// A terminal's grid stream feed.
pub type TerminalEvents = StreamEvents<GridOutput>;
/// A directly integrated agent's stream feed.
pub type DirectAgentEvents = StreamEvents<DirectAgentOutput>;

impl<O> StreamEvents<O> {
    pub async fn recv(&mut self) -> Option<StreamEvent<O>> {
        self.events.recv().await
    }

    pub fn try_recv(&mut self) -> Option<StreamEvent<O>> {
        self.events.try_recv().ok()
    }
}

/// What a stream's codec decides: the only part of a stream that depends on which messages it carries. The state
/// machine ([`Stream`]) is written once against this, so a rule about attaching, reconnecting or the feed cannot
/// hold for one stream and not the other.
///
/// Private to the crate on purpose: callers name streams by their aliases, and a third codec is a protocol change
/// (`StreamKind` gaining a variant), not something a caller plugs in.
pub(crate) trait Codec: 'static {
    type Output: Send + 'static;
    type Input: Send + 'static;
    type Error: std::fmt::Display + Send;
    /// Which stream the attach asks the helm for.
    const STREAM: StreamKind;
    /// The largest output message this stream's socket accepts.
    const MAX_OUTPUT: usize;
    /// How long an attach may take to bring its first message before it counts as failed (R-FCWQN).
    fn first_message_wait(config: &ChannelConfig) -> Duration;
    fn decode(bytes: &[u8]) -> Result<Self::Output, Self::Error>;
    fn encode(input: &Self::Input) -> Result<Vec<u8>, Self::Error>;
}

/// The grid stream's codec: a terminal (an agent's terminal or a shell tab).
pub(crate) enum Grid {}

impl Codec for Grid {
    type Output = GridOutput;
    type Input = GridInput;
    type Error = GridError;
    const STREAM: StreamKind = StreamKind::Grid;
    const MAX_OUTPUT: usize = GRID_MAX_MESSAGE;
    fn first_message_wait(config: &ChannelConfig) -> Duration {
        // Small, but it can sit behind upload data on a slow uplink ("The catch-up's idle bound" in the module docs).
        config.watchdog
    }
    fn decode(bytes: &[u8]) -> Result<GridOutput, GridError> {
        GridOutput::decode(bytes)
    }
    fn encode(input: &GridInput) -> Result<Vec<u8>, GridError> {
        input.encode()
    }
}

/// The direct-agent stream's codec: a directly integrated agent's main surface.
pub(crate) enum DirectAgent {}

impl Codec for DirectAgent {
    type Output = DirectAgentOutput;
    type Input = DirectAgentInput;
    type Error = DirectAgentError;
    const STREAM: StreamKind = StreamKind::DirectAgent;
    const MAX_OUTPUT: usize = DIRECT_AGENT_MAX_OUTPUT_MESSAGE;
    fn first_message_wait(config: &ChannelConfig) -> Duration {
        config.first_snapshot
    }
    fn decode(bytes: &[u8]) -> Result<DirectAgentOutput, DirectAgentError> {
        DirectAgentOutput::decode(bytes)
    }
    fn encode(input: &DirectAgentInput) -> Result<Vec<u8>, DirectAgentError> {
        input.encode()
    }
}

/// Attach one terminal on the current tokio runtime. Panics outside one.
///
/// At most one live stream per terminal per [`AttachmentLease`]; see there.
pub fn open_terminal(
    endpoint: HelmEndpoint,
    attach: TerminalAttach,
    config: ChannelConfig,
) -> (TerminalHandle, TerminalEvents) {
    let dial = helm_dial::<Grid>(endpoint, &config);
    spawn_stream(attach, config, dial)
}

/// Attach one directly integrated agent's main surface on the current tokio runtime. Panics outside one.
///
/// The same rules as [`open_terminal`]: at most one live stream per session per [`AttachmentLease`].
pub fn open_direct_agent(
    endpoint: HelmEndpoint,
    attach: DirectAgentAttach,
    config: ChannelConfig,
) -> (DirectAgentHandle, DirectAgentEvents) {
    let dial = helm_dial::<DirectAgent>(endpoint, &config);
    spawn_direct_agent_stream(attach, config, dial)
}

/// The real [`Dial`]: a socket to the helm, bounded at `C`'s largest output message.
fn helm_dial<C: Codec>(endpoint: HelmEndpoint, config: &ChannelConfig) -> Dial {
    let watchdog = config.watchdog;
    Box::new(move |path| {
        let endpoint = endpoint.clone();
        Box::pin(
            async move { open_socket(&endpoint, path.as_str(), C::MAX_OUTPUT, watchdog).await },
        )
    })
}

/// How a stream opens one attach's socket at a path [`attach_path`] built. The real one is [`open_socket`] against
/// the helm. The seam exists for the ladder's tests, which script failed attempts on tokio's paused clock: real
/// sockets cannot run under it, because the clock jumps past their timeouts while the kernel is still answering.
pub(crate) type Dial =
    Box<dyn Fn(ApiPath) -> BoxFuture<'static, Result<Socket, ConnectError>> + Send + Sync>;

/// Start a grid stream that opens its sockets through `dial`. Panics outside a tokio runtime.
pub(crate) fn spawn_stream(
    attach: TerminalAttach,
    config: ChannelConfig,
    dial: Dial,
) -> (TerminalHandle, TerminalEvents) {
    spawn::<Grid>(attach.into(), config, dial)
}

/// Start a direct-agent stream that opens its sockets through `dial`. Panics outside a tokio runtime.
pub(crate) fn spawn_direct_agent_stream(
    attach: DirectAgentAttach,
    config: ChannelConfig,
    dial: Dial,
) -> (DirectAgentHandle, DirectAgentEvents) {
    spawn::<DirectAgent>(attach.into(), config, dial)
}

/// The one place a stream task starts, whichever codec it runs.
fn spawn<C: Codec>(
    target: Target,
    config: ChannelConfig,
    dial: Dial,
) -> (StreamHandle<C::Input>, StreamEvents<C::Output>) {
    let (handle, events, requests, events_tx) = stream_channels(EVENT_QUEUE);
    let stream = Stream::<C> {
        dial,
        ladder: Ladder::new(config.terminal_ladder.clone()),
        target,
        config,
        requests,
        events: events_tx,
        attachments: 0,
        #[cfg(test)]
        write_failed: None,
    };
    tokio::spawn(stream.run());
    (handle, events)
}

/// A stream that is already over: its feed holds only [`StreamState::Closed`] and its handle's requests go nowhere.
/// Opens no socket and needs no runtime.
///
/// For a caller that must hand out a stream where none may be opened, such as the GUI after a reset retired the UI
/// session a terminal view was made for: the view then sees the same final state as for a stream it closed itself.
pub fn closed_terminal() -> (TerminalHandle, TerminalEvents) {
    closed_stream()
}

/// [`closed_terminal`] for a directly integrated agent's view.
pub fn closed_direct_agent() -> (DirectAgentHandle, DirectAgentEvents) {
    closed_stream()
}

fn closed_stream<I, O>() -> (StreamHandle<I>, StreamEvents<O>) {
    let (handle, events, _requests, events_tx) = stream_channels(1);
    // The feed has room for exactly this one event, and its receiver is `events`, which is still here.
    let _ = events_tx.try_send(StreamEvent::State(StreamState::Closed));
    (handle, events)
}

/// Both ends of one stream's channels, as [`stream_channels`] returns them: the caller's handle and feed, then the
/// request receiver and event sender that serve them.
pub(crate) type StreamChannels<I, O> = (
    StreamHandle<I>,
    StreamEvents<O>,
    mpsc::UnboundedReceiver<Request<I>>,
    mpsc::Sender<StreamEvent<O>>,
);

/// Both ends of one stream's channels: the caller's handle and feed, and the request receiver and event sender that
/// serve them, with the feed bounded at `capacity`.
///
/// The one place a [`StreamHandle`] and [`StreamEvents`] are built, so their fields stay private to this module
/// while the fake streams (`crate::fake::terminal`) hand the GUI the same types the real stream does.
pub(crate) fn stream_channels<I, O>(capacity: usize) -> StreamChannels<I, O> {
    let (requests_tx, requests) = mpsc::unbounded_channel();
    let (events_tx, events) = mpsc::channel(capacity);
    (
        StreamHandle {
            requests: requests_tx,
        },
        StreamEvents { events },
        requests,
        events_tx,
    )
}

/// The path for one attach: the helm's one terminal route, with the size, lease and tab in the query, and for any
/// stream but the grid the stream it reads.
///
/// The grid's path names no stream: an absent `stream` means the grid (R-4DZA6), and leaving it out keeps the grid's
/// attach exactly what it was before a second stream existed. A stream with no size asks for none; the helm fills in
/// its default, which a direct-agent attachment never uses.
fn attach_path(target: &Target, stream: StreamKind) -> Result<ApiPath, crate::PathError> {
    let segments = ["sessions", target.session.as_str(), "term"];
    let size = target
        .size
        .map(|(cols, rows)| (cols.to_string(), rows.to_string()));
    let mut query = Vec::new();
    if let Some((cols, rows)) = &size {
        query.push(("cols", cols.as_str()));
        query.push(("rows", rows.as_str()));
    }
    query.push(("lease", target.lease.0.as_str()));
    if let Some(tab) = &target.tab {
        query.push(("tab", tab.as_str()));
    }
    match stream {
        StreamKind::Grid => {}
        StreamKind::DirectAgent => query.push(("stream", stream.word())),
    }
    ApiPath::api(&segments)?.with_query(&query)
}

/// How one socket ended.
enum Ended {
    /// The socket dropped, its watchdog fired, or the helm detached it for a reason that keeps recovering
    /// (`replaced`, `taken_over`, `input_failed`, `other`). This also covers an attempt that failed before its socket
    /// opened or sent no grid message within the catch-up's idle bound. Two facts decide what happens next. `attached`
    /// means the socket got as far as an attachment, so the ladder starts over. `skip_wait` means the attachment
    /// answered a ping before losing its socket, earning an immediate reconnect. A detach notice never skips the
    /// wait. Only an explicit detach notice can supply a reason or report an input failure.
    Dropped {
        attached: bool,
        skip_wait: bool,
        cause: DropCause,
    },
    /// A detach that waits for the user, including an explicit shell-tab attach refusal.
    Detached {
        code: Option<DetachCode>,
        reason: String,
        tab_unavailable: bool,
    },
    /// A binary message did not decode: the stream reports [`StreamEvent::ProtocolFault`] and ends, whether or not the
    /// socket had attached (R-6TMK4). Neither the ladder nor `attached` applies, because nothing reconnects.
    ProtocolFault,
    Closed,
}

/// Whether a detach notice stops the stream until the user takes control; every other detach waits its rung and
/// reattaches. The match is exhaustive so a new code is a decision someone has to make here. A missing code comes
/// only from a helm older than the codes and is treated like `other`.
///
/// `taken_over` reattaches exactly as `replaced` does, by sharing its arm. Its only source in the single-UI app is a
/// window that was just displaced reconnecting a terminal before its Displaced notice arrives, and the window that
/// holds the seat answers that by attaching again (the migration's orchestrator decided on 2026-11-15). The module
/// docs say why this cannot keep going back and forth.
pub(crate) fn detach_stops(code: Option<DetachCode>, tab_unavailable: bool) -> bool {
    tab_unavailable
        || match code {
            Some(DetachCode::TabClosed | DetachCode::Stalled) => true,
            Some(
                DetachCode::Replaced
                | DetachCode::TakenOver
                | DetachCode::InputFailed
                | DetachCode::Other,
            )
            | None => false,
        }
}

/// The evidence a recovering stream got from its peer. A silent drop has neither a reason nor evidence that
/// input failed. A chat stream follows the same retry policy but never raises a terminal input warning.
#[derive(Clone, Default)]
pub(crate) struct DropCause {
    pub(crate) reason: Option<String>,
    pub(crate) lasting_refusal: bool,
    pub(crate) input_failed: bool,
}

impl DropCause {
    /// Only an attach refusal with a reason can carry advice about waiting. A blank reason still leaves
    /// independent evidence of an input failure intact.
    pub(crate) fn detached(
        stream: StreamKind,
        code: Option<DetachCode>,
        reason: String,
        lasting_refusal: bool,
    ) -> Self {
        let reason = (!reason.trim().is_empty()).then_some(reason);
        Self {
            lasting_refusal: lasting_refusal && code == Some(DetachCode::Other) && reason.is_some(),
            reason,
            input_failed: stream == StreamKind::Grid && code == Some(DetachCode::InputFailed),
        }
    }
}

/// One control message as the text frame that carries it ([`TerminalClientMessage::to_text`] is the one spelling).
fn control_frame(message: &TerminalClientMessage) -> Message {
    Message::text(message.to_text())
}

/// Whether a refusal of the upgrade with `status` is retried on the ladder. Only a 5xx is: the helm answers one for
/// a moment while it restarts, and it says nothing about the terminal (decided by the migration's orchestrator on
/// 2026-11-15). Every other status is the route's own answer about this attach and would come back unchanged.
pub(crate) fn retried_refusal(status: u16) -> bool {
    (500..=599).contains(&status)
}

/// One stream's task: the state machine every rule in the module docs describes, for codec `C`.
struct Stream<C: Codec> {
    dial: Dial,
    /// Where this stream is on its reconnect ladder in the current outage.
    ladder: Ladder,
    target: Target,
    config: ChannelConfig,
    requests: mpsc::UnboundedReceiver<Request<C::Input>>,
    events: mpsc::Sender<StreamEvent<C::Output>>,
    /// How many attachments have begun: the newest one's stamp, 0 before the first.
    attachments: u64,
    /// Tests can hold the caller queue full until the write has actually failed.
    /// Seeing input on the peer only proves that the write started.
    #[cfg(test)]
    write_failed: Option<tokio::sync::oneshot::Sender<()>>,
}

impl<C: Codec> Stream<C> {
    async fn run(mut self) {
        if !self.emit(StreamEvent::State(StreamState::Attaching)).await {
            return;
        }
        loop {
            let ended = match self.connect().await {
                None => Ended::Closed,
                Some(Ok(socket)) => self.serve(socket).await,
                Some(Err(ConnectError::Refused { status })) if !retried_refusal(status) => {
                    if !self
                        .emit(StreamEvent::State(StreamState::Refused { status }))
                        .await
                        || !self.wait_for_take_control().await
                        || !self.emit(StreamEvent::State(StreamState::Attaching)).await
                    {
                        // Closed while waiting for the user: leave through the final `Closed` like every other close.
                        // (When the caller dropped its feed instead, that last emit just fails.)
                        break;
                    }
                    self.ladder.reset();
                    continue;
                }
                // A 5xx lands here too: retried like a connection that never opened.
                Some(Err(error)) => {
                    tracing::debug!(%error, "terminal attach attempt failed");
                    Ended::Dropped {
                        attached: false,
                        skip_wait: false,
                        cause: DropCause::default(),
                    }
                }
            };
            match ended {
                Ended::Closed => break,
                // Not a lost link: reconnecting would replay the same broken message, and doing it here would hide the
                // fault from the caller that bounds repeated ones (R-6TMK4, R-13JEK). End through the final `Closed`.
                Ended::ProtocolFault => {
                    if !self.emit(StreamEvent::ProtocolFault).await {
                        return;
                    }
                    break;
                }
                Ended::Dropped {
                    attached,
                    skip_wait,
                    cause,
                } => {
                    if attached {
                        self.ladder.reset();
                    }
                    let status = self.ladder.schedule(skip_wait);
                    let origin = ReconnectOrigin::after(attached, status);
                    if let Some(wait) = status.next_attempt_in {
                        if !self
                            .emit(StreamEvent::State(StreamState::Reconnecting {
                                status,
                                origin,
                                input_failed: cause.input_failed,
                                reason: cause.reason.clone(),
                                lasting_refusal: cause.lasting_refusal,
                            }))
                            .await
                        {
                            return;
                        }
                        if !self.idle(Some(Instant::now() + wait)).await {
                            break;
                        }
                    }
                    let in_flight = ReconnectStatus {
                        next_attempt_in: None,
                        ..status
                    };
                    if !self
                        .emit(StreamEvent::State(StreamState::Reconnecting {
                            status: in_flight,
                            origin,
                            input_failed: cause.input_failed && status.next_attempt_in.is_none(),
                            reason: cause.reason,
                            lasting_refusal: cause.lasting_refusal,
                        }))
                        .await
                    {
                        return;
                    }
                }
                Ended::Detached {
                    code,
                    reason,
                    tab_unavailable,
                } => {
                    if !self
                        .emit(StreamEvent::State(StreamState::Detached {
                            code,
                            reason,
                            tab_unavailable,
                        }))
                        .await
                        || !self.wait_for_take_control().await
                        || !self.emit(StreamEvent::State(StreamState::Attaching)).await
                    {
                        // As for a refusal: a close while detached still reports `Closed`.
                        break;
                    }
                    self.ladder.reset();
                }
            }
        }
        self.emit(StreamEvent::State(StreamState::Closed)).await;
    }

    /// Open the socket, serving requests meanwhile. `None` when the stream was closed. A socket comes back already
    /// told the latest size, if a resize during the connect changed it from the one the query asked for.
    async fn connect(&mut self) -> Option<Result<Socket, ConnectError>> {
        let asked = self.target.size;
        let path = match attach_path(&self.target, C::STREAM) {
            Ok(path) => path,
            // An empty or dot session id has no route; the helm would answer 404, so say that.
            Err(_) => return Some(Err(ConnectError::Refused { status: 404 })),
        };
        let mut opening = (self.dial)(path);
        loop {
            tokio::select! {
                result = &mut opening => return Some(match result {
                    Ok(socket) => self.send_overtaken_size(socket, asked).await,
                    Err(error) => Err(error),
                }),
                _ = self.events.closed() => return None,
                request = self.requests.recv() => match request {
                    None | Some(Request::Close) => return None,
                    // The query in flight already asked for the old size, so this one is sent once the socket opens.
                    Some(Request::Resize { cols, rows }) => self.target.size = Some((cols, rows)),
                    Some(Request::Input { .. } | Request::TakeControl | Request::ReconnectNow) => {}
                },
            }
        }
    }

    /// Send a newly opened `socket`, whose attach query asked for `asked`, the size the stream holds now, when the two
    /// differ: a resize that came while the attach was connecting. Without it the helm would keep the query's size
    /// until the next resize or attach. A failed send is a failed connect, which reconnects like any other.
    ///
    /// Sending it as the socket's first message is safe before the attachment is live: the helm reads nothing from a
    /// terminal socket until the supervisor has answered the attach, and then forwards the resize to that attachment
    /// like any later one.
    ///
    /// NOTE: The supervisor's attach waits up to a second (its `ATTACH_SIZE_WAIT`) for the query's size to take effect
    /// before it reads the screen it replays. If this resize overtakes the query's size there, that wait can run to its
    /// end before the replay starts. That is inferred from the supervisor's code, not measured. Sending the resize only
    /// once the attachment is live instead would trade that wait for a reflow, and the history sent again, after the
    /// replay.
    ///
    /// A stream with no size (the direct agent's) never gets here with a difference: nothing resizes it.
    async fn send_overtaken_size(
        &self,
        mut socket: Socket,
        asked: Option<(u16, u16)>,
    ) -> Result<Socket, ConnectError> {
        let Some((cols, rows)) = self.target.size.filter(|size| Some(*size) != asked) else {
            return Ok(socket);
        };
        let resize = control_frame(&TerminalClientMessage::Resize { cols, rows });
        match timeout(self.config.watchdog, socket.send(resize)).await {
            Ok(Ok(())) => Ok(socket),
            Ok(Err(error)) => Err(ConnectError::Failed(error.to_string())),
            Err(_) => Err(ConnectError::Failed(
                "sending the terminal's size timed out".into(),
            )),
        }
    }

    /// Keep one writer for a complete group. A read can win the select while a
    /// frame is half written, so the next turn must resume the same future.
    async fn write_group(
        mut sink: futures_util::stream::SplitSink<Socket, Message>,
        messages: Vec<Message>,
        limit: Duration,
    ) -> (futures_util::stream::SplitSink<Socket, Message>, bool) {
        for message in messages {
            if !matches!(timeout(limit, sink.send(message)).await, Ok(Ok(()))) {
                return (sink, false);
            }
        }
        (sink, true)
    }

    /// Serve one open socket until it ends.
    async fn serve(&mut self, socket: Socket) -> Ended {
        let (sink, mut stream) = socket.split();
        let mut idle = Some(sink);
        type Writer = futures_util::stream::SplitSink<Socket, Message>;
        let mut writing: Option<BoxFuture<'static, (Writer, bool)>> = None;
        // A failed write can race a detach behind more than a caller queue's
        // worth of output. Bound time spent reading a continuously ready peer,
        // excluding time waiting for the caller to take the output.
        let mut drain: Option<Duration> = None;
        let watchdog_period = self.config.watchdog;
        let mut attached = false;
        // Each socket has to prove it belongs to this view before it earns an input stamp.
        // The first agent and shell tabs have no preamble. A mismatch can just mean the list
        // and stream caught opposite sides of a Replace, so use ordinary reconnect backoff.
        let mut identity_matches = self.target.agent_instance.is_none();
        let mismatch = || Ended::Dropped {
            attached: false,
            skip_wait: false,
            cause: DropCause::default(),
        };
        // Whether this attachment answered a ping: the evidence that the link worked, which alone earns an immediate
        // reconnect when the socket later drops.
        let mut answered = false;
        let mut ping_sent: Option<Instant> = None;
        let mut next_ping = Instant::now() + self.config.ping_interval;
        // Events read from the socket and not yet accepted by the caller's bounded queue. While this is non-empty the
        // socket is not read, so a slow caller slows the stream instead of growing this.
        let mut pending: VecDeque<StreamEvent<C::Output>> = VecDeque::new();
        // The codec sets the wait for the first message. Each later message gets `replay_idle` until idle or a marker.
        let replay_idle = self.config.replay_idle;
        let mut catch_up = Replay::Waiting(Instant::now() + C::first_message_wait(&self.config));
        let ended = loop {
            if drain == Some(Duration::ZERO) {
                break Ended::Dropped {
                    attached,
                    skip_wait: answered,
                    cause: DropCause::default(),
                };
            }
            let waiting_on_caller = !pending.is_empty();
            let reading_since = drain.map(|_| Instant::now());
            let watchdog = async {
                match ping_sent {
                    Some(sent) if !waiting_on_caller => sleep_until(sent + watchdog_period).await,
                    _ => std::future::pending().await,
                }
            };
            let catch_up_idle = async {
                match catch_up {
                    Replay::Waiting(at) if !waiting_on_caller => sleep_until(at).await,
                    _ => std::future::pending().await,
                }
            };
            tokio::select! {
                // The socket's frames come before the watchdog: a stream that could not run for a while (a busy runtime)
                // finds its deadline passed with the helm's answer already waiting, and the answer must win.
                biased;
                permit = self.events.reserve(), if waiting_on_caller => match permit {
                    Ok(permit) => {
                        if let Some(event) = pending.pop_front() {
                            permit.send(event);
                        }
                        if pending.is_empty() && ping_sent.is_some() {
                            // The watchdog was paused while the caller was behind; restart its clock now rather than
                            // charging the link for the caller's delay.
                            ping_sent = Some(Instant::now());
                        }
                        // The catch-up's bound starts again here. Until the replay ends, only grid messages (and the
                        // `Attached` before the first) pass through `pending`, so this measures the silence between
                        // them.
                        // It counts from the caller taking the message rather than from its read, because while the
                        // caller is behind this stream reads nothing, and what the peer held back meanwhile may still
                        // be on its way.
                        if pending.is_empty() && let Replay::Waiting(at) = &mut catch_up {
                            *at = Instant::now() + replay_idle;
                        }
                    }
                    Err(_) => break Ended::Closed,
                },
                _ = self.events.closed(), if !waiting_on_caller => break Ended::Closed,
                frame = stream.next(), if !waiting_on_caller => {
                    if let (Some(left), Some(start)) = (&mut drain, reading_since) {
                        *left = left.saturating_sub(start.elapsed());
                    }
                    match frame {
                        Some(Ok(Message::Binary(_))) if !identity_matches => break mismatch(),
                        Some(Ok(Message::Binary(bytes))) => match C::decode(&bytes) {
                            Ok(output) => {
                                Self::mark_attached(&mut attached, &mut pending, &mut self.attachments);
                                pending.push_back(StreamEvent::Output(output));
                            }
                            Err(error) => {
                                // The caller is told only that it happened (the error's words can quote the peer's bytes),
                                // so the words are logged here.
                                tracing::warn!(%error, "the terminal stream carried an undecodable message; ending it");
                                break Ended::ProtocolFault;
                            }
                        },
                        Some(Ok(Message::Text(text))) => match serde_json::from_str::<TerminalServerMessage>(&text) {
                            Ok(TerminalServerMessage::AgentInstance { agent_instance }) => {
                                if attached {
                                    break Ended::ProtocolFault;
                                }
                                if self.target.agent_instance.as_ref() != Some(&agent_instance) {
                                    break mismatch();
                                }
                                identity_matches = true;
                            }
                            Ok(TerminalServerMessage::Pong) => {
                                answered |= attached && ping_sent.is_some();
                                ping_sent = None;
                            }
                            Ok(TerminalServerMessage::ReplayComplete) => if catch_up.take_marker(C::STREAM) {
                                if !identity_matches {
                                    break mismatch();
                                }
                                Self::mark_attached(&mut attached, &mut pending, &mut self.attachments);
                                pending.push_back(StreamEvent::ReplayComplete);
                            },
                            Ok(TerminalServerMessage::Detached { reason, code, tab_unavailable, .. })
                                if detach_stops(code, tab_unavailable) =>
                            {
                                break Ended::Detached { code, reason, tab_unavailable };
                            }
                            Ok(TerminalServerMessage::Detached { reason, code, lasting_refusal, .. }) => {
                                tracing::debug!(?code, %reason, "terminal detached; backing off and reattaching");
                                break Ended::Dropped {
                                    attached,
                                    skip_wait: false,
                                    cause: DropCause::detached(C::STREAM, code, reason, !attached && lasting_refusal),
                                };
                            }
                            Ok(TerminalServerMessage::Unknown) | Err(_) => {}
                        },
                        Some(Ok(_)) => {}
                        Some(Err(_)) | None => break Ended::Dropped { attached, skip_wait: answered, cause: DropCause::default() },
                    }
                },
                // Poll the socket again after yielding. A cooperative budget
                // exhaustion can look like an empty socket on the first poll.
                () = tokio::task::yield_now(), if drain.is_some() && !waiting_on_caller => {
                    break Ended::Dropped { attached, skip_wait: answered, cause: DropCause::default() };
                }
                (sink, sent) = async {
                    match &mut writing {
                        Some(write) => write.await,
                        None => std::future::pending().await,
                    }
                } => {
                    writing = None;
                    if sent {
                        idle = Some(sink);
                    } else {
                        drain = Some(watchdog_period);
                        #[cfg(test)]
                        if let Some(signal) = self.write_failed.take() {
                            let _ = signal.send(());
                        }
                    }
                }
                request = self.requests.recv(), if idle.is_some() => {
                    let messages = match request {
                        None | Some(Request::Close) => break Ended::Closed,
                        Some(Request::TakeControl | Request::ReconnectNow) => continue,
                        // Only the attachment this socket carries now, and only once it is live: input for an earlier
                        // one, or typed before this one began, is not this attachment's.
                        Some(Request::Input { attachment, group }) => {
                            if !attached || attachment != Attachment(self.attachments) {
                                continue;
                            }
                            match group.iter().map(C::encode).collect::<Result<Vec<_>, _>>() {
                                Ok(frames) => frames.into_iter().map(Message::binary).collect(),
                                Err(error) => {
                                    tracing::warn!(%error, "dropping a terminal input group that does not encode");
                                    continue;
                                }
                            }
                        }
                        Some(Request::Resize { cols, rows }) => {
                            self.target.size = Some((cols, rows));
                            vec![control_frame(&TerminalClientMessage::Resize { cols, rows })]
                        }
                    };
                    if let Some(sink) = idle.take() {
                        writing = Some(Box::pin(Self::write_group(sink, messages, watchdog_period)));
                    }
                },
                _ = watchdog => {
                    tracing::info!("a terminal stream's watchdog fired");
                    break Ended::Dropped { attached, skip_wait: answered, cause: DropCause::default() };
                }
                _ = catch_up_idle => {
                    catch_up = Replay::Idle;
                    // Nothing arrived: a failed attempt, which climbs the ladder (`attached` is false, so it does not
                    // start over) and earns no immediate retry. Otherwise the catch-up ends on what did arrive.
                    if !attached {
                        tracing::info!("a terminal attach sent no grid message within its catch-up bound");
                        break Ended::Dropped { attached, skip_wait: false, cause: DropCause::default() };
                    }
                    tracing::info!("a terminal replay went quiet before its end; ending its catch-up");
                    pending.push_back(StreamEvent::ReplayIdle);
                }
                _ = sleep_until(next_ping), if !waiting_on_caller && idle.is_some() => {
                    next_ping = Instant::now() + self.config.ping_interval;
                    if ping_sent.is_none() && let Some(sink) = idle.take() {
                        ping_sent = Some(Instant::now());
                        let ping = control_frame(&TerminalClientMessage::Ping);
                        writing = Some(Box::pin(Self::write_group(sink, vec![ping], watchdog_period)));
                    }
                }
            }
        };
        if let Some(mut sink) = idle {
            let _ = timeout(watchdog_period, sink.close()).await;
        }
        // Hand over what the socket delivered before it ended (the tail of a replay, say), unless the caller is gone.
        if !matches!(ended, Ended::Closed) {
            for event in pending {
                if !self.emit(event).await {
                    return Ended::Closed;
                }
            }
        }
        ended
    }

    /// Queue `Attached`, with the new attachment's stamp, ahead of an attachment's first output.
    ///
    /// Takes the stream's fields rather than `self` because it runs inside the select that borrows the event sender.
    fn mark_attached(
        attached: &mut bool,
        pending: &mut VecDeque<StreamEvent<C::Output>>,
        attachments: &mut u64,
    ) {
        if !*attached {
            *attached = true;
            *attachments += 1;
            pending.push_back(StreamEvent::State(StreamState::Attached(Attachment(
                *attachments,
            ))));
        }
    }

    /// Wait outside a socket until `until`, or for the user when `until` is `None`. False when the stream was closed.
    ///
    /// During a reconnect wait (`until` set) a reconnect-now request ends the wait early; while waiting for the user
    /// only take-control does.
    async fn idle(&mut self, until: Option<Instant>) -> bool {
        loop {
            let timeout = async {
                match until {
                    Some(at) => sleep_until(at).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                _ = self.events.closed() => return false,
                request = self.requests.recv() => match request {
                    None | Some(Request::Close) => return false,
                    Some(Request::TakeControl) if until.is_none() => return true,
                    Some(Request::ReconnectNow) if until.is_some() => return true,
                    Some(Request::Resize { cols, rows }) => self.target.size = Some((cols, rows)),
                    Some(Request::Input { .. } | Request::TakeControl | Request::ReconnectNow) => {}
                },
                _ = timeout => return true,
            }
        }
    }

    /// Wait for the user to take control. False when the stream was closed.
    async fn wait_for_take_control(&mut self) -> bool {
        self.idle(None).await
    }

    /// Hand one event to the caller, waiting for room in the queue. False when the caller dropped its feed.
    async fn emit(&self, event: StreamEvent<C::Output>) -> bool {
        self.events.send(event).await.is_ok()
    }
}

#[cfg(test)]
mod tests;
