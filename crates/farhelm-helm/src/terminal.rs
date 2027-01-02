//! `/api/sessions/{id}/term` — the terminal WebSocket, and the pump behind
//! it.
//!
//! One client socket on this side, one multiplexed channel to a supervisor
//! on the other, and a translation between them that has to survive either
//! end going away at any moment. The client is the desktop app's terminal
//! stream (`farhelm-helm-client`'s `terminal` module), one socket per
//! attached terminal, which reconnects on its own. This is the only route in
//! the helm that holds a connection open for the life of a user's attention,
//! which is why nearly everything here is about teardown rather than about
//! bytes.
//!
//! Every attach this route makes is the supervisor's ordinary one under the
//! client's lease, which takes the session's terminals from whoever holds
//! them. The app is single-UI (R-QFYPG), so the helm has no non-displacing route: it never sets the
//! protocol's `ControlMsg::Attach::if_unowned`,
//! which the supervisor still honors for older helms.
//!
//! ## Auth is refused before upgrade; attach failures are delivered on-socket
//!
//! The API authentication boundary runs before `term_ws`, so an
//! unauthenticated request receives HTTP 401 and never becomes a WebSocket.
//! After that boundary, `term_ws` accepts the upgrade and does everything else
//! afterwards: `serve_term` resolves the query (`resolve_attach_request`),
//! routes to the owning host, and only then sends the `Attach`. So by the
//! time anything can be refused — an unparseable `?lease=`, an unknown
//! session or tab, a non-connected host — the WebSocket is open.
//!
//! Every one of those refusals therefore leaves the same way: a
//! `{"type":"detached","reason":...}` text frame, then a close. That
//! uniformity is the point. The notice carries a detach code the client acts
//! on and a reason. An explicit supervisor refusal to attach an unavailable shell tab carries a marker so the
//! desktop can wait for a manual reconnect. An unmarked `other` refusal goes through reconnect backoff.
//! The rule dates from the browser client, which could not
//! read a status code off a failed upgrade at all: the alternative was a
//! socket that opened and closed with nothing said, which the user
//! experienced as a terminal that flickered and vanished, blamed on the
//! network rather than on the request.
//!
//! ## Teardown is the hard part
//!
//! A wedged client must not be able to hold anything on this side open,
//! and a socket that closes normally must not be reported as an error.
//! `settle_outbound` is where that lands: the outbound drain is given
//! `WS_TEARDOWN_GRACE` to finish and is then abandoned, and a handle that
//! has ALREADY completed is never polled again — a real bug once, and
//! invisible from the client, since the socket was closing either way.
//!
//! ## What crosses the socket
//!
//! Binary frames carry the attachment's grid or direct-agent stream,
//! one message per frame in each direction. The attention hook reads
//! just enough of each forwarded input to recognize user activity.
//! Text frames are the control channel, typed once for both ends in
//! `farhelm_proto::terminal_socket`: resize and the heartbeat's ping from the
//! client, and from this side the pong, the marker that separates the
//! catch-up from live updates, and the detach notice.
//!
//! ## Bounds and flow control
//!
//! Both streams use the same frame and queue limits.
//!
//! - Outbound frames can be up to `GRID_MAX_MESSAGE` (1 MiB), and the
//!   per-terminal queue holds up to 4,096 of them, bounded by its 16 MiB of
//!   bytes (the supervisor client's `GRID_EVENT_QUEUE` and
//!   `TERM_QUEUE_BYTES`).
//! - Each inbound binary message goes up as
//!   one data frame (`SupervisorClient::send_grid_input`); one over
//!   `GRID_MAX_INPUT_MESSAGE` ends the attachment with `input_failed`
//!   for a grid and `other` for a directly integrated agent.
//! - The client sends no pause or resume, so the helm pauses and resumes the
//!   supervisor from its own queue's fill (the supervisor client's
//!   `GRID_PAUSE_BYTES`, which also works out how slow a client that still
//!   reads may be). A pause that outlives the supervisor's stall timeout,
//!   from a client that stopped reading, ends the attachment as stalled.
//!
//! Version skew needs nothing of its own here: the protocol version must
//! match, so a supervisor from before protocol 77, which could still stream
//! a terminal as raw bytes, fails the handshake as Needs update.

use crate::sessions::{default_cols, default_rows, resolve_session_ref, route_stream};
use crate::{AppState, SupervisorClient, SupervisorError, TermEvent, TermStream};
use axum::extract::{Path as AxPath, Query, State, WebSocketUpgrade, ws};
use axum::response::IntoResponse;
use farhelm_proto::terminal_socket::{TerminalClientMessage, TerminalServerMessage};
use farhelm_proto::{ErrorKind, StreamKind, TerminalSelector};
use serde::Deserialize;
use std::sync::Arc;
use tracing::error;

// ---- The attachment trace -----------------------------------------------

/// The tracing target of the attachment trace: one debug event when an
/// admitted terminal attachment starts relaying and one when its socket's
/// handler is done with it.
///
/// A dedicated target so that a log can turn exactly these on
/// (`RUST_LOG=…,farhelm_helm::terminal_attachments=debug`) without the rest
/// of this module's debug output. It shows which session a window attached
/// and whether that attachment stayed open, which nothing outside the
/// process shows, since a terminal host serves only its supervisor. The old
/// desktop smoke test read these events; it went when the Dioxus app was
/// deleted, so nothing parses them today.
const ATTACHMENT_TRACE: &str = "farhelm_helm::terminal_attachments";

/// One admitted attachment's trace: `terminal attached` when made, and
/// `terminal ended` when dropped, so every way out of the socket's handler
/// (an early return and a panic's unwinding included) reports the end
/// exactly once.
struct TracedAttachment {
    /// Bounded, escaped copy of the session reference for diagnostics.
    session: String,
    /// `agent`, or `tab:` followed by a bounded, escaped peer identifier.
    terminal: String,
}

impl TracedAttachment {
    /// Escape identifiers once so both lifecycle events show the same
    /// printable values even when a host supplied the session or tab ID.
    fn start(session: &str, tab: Option<&str>) -> Self {
        let traced = Self {
            session: crate::manager::peer_text(session),
            terminal: match tab {
                None => "agent".to_string(),
                Some(tab) => format!("tab:{}", crate::manager::peer_text(tab)),
            },
        };
        tracing::debug!(
            target: ATTACHMENT_TRACE,
            session = %traced.session,
            terminal = %traced.terminal,
            "terminal attached"
        );
        traced
    }
}

impl Drop for TracedAttachment {
    fn drop(&mut self) {
        tracing::debug!(
            target: ATTACHMENT_TRACE,
            session = %self.session,
            terminal = %self.terminal,
            "terminal ended"
        );
    }
}

/// Initial terminal size, carried as query parameters because a WebSocket
/// handshake is a GET with no body. Sizing the terminal at attach time
/// rather than waiting for the first `resize` message is what gets live
/// output to the right width immediately instead of reflowing a moment
/// later.
///
/// What the size does to the catch-up is the supervisor's business, not
/// this route's: the attach waits briefly for the size to take effect in
/// the terminal host before it reads the screen and history it sends, so
/// the grid catch-up is drawn at the new width rather than sent twice, and
/// a full-screen app finishes repainting on the SIGWINCH it already
/// received. A freshly
/// opened tab normally already has the agent terminal's size, so its
/// attach-time resize is a no-op (a failed pre-size of an old tab, or a
/// client that resized between open and attach, degrades to the ordinary
/// resize-at-attach).
///
/// A `grid` parameter, which browser bundles before protocol 77 sent, is
/// ignored like any other unknown one: every attachment streams a grid.
///
/// `tab` and `lease` are PLAN_M4.md item 5's terminal-selector plumbing,
/// and BOTH are additive by construction, not just by `Option`: a request
/// carrying neither must reach the supervisor as the exact pre-M4 `Attach`
/// shape — `TerminalSelector::Agent` and an empty lease — because every
/// caller that predates tabs (an older UI build, a bookmarked URL, a
/// script) still means "attach the agent terminal as my one and only
/// terminal" when it says nothing. `resolve_attach_request` below is
/// where that legacy-absent reading and the new query-parsing both live,
/// deliberately as one function, so the two cannot silently diverge.
#[derive(Deserialize)]
pub(crate) struct TermQuery {
    #[serde(default = "default_cols")]
    cols: u16,
    #[serde(default = "default_rows")]
    rows: u16,
    /// The tab to attach, echoing a `TabInfo::id` this session's
    /// `SessionInfo.tabs` already handed the client. Absent means the
    /// agent terminal — see this struct's own docs. Deliberately NOT
    /// validated for shape (contrast `lease` below): every value,
    /// including an empty string, has an unambiguous supervisor-side
    /// reading, so there is nothing for the helm to reject here.
    tab: Option<String>,
    /// This client's session-scoped attach identity (PLAN_M4.md item 3),
    /// forwarded verbatim to `attach_terminal`. Absent means the empty,
    /// un-leased pre-M4 reading — see this struct's own docs. Kept as
    /// `Option<String>` rather than defaulted straight to `String`
    /// (`#[serde(default)]`) specifically so a PRESENT empty value stays
    /// distinguishable from an ABSENT one at the type level:
    /// `resolve_attach_request` needs to refuse the former while still
    /// reading the latter as empty, and collapsing them early would
    /// destroy exactly the distinction that refusal depends on.
    lease: Option<String>,
    /// The stream the viewer reads (`?stream=grid` or `?stream=direct_agent`), forwarded to the supervisor in
    /// `Attach`. Absent means the grid, which is what every viewer that predates directly integrated agents reads.
    /// The supervisor refuses a stream that is not the terminal's own, so the helm need not know the session's kind
    /// to route it (R-HJEGZ); it relays both streams' frames unread under the same lease, flow control and input bound
    /// (R-4DZA6), and reads the stream only to judge input for attention (`crate::attention::terminal_input`).
    stream: Option<StreamKind>,
}

/// Turn a `?tab=`/`?lease=` query pair into what `attach_terminal` wants,
/// rejecting only the one shape neither the wire nor the supervisor CAN
/// reject on the helm's behalf.
///
/// `tab` needs no local validation at all (PLAN_M4.md item 5): an ABSENT
/// value is the agent terminal (the legacy reading `TermQuery` documents),
/// and every PRESENT value — including an empty string — becomes
/// `TerminalSelector::Tab { id }` and is left entirely to the supervisor's
/// own attach handling, which answers `NotFound` for an id no `TabInfo`
/// ever carried. That is the same visible failure every other unknown tab
/// produces, so there is no separate "shape" rejection to keep in sync
/// with it — one canonical path instead of two.
///
/// `lease` is asymmetric, and deliberately so. An ABSENT lease is the
/// pre-M4 un-leased singleton reading (`ControlMsg::Attach::lease`'s own
/// docs) — which IS the empty string on the wire, because that is what
/// every caller written before leases existed sends. A PRESENT but
/// EXPLICITLY EMPTY `?lease=` cannot be forwarded as that same empty
/// string: once it reaches the supervisor there is no way to tell "this
/// caller said nothing" apart from "this caller said lease is empty" —
/// the wire has only one empty-string value, not two — and the supervisor
/// already treats an empty lease as legal legacy content, so it has no
/// hook to refuse it either. Collapsing the two would let a client that
/// explicitly opted into the un-leased singleton reading (a stale
/// bookmark, a hand-written URL) silently join — and be joined by —
/// every OTHER un-leased attachment on the session: the one outcome
/// PLAN_M4.md item 3's per-session takeover exists to prevent. So this is
/// refused HERE, before it becomes indistinguishable from absence, which
/// is the only point in the whole path where the distinction still
/// exists to check.
fn resolve_attach_request(q: &TermQuery) -> anyhow::Result<(TerminalSelector, &str)> {
    let terminal = match &q.tab {
        None => TerminalSelector::Agent,
        Some(id) => TerminalSelector::Tab { id: id.clone() },
    };
    let lease = match q.lease.as_deref() {
        None => "",
        Some("") => {
            return Err(anyhow::anyhow!(
                "terminal websocket's ?lease= must not be empty"
            ));
        }
        Some(lease) => lease,
    };
    Ok((terminal, lease))
}

/// Resolve `q`, route to the session's owning host, and attach — as one
/// `Result` (PLAN_M4.md item 5; owner routing per PLAN_M6.md item 5).
///
/// Folding the local query-shape check, the owner lookup, and the
/// supervisor round trip into a single function is what lets `serve_term`
/// report every kind of failure through one notice-then-close arm instead
/// of three copies of the same three lines: whether an `Err` came from
/// `resolve_attach_request` refusing the shape, from the session's host
/// being unreachable, or from the supervisor refusing the attach itself,
/// all are, from the client's perspective, "this attach did not happen,"
/// and all leave through that one arm, with a detach code (`tab_closed` or
/// `other`) read from the error's kind and whether a tab was asked for.
///
/// That uniformity is also what gives the terminal socket its half of
/// the session-view part's host-unreachable story (`CONTRACT/session-view.md`) for free: the refusal text names the
/// host's actual state. Leave an unreachable host's `other` unmarked. Only an explicit
/// supervisor refusal can set the tab marker here (R-2VD3M, R-NVPBC).
///
/// The client is returned alongside the attachment because `serve_term`
/// must keep talking to the SAME connection for the socket's whole life —
/// input, resize, detach. The resolved key travels with it, because later
/// resize messages must never send the public full reference, and the
/// attention hook names the session by its entry and bare ID.
/// Re-routing per message would let a mid-session reconnect silently move a live
/// terminal's writes to a different connection than the one its attachment lives on.
async fn attach_from_query(
    state: &AppState,
    session_id: &str,
    q: &TermQuery,
) -> anyhow::Result<(
    Arc<SupervisorClient>,
    crate::store::SessionKey,
    u32,
    TermStream,
)> {
    let (terminal, lease) = resolve_attach_request(q)?;
    let key = resolve_session_ref(state, session_id).await?;
    let (_claim, client) = route_stream(state, &key).await?;
    let (channel, stream) = client
        .attach_terminal_stream(
            &key.session_id,
            q.cols,
            q.rows,
            terminal,
            lease,
            q.stream.unwrap_or(StreamKind::Grid),
        )
        .await?;
    Ok((client, key, channel, stream))
}

/// Whether this failure says the TAB being attached does not exist, which
/// the client must hear as `tab_closed` rather than as a failed attempt.
///
/// Every `NotFound` a tab attach can meet describes current state, not a
/// passing condition: the supervisor looks the tab up among the session's
/// live tabs at attach time (its tab hosts; an exited but unreaped tab
/// already counts as gone); and a session or host the helm cannot route has
/// taken its tabs with it.
/// Transport trouble (a lost supervisor, an unreachable host) arrives as
/// other kinds and keeps recovering. Reported as `other`, this refusal
/// sent the old browser client's reconnect ladder through six attempts per
/// tab, each rebuilding a terminal, which is what starved the old browser
/// page in the island-cap test (FLAKES.md, 2026-09-29) and would do the same
/// to a view listing tabs the supervisor no longer has.
///
/// Tab attaches only. The agent terminal's `NotFound` carries the
/// supervisor's account of what happened to the session (a reboot, a
/// restart gap, what restart would do), and the client keeps retrying it,
/// with that account on its reconnect card (R-48MNQ), rather than stopping
/// as it does for a closed tab.
fn refused_as_missing_tab(error: &anyhow::Error, q: &TermQuery) -> bool {
    q.tab.is_some()
        && error
            .downcast_ref::<SupervisorError>()
            .is_some_and(|supervised| supervised.kind() == ErrorKind::NotFound)
}

/// Preserve the code and reason whether the supervisor ended the stream or
/// the helm rejected input locally. Only the initial attach can mark a
/// shell tab unavailable or report a lasting refusal.
fn detached_notice(detach: &crate::client::Detach) -> TerminalServerMessage {
    TerminalServerMessage::Detached {
        reason: detach.reason.clone(),
        code: Some(detach.code),
        tab_unavailable: false,
        lasting_refusal: false,
    }
}

/// Keep the shell-tab marker (R-2VD3M) independent of the supervisor's
/// lasting indication (R-W8BNX).
fn refused_attach_notice(error: &anyhow::Error, q: &TermQuery) -> TerminalServerMessage {
    let code = if refused_as_missing_tab(error, q) {
        farhelm_proto::DetachCode::TabClosed
    } else {
        farhelm_proto::DetachCode::Other
    };
    let unavailable = error.downcast_ref::<SupervisorError>().filter(|error| {
        error.origin() == crate::client::ErrorOrigin::SupervisorReply
            && error.kind() == ErrorKind::Unavailable
    });
    TerminalServerMessage::Detached {
        reason: format!("{error:#}"),
        code: Some(code),
        tab_unavailable: q.tab.is_some() && unavailable.is_some(),
        lasting_refusal: unavailable.is_some_and(SupervisorError::lasting_refusal),
    }
}

/// One control message as the text frame that carries it ([`TerminalServerMessage::to_text`] is the one spelling).
fn control_frame(message: &TerminalServerMessage) -> ws::Message {
    ws::Message::Text(message.to_text().into())
}

/// Terminal WebSocket: binary frames are the attachment's grid messages in
/// both directions; text frames are small JSON control messages (client →
/// resize/ping; server → detached notice, replay-complete marker, pong).
/// This is the client-facing twin of the proto data channel, kept equally
/// dumb.
///
/// `?cols=`/`?rows=` set the initial size (see `TermQuery`'s docs).
///
/// `?tab=<id>` and `?lease=<id>` (PLAN_M4.md item 5) select which of the
/// session's terminals this socket attaches and under which client
/// identity; BOTH default to the exact pre-M4 behavior when absent —
/// the agent terminal, un-leased — so a caller that predates tabs sees no
/// change at all. `resolve_attach_request` owns the one shape check the
/// helm makes locally (an explicitly empty `?lease=`, never `?tab=` —
/// see that function's own docs for why the two are asymmetric);
/// everything else, including an unknown tab id, is the supervisor's own
/// `NotFound` and reaches this socket exactly like any other attach
/// failure — a `{"type":"detached",...}` notice, then close, never a bare
/// disconnect the client could only report as a lost connection rather
/// than as the session's state (see `serve_term`'s single attach-failure
/// arm).
///
/// The client → server text messages, all `{"type": ...}` and typed as
/// [`TerminalClientMessage`] (the server → client ones as
/// [`TerminalServerMessage`]), one definition both ends share:
/// - `{"type":"resize","cols":N,"rows":N}` — the terminal's new size.
/// - `{"type":"ping"}` — the client's liveness probe, answered with
///   `{"type":"pong"}` and forwarded to nobody. The desktop app's helm client
///   (`farhelm-helm-client`'s terminal stream) sends one on a timer, never
///   more than one unanswered, and reconnects when one goes unanswered too
///   long.
///
/// The ping is the one client message this helm ANSWERS itself rather than
/// relaying, and that is the whole design rather than an optimization. What
/// the client needs to know is whether ITS socket is still carrying
/// anything — the laptop-wake case, where a NAT or sleep timeout killed the
/// connection and left both ends believing it is open — and that question
/// is answered entirely by this end replying. Round-tripping it to the
/// supervisor would answer a different question (is the HOST healthy),
/// which already has its own surfaces: the host's connection state, the
/// stall detach, and the detach notice this socket would receive anyway.
/// It would also put a periodic message on every idle session's control
/// path for no added signal.
///
/// The client sends no flow control: the helm pauses and resumes the
/// supervisor from its own queue (this module's "Bounds and flow control").
/// A `pause` or `resume` from a client is an unknown message, ignored.
///
/// For a replacement the helm sends the instance id as text before the first replay frame.
/// No such frame precedes a shell tab's replay or that of the session's first agent.
///
/// Other server → client controls, all text: `{"type":"pong"}`,
/// `{"type":"detached","reason":...}` and, as of PLAN_M5.md item 4,
/// `{"type":"replay_complete"}` — the attach's
/// catch-up boundary, forwarded on this SAME socket after the binary
/// catch-up messages it follows and before any live ones, because
/// [`TermEvent::ReplayComplete`] rides the terminal's data queue rather
/// than jumping ahead of it (see that variant's own docs for why the
/// ordering is the whole point). Consumers must treat it as pure
/// presentation, never as a signal for session or lifecycle behavior —
/// the same restriction `ControlMsg::ReplayComplete`'s docs place on every
/// consumer of the wire message it forwards.
pub(crate) async fn term_ws(
    State(state): State<Arc<AppState>>,
    upgrade: WebSocketUpgrade,
    AxPath(id): AxPath<String>,
    Query(q): Query<TermQuery>,
) -> impl IntoResponse {
    upgrade
        .protocols([crate::auth::WS_PROTOCOL])
        // Both bounds, not just the message: a peer can otherwise send one
        // enormous frame or a run of small ones assembled into one message,
        // and only one of those is what `max_message_size` alone stops. The
        // tungstenite 0.29 default frame bound is 16 MiB, and its frame
        // reader reserves the declared length before any payload arrives.
        .max_frame_size(TERM_WS_MAX_MESSAGE)
        .max_message_size(TERM_WS_MAX_MESSAGE)
        .on_upgrade(move |socket| async move {
            if let Err(e) = serve_term(state, id, q, socket).await {
                // A refusal can carry host text into the operator's terminal.
                error!(error = %crate::manager::peer_text(&format!("{e:#}")), "terminal websocket ended with error");
            }
        })
}

/// The largest WebSocket message, and frame, a terminal socket accepts from
/// the client: 8 MiB, the protocol's frame cap
/// ([`farhelm_proto::MAX_FRAME_LEN`]).
///
/// A client message is at most `GRID_MAX_INPUT_MESSAGE` (64 KiB), and one
/// over that ends the attachment when it arrives
/// (`SupervisorClient::send_grid_input`), so this only bounds what the
/// socket layer reads before that check, and what it reserves for a frame's
/// declared length. Kept at the frame cap rather than tightened to the grid
/// bound: a message between the two is then refused by the grid bound, with
/// a detach notice naming it, instead of by the socket layer, whose error
/// closes the socket with nothing said.
const TERM_WS_MAX_MESSAGE: usize = farhelm_proto::MAX_FRAME_LEN as usize;

/// How long a terminal WebSocket's outbound drain gets to deliver its
/// final detach notice once the handler is unwinding.
///
/// R-PSX9S has the helm forward every detach's code in its detached notice,
/// and R-7VNHE wants a stall detached with a visible reason; a bare
/// connection close carries neither, and that notice is one small text
/// frame, so this only has to cover a socket that is working. A socket
/// that is NOT working is the case this bound exists for: the client
/// that stopped reading is precisely the one whose detach is being
/// delivered, and waiting on it indefinitely would reinstate the pin the
/// detach just removed.
const WS_TEARDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(5);

/// The test-only control message that panics the inbound task, for
/// exercising its panic cleanup. Checked before the shared parse, so the
/// shared [`TerminalClientMessage`] carries no test variant and malformed
/// client input stays harmless in shipped builds.
#[cfg(test)]
const TEST_PANIC_TEXT_MESSAGE: &str = r#"{"type":"panic"}"#;

/// Pump one attached terminal between the client and the supervisor.
///
/// The body of the terminal path, and deliberately the dumbest part of it:
/// frames are never buffered or transformed in either direction. Everything
/// a client draws comes from the supervisor's grid messages, and every input
/// message reaches it unedited — that is what "full fidelity" in R-CAP7W
/// costs here, and any rewriting added at this layer would break it. The one
/// look at a frame is the attention hook's (`crate::attention::terminal_input`),
/// which reads an input message's kind after forwarding it, to tell the
/// user's input from the app's focus reports and pointer motion.
///
/// Try to send the detach notice before closing the socket. A bare close
/// would lose the code (R-PSX9S) the app uses both to decide whether to
/// reattach (R-NVPBC) and to warn of lost input (R-48MNQ).
/// `detach` runs on every exit path, including an
/// inbound task panic, so the supervisor never keeps an attachment alive for
/// a client that is gone.
///
/// # Why two tasks
///
/// Inbound (client → supervisor) and outbound (supervisor → client) run
/// as separate tasks rather than two arms of one `select!`. Since the
/// helm's outbound queue became bounded, every inbound forward — input and
/// resize — can park waiting for capacity, and in a single
/// loop that parking also stops draining terminal events. That is the
/// worst possible coupling: a big paste blocks output delivery, the
/// per-terminal queue backs up, and a perfectly healthy viewer trips the
/// stalled-terminal detach. Splitting them means a blocked inbound send
/// cannot starve the outbound drain.
///
/// Inbound ORDER is preserved regardless: every inbound message
/// originates from this one WebSocket read loop and are forwarded from it
/// in arrival order. Only the outbound drain moved.
async fn serve_term(
    state: Arc<AppState>,
    session_id: String,
    q: TermQuery,
    mut socket: ws::WebSocket,
) -> anyhow::Result<()> {
    use futures_util::{SinkExt, StreamExt};

    // One arm covers both failure sources `attach_from_query` can produce
    // — a locally-refused query shape (an explicit empty `?lease=`) and a
    // supervisor-side attach refusal (unknown session, unknown tab, a
    // terminal that cannot be read) — because both must reach the user
    // the same way: a `{"type":"detached",...}` notice, then a closed
    // socket, never a bare disconnect the client could only report as a lost
    // connection rather than as a refusal of the request it just made. See
    // `attach_from_query`'s own docs for why folding them into one
    // `Result` is what keeps this a single arm instead of two copies of
    // the same three lines.
    let (client, key, channel, mut events) = match attach_from_query(&state, &session_id, &q).await
    {
        Ok(parts) => parts,
        Err(e) => {
            let notice = refused_attach_notice(&e, &q);
            // Bound this notice because a peer that cannot accept a
            // hundred-byte notice within the grace period is one the
            // reason would never have reached anyway.
            let _ =
                tokio::time::timeout(WS_TEARDOWN_GRACE, socket.send(control_frame(&notice))).await;
            return Err(e);
        }
    };

    let (mut ws_tx, mut ws_rx) = socket.split();

    // The detach signal, watched independently of the event queue. This is
    // the priority path that makes teardown always possible: a client
    // that has stopped reading can block the `ws_tx.send` below
    // indefinitely, and without a way to abandon that send, a stall detach
    // would leave this handler, its queued frames, and the attachment
    // itself pinned for as long as the wedge lasted — the very leak the
    // stall detach exists to prevent.
    let mut detach_signal = events.detach_signal();
    // The heartbeat's return path (PLAN_M6.md item 7). The inbound half
    // reads the ping, but `ws_tx` belongs to the outbound task — and it has
    // to stay there: two halves writing to one sink is exactly the
    // interleaving that would let a pong land in the middle of a terminal
    // frame. So the ping crosses as a bare signal and the answer is written
    // where every other outbound message is written.
    //
    // `Notify` rather than a channel, because coalescing IS the wanted
    // behavior rather than a limit to configure: a ping arriving while an
    // earlier pong is still unsent means the outbound half is already
    // stuck, and a second answer to a socket that has not taken the first
    // one adds nothing. `notify_one` collapses those into the single
    // pending permit — the same drop, without a queue depth to justify or a
    // sender to keep alive so the receiver does not spin.
    let pong = Arc::new(tokio::sync::Notify::new());
    let pong_outbound = Arc::clone(&pong);
    // Held until this handler returns, so the attachment trace reports this
    // attachment starting here and ending exactly once, however it ends.
    let _traced = TracedAttachment::start(&session_id, q.tab.as_deref());
    let mut outbound = tokio::spawn(async move {
        // Use the same interruptible write as for data. Even a backlog that arrived before the
        // supervisor's attach reply belongs to the agent that reply names.
        let mut identity = events.agent_instance.take();
        loop {
            // A pong does not queue behind the terminal's events: a
            // heartbeat is only ever sent when that queue has been silent,
            // so parking the answer behind it would answer late precisely
            // when the answer is being timed. It still goes out through the
            // same detach-racing send below as everything else, which is
            // what keeps a wedged client from pinning this handler on a
            // one-frame write — and through the same sink, since two halves
            // writing to one socket is exactly the interleaving that would
            // let a pong land in the middle of a terminal frame.
            let message = if let Some(agent_instance) = identity.take() {
                control_frame(&TerminalServerMessage::AgentInstance { agent_instance })
            } else {
                let next = tokio::select! {
                    event = events.recv() => match event {
                        Some(event) => Some(event),
                        None => break,
                    },
                    // `None` stands for the pong: the signal carries no
                    // payload, because the only thing a ping conveys is that it
                    // arrived.
                    _ = pong_outbound.notified() => None,
                };
                match next {
                    None => control_frame(&TerminalServerMessage::Pong),
                    Some(TermEvent::Data(bytes)) => ws::Message::Binary(bytes.into()),
                    // The catch-up boundary (PLAN_M5.md item 4). Built as an
                    // ordinary outbound `Message` rather than sent inline like
                    // `Detached` below, deliberately: it must go through the
                    // SAME `select!` — racing the client's detach signal —
                    // as a `Data` message would, so a viewer that vanished
                    // between the marker and this send abandons it exactly
                    // like abandoned data, instead of the marker getting a
                    // priority path data never had.
                    Some(TermEvent::ReplayComplete) => {
                        control_frame(&TerminalServerMessage::ReplayComplete)
                    }
                    Some(TermEvent::Detached(reason)) => {
                        let notice = detached_notice(&reason);
                        // Bound this notice because a peer that cannot accept a
                        // hundred-byte notice within the grace period is one the
                        // reason would never have reached anyway.
                        let _ = tokio::time::timeout(
                            WS_TEARDOWN_GRACE,
                            ws_tx.send(control_frame(&notice)),
                        )
                        .await;
                        break;
                    }
                }
            };
            tokio::select! {
                sent = ws_tx.send(message) => {
                    if sent.is_err() {
                        break;
                    }
                }
                reason = detach_signal.detached() => {
                    // Abandon the in-flight send along with everything
                    // still queued behind it: this viewer is gone, and the
                    // backlog is exactly the data it already proved it was
                    // not reading.
                    let reason =
                        reason.unwrap_or_else(|| crate::client::Detach::other("detached"));
                    let notice = detached_notice(&reason);
                    // Bound this notice because the peer was just proven not
                    // to read, and a peer that cannot accept a hundred-byte
                    // notice within the grace period is one the reason would
                    // never have reached anyway.
                    let _ = tokio::time::timeout(
                        WS_TEARDOWN_GRACE,
                        ws_tx.send(control_frame(&notice)),
                    )
                    .await;
                    break;
                }
            }
        }
    });

    let client_inbound = Arc::clone(&client);
    // Resizes belong to this attachment's original connection and bare wire ID.
    let session_id_inbound = key.session_id.clone();
    let state_inbound = Arc::clone(&state);
    // The supervisor accepted exactly the stream asked for, so this says how
    // to read every input frame on this attachment.
    let stream_kind = q.stream.unwrap_or(StreamKind::Grid);
    let inbound = tokio::spawn(async move {
        while let Some(msg) = ws_rx.next().await {
            match msg {
                Ok(ws::Message::Binary(bytes)) => {
                    // The attachment is over: this message was over the
                    // bound and ended it (the reason is published for the
                    // outbound half to deliver), or it had already ended.
                    // Stop reading the client. `send_grid_input` forwards
                    // nothing for an ended attachment either way.
                    if client_inbound
                        .send_grid_input(channel, bytes.to_vec())
                        .await
                        .is_err()
                    {
                        break;
                    }
                    // Input that reached the session is the user attending to
                    // it: it clears the agent's blocked mark (R-KAMR0).
                    // A tab's input counts too, since a tab is part of the
                    // session. Peeking at the frame leaves what the supervisor
                    // received untouched, and the hook never waits, so it
                    // cannot hold up the keystrokes queued behind this one.
                    crate::attention::terminal_input(&state_inbound, &key, stream_kind, &bytes);
                }
                #[cfg(test)]
                Ok(ws::Message::Text(text)) if text.as_str() == TEST_PANIC_TEXT_MESSAGE => {
                    panic!("test inbound terminal task panic")
                }
                Ok(ws::Message::Text(text)) => {
                    match serde_json::from_str::<TerminalClientMessage>(&text) {
                        Ok(TerminalClientMessage::Resize { cols, rows }) => {
                            client_inbound
                                .resize(&session_id_inbound, channel, cols, rows)
                                .await;
                        }
                        // The one client message answered HERE rather than
                        // relayed (see `term_ws`'s docs). Notifying never parks,
                        // which is the property this loop needs: the client
                        // that is not draining is exactly the one whose ping
                        // would otherwise block every keystroke queued behind
                        // it.
                        Ok(TerminalClientMessage::Ping) => pong.notify_one(),
                        // Unparseable or unknown: ignored on purpose, so a
                        // newer client talking to an older helm
                        // degrades rather than dropping the terminal. That
                        // includes a `pause` or `resume`, which no client sends
                        // now: the supervisor keeps one paused flag per
                        // attachment, and the helm's own flow control
                        // (`SupervisorClient::spawn_grid_flow`) owns it.
                        Err(_) => {}
                    }
                }
                Ok(ws::Message::Close(_)) => break,
                Ok(_) => {} // ping/pong handled by axum
                // Surfaced, not swallowed: an oversized message or a
                // protocol error here is otherwise invisible to both the
                // user (generic "connection closed") and the log.
                Err(e) => {
                    return Err(anyhow::Error::new(e).context("terminal websocket receive failed"));
                }
            }
        }
        anyhow::Ok(())
    });
    let mut inbound = inbound;

    // Either half ending must end the whole handler, and the outbound arm
    // is the one that matters for teardown. A client that stops reading
    // never closes its socket and never sends anything, so the inbound
    // loop alone would wait forever — pinning this handler, its socket,
    // and every frame queued for it for exactly as long as the wedge
    // lasts. That is the leak the stall detach exists to end, so the
    // detach has to be able to end this handler by itself.
    enum SocketEnd {
        Inbound(Result<anyhow::Result<()>, tokio::task::JoinError>),
        Outbound,
    }
    let end = tokio::select! {
        result = &mut inbound => SocketEnd::Inbound(result),
        _ = &mut outbound => SocketEnd::Outbound,
    };

    let (result, outbound_finished, inbound_finished) = match end {
        SocketEnd::Inbound(result) => {
            // Keep the panic as the returned result, but do not return before
            // the detach below: the supervisor attachment must be cleaned up
            // even when the client-to-supervisor task panics.
            let result =
                match result {
                    Ok(result) => result,
                    Err(join) => Err(anyhow::Error::new(join)
                        .context("terminal websocket inbound task panicked")),
                };
            (result, false, true)
        }
        SocketEnd::Outbound => (Ok(()), true, false),
    };
    if !inbound_finished {
        inbound.abort();
        let _ = inbound.await;
    }

    // Let detach finish within the same grace as forced teardown. The
    // independently owned upstream send survives this wait, so timing out
    // bounds this handler without dropping the supervisor notification.
    detach_bounded(&client, channel).await;
    settle_outbound(outbound, outbound_finished, WS_TEARDOWN_GRACE).await;
    result
}

/// Bound local detach after client I/O is gone. Once the local attachment
/// is removed, the client's independent task owns upstream notification;
/// this timeout cannot cancel a send waiting for writer capacity.
async fn detach_bounded(client: &SupervisorClient, channel: u32) {
    if tokio::time::timeout(WS_TEARDOWN_GRACE, client.detach(channel))
        .await
        .is_err()
    {
        tracing::warn!(
            channel,
            "supervisor detach timed out during terminal teardown"
        );
    }
}

/// Let a terminal socket's outbound drain finish, aborting it past
/// `grace` — and never polling its `JoinHandle` more than once past
/// completion.
///
/// That last clause is the entire reason this is a function rather than
/// three lines at the call site. `tokio::JoinHandle`'s documented contract
/// is that polling it after it has already returned `Ready` panics — it is
/// not a fused future — and the teardown it belongs to had two independent
/// ways to do exactly that: the `select!` above can be what drives the
/// handle to completion (the supervisor ended the attachment first), and so
/// can the timeout below (the ordinary case — the client went away, the
/// drain sent its detach notice and stopped). Either one left the old
/// `timeout(...); handle.await` pair polling a spent handle, so a plain page
/// navigation in the old browser client printed "JoinHandle polled after
/// completion" into the helm's log on the way out.
///
/// `already_finished` is the caller's report of the first case; the second
/// is handled by only awaiting after an `abort`, which is the one path where
/// the handle is known to still be outstanding.
async fn settle_outbound(
    mut outbound: tokio::task::JoinHandle<()>,
    already_finished: bool,
    grace: std::time::Duration,
) {
    if already_finished {
        return;
    }
    if tokio::time::timeout(grace, &mut outbound).await.is_err() {
        outbound.abort();
        // Safe to await: the timeout expired, so nothing has taken this
        // handle's output yet, and the abort only makes it resolve sooner.
        let _ = outbound.await;
    }
}

#[cfg(test)]
mod tests {
    /// Keep a qualified URL alive through the connection future, including concurrent peer setup.
    async fn connect_session(
        harness: &crate::rest_harness::Harness,
        addr: std::net::SocketAddr,
        path: &str,
    ) -> WsTestClient {
        WsTestClient::connect(addr, &session_path(harness, path)).await
    }

    /// Build this fixture's public reference from its registered entry, keeping wire IDs bare.
    fn session_path(harness: &crate::rest_harness::Harness, path: &str) -> String {
        let prefix = "/api/sessions/";
        let Some(suffix) = path.strip_prefix(prefix) else {
            return path.to_string();
        };
        let entry = harness
            .manager
            .snapshots()
            .into_iter()
            .find(|host| host.kind == crate::store::HostKind::Local)
            .expect("the fixture has a local host")
            .entry_uuid;
        format!("{prefix}{entry}:{suffix}")
    }

    use super::{TermQuery, default_cols, default_rows, refused_attach_notice};
    use crate::BUILD_STAMP_HEADER;
    use crate::client::{SupervisorClient, SupervisorError};
    use crate::rest_harness::{self, WsTestClient};
    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use farhelm_proto::io::{FrameReader, FrameWriter, handshake};
    use farhelm_proto::terminal_socket::TerminalServerMessage;
    use farhelm_proto::{ControlMsg, ErrorKind, Frame, TerminalSelector};
    use std::time::Duration;
    use tower::ServiceExt;

    /// A terminal attach naming a bare session ID (as an old browser tab did) must explain its stale
    /// reference on the socket, without attaching the live session whose bare suffix happens to match.
    #[farhelm_testtrace::test]
    async fn bare_terminal_target_is_refused_before_supervisor_dispatch() {
        let (client, server) = tokio::io::duplex(64 * 1024);
        let (observe, peer) = rest_harness::silent_supervisor(server);
        let mut harness = rest_harness::spliced_helm(client).await;
        let host = harness
            .manager
            .snapshots()
            .into_iter()
            .find(|host| host.kind == crate::store::HostKind::Local)
            .unwrap()
            .id;
        crate::sessions::route_session(
            &harness.state,
            &crate::store::SessionKey::new(host, "sess-1"),
        )
        .await
        .expect("premise: the matching bare suffix is routable");
        let addr = harness.serve().await;
        let mut ws = WsTestClient::connect(addr, "/api/sessions/sess-1/term").await;
        let (opcode, bytes) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("a refused attach must explain why")
            .unwrap();
        assert_eq!(opcode, 1);
        let notice: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(notice["type"], "detached");
        assert!(
            notice["reason"]
                .as_str()
                .unwrap()
                .contains("full session ID")
        );
        observe.send(()).unwrap();
        peer.await.unwrap();
    }

    /// Public references stop at attachment admission. A later client resize must use the
    /// same connection and bare ID, or an initially working terminal fails only after resizing.
    #[farhelm_testtrace::test]
    async fn qualified_terminal_attach_and_later_resize_keep_bare_wire_ids() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let mut peer = rest_harness::FakeSupervisor::accept(peer_side).await;
            let ControlMsg::Attach {
                req_id,
                session_id,
                channel,
                ..
            } = peer.recv().await
            else {
                panic!("expected terminal admission");
            };
            assert_eq!(session_id, "sess-1");
            peer.send(&ControlMsg::Attached {
                agent_instance: None,
                req_id,
                channel,
                stream: farhelm_proto::StreamKind::Grid,
            })
            .await;
            peer.send_frame(&Frame::data(channel, b"ready".to_vec()))
                .await;
            let ControlMsg::Resize {
                session_id,
                channel: resized,
                cols,
                rows,
            } = peer.recv().await
            else {
                panic!("expected resize on the attached connection");
            };
            assert_eq!(session_id, "sess-1");
            assert_eq!(resized, channel);
            assert_eq!((cols, rows), (101, 43));
        });
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let mut ws = connect_session(&harness, addr, "/api/sessions/sess-1/term").await;
        let (opcode, bytes) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("attached terminal must deliver its live bytes")
            .unwrap();
        assert_eq!(opcode, 2);
        assert_eq!(bytes, b"ready");
        ws.send_text(r#"{"type":"resize","cols":101,"rows":43}"#)
            .await;
        tokio::time::timeout(Duration::from_secs(5), peer)
            .await
            .expect("resize must reach the attached supervisor")
            .unwrap();
    }

    /// A client that forgets to request an upgrade must receive Axum's
    /// ordinary missing-upgrade response, not an internal error. The
    /// authenticated request matters: without it, middleware would reject the
    /// request before handler extraction.
    #[farhelm_testtrace::test]
    async fn an_authenticated_plain_terminal_get_is_not_an_internal_error() {
        let harness = rest_harness::idle_helm().await;
        let request = Request::builder()
            .uri(session_path(&harness, "/api/sessions/sess-1/term"))
            .header("host", "127.0.0.1:7433")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = harness.router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = String::from_utf8(to_bytes(response.into_body(), 4096).await.unwrap().to_vec())
            .unwrap();
        assert!(
            !body.contains("AuthenticatedSocket"),
            "unexpected body: {body}"
        );
    }
    /// Every exit shape of a terminal socket's teardown must leave its
    /// outbound drain settled WITHOUT ever polling a spent `JoinHandle`.
    ///
    /// This is a regression test for a live bug, not a test of tokio: the
    /// old teardown polled the handle in the `select!` and then again in
    /// the timeout and again in a trailing `await`, so an ordinary page
    /// navigation in the old browser client — the drain finishing inside
    /// the grace period — panicked the connection task with "JoinHandle
    /// polled after completion". A panic there is invisible from the client
    /// side (the socket is already closing either way), which is exactly why
    /// it survived until someone read the webserver log, and why the
    /// property is pinned here at the seam instead of end to end.
    ///
    /// All three shapes run, because each reaches the handle differently:
    /// already-driven-to-completion by the caller, completing inside the
    /// grace, and never completing at all (the wedged client the grace
    /// exists for).
    #[farhelm_testtrace::test]
    async fn outbound_teardown_never_polls_a_finished_join_handle() {
        // Driven to completion by the caller, exactly as the `select!`
        // arm does before reporting `already_finished`.
        let mut handle = tokio::spawn(async {});
        (&mut handle).await.expect("the task cannot panic");
        super::settle_outbound(handle, true, Duration::from_secs(5)).await;

        // Finishes on its own inside the grace: the ordinary navigation
        // case, and the one the old code panicked on.
        let handle = tokio::spawn(async {
            // sleep-ok: make the drain initially pending, with completion intended to fall within teardown's grace.
            tokio::time::sleep(Duration::from_millis(20)).await;
        });
        super::settle_outbound(handle, false, Duration::from_secs(5)).await;

        // Never finishes: aborted past the grace, which must also not
        // leave this call hanging.
        let handle = tokio::spawn(async {
            std::future::pending::<()>().await;
        });
        let start = tokio::time::Instant::now();
        super::settle_outbound(handle, false, Duration::from_millis(50)).await;
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "a wedged drain must be abandoned at the grace, not waited on"
        );
    }

    /// Normal teardown bounds its wait while preserving the real client's
    /// independently owned upstream send under writer backpressure.
    ///
    /// The peer first completes a real attach, then stops reading while
    /// terminal input fills the client's bounded writer queue. The helper
    /// must return at the teardown grace; once the peer resumes reading, it
    /// must still receive the Detach that the timed-out caller no longer owns.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn ordinary_detach_wait_is_bounded_by_the_teardown_grace() {
        use farhelm_proto::TerminalSelector;

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let (release_tx, release_rx) = tokio::sync::oneshot::channel();
        let peer = tokio::spawn(async move {
            let (read, write) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(read);
            let mut writer = FrameWriter::new(write);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .expect("peer handshake");
            let request = farhelm_proto::io::parse_control(
                &reader
                    .read_frame()
                    .await
                    .expect("attach read")
                    .expect("peer remains connected"),
            )
            .expect("attach control");
            let ControlMsg::Attach {
                req_id, channel, ..
            } = request
            else {
                panic!("expected Attach, got {request:?}");
            };
            writer
                .write_control(&ControlMsg::Attached {
                    agent_instance: None,
                    req_id,
                    channel,
                    stream: farhelm_proto::StreamKind::Grid,
                })
                .await
                .expect("attach reply");

            release_rx.await.expect("test releases the stalled peer");
            loop {
                let frame = reader
                    .read_frame()
                    .await
                    .expect("peer read")
                    .expect("peer remains connected");
                if frame.kind == farhelm_proto::FrameKind::Control
                    && matches!(
                        farhelm_proto::io::parse_control(&frame).expect("control frame"),
                        ControlMsg::Detach { channel: got } if got == channel
                    )
                {
                    return channel;
                }
            }
        });
        let (read, write) = tokio::io::split(client_side);
        let client = SupervisorClient::start(read, write)
            .await
            .expect("client handshake");
        let (channel, _events) = client
            .attach_terminal("sess-1", 80, 24, TerminalSelector::default(), "")
            .await
            .expect("terminal attach");

        // The first frame is larger than the sealed duplex buffer. The
        // writer is still sending it when every remaining slot is filled.
        let message = vec![b'x'; farhelm_proto::grid::GRID_MAX_INPUT_MESSAGE];
        tokio::time::timeout(Duration::from_secs(1), async {
            for _ in 0..=crate::client::SUPERVISOR_WRITER_QUEUE {
                client
                    .send_grid_input(channel, message.clone())
                    .await
                    .expect("live attachment");
            }
        })
        .await
        .expect("one in-flight frame and a full queue must fit");

        let start = tokio::time::Instant::now();
        let grace = super::WS_TEARDOWN_GRACE;
        tokio::time::timeout(
            grace + Duration::from_millis(10),
            super::detach_bounded(&client, channel),
        )
        .await
        .expect("teardown must return at the grace while the peer is still blocked");
        assert!(start.elapsed() >= grace, "teardown must use its full grace");
        release_tx.send(()).expect("peer is waiting for release");
        let detached = tokio::time::timeout(Duration::from_secs(5), peer)
            .await
            .expect("the independent detach send was lost after caller timeout")
            .expect("peer task panicked");
        assert_eq!(detached, channel);
    }

    /// For a completed initial attach catch-up, the marker's ordering
    /// property is: it must reach the client AFTER the binary replay
    /// bytes it describes and BEFORE any binary live byte, on the exact
    /// same socket (PLAN_M5.md item 4) — not the marker's whole contract,
    /// which also covers attaches a takeover/detach/stall ends before a
    /// marker is owed, and the markerless history resend after a reset (see
    /// `TermEvent::ReplayComplete`'s own docs); neither is this test's
    /// concern. This is the real-socket complement to
    /// `client::tests::replay_complete_marker_is_ordered_between_replay_and_live_data_in_the_queue`
    /// — that test pins the ordering inside `SupervisorClient`'s queue;
    /// this one pins that `serve_term`'s WS forwarding does not reorder or
    /// drop the marker on the way to a real `WsTestClient`, and that it
    /// arrives as the documented `{"type":"replay_complete"}` text frame
    /// rather than, say, folded into the binary stream.
    #[farhelm_testtrace::test]
    async fn term_ws_delivers_the_replay_complete_marker_between_replay_and_live_bytes() {
        use farhelm_proto::ControlMsg;

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(&harness, addr, "/api/sessions/sess-1/term"),
            peer
        );
        let (_reader, mut writer, channel) = peer.unwrap();

        writer
            .write_frame(&farhelm_proto::Frame::data(channel, b"replay".to_vec()))
            .await
            .unwrap();
        writer
            .write_control(&ControlMsg::ReplayComplete { channel })
            .await
            .unwrap();
        writer
            .write_frame(&farhelm_proto::Frame::data(channel, b"live".to_vec()))
            .await
            .unwrap();

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no replay data arrived")
            .expect("socket closed before the replay data");
        assert_eq!(opcode, 2, "replay bytes are a binary frame");
        assert_eq!(payload, b"replay");

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no replay-complete marker arrived")
            .expect("socket closed before the marker");
        assert_eq!(opcode, 1, "the marker is a text frame");
        let notice: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert_eq!(
            notice,
            serde_json::json!({"type": "replay_complete"}),
            "the marker must be exactly this fixed object — no stray fields (a channel, say, \
             which the socket has no need to name since it IS the channel) and no missing ones"
        );

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no live data arrived")
            .expect("socket closed before the live data");
        assert_eq!(opcode, 2, "live bytes are a binary frame");
        assert_eq!(
            payload, b"live",
            "live output must follow the marker, not race ahead of it"
        );
    }

    /// The attachment trace reports an admitted attachment starting, with the
    /// session as the client named it and `terminal=agent`, and reports its
    /// end once when the client closes the socket.
    ///
    /// Why: these events let an operator see which terminal a window has
    /// attached and how long it stayed attached. Spec: after an attach of `<entry>:sess-1`'s
    /// agent terminal, exactly one `terminal attached` event on the
    /// `farhelm_helm::terminal_attachments` target names that session and
    /// `agent` by the time the attachment's first data frame arrives, and
    /// none says it ended; after the client drops the socket, exactly one
    /// `terminal ended` event names it, within a bound.
    #[farhelm_testtrace::test]
    async fn the_attachment_trace_reports_an_attachment_start_and_end_once() {
        let events = crate::test_capture::current();
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let path = session_path(&harness, "/api/sessions/sess-1/term");
        let session = path
            .strip_prefix("/api/sessions/")
            .and_then(|rest| rest.strip_suffix("/term"))
            .expect("a session path")
            .to_string();
        let session = format!("\"{session}\"");
        let traced = |message: &str| {
            crate::test_capture::matching(&events, message)
                .into_iter()
                .filter(|event| {
                    event.target == super::ATTACHMENT_TRACE
                        && event.field("session") == Some(session.as_str())
                        && event.field("terminal") == Some("agent")
                })
                .count()
        };
        let (mut ws, peer) = tokio::join!(WsTestClient::connect(addr, &path), peer);
        let (_reader, mut writer, channel) = peer.unwrap();
        // The handler traces the start before it relays anything, so the
        // first frame reaching the client is the point by which it has.
        writer
            .write_frame(&Frame::data(channel, b"first".to_vec()))
            .await
            .unwrap();
        let (opcode, _) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("the first frame never arrived")
            .expect("socket closed before the first frame");
        assert_eq!(opcode, 2);
        assert_eq!(traced("terminal attached"), 1);
        assert_eq!(traced("terminal ended"), 0);

        drop(ws);
        let ended = tokio::time::timeout(Duration::from_secs(10), async {
            while traced("terminal ended") == 0 {
                tokio::time::sleep(Duration::from_millis(20)).await; // sleep-ok: bounded polling for the handler's teardown, which has no other observable here
            }
        })
        .await;
        assert!(
            ended.is_ok(),
            "the trace never reported the attachment ending"
        );
        assert_eq!(traced("terminal ended"), 1);
        assert_eq!(traced("terminal attached"), 1);
    }

    /// Both lifecycle events escape host-supplied identifiers, even on a
    /// successful attachment. A nonprinting character stays legible in logs.
    #[farhelm_testtrace::test]
    async fn the_attachment_trace_escapes_peer_identifiers() {
        let events = crate::test_capture::current();
        let traced =
            super::TracedAttachment::start("sess\u{200b}-1", Some("shell\n\u{1b}[2J\t\r\0"));
        drop(traced);
        for message in ["terminal attached", "terminal ended"] {
            let matches: Vec<_> = crate::test_capture::matching(&events, message)
                .into_iter()
                .filter(|event| event.target == super::ATTACHMENT_TRACE)
                .collect();
            assert_eq!(matches.len(), 1, "{message}: {matches:?}");
            assert_eq!(matches[0].field("session"), Some(r#""sess\u{200b}-1""#));
            assert_eq!(
                matches[0].field("terminal"),
                Some(r#"tab:"shell\n\u{1b}[2J\t\r\0""#),
                "{message}: peer controls must remain printable log data"
            );
        }
    }

    /// A terminal peer declaring an oversized frame is refused before its
    /// payload arrives, so the WebSocket cannot reserve the frame's declared
    /// length while waiting for bytes that never come.
    #[farhelm_testtrace::test]
    async fn an_oversized_terminal_frame_is_refused_before_its_bytes_arrive() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(&harness, addr, "/api/sessions/sess-1/term"),
            peer
        );
        let (_reader, _writer, _channel) = peer.unwrap();

        // The header declares more than the socket's cap, but no payload
        // bytes are sent. Only the frame bound can reject this declaration
        // before the reader waits for or reserves the missing payload.
        ws.send_frame_header(2, super::TERM_WS_MAX_MESSAGE + 1)
            .await;
        let result = tokio::time::timeout(super::WS_TEARDOWN_GRACE, ws.recv())
            .await
            .expect("the oversized frame must be refused within the teardown grace");
        assert!(
            result.is_none(),
            "an oversized terminal frame must close before any payload arrives: {result:?}"
        );
    }

    /// A client that stops reading must not pin the WebSocket handler:
    /// the stall detach has to end it even while a send to that client is
    /// blocked.
    ///
    /// This is the teardown half of the detach-not-block design. The
    /// failure it guards is specific and quiet: `serve_term` parked in
    /// `ws_tx.send()` to a client that stopped reading cannot observe a
    /// detach that arrives through the terminal's data queue, because that
    /// queue is backed up behind the very send it is parked in. Handler,
    /// socket, queued frames, and the notification task would then stay
    /// alive for as long as the wedge lasted, which is exactly the unbounded
    /// pin the stall detach exists to end.
    ///
    /// The premise is a handler parked mid-send with its attachment still
    /// live. The test client's receive buffer is kept small, so the
    /// server's sends block after a few MiB, and the flood stops short of
    /// the helm's own overflow detach, which would end the attachment by
    /// another path. Both are observed: the stand-in stops at the helm's own
    /// `PauseOutput`, sent only once the attachment's queue reached its pause
    /// mark (so the handler is not draining it), and that pause must be the
    /// first thing it hears, so no overflow detach came first.
    ///
    /// The oracle is the handler's own end. The helm's supervisor client
    /// acknowledges the supervisor's stalled `Detached` with one `Detach` of
    /// its own at once, in addition to the handler's; a second
    /// `Detach` comes only from `serve_term`'s teardown, after its outbound
    /// half got past the blocked send (racing the detach signal) and past
    /// the notice it then tries to send to the same socket (bounded by the
    /// grace). The socket is not read before that, so a regression in
    /// either hangs here instead of passing. Spec: after the stalled
    /// `Detached` the supervisor receives exactly two `Detach` frames for the
    /// channel and nothing else, within twice the teardown grace plus
    /// headroom, and the WebSocket then closes.
    #[farhelm_testtrace::test]
    async fn a_wedged_browser_is_torn_down_by_the_stall_detach() {
        let (client_side, peer_side) = tokio::io::duplex(1024 * 1024);
        let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let path = session_path(&harness, "/api/sessions/sess-1/term");
        let (mut ws, peer) = tokio::join!(
            WsTestClient::connect_with_receive_buffer(addr, &path, SMALL_RECEIVE_BUFFER),
            peer
        );
        let (reader, mut writer, channel) = peer.unwrap();

        // Read exactly one frame, proving the socket works, and then stop
        // reading until the handler has ended — the wedged client.
        writer
            .write_frame(&Frame::data(channel, b"first".to_vec()))
            .await
            .unwrap();
        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no first frame")
            .expect("socket closed early");
        assert_eq!((opcode, payload.as_slice()), (2, &b"first"[..]));

        let flood = flood_until_heard(reader, &mut writer, channel, 32 * 1024, 0).await;
        assert!(
            is_control(&flood.heard, &ControlMsg::PauseOutput { channel }),
            "fixture premise: the stream must be paused, and not detached, before the stall \
             detach is injected: {:?} after {} frames",
            flood.heard,
            flood.written
        );
        let mut reader = flood.reader;

        writer
            .write_control(&ControlMsg::Detached {
                channel,
                reason: farhelm_proto::DETACH_REASON_STALLED.to_string(),
                code: farhelm_proto::DetachCode::Stalled,
            })
            .await
            .unwrap();

        // The bound is deliberately wider than one grace period: a blocked
        // notice consumes one grace before the handler can detach upstream,
        // then the detach round trip still needs headroom on a loaded machine.
        //
        // Two, because the client acknowledges the supervisor's `Detached`
        // with a `Detach` of its own (`SupervisorClient::dispatch`) and the
        // handler's teardown sends another (`detach_bounded`), and only the
        // second shows the handler got past the blocked send. A cleanup that
        // drops either of them as a duplicate must change this oracle, or the
        // test would wait for a frame that never comes.
        let mut others = Vec::new();
        let ended = tokio::time::timeout(
            super::WS_TEARDOWN_GRACE * 2 + Duration::from_secs(5),
            async {
                let mut detaches = 0;
                while detaches < 2 {
                    let frame = reader
                        .read_frame()
                        .await
                        .expect("the supervisor connection must remain readable")
                        .expect("the supervisor connection closed before detach");
                    if is_control(&frame, &ControlMsg::Detach { channel }) {
                        detaches += 1;
                    } else {
                        others.push(frame);
                    }
                }
            },
        )
        .await;
        assert!(
            ended.is_ok(),
            "the handler never detached in teardown — `serve_term` is still pinned on a send to a \
             browser that stopped reading"
        );
        assert!(
            others.is_empty(),
            "nothing but the two detaches may follow the stall: {others:?}"
        );
        tokio::time::timeout(Duration::from_secs(10), async {
            while let Some((opcode, _)) = ws.recv().await {
                if opcode == 8 {
                    break;
                }
            }
        })
        .await
        .expect("the ended handler must close the browser socket");
    }

    /// A panic in the client-to-supervisor task must still leave the
    /// supervisor-side attachment cleaned up. The `panic` message exists only
    /// in test builds because deployed clients' malformed messages are
    /// intentionally ignored rather than treated as a fault injection path.
    #[farhelm_testtrace::test]
    async fn a_panicking_inbound_task_is_torn_down_by_detach() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(&harness, addr, "/api/sessions/sess-1/term"),
            peer
        );
        let (mut reader, _writer, channel) = peer.unwrap();

        ws.send_text(r#"{"type":"panic"}"#).await;

        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let frame = reader
                    .read_frame()
                    .await
                    .expect("the supervisor connection must remain readable")
                    .expect("the supervisor connection closed before detach");
                let message = farhelm_proto::io::parse_control(&frame).unwrap();
                if matches!(message, ControlMsg::Detach { channel: got } if got == channel) {
                    return;
                }
            }
        })
        .await
        .expect("a panicking inbound task must still detach its supervisor attachment");
    }

    /// Drive a scripted supervisor peer through an attach, returning the
    /// reader/writer halves positioned right after the `Attached` reply.
    ///
    /// Most relay tests use a grid. Tests of the shared input path
    /// call `accept_stream` directly to cover both kinds.
    async fn scripted_supervisor_attach(
        peer_side: tokio::io::DuplexStream,
    ) -> (
        FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
        u32,
    ) {
        accept_stream(peer_side, farhelm_proto::StreamKind::Grid).await
    }

    /// Check the attachment's stream at admission. A direct-agent test
    /// accidentally attached to the default grid would test the wrong
    /// policy even with exactly the same bytes on the socket.
    async fn accept_stream(
        peer_side: tokio::io::DuplexStream,
        expected: farhelm_proto::StreamKind,
    ) -> (
        FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
        u32,
    ) {
        let (r, w) = tokio::io::split(peer_side);
        let mut reader = FrameReader::new(r);
        let mut writer = FrameWriter::new(w);
        handshake(&mut reader, &mut writer, "supervisor")
            .await
            .unwrap();
        let request =
            farhelm_proto::io::parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
        let ControlMsg::Attach {
            req_id,
            channel,
            stream,
            ..
        } = request
        else {
            panic!("expected an Attach, got {request:?}");
        };
        assert_eq!(stream, expected);
        writer
            .write_control(&ControlMsg::Attached {
                agent_instance: None,
                req_id,
                channel,
                stream,
            })
            .await
            .unwrap();
        (reader, writer, channel)
    }

    /// The supervisor can fill the queue before the caller sees the attach reply. A replacement's
    /// identity must still precede the very first byte of replay, which must arrive unedited.
    #[farhelm_testtrace::test]
    async fn data_that_beat_the_attach_reply_reaches_the_browser_first() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request =
                farhelm_proto::io::parse_control(&reader.read_frame().await.unwrap().unwrap())
                    .unwrap();
            let ControlMsg::Attach {
                req_id, channel, ..
            } = request
            else {
                panic!("expected an Attach, got {request:?}");
            };
            writer
                .write_frame(&Frame::data(channel, b"early".to_vec()))
                .await
                .unwrap();
            writer
                .write_control(&ControlMsg::Attached {
                    agent_instance: Some("second".into()),
                    req_id,
                    channel,
                    stream: farhelm_proto::StreamKind::Grid,
                })
                .await
                .unwrap();
            (reader, writer)
        });
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(&harness, addr, "/api/sessions/sess-1/term"),
            peer
        );
        let _peer_halves = peer.unwrap();

        let (opcode, identity) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(opcode, 1);
        assert_eq!(
            serde_json::from_slice::<TerminalServerMessage>(&identity).unwrap(),
            TerminalServerMessage::AgentInstance {
                agent_instance: "second".into()
            }
        );
        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("the early data frame never arrived")
            .expect("socket closed before the early data frame");
        assert_eq!(opcode, 2, "attachment data travels as binary frames");
        assert_eq!(payload, b"early");
    }

    /// Read the supervisor side until `want` names a frame, returning every
    /// frame read before it; a bounded wait, so a frame that never comes
    /// fails the test instead of hanging it.
    async fn read_until(
        reader: &mut FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        what: &str,
        want: impl Fn(&Frame) -> bool,
    ) -> Vec<Frame> {
        let mut before = Vec::new();
        tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                let frame = reader
                    .read_frame()
                    .await
                    .expect("the supervisor connection must stay readable")
                    .expect("the supervisor connection closed");
                if want(&frame) {
                    return;
                }
                before.push(frame);
            }
        })
        .await
        .unwrap_or_else(|_| panic!("the supervisor never received {what}; got {before:?}"));
        before
    }

    /// Whether `frame` is the control message `expected`.
    fn is_control(frame: &Frame, expected: &ControlMsg) -> bool {
        frame.kind == farhelm_proto::FrameKind::Control
            && farhelm_proto::io::parse_control(frame).ok().as_ref() == Some(expected)
    }

    /// A grid stream crosses the helm unread in both directions: large
    /// frames reach the client whole, each client message reaches the
    /// supervisor as one frame, and the control messages keep their meaning.
    ///
    /// Why: an attachment carries one grid message per data frame both ways
    /// (`farhelm_proto::grid`, "Framing"), so a frame the helm cut, joined or
    /// refused is a protocol error at the far end; a long row or a long paste
    /// part is ordinary traffic. The large frame is sent before the
    /// `Attached` reply, as a supervisor starts streaming before its reply is
    /// read, so the bound in force before the reply is the one under test.
    /// Spec: the client receives a 200 KiB data frame byte for byte, then
    /// `replay_complete`; a binary message of exactly the 64 KiB input bound
    /// reaches the supervisor as one identical data frame, and of a resize, a
    /// pause, a resume and a second resize sent after it, only the two
    /// resizes follow, in order: flow control is the helm's own, so a
    /// client's pause and resume are not forwarded (the second resize shows
    /// they were read and dropped, since the socket's messages are forwarded
    /// in arrival order).
    #[farhelm_testtrace::test]
    async fn a_grid_stream_is_relayed_unread_in_both_directions() {
        let early: Vec<u8> = (0..200 * 1024).map(|i| (i % 251) as u8).collect();
        let early_sent = early.clone();
        let (client_side, peer_side) = tokio::io::duplex(1024 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request =
                farhelm_proto::io::parse_control(&reader.read_frame().await.unwrap().unwrap())
                    .unwrap();
            let ControlMsg::Attach {
                req_id, channel, ..
            } = request
            else {
                panic!("expected an Attach, got {request:?}");
            };
            writer
                .write_frame(&Frame::data(channel, early_sent))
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
            writer
                .write_control(&ControlMsg::ReplayComplete { channel })
                .await
                .unwrap();
            (reader, writer, channel)
        });
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(&harness, addr, "/api/sessions/sess-1/term"),
            peer
        );
        let (mut reader, _writer, channel) = peer.unwrap();

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("the large grid frame never arrived")
            .expect("socket closed before the large grid frame");
        assert_eq!(opcode, 2, "grid messages travel as binary frames");
        assert!(
            payload == early,
            "the grid frame must arrive whole and unchanged"
        );
        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no replay-complete marker arrived")
            .expect("socket closed before the marker");
        assert_eq!(
            (
                opcode,
                serde_json::from_slice::<serde_json::Value>(&payload).unwrap()
            ),
            (1, serde_json::json!({"type": "replay_complete"}))
        );

        let input: Vec<u8> = (0..farhelm_proto::grid::GRID_MAX_INPUT_MESSAGE)
            .map(|i| b'a' + (i % 26) as u8)
            .collect();
        ws.send_frame(true, 2, &input).await;
        ws.send_text(r#"{"type":"resize","cols":90,"rows":30}"#)
            .await;
        ws.send_text(r#"{"type":"pause"}"#).await;
        ws.send_text(r#"{"type":"resume"}"#).await;
        ws.send_text(r#"{"type":"resize","cols":100,"rows":40}"#)
            .await;

        let frame = tokio::time::timeout(Duration::from_secs(5), reader.read_frame())
            .await
            .expect("the browser's grid input never reached the supervisor")
            .unwrap()
            .expect("connection closed");
        assert_eq!(
            (frame.kind, frame.channel, frame.body.len()),
            (farhelm_proto::FrameKind::Data, channel, input.len()),
            "one browser message must be one data frame on the attachment's channel"
        );
        assert!(frame.body == input, "the input must arrive unchanged");
        for expected in [
            ControlMsg::Resize {
                session_id: "sess-1".to_string(),
                channel,
                cols: 90,
                rows: 30,
            },
            ControlMsg::Resize {
                session_id: "sess-1".to_string(),
                channel,
                cols: 100,
                rows: 40,
            },
        ] {
            let frame = tokio::time::timeout(Duration::from_secs(5), reader.read_frame())
                .await
                .expect("a control message after the input never arrived")
                .unwrap()
                .expect("connection closed");
            assert!(
                is_control(&frame, &expected),
                "expected {expected:?}, got {frame:?}"
            );
        }
    }

    /// A supervisor can lose confirmation of a write even for a short
    /// message. A shell tab must get its reason and code intact, since
    /// the code determines whether an input warning survives reconnect.
    /// Identical text on an ordinary detach must leave it ordinary.
    #[farhelm_testtrace::test]
    async fn the_relay_preserves_the_supervisors_input_failure_code_and_reason() {
        use farhelm_proto::DetachCode;

        for (code, spelling) in [
            (DetachCode::InputFailed, "input_failed"),
            (DetachCode::Other, "other"),
        ] {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
            let mut harness = rest_harness::spliced_helm(client_side).await;
            let addr = harness.serve().await;
            let (mut ws, peer) = tokio::join!(
                connect_session(&harness, addr, "/api/sessions/sess-1/term?tab=tab-1"),
                peer
            );
            let (_reader, mut writer, channel) = peer.unwrap();
            // Prove this shell is live. Its initial attach can also send
            // an ordinary detach, with a different meaning for the tab.
            writer
                .write_control(&ControlMsg::ReplayComplete { channel })
                .await
                .unwrap();
            let (opcode, marker) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
                .await
                .expect("no replay-complete marker arrived")
                .expect("socket closed before the marker");
            assert_eq!(opcode, 1);
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&marker).unwrap(),
                serde_json::json!({"type": "replay_complete"})
            );
            let reason = "The terminal did not confirm the write.";
            writer
                .write_control(&ControlMsg::Detached {
                    channel,
                    reason: reason.into(),
                    code,
                })
                .await
                .unwrap();
            let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
                .await
                .expect("no detach notice arrived")
                .expect("socket closed before the detach notice");
            assert_eq!(opcode, 1);
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&payload).unwrap(),
                serde_json::json!({"type": "detached", "reason": reason, "code": spelling})
            );
        }
    }

    /// A grid input refused here needs the same warning as one refused
    /// by the supervisor. Sending the next message could turn the user's
    /// command into a different one.
    #[farhelm_testtrace::test]
    async fn an_oversized_grid_input_message_ends_the_attachment() {
        check_oversized_input(farhelm_proto::StreamKind::Grid, "input_failed").await;
    }

    /// Chat shares the frame bound but has its own prompt recovery.
    /// Rejecting a chat message must never imply missing terminal input.
    #[farhelm_testtrace::test]
    async fn an_oversized_direct_agent_message_keeps_the_ordinary_detach_code() {
        check_oversized_input(farhelm_proto::StreamKind::DirectAgent, "other").await;
    }

    /// Queue a small message behind a 64 KiB + 1 message without waiting
    /// for the refusal. Neither may reach the supervisor. The client gets
    /// a typed detach notice before the close.
    async fn check_oversized_input(stream: farhelm_proto::StreamKind, expected_code: &str) {
        let (client_side, peer_side) = tokio::io::duplex(1024 * 1024);
        let peer = tokio::spawn(accept_stream(peer_side, stream));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let path = format!("/api/sessions/sess-1/term?stream={}", stream.word());
        let (mut ws, peer) = tokio::join!(connect_session(&harness, addr, &path), peer);
        let (mut reader, _writer, channel) = peer.unwrap();

        // Queue the small frame immediately after the oversized one,
        // without waiting for the helm to report the refusal.
        let oversized = vec![b'x'; farhelm_proto::grid::GRID_MAX_INPUT_MESSAGE + 1];
        ws.send_frames(&[(2, &oversized), (2, br#"{"t":"text","data":"after"}"#)])
            .await;

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no detach notice arrived")
            .expect("socket closed before the detach notice");
        assert_eq!(opcode, 1, "the detach notice is a text frame");
        let notice: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert_eq!(notice["type"], "detached", "{notice}");
        assert_eq!(notice["code"], expected_code, "{notice}");
        assert!(notice.get("tab_unavailable").is_none(), "{notice}");
        let expected = match stream {
            farhelm_proto::StreamKind::Grid => "terminal input was too large",
            farhelm_proto::StreamKind::DirectAgent => "message was too large",
        };
        assert!(
            notice["reason"].as_str().unwrap().starts_with(expected),
            "{notice}"
        );
        tokio::time::timeout(Duration::from_secs(5), async {
            while let Some((opcode, _)) = ws.recv().await {
                if opcode == 8 {
                    break;
                }
            }
        })
        .await
        .expect("the socket must close after the notice");

        // Both the refusal and the handler's teardown release the channel.
        // Teardown waits for the inbound task, so any input it forwarded
        // would precede at least the second Detach on the writer FIFO.
        for _ in 0..2 {
            let frame = tokio::time::timeout(Duration::from_secs(5), reader.read_frame())
                .await
                .expect("the supervisor never received both detaches")
                .unwrap()
                .expect("connection closed");
            assert!(
                is_control(&frame, &ControlMsg::Detach { channel }),
                "only detach may reach the supervisor, got {:?} on {}",
                frame.kind,
                frame.channel
            );
        }
    }

    /// The receive buffer a test's wedged or slow client asks for: small,
    /// so the server's sends block after the kernel's own send buffer
    /// rather than after megabytes of loopback autotuning.
    const SMALL_RECEIVE_BUFFER: u32 = 16 * 1024;

    /// What [`flood_until_heard`] saw.
    struct Flood {
        reader: FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        /// The first frame the stand-in heard from the helm.
        heard: Frame,
        /// Data frames written, numbered from 0 in their first four bytes.
        written: u32,
    }

    /// Write numbered data frames of `size` bytes on `channel` until the
    /// helm says anything, then `after` more, the way a supervisor's sender
    /// stops at a pause while what is already queued on its connection still
    /// goes out.
    ///
    /// The stand-in reads on a task of its own and the writer stops at its
    /// signal. The writer yields after each frame so the reader and the
    /// helm run between frames on this single-threaded runtime; a bound on
    /// the frames written turns a helm that never answers into a failure
    /// rather than a hang.
    async fn flood_until_heard(
        mut reader: FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
        writer: &mut FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
        channel: u32,
        size: usize,
        after: u32,
    ) -> Flood {
        const MOST_FRAMES: u32 = 4096;
        let (heard_tx, heard_rx) = tokio::sync::watch::channel(false);
        let watcher = tokio::spawn(async move {
            let heard = tokio::time::timeout(Duration::from_secs(30), reader.read_frame())
                .await
                .expect("the supervisor never heard from the helm while the browser was behind")
                .unwrap()
                .expect("connection closed");
            heard_tx.send_replace(true);
            (reader, heard)
        });
        let mut written = 0u32;
        let mut stop_at = None;
        while stop_at.is_none_or(|stop| written < stop) {
            assert!(
                written < MOST_FRAMES,
                "the helm said nothing after {written} frames"
            );
            if stop_at.is_none() && *heard_rx.borrow() {
                stop_at = Some(written + after);
                continue;
            }
            let mut body = vec![0u8; size];
            body[..4].copy_from_slice(&written.to_be_bytes());
            writer
                .write_frame(&Frame::data(channel, body))
                .await
                .unwrap();
            written += 1;
            tokio::task::yield_now().await;
        }
        let (reader, heard) = watcher.await.unwrap();
        Flood {
            reader,
            heard,
            written,
        }
    }

    /// A grid stream whose client falls behind is paused by the helm, and
    /// resumed once the client catches up, without losing a frame, at the
    /// supervisor's message size and with its writer queue's worth still
    /// arriving after the pause.
    ///
    /// Why: the grid client sends no pause of its own, and the helm reads
    /// the supervisor connection without waiting on any one terminal, so
    /// without this pause a client slower than the supervisor fills its
    /// terminal's queue and is detached as stalled at the first large
    /// catch-up or flood. What was already on its way when the pause went
    /// out still arrives, and must fit. Spec: a stand-in supervisor writes
    /// 32 KiB frames (its sender's packing) to a client that is not
    /// reading, and 64 more (its writer queue) once it hears from the helm;
    /// what it hears first is `PauseOutput` for the channel, not a `Detach`.
    /// The client then reads every frame written, in order, after which the
    /// supervisor receives `ResumeOutput` for the channel and nothing before
    /// it.
    #[farhelm_testtrace::test]
    async fn a_slow_browser_pauses_and_resumes_its_grid_stream() {
        slow_browser_pauses_and_resumes(32 * 1024, 64, false).await;
    }

    /// A client's own resume and pause, sent while the
    /// helm holds the stream paused, neither lift the helm's pause nor
    /// reach the supervisor; the helm still resumes the stream itself once
    /// the client catches up.
    ///
    /// Why: the supervisor keeps one paused flag per attachment. A
    /// forwarded client resume would lift the pause the helm needs to keep
    /// its queue within bounds, and a forwarded pause the helm never sent
    /// would hold the stream paused until the stall detach, since the helm
    /// resumes only its own pauses. Spec: as the 32 KiB case, but once the
    /// helm's `PauseOutput` is heard the client sends `resume`, `pause`
    /// and then a resize; the supervisor's next message is that `Resize`,
    /// with nothing before it, and after the client reads every frame the
    /// helm's `ResumeOutput` still arrives with nothing before it.
    #[farhelm_testtrace::test]
    async fn a_browser_pause_or_resume_never_touches_a_grid_streams_flow() {
        slow_browser_pauses_and_resumes(32 * 1024, 64, true).await;
    }

    /// The same, with rows at the format's largest message and several of
    /// them still arriving after the pause.
    ///
    /// Why: a row that does not fit the supervisor's 32 KiB packing goes
    /// alone in a message of up to 1 MiB, so what follows a pause can be
    /// megabytes in a few frames, which is what the helm's byte budget has
    /// to absorb while its event count barely moves. Spec: as above with
    /// 1 MiB frames and 8 of them after the stand-in hears from the helm.
    #[farhelm_testtrace::test]
    async fn a_slow_browser_survives_large_rows_arriving_after_the_pause() {
        slow_browser_pauses_and_resumes(farhelm_proto::grid::GRID_MAX_MESSAGE, 8, false).await;
    }

    /// One run of the slow-browser tests: frames of `size`, and `after`
    /// more once the helm has spoken. With `browser_flow`, the client sends
    /// its own `resume` and `pause` (then a resize as a marker) while the
    /// helm's pause holds, and the supervisor must hear only the resize.
    async fn slow_browser_pauses_and_resumes(size: usize, after: u32, browser_flow: bool) {
        let (client_side, peer_side) = tokio::io::duplex(1024 * 1024);
        let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let path = session_path(&harness, "/api/sessions/sess-1/term");
        let (mut ws, peer) = tokio::join!(
            WsTestClient::connect_with_receive_buffer(addr, &path, SMALL_RECEIVE_BUFFER),
            peer
        );
        let (reader, mut writer, channel) = peer.unwrap();

        let flood = flood_until_heard(reader, &mut writer, channel, size, after).await;
        let (mut reader, written) = (flood.reader, flood.written);
        assert!(
            is_control(&flood.heard, &ControlMsg::PauseOutput { channel }),
            "a browser falling behind must pause its grid stream before anything else: {:?} \
             after {written} frames",
            flood.heard
        );
        if browser_flow {
            // The socket's messages reach the supervisor in arrival order,
            // so the resize arriving first, alone, shows that the resume and
            // pause before it were read and dropped.
            ws.send_text(r#"{"type":"resume"}"#).await;
            ws.send_text(r#"{"type":"pause"}"#).await;
            ws.send_text(r#"{"type":"resize","cols":91,"rows":31}"#)
                .await;
            let resize = ControlMsg::Resize {
                session_id: "sess-1".to_string(),
                channel,
                cols: 91,
                rows: 31,
            };
            let before = read_until(&mut reader, "the marker resize", |frame| {
                is_control(frame, &resize)
            })
            .await;
            assert!(
                before.is_empty(),
                "a browser's pause and resume on a grid socket must not be forwarded: {before:?}"
            );
        }

        for expected in 0..written {
            let (opcode, payload) = tokio::time::timeout(Duration::from_secs(10), ws.recv())
                .await
                .unwrap_or_else(|_| panic!("frame {expected} of {written} never arrived"))
                .unwrap_or_else(|| panic!("socket closed before frame {expected} of {written}"));
            assert_eq!(opcode, 2, "frame {expected} is not a binary frame");
            assert_eq!(
                (
                    payload.len(),
                    u32::from_be_bytes(payload[..4].try_into().unwrap())
                ),
                (size, expected),
                "frames must arrive whole and in order"
            );
        }
        let before = read_until(&mut reader, "ResumeOutput", |frame| {
            is_control(frame, &ControlMsg::ResumeOutput { channel })
        })
        .await;
        assert!(
            before.is_empty(),
            "nothing but the resume may follow the pause here: {before:?}"
        );
    }

    /// The heartbeat's ping is answered BY THE HELM and never relayed
    /// (PLAN_M6.md item 7).
    ///
    /// Both halves are the contract, and each fails differently. Without
    /// the answer, a client on a healthy-but-quiet socket would time its
    /// own probe out, tear a perfectly good terminal down, and reattach on
    /// a ladder — turning the check that exists to catch dead sockets into
    /// a generator of spurious reconnects. Without the non-relay, every
    /// idle terminal in a fleet would put a periodic message on its host's
    /// control path forever, and a probe about the CLIENT's socket would
    /// be answered by the health of something else entirely.
    ///
    /// The non-relay is proven positively rather than by waiting for an
    /// absence: a `resize` follows the ping, and the first control frame the
    /// supervisor sees must be that resize. A relayed ping would be sitting
    /// in front of it, in the same order this one socket wrote them.
    #[farhelm_testtrace::test]
    async fn term_ws_answers_a_heartbeat_ping_without_relaying_it() {
        use farhelm_proto::ControlMsg;

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(scripted_supervisor_attach(peer_side));
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(&harness, addr, "/api/sessions/sess-1/term"),
            peer
        );
        let (mut reader, _writer, channel) = peer.unwrap();

        ws.send_text(r#"{"type":"ping"}"#).await;
        ws.send_text(r#"{"type":"resize","cols":81,"rows":25}"#)
            .await;

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("the helm never answered the heartbeat")
            .expect("socket closed before the pong");
        assert_eq!(opcode, 1, "the pong is a text frame");
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&payload).unwrap(),
            serde_json::json!({"type": "pong"}),
            "the answer is exactly this fixed object — the browser matches on its type and \
             nothing else"
        );

        let frame = tokio::time::timeout(Duration::from_secs(5), reader.read_frame())
            .await
            .expect("the supervisor never saw the resize that followed the ping")
            .unwrap()
            .expect("connection closed");
        let resize = ControlMsg::Resize {
            session_id: "sess-1".to_string(),
            channel,
            cols: 81,
            rows: 25,
        };
        assert!(
            is_control(&frame, &resize),
            "the ping must not reach the supervisor at all, so the resize is the FIRST control \
             frame it sees: {frame:?}"
        );
    }

    /// The terminal route reaches the supervisor as its ordinary attach,
    /// never with the protocol's `if_unowned` set.
    ///
    /// Every attach the app makes goes through this route: the app is
    /// single-UI (R-QFYPG), so a
    /// reconnect is an attach like the first. Pinned at
    /// the wire because a route that set the flag would have the supervisor
    /// refuse every attach while another lease holds the session, and the
    /// helm would then pass that refusal on as transport trouble the client
    /// keeps retrying.
    #[farhelm_testtrace::test]
    async fn the_terminal_route_makes_the_ordinary_attach() {
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request =
                farhelm_proto::io::parse_control(&reader.read_frame().await.unwrap().unwrap())
                    .unwrap();
            let ControlMsg::Attach { if_unowned, .. } = request else {
                panic!("expected an Attach, got {request:?}");
            };
            if_unowned
        });
        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let path = "/api/sessions/sess-1/term";
        let (_ws, asked) = tokio::join!(connect_session(&harness, addr, path), peer);
        assert!(!asked.unwrap(), "{path} must attach with if_unowned unset");
    }

    /// Every reply carries this helm's build stamp (PLAN_M6.md item 6;
    /// `farhelm_proto::http::BUILD_STAMP_HEADER` says who reads it).
    ///
    /// Asserted on the responses that do NOT come from a handler as well as
    /// the ones that do, and those are the interesting cases: the stamp is
    /// added by the OUTERMOST layer precisely so a refusal carries it too.
    ///
    /// The rejected-origin leg is the one that caught a real hole: the
    /// origin guard answers 403 and returns before anything inside it runs,
    /// so a stamp inserted in that guard's own success path — where this
    /// started — was absent from exactly that reply.
    #[farhelm_testtrace::test]
    async fn every_reply_carries_the_helms_build_stamp() {
        let harness = rest_harness::helm_listing(vec![]).await;
        for (uri, origin, expected) in [
            ("/api/sessions", None, axum::http::StatusCode::OK),
            (
                "/api/sessions/nope",
                None,
                axum::http::StatusCode::NOT_FOUND,
            ),
            (
                "/api/sessions",
                Some("http://attacker.example"),
                axum::http::StatusCode::FORBIDDEN,
            ),
        ] {
            let mut builder = axum::http::Request::builder()
                .method("GET")
                .uri(session_path(&harness, uri))
                .header("host", "127.0.0.1:7433");
            if let Some(origin) = origin {
                builder = builder.header("origin", origin);
            }
            let request = builder.body(axum::body::Body::empty()).unwrap();
            let response = tower::ServiceExt::oneshot(harness.router(), request)
                .await
                .unwrap();
            assert_eq!(response.status(), expected, "{uri}");
            assert_eq!(
                response
                    .headers()
                    .get(BUILD_STAMP_HEADER)
                    .and_then(|value| value.to_str().ok()),
                Some(farhelm_proto::BUILD_VERSION),
                "{uri} must carry the stamp the UI compares against its own"
            );
        }
    }

    /// The ways a WS attach's selector/lease/stream resolve to an `Attach`
    /// frame — no param (the legacy pre-M4 reading, and a grid stream),
    /// `?tab=` alone, `?lease=` alone, and `?stream=` naming either stream —
    /// share one assertion shape (the resolved `terminal`/`lease`/`stream`
    /// reaching the supervisor's `Attach`) and differ only in the query
    /// string and the expected values, so one parameterized test replaces
    /// near-identical ones. The stream cases matter because the helm never
    /// reads the session's kind: the viewer's `?stream=` is the only thing
    /// that tells the supervisor which stream to send (R-4DZA6).
    /// `term_ws_with_tab_and_lease_together_carries_both_on_one_attach`
    /// below is deliberately NOT folded in here: it is the one case whose
    /// entire point is that two fields combine on the SAME frame, which a
    /// shared loop body would only obscure.
    #[farhelm_testtrace::test]
    async fn term_ws_selector_and_lease_reach_the_attach_frame() {
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        use farhelm_proto::{ControlMsg, TerminalSelector};

        use farhelm_proto::StreamKind;

        let cases: [(&str, TerminalSelector, &str, StreamKind); 5] = [
            ("", TerminalSelector::Agent, "", StreamKind::Grid),
            (
                "?tab=tab-1",
                TerminalSelector::Tab { id: "tab-1".into() },
                "",
                StreamKind::Grid,
            ),
            (
                "?lease=client-abc",
                TerminalSelector::Agent,
                "client-abc",
                StreamKind::Grid,
            ),
            (
                "?stream=grid",
                TerminalSelector::Agent,
                "",
                StreamKind::Grid,
            ),
            (
                "?stream=direct_agent",
                TerminalSelector::Agent,
                "",
                StreamKind::DirectAgent,
            ),
        ];

        for (query, expected_terminal, expected_lease, expected_stream) in cases {
            let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
            let peer = tokio::spawn(async move {
                let (r, w) = tokio::io::split(peer_side);
                let mut reader = FrameReader::new(r);
                let mut writer = FrameWriter::new(w);
                handshake(&mut reader, &mut writer, "supervisor")
                    .await
                    .unwrap();
                let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
                let ControlMsg::Attach {
                    req_id,
                    channel,
                    terminal,
                    lease,
                    stream,
                    ..
                } = request
                else {
                    panic!("expected Attach, got {request:?}");
                };
                assert_eq!(terminal, expected_terminal, "for query {query:?}");
                assert_eq!(lease, expected_lease, "for query {query:?}");
                assert_eq!(stream, expected_stream, "for query {query:?}");
                writer
                    .write_control(&ControlMsg::Attached {
                        agent_instance: None,
                        req_id,
                        channel,
                        stream,
                    })
                    .await
                    .unwrap();
            });

            let mut harness = rest_harness::spliced_helm(client_side).await;
            let addr = harness.serve().await;
            let path = format!("/api/sessions/sess-1/term{query}");
            let (_ws, peer) = tokio::join!(connect_session(&harness, addr, &path), peer);
            peer.unwrap();
        }
    }

    /// A `?stream=direct_agent` attachment's input is judged as direct-agent
    /// input for attention: a `send_prompt` frame typed into a blocked
    /// session reaches the supervisor unchanged and clears the session's
    /// blocked mark (R-8XZ82, R-QFDQ8). Why: the helm reads only an input's
    /// `t` and must read it in the vocabulary the attachment negotiated; the
    /// same frame read as grid input decodes as nothing and would leave the
    /// user's answer to a blocked agent unnoticed.
    #[farhelm_testtrace::test]
    async fn a_direct_agent_attachments_prompt_clears_the_blocked_mark() {
        use farhelm_proto::direct_agent::DirectAgentInput;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        use farhelm_proto::{ControlMsg, StreamKind};

        let prompt = DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "go on".into(),
            attachments: vec![],
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        }
        .encode()
        .unwrap();
        assert!(
            serde_json::from_slice::<farhelm_proto::grid::GridInput>(&prompt).is_err(),
            "the premise: read as grid input, the frame is nothing"
        );
        let forwarded = prompt.clone();
        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::Attach {
                req_id,
                channel,
                stream,
                ..
            } = request
            else {
                panic!("expected Attach, got {request:?}");
            };
            assert_eq!(stream, StreamKind::DirectAgent);
            writer
                .write_control(&ControlMsg::Attached {
                    agent_instance: None,
                    req_id,
                    channel,
                    stream,
                })
                .await
                .unwrap();
            let input = tokio::time::timeout(Duration::from_secs(5), reader.read_frame())
                .await
                .expect("the prompt never reached the supervisor")
                .unwrap()
                .expect("the helm closed before forwarding the prompt");
            assert_eq!(input.channel, channel);
            assert_eq!(input.body, forwarded, "forwarded unread");
            // Hold the connection open until the test is done with the attachment.
            reader
        });

        let mut harness = rest_harness::spliced_helm(client_side).await;
        let host = rest_harness::local_id(&harness.store).await;
        let key = crate::store::SessionKey::new(host, "sess-1");
        assert!(
            harness
                .store
                .mark_blocked(&key)
                .await
                .unwrap()
                .newly_blocked,
            "the premise: the session is blocked"
        );
        let addr = harness.serve().await;
        let mut ws = connect_session(
            &harness,
            addr,
            "/api/sessions/sess-1/term?stream=direct_agent",
        )
        .await;
        ws.send(2, &prompt).await;
        let _reader = peer.await.unwrap();

        let keys = [key.clone()];
        let mut revisions = harness.manager.events().subscribe();
        let cleared = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                revisions.borrow_and_update();
                if harness
                    .store
                    .blocked_sessions(&keys)
                    .await
                    .unwrap()
                    .is_empty()
                {
                    return;
                }
                revisions.changed().await.unwrap();
            }
        })
        .await;
        assert!(cleared.is_ok(), "the prompt never cleared the blocked mark");
    }

    /// `?tab=<id>&lease=<id>` together must carry BOTH fields onto the
    /// SAME `Attach` — the parameterized selector test above deliberately
    /// covers each field in isolation, which would not catch a
    /// regression where handling one query param clobbers the other
    /// (e.g. an extractor path that overwrites `terminal` and forgets to
    /// also thread `lease`, or vice versa). Typing on that attachment
    /// must reset host idle time even though jobs in the tab don't.
    #[farhelm_testtrace::test]
    async fn term_ws_with_tab_and_lease_together_carries_both_on_one_attach() {
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        use farhelm_proto::{ControlMsg, TerminalSelector};

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::Attach {
                req_id,
                channel,
                terminal,
                lease,
                ..
            } = request
            else {
                panic!("expected Attach, got {request:?}");
            };
            assert_eq!(terminal, TerminalSelector::Tab { id: "tab-1".into() });
            assert_eq!(lease, "client-abc");
            writer
                .write_control(&ControlMsg::Attached {
                    agent_instance: None,
                    req_id,
                    channel,
                    stream: farhelm_proto::StreamKind::Grid,
                })
                .await
                .unwrap();
            writer
                .write_control(&ControlMsg::ReplayComplete { channel })
                .await
                .unwrap();
            (reader, writer, channel)
        });

        let mut harness = rest_harness::spliced_helm(client_side).await;
        let host = rest_harness::local_id(&harness.store).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(
                &harness,
                addr,
                "/api/sessions/sess-1/term?tab=tab-1&lease=client-abc"
            ),
            peer
        );
        let (mut reader, _writer, channel) = peer.unwrap();
        let (opcode, marker) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("tab replay never completed")
            .expect("socket closed before tab replay completed");
        assert_eq!(opcode, 1);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&marker).unwrap(),
            serde_json::json!({"type": "replay_complete"})
        );
        let generation = || harness.manager.activity().snapshot(host).generation;
        let before = generation();
        // The relay counts input after forwarding it. Seeing the next
        // frame proves it has handled the keystroke. Focus itself doesn't
        // count, so it can't stand in for a missed reset.
        for payload in [
            br#"{"t":"text","data":"a"}"#.as_slice(),
            br#"{"t":"focus","focused":true}"#.as_slice(),
        ] {
            ws.send(2, payload).await;
            let frame = tokio::time::timeout(Duration::from_secs(5), reader.read_frame())
                .await
                .expect("tab input never reached the supervisor")
                .unwrap()
                .expect("connection closed during tab input");
            assert_eq!(frame.channel, channel);
            assert_eq!(frame.body, payload);
        }
        assert_eq!(generation(), before + 1);
    }

    /// An unknown `?tab=` id must surface on the WebSocket exactly like
    /// any other attach failure (PLAN_M4.md item 5): a
    /// `{"type":"detached",...}` notice carrying the supervisor's own
    /// `NotFound` message, then the socket closes — never a bare
    /// disconnect a client would blame on the network instead of the
    /// session. The supervisor owns the real "does this tab exist" check
    /// (see `resolve_attach_request`'s docs, including for why `?tab=`
    /// gets no local shape check at all); this test is what proves its
    /// `NotFound` reaches the client rather than being swallowed
    /// somewhere in the WS plumbing this PR adds. The notice's code is
    /// `tab_closed`, because a tab the supervisor cannot find is gone and
    /// the client must stop trying to attach it (see
    /// `refused_as_missing_tab`). Both the notice recv
    /// AND the close recv are wrapped in a bounded timeout: a regression
    /// that left either one pending must fail this test, not hang it.
    #[farhelm_testtrace::test]
    async fn term_ws_with_unknown_tab_id_surfaces_the_supervisors_not_found_error() {
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};
        use farhelm_proto::{ControlMsg, ErrorKind, TerminalSelector};

        const SENTINEL: &str = "SENTINEL-tab-attach-6e21: no such tab";

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let request = parse_control(&reader.read_frame().await.unwrap().unwrap()).unwrap();
            let ControlMsg::Attach {
                req_id, terminal, ..
            } = request
            else {
                panic!("expected Attach, got {request:?}");
            };
            assert_eq!(
                terminal,
                TerminalSelector::Tab {
                    id: "no-such-tab".into()
                }
            );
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
        });

        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(
            connect_session(&harness, addr, "/api/sessions/sess-1/term?tab=no-such-tab"),
            peer
        );
        peer.unwrap();

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no detach notice arrived")
            .expect("socket closed before sending a notice");
        assert_eq!(opcode, 1, "the detach notice is a text frame");
        let notice: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert_eq!(notice["type"], "detached");
        assert!(
            notice["reason"].as_str().unwrap().contains(SENTINEL),
            "reason must carry the supervisor's own message: {notice}"
        );
        assert_eq!(
            notice["code"], "tab_closed",
            "a tab the supervisor says does not exist is closed, not a failed attempt: {notice}"
        );

        assert!(
            tokio::time::timeout(Duration::from_secs(5), ws.recv())
                .await
                .expect("socket never closed after the failed attach's notice")
                .is_none(),
            "the socket must close once the failed attach's notice is sent"
        );
    }

    /// Wait until the supervisor sees the real attach request. A scripted error supplies the reply origin.
    /// For transport loss the test closes the manager-side connection, since the splice outlives the scripted peer.
    async fn detach_notice_for_initial_attach_failure(
        path: &str,
        expected_terminal: TerminalSelector,
        reply: Option<(ErrorKind, bool)>,
    ) -> serde_json::Value {
        use farhelm_proto::ControlMsg;
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake, parse_control};

        let (client_side, peer_side) = tokio::io::duplex(64 * 1024);
        let peer = tokio::spawn(async move {
            let (r, w) = tokio::io::split(peer_side);
            let mut reader = FrameReader::new(r);
            let mut writer = FrameWriter::new(w);
            handshake(&mut reader, &mut writer, "supervisor")
                .await
                .unwrap();
            let frame = tokio::time::timeout(Duration::from_secs(5), reader.read_frame())
                .await
                .expect("the helm never sent Attach")
                .unwrap()
                .expect("the helm closed the connection before Attach");
            let request = parse_control(&frame).unwrap();
            let ControlMsg::Attach {
                req_id, terminal, ..
            } = request
            else {
                panic!("expected Attach, got {request:?}");
            };
            assert_eq!(
                terminal, expected_terminal,
                "the supervisor receives the requested terminal"
            );
            if let Some((kind, lasting_refusal)) = reply {
                writer
                    .write_control(&ControlMsg::Error {
                        create_unaccepted: false,
                        lasting_refusal,
                        req_id,
                        message: "scripted refusal".to_string(),
                        kind,
                    })
                    .await
                    .unwrap();
            }
        });

        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let (mut ws, peer) = tokio::join!(connect_session(&harness, addr, path), peer);
        peer.unwrap();
        if reply.is_none() {
            let local = rest_harness::local_id(&harness.store).await;
            harness.fleet.kill_connection(local);
        }
        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no detach notice arrived")
            .expect("socket closed before sending a notice");
        assert_eq!(opcode, 1, "the detach notice is a text frame");
        serde_json::from_slice(&payload).unwrap()
    }

    /// A supervisor's explicit unavailable reply and a dropped link while attaching can have similar user-facing
    /// reasons. The tab marker distinguishes their sources so a temporary outage keeps retrying. Main terminal
    /// errors retain the ordinary retry policy, since there is no other terminal to restore in their place. The
    /// helm's own refusal gives its words as they are, which the app's reconnect card shows (R-48MNQ).
    #[farhelm_testtrace::test]
    async fn only_an_explicit_unavailable_tab_reply_is_marked() {
        let main = "/api/sessions/sess-1/term";
        let tab = "/api/sessions/sess-1/term?tab=some-tab";
        for (path, reply, marked) in [
            (main, Some(ErrorKind::NotFound), false),
            (main, Some(ErrorKind::Unavailable), false),
            (tab, Some(ErrorKind::Unavailable), true),
            (tab, None, false),
        ] {
            let expected = if path == tab {
                TerminalSelector::Tab {
                    id: "some-tab".into(),
                }
            } else {
                TerminalSelector::Agent
            };
            let notice = detach_notice_for_initial_attach_failure(
                path,
                expected,
                reply.map(|kind| (kind, false)),
            )
            .await;
            assert!(notice.get("lasting_refusal").is_none(), "{notice}");
            assert_eq!(notice["type"], "detached");
            assert_eq!(notice["code"], "other", "{path} {reply:?}: {notice}");
            assert_eq!(
                notice["tab_unavailable"].as_bool(),
                marked.then_some(true),
                "{path} {reply:?}: {notice}"
            );
            let reason = notice["reason"].as_str().unwrap();
            let expected = if reply.is_some() {
                "scripted refusal"
            } else {
                "connection closed after the request was sent"
            };
            assert!(reason.contains(expected), "{path} {reply:?}: {notice}");
        }
        let query = TermQuery {
            cols: default_cols(),
            rows: default_rows(),
            tab: Some("some-tab".into()),
            lease: None,
            stream: None,
        };
        let error =
            SupervisorError::helm(ErrorKind::Unavailable, "host is disconnected".to_owned());
        assert!(matches!(
            refused_attach_notice(&error.into(), &query),
            TerminalServerMessage::Detached {
                code: Some(farhelm_proto::DetachCode::Other),
                tab_unavailable: false,
                lasting_refusal: false,
                reason,
            } if reason == "host is disconnected"
        ));
    }

    /// Identical reasons must produce different notices solely on the
    /// strength of the typed reply (R-W8BNX). Check the independent
    /// shell-tab marker too (R-2VD3M).
    #[farhelm_testtrace::test]
    async fn only_unavailable_attach_forwards_lasting_refusal() {
        let main = "/api/sessions/sess-1/term";
        let chat = "/api/sessions/sess-1/term?stream=direct_agent";
        let tab = "/api/sessions/sess-1/term?tab=some-tab";
        for (path, kind, marked, expected) in [
            (main, ErrorKind::Unavailable, true, true),
            (chat, ErrorKind::Unavailable, true, true),
            (chat, ErrorKind::Unavailable, false, false),
            (tab, ErrorKind::Unavailable, true, true),
            (main, ErrorKind::NotFound, true, false),
        ] {
            let terminal = if path == tab {
                TerminalSelector::Tab {
                    id: "some-tab".into(),
                }
            } else {
                TerminalSelector::Agent
            };
            let notice =
                detach_notice_for_initial_attach_failure(path, terminal, Some((kind, marked)))
                    .await;
            assert_eq!(notice["type"], "detached");
            assert_eq!(notice["code"], "other");
            assert_eq!(notice["reason"], "scripted refusal");
            assert_eq!(
                notice["tab_unavailable"].as_bool(),
                (path == tab).then_some(true)
            );
            assert_eq!(
                notice["lasting_refusal"].as_bool(),
                expected.then_some(true),
                "{path} {kind:?}: {notice}"
            );
        }
    }

    /// An explicit, empty `?lease=` (as opposed to no `?lease=` at all)
    /// must be REJECTED helm-side (`resolve_attach_request`'s asymmetry,
    /// item 5's own docs): the wire's empty lease IS the legal legacy
    /// meaning, so the supervisor cannot refuse it — accepting `?lease=`
    /// here would silently fold "this client explicitly opted into the
    /// un-leased singleton reading" back into "this client said nothing",
    /// which would make one session view's own terminal sockets take
    /// each other over. The failure path is the same detach-notice-then-
    /// close every other refusal in this file uses, and the scripted peer
    /// proves NO `Attach` ever left the helm for it.
    ///
    /// The no-`Attach` check runs AFTER the WS client has already
    /// observed both the notice and the socket's close — not a fixed
    /// timer racing the request (a flaw an earlier version of this class
    /// of test had for `?tab=`): by the time the client sees the close,
    /// `serve_term` has already returned, so anything it was ever going
    /// to send to the supervisor has already been sent, and checking for
    /// it needs no guess at how long "long enough" is.
    #[farhelm_testtrace::test]
    async fn term_ws_with_empty_lease_is_refused_locally_without_contacting_the_supervisor() {
        use farhelm_proto::io::{FrameReader, FrameWriter, handshake};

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

        let mut harness = rest_harness::spliced_helm(client_side).await;
        let addr = harness.serve().await;
        let mut ws = WsTestClient::connect(
            addr,
            &session_path(&harness, "/api/sessions/sess-1/term?lease="),
        )
        .await;

        let (opcode, payload) = tokio::time::timeout(Duration::from_secs(5), ws.recv())
            .await
            .expect("no detach notice arrived")
            .expect("socket closed before sending a notice");
        assert_eq!(opcode, 1, "the detach notice is a text frame");
        let notice: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert_eq!(notice["type"], "detached");
        assert!(
            notice["reason"]
                .as_str()
                .unwrap()
                .contains("must not be empty"),
            "reason must name the empty-lease shape problem: {notice}"
        );

        // Bounded, not indefinite: a regression that left the socket open
        // must fail this test rather than hang it.
        assert!(
            tokio::time::timeout(Duration::from_secs(5), ws.recv())
                .await
                .expect("socket never closed after the local refusal's notice")
                .is_none(),
            "the socket must close once the locally-refused attach's notice is sent"
        );

        // Only NOW — after both the notice and the close are observed, so
        // `serve_term` has already returned and anything it would ever
        // send has already been sent — check that no `Attach` reached the
        // peer. A short timeout suffices: nothing further can arrive at
        // this point, so this is not a race against the request, only a
        // way to turn "nothing queued" into an assertion without blocking
        // forever on a connection this test keeps open indefinitely.
        let mut reader = peer.await.unwrap();
        let got = tokio::time::timeout(Duration::from_millis(200), reader.read_frame()).await;
        assert!(
            got.is_err(),
            "an Attach reached the supervisor for an explicitly empty ?lease=, which must be \
             refused locally instead"
        );
    }

    // ---- Multi-host aggregation and routing (PLAN_M6.md item 5) ------
    //
    // Everything below stands the real serving path up over a scripted
    // FLEET rather than one connection (see `rest_harness`), because the
    // properties are about more than one host at a time: which rows appear
    // together and in what order, which of them are stale, and which host
    // an operation reaches.
}
