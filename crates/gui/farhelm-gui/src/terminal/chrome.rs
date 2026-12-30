//! What a session's main surface says about its stream, whichever surface it is: the pieces an attached terminal
//! ([`super::attached`]) and a directly integrated agent's view ([`crate::direct_agent`]) share.
//!
//! Both surfaces own one stream from the helm client, which is one state machine over two codecs, so both meet the
//! same outages and must tell the user about them the same way. Rather than a second copy of the terminal's notices,
//! the stream-agnostic parts live here, and the terminal's module docs ("The reconnect card", "The phase line",
//! "Protocol faults") stay the one explanation of how they behave:
//!
//! - **The red status band** ([`status_line`], [`status_banner`]): why the stream is stopped, with Reconnect where it
//!   waits for the user.
//! - **The reconnect card** ([`reconnect_card`], [`reconnect_line`]): the calm card over the kept screen while the
//!   stream retries (R-48MNQ), with its phase line (R-X2Z4P), the supplied reason and Reconnect
//!   now, drawn from the surface's [`Recovery`].
//! - **The hold** ([`Hold`], [`NoticeHold`]): how much of those notices the owner holds back while its own Restart or
//!   Delete explains what is happening.
//! - **The fault ladder** ([`fault_restart`], [`FAULTS_FORGOTTEN_AFTER`]): the six rungs a surface waits before
//!   reopening a stream it closed over a protocol fault, and the red band past them (R-MGAHC, R-QN2WF).
//! - **The host frame and the inert veil** ([`host_frame`], [`frame_color`], [`inert_scrim`]): the host-colored band
//!   around the surface (R-K76XK), the color it takes, and the dimming scrim a status card stands over.
//!
//! Each piece is a free function or a plain type, not a shared owner: the two surfaces keep their own state (a
//! terminal has views to stage and a size to fit, a transcript has neither), and only what they draw and decide from
//! it is shared. The element ids stay the terminal's, so tests and the test bridge find a card or a band by one
//! selector on either surface.
//!
//! The words are shared too, so they speak of the session and never of "this terminal": a directly integrated agent's
//! surface shows them unchanged.

use std::time::{Duration, Instant};

use farhelm_helm_client::terminal::{
    ReconnectOrigin, ReconnectPhase, ReconnectStatus, StreamState, TerminalLadder,
};
use farhelm_proto::DetachCode;
use farhelm_proto::host_appearance::HostColor;
use farhelm_proto::ui_channel::{HostView, PREFERENCES_KEY, Preferences, SessionRow};
use gpui::{
    AnyElement, App, Context, Div, ExternalPaths, InteractiveElement, IntoElement, ParentElement,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::components::{
    Banner, Button, HoverHelp, Role, Tier, scroll_from_controls, status_card, status_heading,
    unavailable_name,
};
use crate::focus;
use crate::host_text::{HostSentence, HostText};
use crate::{theme, ticker};

// ---- Words and ids -------------------------------------------------------------------------------------------------

/// A retry alone says nothing about whether waiting can help (R-48MNQ).
const UNAVAILABLE_TEXT: &str = "Session unavailable";
pub(crate) const RECONNECTING_TEXT: &str = "Session unavailable — reconnecting";

/// Even with a working connection, a slow reader can end an attachment.
pub(crate) const RECONNECT_EXPLANATION: &str = "Farhelm will keep trying automatically.";

/// The phase line's text size and the space between it and the explanation above it: `.session-unavailable-detail`'s
/// `font-size: 11.5px` and `margin-top: 7px`.
const RECONNECT_LINE_TEXT: f32 = 11.5;
const RECONNECT_LINE_GAP: f32 = 7.;

/// The explanation's id, for tests and the bridge.
pub(crate) const RECONNECT_EXPLANATION_ID: &str = "terminal-reconnect-explanation";

/// The phase line's id and selector (the old `.terminal-reconnect-status`), for tests and the bridge.
pub(crate) const RECONNECT_LINE_ID: &str = "terminal-reconnect-status";

/// The reason line's id and selector, for tests and the bridge.
pub(crate) const RECONNECT_REASON_ID: &str = "terminal-reconnect-reason";

/// Reconnect now's hover help, the old button's tooltip word for word.
const RECONNECT_NOW_HELP: &str = "Try reconnecting right away";

const RECONNECT_BUSY_HELP: &str = "A reconnect attempt is already underway";

/// Avoid flashing the button unavailable for an attempt that finishes almost immediately.
pub(crate) const RECONNECT_BUSY_DELAY: Duration = Duration::from_millis(250);

/// Reconnect now's id, which tests and the test bridge find it by.
pub(crate) const RECONNECT_NOW_ID: &str = "terminal-reconnect-now";

/// The reconnect card's selector, and its scrim's, for tests and the bridge.
pub(crate) const RECONNECT_CARD_ID: &str = "terminal-reconnect-card";
pub(crate) const RECONNECT_SCRIM_ID: &str = "terminal-reconnect-scrim";

/// The red status band's selector, for tests that must tell it from the reconnect card.
pub(crate) const STATUS_BANNER_ID: &str = "terminal-status-banner";

/// `.session-unavailable-card`'s `max-width: 42rem`.
const RECONNECT_CARD_MAX_WIDTH: f32 = 672.;

/// The reconnect overlay's `padding: 20px`, between the pane's edge and the card.
const RECONNECT_SCRIM_PADDING: f32 = 20.;

/// The status line's Reconnect's id, which tests find it by.
pub(crate) const STATUS_RECONNECT_ID: &str = "terminal-status-reconnect";

/// The status line's Reconnect's hover help. The old app's button in this place was Take control, offered only after
/// another client took the session over, and its help promised to detach that client. One UI holds the helm at a time,
/// so the button only attaches this view again (decided by the migration's orchestrator on 2026-11-15), and it takes
/// the word of the old app's other reattach button, the reconnect card's Reconnect now.
const STATUS_RECONNECT_HELP: &str = "Reconnect to this session";

/// The frame's selector, for tests and the bridge.
pub(crate) const HOST_FRAME_ID: &str = "terminal-host-frame";

/// The frame's width (`box-shadow: inset 0 0 0 4px`), inside the pane's padding.
pub(crate) const HOST_FRAME_WIDTH: f32 = 4.;

/// The inert surface's veil's element id, and the bridge's selector for it.
pub(crate) const INERT_SCRIM_ID: &str = "terminal-inert-scrim";

// ---- The hold ------------------------------------------------------------------------------------------------------

/// How much of a surface's own notices its owner holds back now (`AttachedTerminal::hold_notices`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    /// Nothing: every notice shows as the stream and the program are.
    #[default]
    Nothing,
    /// The reconnect card alone, while the owner's own request drops and reattaches the stream as a matter of course
    /// (a Restart of the session, whose relaunch moves the viewer with a detach that reconnects). The status line and
    /// the exit line still show.
    ReconnectCard,
    /// Every notice: the status line, the exit line and the reconnect card, for something that both kills the program
    /// and detaches the viewer (a Delete of the session).
    Everything,
}

/// Says, each time the surface draws, how much of its own notices is held back now (see
/// `AttachedTerminal::hold_notices`). Asked rather than told, so the answer comes from wherever the caller keeps it
/// and the surface keeps no copy that could go stale.
pub type NoticeHold = Box<dyn Fn(&App) -> Hold>;

// ---- The status band -----------------------------------------------------------------------------------------------

/// What the status line says, and whether it offers Reconnect. `reason` is the helm's or supervisor's own
/// explanation of a detach, which is host-supplied text and is drawn escaped after `words`.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusLine {
    pub words: SharedString,
    pub reason: Option<HostText>,
    pub offers_reconnect: bool,
}

/// What the red band says for a stream in `stream`, if anything. While live, catching up or retrying,
/// there is no red band. `fault` is the surface's stream error once protocol faults ran
/// past the restarts' bound, which wins over the stream's own state, since no stream is left then. `attached` says
/// the stream ever announced an attachment, which decides whether a closed tab explains itself.
///
/// The caller handles retirement: a retired surface says nothing.
pub(crate) fn status_line(
    stream: &StreamState,
    fault: Option<&SharedString>,
    attached: bool,
) -> Option<StatusLine> {
    let line = |words: String, reason, offers_reconnect| {
        Some(StatusLine {
            words: words.into(),
            reason,
            offers_reconnect,
        })
    };
    // Faults past the restarts' bound: nothing restarts by itself any more, so the band offers the user's Reconnect.
    if let Some(fault) = fault {
        return line(fault.to_string(), None, true);
    }
    match stream {
        // The reconnect card owns automatic retries, even after a lasting refusal (R-48MNQ).
        StreamState::Attaching | StreamState::Attached(_) | StreamState::Reconnecting { .. } => {
            None
        }
        // The helm client stops a stalled viewer and a refused attach until the user asks again, and nothing else can
        // ask it to (R-QT6HH: a viewer detached for stalling keeps its last screen and the reason, and "comes back only
        // when the user asks"), so every stopping detach and every refusal offers Reconnect. A closed tab is gone, so
        // there is nothing to reconnect to. A tab that was attached and then closed or reaped says nothing: the session
        // view drops it at the next pushed tab list, moments later, and R-X6VMT has a tab whose process exits on its
        // own "reaped silently: it disappears as if closed". A tab the helm never attached (one the supervisor cannot
        // find) still explains itself, or its pane would stay blank. Only a tab's stream is ever detached as closed.
        StreamState::Detached {
            code: Some(DetachCode::TabClosed),
            ..
        } if attached => None,
        // A stall says only that this view fell behind. Even a program that already exited can have
        // a stalled viewer. Replace the stock wire wording but keep any extra detail a host sends.
        StreamState::Detached {
            code: Some(DetachCode::Stalled),
            reason,
            ..
        } => {
            let words = "This view fell behind. Reconnect to catch up.";
            if reason == farhelm_proto::DETACH_REASON_STALLED {
                line(words.into(), None, true)
            } else {
                line(
                    format!("{words} "),
                    Some(HostText::from_host(reason.as_str())),
                    true,
                )
            }
        }
        StreamState::Detached { code, reason, .. } => line(
            "Detached: ".into(),
            Some(HostText::from_host(reason.as_str())),
            *code != Some(DetachCode::TabClosed),
        ),
        // The old app's words for a socket it could not open. The helm's status goes to the log, not the screen.
        StreamState::Refused { .. } => line("Connection error".into(), None, true),
        StreamState::Closed => line("Connection closed".into(), None, false),
    }
}

/// The status line drawn: the old terminal's red `.banner` (the shared [`Banner`]), with Reconnect in
/// `.banner-reclaim`'s place when `line` offers it and `reachable` (an inert surface's veil hides it, and Tab could
/// still reach a button under it). `reconnect` is the user's Reconnect.
pub(crate) fn status_banner(
    line: StatusLine,
    reachable: bool,
    reconnect: impl Fn(&mut App) + 'static,
) -> Banner {
    let mut sentence = HostSentence::new("terminal-status").text(line.words);
    if let Some(reason) = &line.reason {
        sentence = sentence.host(reason);
    }
    Banner::new(sentence).when(line.offers_reconnect && reachable, |banner| {
        banner.action(
            Button::new(
                STATUS_RECONNECT_ID,
                "Reconnect",
                HoverHelp::tooltip(STATUS_RECONNECT_HELP),
                Role::Button,
            )
            .on_click(move |_, _, cx| reconnect(cx)),
        )
    })
}

/// Describe only signals whose numbers agree on Linux and macOS. The number came from
/// the host, which needn't run the same OS as this app. For other numbers the terminal
/// and the transcript keep their respective numeric exit lines.
pub(crate) fn signal_exit(subject: &str, signal: i32) -> Option<String> {
    // Even fault signals can be sent explicitly. The exit status tells us which
    // signal arrived, but can't tell us whether the program actually faulted.
    let named = |name: &str| Some(format!("{subject} received signal {signal} ({name})"));
    let description = match signal {
        1 => "received a hangup",
        2 => "was interrupted",
        3 => "was asked to quit",
        4 => return named("illegal instruction"),
        6 => "aborted",
        8 => return named("arithmetic error"),
        // The signal says nothing about who sent it. Running out of memory is
        // one possibility worth checking on the host.
        9 => {
            return Some(format!(
                "{subject} was killed (signal 9). The host may have run out of memory."
            ));
        }
        11 => return named("invalid memory access"),
        13 => return named("broken pipe"),
        14 => "received an alarm",
        15 => "was asked to stop",
        _ => return None,
    };
    Some(format!("{subject} {description} (signal {signal})"))
}

// ---- The reconnect card --------------------------------------------------------------------------------------------

/// Keep the classification with the host's words so that replacing or clearing the reason
/// also retires the previous refusal's advice and presentation (R-GRV1B).
#[derive(Clone, Debug)]
pub(crate) struct RecoveryReason {
    origin: ReconnectOrigin,
    words: HostText,
    lasting_refusal: bool,
}

impl RecoveryReason {
    /// Both an initial refusal and a live disconnect can start at attempt one.
    /// Only the stream can tell them apart or identify a lasting refusal.
    pub(crate) fn from_report(
        origin: ReconnectOrigin,
        words: Option<&str>,
        lasting_refusal: bool,
    ) -> Option<Self> {
        let words = words.filter(|words| !words.trim().is_empty())?;
        Some(Self {
            origin,
            words: HostText::from_host(words),
            lasting_refusal,
        })
    }
}

/// Each report replaces the reconnect card's phase and reason. The attempt's start survives further
/// reports and the catch-up after attachment, so neither postpones the busy indication (R-CSP8M).
#[derive(Clone, Debug)]
pub(crate) struct Recovery {
    /// What the phase line says.
    pub(crate) status: ReconnectStatus,
    pub(crate) reason: Option<RecoveryReason>,
    attempt_since: Option<Instant>,
}

impl Recovery {
    /// Only a scheduled wait separates attempts on the card. A protocol fault schedules one
    /// locally, with no refusal to report.
    pub(crate) fn reported(
        status: ReconnectStatus,
        reason: Option<RecoveryReason>,
        previous: Option<&Self>,
        now: Instant,
    ) -> Recovery {
        Recovery {
            status,
            reason,
            attempt_since: status
                .next_attempt_in
                .is_none()
                .then(|| previous.and_then(|old| old.attempt_since).unwrap_or(now)),
        }
    }

    /// The heading and both views' animation handles follow the same evidence.
    /// This has no say in whether the stream retries.
    pub(crate) fn lasting_refusal(&self) -> bool {
        self.reason
            .as_ref()
            .is_some_and(|reason| reason.lasting_refusal)
    }

    /// A local restart opens a fresh stream, which won't report the end of the wait we scheduled.
    pub(crate) fn start_attempt(&mut self, now: Instant) {
        self.status.next_attempt_in = None;
        self.attempt_since = Some(now);
    }

    /// Time until the button changes. Zero means already busy, absent means between attempts.
    fn busy_remaining(&self, now: Instant) -> Option<Duration> {
        self.attempt_since
            .map(|start| RECONNECT_BUSY_DELAY.saturating_sub(now.saturating_duration_since(start)))
    }

    fn is_busy(&self, now: Instant) -> bool {
        self.busy_remaining(now) == Some(Duration::ZERO)
    }
}

/// Wake the card once even when the spinner is still. The view owns this deadline only while
/// drawn. On return from a hidden tab the attempt may already have crossed the threshold.
pub(crate) fn busy_deadline<T: 'static>(
    card: Option<&Recovery>,
    cx: &mut Context<T>,
) -> Option<ticker::Deadline> {
    let left = card?.busy_remaining(cx.background_executor().now())?;
    let view = cx.entity_id();
    (!left.is_zero()).then(|| ticker::after(left, cx, move |cx| cx.notify(view)))
}

/// The phase line shows what Farhelm is trying and when. A program that stopped reading
/// input can cause a disconnect even while the host is online.
/// Only the retrying lines carry the attempt, and only the waits carry the seconds.
pub(crate) fn reconnect_line(status: ReconnectStatus, lasting: bool) -> String {
    let ReconnectStatus {
        attempt: n,
        of,
        phase,
        next_attempt_in,
    } = status;
    match (phase, next_attempt_in.map(rounded_seconds)) {
        (ReconnectPhase::Retrying, None) if lasting => {
            format!("Checking again (attempt {n} of {of})…")
        }
        (ReconnectPhase::Retrying, Some(seconds)) if lasting => {
            format!("Next check in {seconds}s (attempt {n} of {of})")
        }
        (ReconnectPhase::Probing, None) if lasting => "Checking again…".to_owned(),
        (ReconnectPhase::Probing, Some(seconds)) if lasting => format!("Checking every {seconds}s"),
        (ReconnectPhase::Retrying, None) => format!("Reconnecting (attempt {n} of {of})…"),
        (ReconnectPhase::Retrying, Some(seconds)) => {
            format!("Reconnecting in {seconds}s (attempt {n} of {of})…")
        }
        (ReconnectPhase::Probing, None) => {
            "Checking whether the session is reachable again…".to_owned()
        }
        (ReconnectPhase::Probing, Some(seconds)) => {
            format!("Retrying every {seconds}s")
        }
    }
}

/// `wait` in whole seconds, rounded to the nearest with a half second rounding up: the old card's
/// `Math.round(delayMs / 1000)`, so the ladder's first rung reads "1s" rather than "0s".
fn rounded_seconds(wait: Duration) -> u128 {
    (wait.as_millis() + 500) / 1000
}

/// The reconnect card over its scrim. A lasting refusal puts the host's explanation
/// in place of the usual reassurance and leaves only the phase line to describe retries.
/// Reconnect now calls `reconnect_now` unless the attempt has made the button unavailable (R-CSP8M).
/// `scroll` is the card's own scroll position, which the owner keeps across frames and makes anew per outage.
///
/// The card takes the pointer, so it hides the surface's own drop target under it; `dropped` is the surface's drop
/// handler, so a file dropped on the card is refused (the surface is reconnecting) rather than lost.
///
/// Its lines are there for a screen reader to read, and none is announced: the phase line changes with every attempt,
/// and each would interrupt (R-AMCX3).
///
/// The button is the component layer's neutral tier in its compact geometry, the closest to the old
/// `.terminal-reconnect-now` (12 pixels of text, `padding: 1px 8px`); it keeps the component's own text size and its
/// 2-pixel padding.
pub(crate) fn reconnect_card(
    step: u8,
    recovery: &Recovery,
    scroll: &ScrollHandle,
    reconnect_now: impl Fn(&mut App) + 'static,
    dropped: impl Fn(&ExternalPaths, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let palette = theme::palette(cx);
    let lasting = recovery.lasting_refusal();
    let heading = if lasting {
        UNAVAILABLE_TEXT
    } else {
        RECONNECTING_TEXT
    };
    let busy = recovery.is_busy(cx.background_executor().now());
    let help = if busy {
        RECONNECT_BUSY_HELP
    } else {
        RECONNECT_NOW_HELP
    };
    let button = Button::new(
        RECONNECT_NOW_ID,
        "Reconnect now",
        HoverHelp::tooltip(help),
        Role::Button,
    )
    .when(busy, |button| {
        button
            .busy(true)
            .accessible_name(unavailable_name("Reconnect now", help))
    })
    .tier(Tier::Neutral)
    .compact()
    .on_click(move |_, _, cx| reconnect_now(cx));
    let card = status_card(cx)
        .id("terminal-reconnect-card")
        .debug_selector(|| RECONNECT_CARD_ID.into())
        // `max-width: min(42rem, 100%)`: the cap, and the scrim's row shrinks the card to a narrower pane, wrapping
        // its words. A fitting card is centered, and a pane too short for it scrolls the card rather than cutting
        // off its button; the scroll region lets Tab onto the button bring it into view.
        .max_w(px(RECONNECT_CARD_MAX_WIDTH))
        .max_h_full()
        .overflow_y_scroll()
        // The card takes the pointer: a press on its words must not reach the screen behind it. The scrim around
        // it does not (see the module docs).
        .occlude()
        .on_drop(dropped)
        .child(status_heading((!lasting).then_some(step), heading, cx))
        .when(!lasting, |card| {
            card.child(
                div()
                    .mt(px(9.))
                    .text_size(px(12.))
                    .text_color(theme::color(palette.fg_1))
                    .child(HostSentence::new(RECONNECT_EXPLANATION_ID).text(RECONNECT_EXPLANATION)),
            )
        })
        .when_some(recovery.reason.as_ref(), |card, reason| {
            card.child(
                div()
                    .debug_selector(|| RECONNECT_REASON_ID.into())
                    .mt(px(RECONNECT_LINE_GAP))
                    .text_size(px(if lasting { 12. } else { RECONNECT_LINE_TEXT }))
                    .text_color(theme::color(if lasting {
                        palette.fg_1
                    } else {
                        palette.fg_2
                    }))
                    .child(
                        HostSentence::new(RECONNECT_REASON_ID)
                            .text(match reason.origin {
                                ReconnectOrigin::LiveDisconnect => "Disconnected: ",
                                ReconnectOrigin::InitialRefusal => "Could not connect: ",
                                ReconnectOrigin::FailedRetry => "Last attempt failed: ",
                            })
                            .host(&reason.words),
                    ),
            )
        })
        .child(
            div()
                .debug_selector(|| RECONNECT_LINE_ID.into())
                .mt(px(RECONNECT_LINE_GAP))
                .text_size(px(RECONNECT_LINE_TEXT))
                .text_color(theme::color(palette.fg_2))
                .child(
                    HostSentence::new(RECONNECT_LINE_ID)
                        .text(reconnect_line(recovery.status, lasting)),
                ),
        )
        .child(div().mt(px(10.)).flex().child(button));
    // Tab onto Reconnect now scrolls the button into view, which in a short pane scrolls the heading and the
    // explanation above it out of view. Page Up, Page Down, Home and End from the button scroll the card, so the
    // keyboard can bring them back as the wheel can (R-W4PPP).
    let card = scroll_from_controls(card, scroll);
    // No listener, no focus tracking and no occlusion, so GPUI gives the scrim no hitbox, as the Delete scrim has
    // none: a press beside the card reaches the surface.
    div()
        .id("terminal-reconnect-scrim")
        .debug_selector(|| RECONNECT_SCRIM_ID.into())
        .role(Role::Status)
        .aria_label(heading)
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .flex()
        .items_center()
        .justify_center()
        .p(px(RECONNECT_SCRIM_PADDING))
        .bg(theme::color(palette.scrim))
        .child(focus::scroll_region(card, scroll))
        .into_any_element()
}

// ---- The fault ladder ----------------------------------------------------------------------------------------------

/// How long after a restart's replay goes live, with no fault since, its fault count starts over (see "Protocol
/// faults" in the attached terminal's module docs). Not as soon as the replay completes: a peer that faults on live
/// output right after every replay would then loop on the first rung, a full replay every half second, forever. As
/// long as the ladder's longest active retry, so a peer that faults again within that time keeps climbing the rungs
/// rather than starting over at the first; the length is a judgment, not a measurement.
pub(crate) const FAULTS_FORGOTTEN_AFTER: Duration = Duration::from_secs(15);

/// What a surface's stream error names when the helm client reported a message it could not decode
/// ([`farhelm_helm_client::terminal::StreamEvent::ProtocolFault`], R-6TMK4): "Terminal stream error: an undecodable
/// message", say. The app's own words, because the event carries none: the decoder's error can quote the peer's bytes,
/// and the band shows only text the app wrote.
pub(crate) const UNDECODABLE: &str = "unreadable stream data";

/// Where the `faults`-th protocol fault in a row (counted from 1) leaves the surface: the recovery report for the
/// restart it waits for, on the stream ladder's active rungs, or `None` past the last of them, when the red band
/// takes over (R-MGAHC). There is no probing phase as for a lost network: a peer that breaks the format on every
/// replay does not get better with time.
pub(crate) fn fault_restart(faults: u32) -> Option<ReconnectStatus> {
    let rungs = TerminalLadder::default().retries;
    let of = u32::try_from(rungs.len()).unwrap_or(u32::MAX);
    let wait = usize::try_from(faults.checked_sub(1)?)
        .ok()
        .and_then(|index| rungs.get(index).copied())?;
    Some(ReconnectStatus {
        attempt: faults,
        of,
        phase: ReconnectPhase::Retrying,
        next_attempt_in: Some(wait),
    })
}

// ---- The frame and the veil ----------------------------------------------------------------------------------------

/// The thin frame around a session's main surface in its host's identity color: a 4-pixel band inside the pane's
/// padding, as the old app drew it (an inset shadow over the terminal's padding, so the content neither moves nor
/// shrinks, R-K76XK). It takes no pointer: it draws no hitbox.
pub(crate) fn host_frame(color: HostColor, cx: &App) -> AnyElement {
    div()
        .debug_selector(|| HOST_FRAME_ID.into())
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .border(px(HOST_FRAME_WIDTH))
        .border_color(theme::color(crate::hosts::identity::tint(
            color,
            theme::palette(cx),
        )))
        .into_any_element()
}

/// The color the thin frame around session `session`'s main surface takes (R-64VZZ: "when on, every session's thin
/// terminal frame takes its host icon's color"): its host's identity color while the shared preference (R-VBCAF) is on,
/// the default color drawing in the ordinary foreground; `None` while the preference is off or unset (it starts off),
/// or the session or its host is not listed. Only the frame changes: the surface's background, palette and size stay
/// as they are. Read from the pushed state, so an owner asks again whenever the store changes.
pub(crate) fn frame_color(session: &str, cx: &App) -> Option<HostColor> {
    let store = crate::session::current_store(cx)?;
    let collections = store.read(cx).collections();
    let on = collections
        .get::<Preferences>(PREFERENCES_KEY)
        .and_then(|preferences| preferences.color_terminal_frames)
        == Some(true);
    if !on {
        return None;
    }
    let row = collections.get::<SessionRow>(session)?;
    collections
        .get::<HostView>(&HostView::key(row.host))
        .map(|host| host.color)
}

/// The veil over an inert surface: the old terminal scrim (`--scrim`) across the whole pane, status line included,
/// taking every press, hover and wheel turn, so the surface under it is seen and not touched.
pub(crate) fn inert_scrim(cx: &App) -> Div {
    div()
        .debug_selector(|| INERT_SCRIM_ID.into())
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .bg(theme::color(theme::palette(cx).scrim))
        .occlude()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::layers;
    use crate::test_support::{self, advance, click, keys, settle};
    use farhelm_helm_client::fake::terminal::{FakeStream, FakeStreamRequest};
    use gpui::{Modifiers, VisualTestContext};

    /// Read the last draw, without requesting one. An extra frame here would hide a missed
    /// deadline, especially when reduced motion leaves no spinner to redraw the card.
    pub(crate) fn check_button(cx: &mut VisualTestContext, busy: bool) {
        cx.update(|window, _| {
            let button = window
                .driver_nodes()
                .iter()
                .find(|node| node.element_id.as_deref() == Some(RECONNECT_NOW_ID))
                .expect("Reconnect now on the card");
            assert_eq!(button.disabled, busy);
            let name = if busy {
                "Reconnect now: a reconnect attempt is already underway"
            } else {
                "Reconnect now"
            };
            assert_eq!(button.label.as_deref(), Some(name));
        });
    }

    /// Hover afresh to check the busy button's help without picking up
    /// a tooltip left over from the previous state (R-KYSGE).
    pub(crate) fn check_busy_help(cx: &mut VisualTestContext) {
        check_button(cx, true);
        let away = test_support::center(cx, RECONNECT_CARD_ID);
        cx.simulate_mouse_move(away, None, Modifiers::none());
        settle(cx);
        let at = test_support::center(cx, RECONNECT_NOW_ID);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        advance(cx, layers::HOVER_DELAY);
        let shown = cx.update(|window, cx| layers::shown_tooltip(window, cx));
        assert_eq!(
            shown.as_ref().map(|help| help.text.as_ref()),
            Some(RECONNECT_BUSY_HELP)
        );
    }

    /// Both surfaces get the same ladder from the fake. Exercise a short attempt and two long
    /// ones, including a manual retry. Inspect requests because a stream ignores a retry it
    /// receives mid-attempt, which would otherwise hide a press getting past the busy button.
    pub(crate) fn check_retries<I, O>(cx: &mut VisualTestContext, stream: &mut FakeStream<I, O>) {
        cx.update(|window, cx| {
            window.set_driver_enabled(true);
            ticker::set_reduced_motion(true, cx);
        });
        stream.drop_proven_link();
        settle(cx);
        check_button(cx, false);
        let focused = |cx: &mut VisualTestContext| {
            assert_eq!(
                test_support::focused_id(cx).as_deref(),
                Some(RECONNECT_NOW_ID)
            );
        };
        keys(cx, "shift-tab");
        focused(cx);
        stream.received();
        advance(cx, RECONNECT_BUSY_DELAY);
        check_button(cx, true);
        focused(cx);
        click(cx, RECONNECT_NOW_ID);
        keys(cx, "enter space");
        focused(cx);
        assert!(
            !stream
                .received()
                .iter()
                .any(|request| matches!(request, FakeStreamRequest::ReconnectNow))
        );

        stream.drop_link();
        settle(cx);
        check_button(cx, false);
        focused(cx);
        keys(cx, "enter");
        assert!(
            stream
                .received()
                .iter()
                .any(|request| matches!(request, FakeStreamRequest::ReconnectNow))
        );
        settle(cx);
        advance(cx, RECONNECT_BUSY_DELAY - Duration::from_millis(1));
        check_button(cx, false);
        stream.drop_link();
        settle(cx);
        advance(cx, RECONNECT_BUSY_DELAY);
        check_button(cx, false);

        stream.end_wait();
        settle(cx);
        check_button(cx, false);
        advance(cx, RECONNECT_BUSY_DELAY);
        check_button(cx, true);
        focused(cx);
        // Moving the pointer alone can't dismiss help that keyboard focus
        // owns. Leave the button before checking its new hover text (R-AXZPT).
        keys(cx, "tab");
        check_busy_help(cx);
    }

    /// Exercise the same sequence on both codecs. A still spinner and a dropped
    /// animation subscription are different things, so check the glyph and the owner
    /// separately. Leave the last probe in flight for the caller's successful replay.
    pub(crate) fn check_lasting_refusal<I, O>(
        cx: &mut VisualTestContext,
        stream: &mut FakeStream<I, O>,
        open: impl Fn(&mut FakeStream<I, O>),
        holds_spinner: impl Fn(&App) -> bool,
    ) {
        cx.update(|window, cx| {
            window.set_driver_enabled(true);
            ticker::set_active_override(Some(true), cx);
        });
        let check = |cx: &mut VisualTestContext, lasting: bool, reason: &str, phase: &str| {
            settle(cx);
            let nodes = test_support::frame(cx);
            let words = crate::session_list::tests::painted(&nodes);
            let spoken = |id: &str| {
                nodes
                    .iter()
                    .find(|node| node.element_id.as_deref() == Some(id))
                    .and_then(test_support::spoken)
            };
            let heading = if lasting {
                "Session unavailable"
            } else {
                RECONNECTING_TEXT
            };
            assert!(words.iter().any(|word| word == heading), "{words:?}");
            assert_eq!(spoken(RECONNECT_SCRIM_ID), Some(heading));
            assert_eq!(spoken(RECONNECT_REASON_ID), Some(reason));
            assert_eq!(spoken(RECONNECT_LINE_ID), Some(phase));
            assert!(words.iter().any(|word| word == phase), "{words:?}");
            assert_eq!(
                words.iter().any(|word| word == RECONNECT_EXPLANATION),
                !lasting
            );
            assert_eq!(
                cx.debug_bounds("status-heading-spinner").is_some(),
                !lasting
            );
            assert_eq!(cx.update(|_, cx| holds_spinner(cx)), !lasting);
            assert!(cx.debug_bounds(STATUS_BANNER_ID).is_none());
        };
        const WORDS: &str = "Update Farhelm on this host.";
        const FIRST: &str = "Could not connect: Update Farhelm on this host.";
        open(stream);
        stream.refuse_lasting_attach(WORDS);
        check(cx, true, FIRST, "Next check in 1s (attempt 1 of 6)");
        check_button(cx, false);
        click(cx, RECONNECT_NOW_ID);
        assert!(
            stream
                .received()
                .iter()
                .any(|request| matches!(request, FakeStreamRequest::ReconnectNow))
        );
        check(cx, true, FIRST, "Checking again (attempt 1 of 6)…");
        advance(cx, RECONNECT_BUSY_DELAY);
        check_button(cx, true);

        // An older host can send the same words without classifying the refusal.
        open(stream);
        stream.detach(Some(DetachCode::Other), WORDS);
        check(
            cx,
            false,
            "Last attempt failed: Update Farhelm on this host.",
            "Reconnecting in 1s (attempt 2 of 6)…",
        );
        check_button(cx, false);

        cx.update(|_, cx| ticker::set_reduced_motion(true, cx));
        for attempt in 3..=8 {
            open(stream);
            stream.refuse_lasting_attach("Check the folder\u{202e}.");
            settle(cx);
            if attempt >= 7 {
                let reason = "Last attempt failed: Check the folder<U+202E>.";
                check(cx, true, reason, "Checking every 30s");
                stream.end_wait();
                check(cx, true, reason, "Checking again…");
            }
        }
    }

    /// An explicit signal looks just like a fault in the exit status. Name the signal
    /// without claiming the program ran a particular instruction or wrote to a pipe.
    #[test]
    fn signal_exits_name_the_signal_without_diagnosing_a_fault() {
        for (signal, name) in [
            (4, "illegal instruction"),
            (8, "arithmetic error"),
            (11, "invalid memory access"),
            (13, "broken pipe"),
        ] {
            assert_eq!(
                signal_exit("The process", signal),
                Some(format!("The process received signal {signal} ({name})"))
            );
        }
    }

    /// The fault ladder is shared by the terminal and the direct-agent view, so its numbers are pinned here once:
    /// faults 1 to 6 wait the stream ladder's six active rungs in order, numbered "of 6", and the seventh has no
    /// restart (the red band, R-MGAHC). A zero count is no fault at all.
    #[test]
    fn faults_wait_the_six_rungs_and_the_seventh_stops() {
        let waits: Vec<_> = (1..=6)
            .map(|fault| fault_restart(fault).and_then(|status| status.next_attempt_in))
            .collect();
        let expected: Vec<_> = TerminalLadder::default()
            .retries
            .into_iter()
            .map(Some)
            .collect();
        assert_eq!(waits, expected);
        assert_eq!(
            fault_restart(3).map(|status| (status.attempt, status.of)),
            Some((3, 6))
        );
        assert_eq!(fault_restart(7), None);
        assert_eq!(fault_restart(0), None);
    }
}
