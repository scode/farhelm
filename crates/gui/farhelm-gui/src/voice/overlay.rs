//! The terminal draws the recording over its grid. A direct agent can give
//! the same controls a row without changing a remote program's screen size.
//! Both surfaces leave menus, keyboard focus and hover help to the usual owners.
//!
//! A kept recording's bar takes the same place whenever no recording pill is there. The pill follows the surface that
//! took the gesture. The bar follows the session, because a Restart replaces the surface and must not hide it.

use std::time::Duration;

use farhelm_proto::ui_channel::{PREFERENCES_KEY, Preferences};
use gpui::{
    App, AppContext as _, Context, Div, EntityId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, RenderOnce, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, accesskit::Live, div, prelude::FluentBuilder as _,
    px, relative,
};

use super::controller::{self, Phase, Status};
use super::files::{Stopped, Undelivered};
use super::recordings::{self, Kept, RecordingId};
use crate::assets::Icon;
use crate::components::{self, Button, HoverHelp, MenuItem, Role, ScrollBox, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText, Line, announced};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::notices::{self, Notice};
use crate::operations::{NotStarted, OpKey, Outcome};
use crate::theme::{self, metrics};
use crate::{session, ticker};

pub(crate) const DETAILS_ID: &str = "session-details-mic";

/// Only the surface that took the gesture should draw the controls. A parked
/// surface can still have a live entity while a different one is recording.
pub(crate) fn for_surface(id: EntityId, cx: &App) -> Option<Status> {
    controller::status(cx).filter(|status| status.target == id)
}

/// The ticker notifies this element state only on actual animation ticks.
/// Reading the atomic on every terminal redraw would animate at the rate of
/// terminal output, even with reduced motion enabled.
struct Meter {
    _ticks: ticker::Animating,
    _observe: gpui::Subscription,
    rms: f32,
}

impl Meter {
    /// Keep the first level until the next delivered tick. The state is
    /// keyed by stream so a switch can never reuse the previous input.
    fn start(window: &Window, level: super::Level, cx: &mut Context<Self>) -> Self {
        Self {
            rms: level.read(),
            _ticks: ticker::animate(window, cx),
            _observe: cx.observe_self(move |meter, _| meter.rms = level.read()),
        }
    }
}

/// The direct-agent view holds one one-second clock for its live counts,
/// this recording's included, and lends it here. Reuse it while present so
/// a single tick wakes the surface only once.
pub(crate) enum Placement<'a> {
    Terminal,
    AboveComposer {
        clock: Option<&'a ticker::Clock>,
        asking: bool,
    },
}

/// Leave room for the widest input label, elapsed time and the hint or both
/// buttons at the pane's 320 px floor. A compact hands-free row wraps once (two 27 px controls,
/// plus the border). Longer notices get a two-line scrolling box instead
/// of taking space from the answers. The regular bar can wrap twice,
/// with 8 px gaps and 13 px of padding and border in all. Budget each
/// state's tallest form so the cap stays put as the elapsed time grows.
/// Keep a compact hold within 66 px so a 420 px pane still has the 354 px
/// the editor reserves for a slash menu and permission controls.
/// Persistent errors must leave room for questions even if never dismissed.
pub(crate) fn composer_room(status: &Status, asking: bool) -> f32 {
    if asking && status.dismiss.is_some() {
        return kept_room(true);
    }
    // Beside a question the warning shares a row. Elsewhere it takes a line and the gap above it.
    let extra = if status.not_saved && !asking {
        HINT_LINE + 8.
    } else {
        0.
    };
    if status.cancel_hint() {
        // A hold has just one button. Even at 320 px, readiness, meter and
        // time fit together, leaving the picker a row of its own. The compact
        // bar has 304 px for one line of Inter. Allow two in the padded bar.
        return if asking {
            3. + 17. + 27. + HINT_LINE
        } else {
            13. + 17. + 27. + 2. * 8. + 2. * HINT_LINE + extra
        };
    }
    match (asking, &status.phase) {
        (true, Phase::Opening | Phase::Listening { .. }) => 57.,
        (true, _) => 78.,
        (false, Phase::Note(_)) => 13. + 48.,
        (false, Phase::Error(_)) => 13. + 48. + 8. + 27.,
        (false, Phase::Opening | Phase::Listening { .. }) => 13. + 3. * 27. + 2. * 8. + extra,
    }
}

/// Room for a kept bar in its tallest form at the pane's 320 px floor: the message box, one row of buttons (they need
/// 260 of the 304 px), and the regular bar's gap, padding and border. Like a microphone error, this bar stays until
/// the user deals with it, so beside a question it has to leave the same room as a compact hold.
pub(crate) fn kept_room(asking: bool) -> f32 {
    if asking {
        3. + KEPT_TEXT_COMPACT + 27.
    } else {
        13. + KEPT_TEXT + 8. + 27.
    }
}

/// Four lines, or two beside a question. Longer text scrolls inside the box.
const KEPT_TEXT: f32 = 4. * HINT_LINE;
const KEPT_TEXT_COMPACT: f32 = 2. * HINT_LINE;

/// Why a surface can't take a kept recording right now (`voice_accepts_kept`). A disabled button has to say what to do
/// about it, and a recording that was on its way has to say what happened, so each case has words for both.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Refusal {
    /// Nothing but a Restart brings the agent back.
    AgentEnded,
    /// The connection can return by itself.
    Disconnected,
    /// The chat's draft holds as many attachments as it can.
    Full,
    /// Replace holds the prompt read-only even if the agent is still running.
    Replacing,
    /// Changing the model won't help with this agent.
    Unsupported,
}

impl Refusal {
    /// A recording can outlive its original session. Check the receiving agent even when
    /// the user has already recorded the audio elsewhere (R-27FD6).
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn check_agent(kind: farhelm_proto::AgentKind) -> Result<(), Self> {
        use farhelm_proto::AgentKind;
        match kind {
            AgentKind::ClaudeDirect => Err(Self::Unsupported),
            AgentKind::Claude
            | AgentKind::Codex
            | AgentKind::CodexDirect
            | AgentKind::Goose
            | AgentKind::Pi
            | AgentKind::Omp
            | AgentKind::Grok
            | AgentKind::Antigravity
            | AgentKind::AntigravityAcp
            | AgentKind::Muse
            | AgentKind::Custom
            | AgentKind::Generic => Ok(()),
        }
    }

    /// A refused shortcut and the disabled buttons on the bar or notice share the same advice.
    pub(crate) fn help(self) -> String {
        match self {
            Self::AgentEnded => "Restart the agent first".to_owned(),
            Self::Disconnected => "Wait for Farhelm to reconnect, or resume the host".to_owned(),
            Self::Full => crate::direct_agent::view::slots_full(),
            Self::Replacing => {
                "The session's prompt box is read-only until Replace finishes or is canceled."
                    .to_owned()
            }
            Self::Unsupported => {
                "Claude (Farhelm) doesn't support dictation. Type your prompt instead.".into()
            }
        }
    }

    /// The reason on a recording that the user had already sent. The same refusal can
    /// arrive as the microphone closes or after the host has the file.
    pub(crate) fn stopped(self) -> Stopped {
        match self {
            Self::AgentEnded => Stopped::NotSent(Undelivered::AgentEnded),
            Self::Disconnected => Stopped::NotSent(Undelivered::Disconnected),
            Self::Full => Stopped::NotSent(Undelivered::Full),
            Self::Replacing => Stopped::Microphone(Stopped::NOT_SENT_REPLACING.into()),
            // Both paths into capture check the agent, and the same surface must still
            // be open at handoff. Keep a readable reason if that invariant ever breaks.
            Self::Unsupported => Stopped::UploadRefused(self.help()),
        }
    }
}

/// The first line while the recording is on its way. There is nothing to decide until that ends.
const UPLOADING: &str = "Uploading the recording…";

const CANCEL_HINT: &str = "Keep holding and press any other key to cancel.";
const NOT_SAVED: &str = "Not saved. Quitting loses this recording.";
const HINT_LINE: f32 = 17.;

/// A separate live status. Its name and value stay the same even if a permission request makes the visible
/// warning shorter. Changing the readiness text instead would announce Listening again (R-EF4P7).
#[derive(IntoElement)]
struct SaveWarning {
    compact: bool,
    ink: theme::Token,
}

impl RenderOnce for SaveWarning {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = SharedString::from("voice-not-saved");
        let warning = announced(
            div()
                .id(id.clone())
                .role(Role::Status)
                .aria_label(NOT_SAVED)
                .aria_value(NOT_SAVED),
            Live::Polite,
        )
        .font_family(crate::assets::UI_FONT)
        .text_color(theme::color(self.ink))
        .text_size(metrics::TEXT_SM)
        .line_height(px(HINT_LINE))
        .text_center();
        if self.compact {
            components::with_hover_help(
                warning.flex_none().child("Not saved"),
                &id,
                &HoverHelp::tooltip(NOT_SAVED),
                false,
                None,
                window,
                cx,
            )
        } else {
            warning.w_full().min_w_0().child(NOT_SAVED)
        }
    }
}

/// Keep the timer outside the live regions. A screen reader can read the
/// limit on demand without announcing a new warning every second.
#[derive(IntoElement)]
struct Elapsed {
    seconds: u64,
    terminal: bool,
    beside_meter: bool,
    warn: theme::Token,
}

impl RenderOnce for Elapsed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The wall clock can run ahead of the last buffer. Only the recorder
        // decides when to stop, based on the number of samples it has.
        let limit = recordings::length(super::MAX_SAMPLES);
        let shown = Duration::from_secs(self.seconds).min(limit);
        let final_minute = shown >= limit.saturating_sub(Duration::from_secs(60));
        let elapsed = recordings::clock(shown);
        let label = if final_minute {
            format!("{elapsed} / {}", recordings::clock(limit))
        } else {
            elapsed.clone()
        };

        // Reserve both times from the first tick. Otherwise the suffix can
        // put Cancel under a pointer aimed at Send. The compact failed-save
        // row fits just the elapsed time alongside the meter and "Not saved".
        // In Inter the longest reading takes about 80 px at TEXT_MD, 74 at
        // TEXT_SM and 31 at TEXT_SM without the suffix.
        let width = if self.beside_meter {
            34.
        } else if self.terminal {
            82.
        } else {
            76.
        };
        let id = SharedString::from("voice-elapsed");
        let timer = div()
            .id(id.clone())
            .role(Role::Label)
            .aria_label(label.clone())
            .flex_none()
            .w(px(width))
            .font_family(crate::assets::UI_FONT)
            .when(!self.terminal, |timer| timer.text_size(metrics::TEXT_SM))
            .when(final_minute, |timer| {
                timer.text_color(theme::color(self.warn))
            })
            .child(if self.beside_meter { elapsed } else { label });
        // An ask can come and go under a resting pointer. Keep tracking the timer even when
        // the limit fits on screen and there's no help to show (R-KYSGE).
        let help = (final_minute && self.beside_meter)
            .then(|| HoverHelp::tooltip("Recording stops after 10 minutes"));
        components::with_hover_help(timer, &id, help.as_ref(), false, None, window, cx)
    }
}

/// A held modifier and the hands-free buttons are mutually exclusive.
/// Other triggers need neither.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Controls {
    Hint,
    Buttons,
    /// Same buttons, but Cancel discards only the new take.
    Continuing,
    Neither,
}

/// The clocks we start live exactly as long as their elements are drawn.
/// Switching tabs can park the owner without ever rendering it again.
pub(crate) fn indicator(
    status: Status,
    presses: &crate::terminal::disclosure::MessagePresses,
    placement: Placement<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let terminal = matches!(placement, Placement::Terminal);
    let moving = ticker::is_active(window, cx) && !ticker::reduced_motion(cx);
    let mut opacity = 1.;
    let mut audio = None;
    match &status.phase {
        Phase::Opening if terminal && moving => {
            let pulse =
                window.use_keyed_state("voice-pulse", cx, |window, cx| ticker::pulse(window, cx));
            let step = pulse.read(cx).step(cx);
            opacity -= step.min(ticker::PULSE_STEPS - step) as f32 * 0.1;
        }
        Phase::Listening { since, level } => {
            if !matches!(placement, Placement::AboveComposer { clock: Some(_), .. }) {
                window.use_keyed_state("voice-seconds", cx, |_, cx| ticker::every_second(cx));
            }
            let elapsed = ticker::wall_now(cx)
                .duration_since(*since)
                .unwrap_or_default()
                .as_secs();
            let rms = if moving {
                let meter =
                    window.use_keyed_state(("voice-meter", status.stream), cx, |window, cx| {
                        Meter::start(window, level.clone(), cx)
                    });
                Some(meter.read(cx).rms)
            } else {
                None
            };
            audio = Some((elapsed, rms));
        }
        _ => {}
    }
    let controls = match &status.phase {
        _ if status.cancel_hint() => Controls::Hint,
        Phase::Opening | Phase::Listening { .. } if status.continuing => Controls::Continuing,
        Phase::Opening | Phase::Listening { .. } if status.toggle => Controls::Buttons,
        _ => Controls::Neither,
    };
    // Changing microphones can't help with a refusal before device
    // selection (e.g. a shell tab), or on an unsupported desktop.
    let picker = match status.phase {
        Phase::Note(_) => None,
        Phase::Error(_) if !cfg!(target_os = "macos") => None,
        _ => status.label,
    };
    let dismiss = status.dismiss.map(|id| {
        let presses = presses.clone();
        // As with upload messages, let focus recovery handle a disappearing
        // button. A click that didn't take focus must leave the user where they were.
        dismiss_button(terminal).on_click(move |event, _, cx| {
            if controller::dismiss_message(id, cx) && matches!(event, gpui::ClickEvent::Mouse(_)) {
                presses.dismissed_by_pointer(cx);
            }
        })
    });
    // GPUI can pair a press with the next frame's listener. Give each
    // message its own subtree even when the words are identical (R-G9KB0).
    let pill = status.dismiss.map_or_else(
        || SharedString::from("voice-pill"),
        |id| SharedString::from(format!("voice-pill-{id}")),
    );
    draw(
        &status.phase,
        dismiss,
        controls,
        picker,
        placement,
        opacity,
        audio,
        status.not_saved,
        cx,
    )
    .id(pill)
}

/// The golden scenes use this same compact button without a live controller.
pub(crate) fn dismiss_button(terminal: bool) -> Button {
    Button::new(
        "voice-dismiss",
        "Dismiss",
        HoverHelp::tooltip("Dismiss this dictation message"),
        Role::Button,
    )
    .compact()
    .on_dark(!terminal)
    .first_click_only(true)
    .tier(Tier::Neutral)
}

/// The floating pill follows the app appearance. A direct agent's bar sits on the dark transcript
/// in either appearance, so tint that ground with the recording state and keep the ink light.
#[allow(
    clippy::too_many_arguments,
    reason = "the same rendering inputs for the live view and frozen golden scenes"
)]
pub(crate) fn draw(
    phase: &Phase,
    dismiss: Option<Button>,
    controls: Controls,
    picker: Option<Line>,
    placement: Placement<'_>,
    opacity: f32,
    audio: Option<(u64, Option<f32>)>,
    not_saved: bool,
    cx: &App,
) -> Div {
    let terminal = matches!(placement, Placement::Terminal);
    let compact = matches!(placement, Placement::AboveComposer { asking: true, .. });
    let chrome = theme::palette(cx);
    let palette = if terminal { chrome } else { &theme::DARK };
    let warning = || SaveWarning {
        compact,
        ink: palette.warn,
    };
    // Share the meter row in both modes. During a hold the hint needs the full width,
    // and pressing a key to scroll it would cancel the recording.
    let beside_meter = compact && not_saved;
    let (text, ink, frame) = match phase {
        Phase::Opening => ("Opening microphone…", palette.warn, Some(theme::DARK.warn)),
        Phase::Listening { .. } => ("Listening — speak now", palette.ok, Some(theme::DARK.ok)),
        Phase::Error(reason) => (reason.as_str(), palette.danger, None),
        Phase::Note(note) => (note.as_str(), palette.fg_0, None),
    };
    // A screen reader is told of the state when it changes, and of an error or note shown in its place (R-EF4P7).
    // macOS announces a value and Linux a name, so the words are both. The words stand alone here. The clock and the
    // meter are elements of their own, so their updates are silent. The cancel hint and failed-save warning each
    // have their own announcement, so a change in either can't repeat readiness.
    let readiness = announced(
        div()
            .id("voice-readiness")
            .role(Role::Status)
            .aria_label(text.to_owned())
            .aria_value(text.to_owned()),
        Live::Polite,
    )
    .font_weight(FontWeight::SEMIBOLD)
    .child(text.to_owned());
    let mut pill = shell("voice-status", terminal, compact, ink, palette);
    // A refusal can take several sentences. Keep the whole message reachable by keyboard.
    pill = if !terminal && frame.is_none() {
        pill.child(
            div().w_full().child(
                ScrollBox::new(
                    "voice-message",
                    text.to_owned(),
                    HoverHelp::tooltip(text.to_owned()),
                    Role::Region,
                    readiness.text_color(theme::color(ink)).line_height(px(17.)),
                )
                .on_dark(true)
                .max_height(px(if compact && dismiss.is_some() {
                    KEPT_TEXT_COMPACT
                } else {
                    48.
                })),
            ),
        )
    } else {
        pill.child(readiness)
    };
    if let Some((elapsed, rms)) = audio {
        // Keep the slot even when the meter is off. An activation click must
        // release over the same Send or Cancel button it pressed.
        let slot = div()
            .flex_none()
            .w(px(if beside_meter { 20. } else { 52. }))
            .h(px(6.));
        let meter = if let Some(level) = rms {
            // A square root gives quiet speech a visible share of the bar.
            slot.id("voice-level")
                .debug_selector(|| "voice-level".into())
                .rounded(px(3.))
                .bg(theme::color(palette.border))
                .child(
                    div()
                        .h_full()
                        .rounded(px(3.))
                        .w(relative(level.sqrt()))
                        .bg(theme::color(ink)),
                )
                .into_any_element()
        } else {
            slot.into_any_element()
        };
        // A hold needs a whole line for the cancel hint. Use the compact
        // horizontal gaps to keep readiness, meter and time together at 320 px.
        pill = pill
            .when(!terminal && controls == Controls::Hint, |bar| {
                bar.gap_x(px(4.))
            })
            .child(meter)
            .child(Elapsed {
                seconds: elapsed,
                terminal,
                beside_meter,
                warn: palette.warn,
            });
    }
    if beside_meter {
        pill = pill.child(warning());
    }
    if let Some(label) = picker {
        let picker = Picker::Recording {
            label,
            on_dark: !terminal,
        };
        pill = if terminal {
            pill.child(picker)
        } else {
            pill.child(div().flex_none().ml_auto().child(picker))
        };
    }
    pill = pill.children(dismiss);
    if controls == Controls::Hint {
        // Take a separate flex line even in a wide terminal. The direct
        // agent's inherited monospace would wrap at the minimum pane width.
        let hint = div()
            .id("voice-cancel-hint")
            .role(Role::Label)
            .aria_label(CANCEL_HINT);
        pill = pill.child(
            announced(hint, Live::Polite)
                .w_full()
                .min_w_0()
                .text_center()
                .font_family(crate::assets::UI_FONT)
                .text_size(metrics::TEXT_SM)
                .line_height(px(HINT_LINE))
                .text_color(theme::color(palette.fg_1))
                .child(CANCEL_HINT),
        );
    }
    if matches!(controls, Controls::Buttons | Controls::Continuing) {
        // Either live button can replace Continue under the pointer between
        // clicks. Only a fresh click may end the new take (R-3J7J9).
        let cancel = Button::new(
            "voice-cancel",
            "Cancel",
            HoverHelp::tooltip(if controls == Controls::Continuing {
                "Discard only the new audio and keep what you already recorded"
            } else {
                "Discard this recording"
            }),
            Role::Button,
        )
        .compact()
        .first_click_only(true)
        .on_dark(!terminal)
        .tier(Tier::Neutral)
        // Even while the microphone opens, Cancel can lose the new take (R-2P4J5).
        .discards(true)
        .on_click(|_, _, cx| controller::cancel(cx));
        pill = pill.child(cancel);
        pill = pill.child(
            Button::new(
                "voice-send",
                "Send",
                HoverHelp::tooltip("Stop recording and send the voice prompt"),
                Role::Button,
            )
            .compact()
            .first_click_only(true)
            .on_dark(!terminal)
            .tier(Tier::Primary)
            .on_click(|_, window, cx| controller::send(window, cx)),
        );
    }
    if not_saved && !compact {
        pill = pill.child(warning());
    }
    place(pill, terminal, frame, opacity)
}

/// The box around a recording's controls. The terminal floats it over text. Above a composer it has its own line,
/// with the words in the same column as the prompt mark.
fn shell(
    id: &'static str,
    terminal: bool,
    compact: bool,
    ink: theme::Token,
    palette: &theme::Palette,
) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .occlude()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .max_w(relative(1.))
        .min_w_0()
        .py(px(6.))
        .px(px(10.))
        .when(terminal, |pill| {
            pill.justify_center()
                .bg(theme::color(palette.card))
                .rounded(px(16.))
                .border_2()
                .border_color(theme::color(ink))
        })
        .when(!terminal, |bar| {
            bar.w_full()
                .px(px(8.))
                .bg(theme::color(ink).opacity(0.08))
                .border_t_1()
                .border_color(theme::color(palette.border))
        })
        .when(compact, |pill| pill.py(px(1.)).gap_x(px(4.)).gap_y(px(0.)))
        .text_size(metrics::TEXT_MD)
        .text_color(theme::color(ink))
}

/// Center the controls at the bottom of a terminal, inside the glowing `frame` of an open microphone if there is one,
/// or give them a row of their own above a composer.
fn place(pill: Stateful<Div>, terminal: bool, frame: Option<theme::Token>, opacity: f32) -> Div {
    let row = div()
        .flex()
        .justify_center()
        .min_w_0()
        .w_full()
        .flex_none()
        .when(terminal, |row| row.p(px(10.)))
        .child(pill);
    if !terminal {
        return row;
    }
    // The outer edge belongs to the optional host frame. Keep
    // every band absolutely positioned and leave pointer events to the grid.
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .justify_end()
        .items_end()
        .when_some(frame, |pane, frame| {
            pane.children((0..4).map(|i| {
                let inset = px(crate::terminal::chrome::HOST_FRAME_WIDTH + 2. * i as f32);
                div()
                    .absolute()
                    .left(inset)
                    .right(inset)
                    .top(inset)
                    .bottom(inset)
                    .border_2()
                    .border_color(theme::color(frame))
                    .opacity(opacity * [1., 0.45, 0.20, 0.08][i])
            }))
        })
        .child(row)
}

/// What a kept recording is waiting for, and what the user can do about it, or only that it's uploading. `accepts` is
/// the surface's answer to whether it can take the existing WAV. Only recording more requires current model support.
/// Every button acts on the recording drawn here, even if a previous press has already taken it off the bar.
///
/// It takes no key and never focus by itself: the user has stopped dictating and is back at the agent.
pub(crate) fn kept_bar(
    kept: Kept,
    accepts: Result<(), Refusal>,
    model_ready: Result<(), String>,
    placement: &Placement<'_>,
    cx: &App,
) -> Stateful<Div> {
    let terminal = matches!(placement, Placement::Terminal);
    let compact = matches!(placement, Placement::AboveComposer { asking: true, .. });
    let palette = if terminal {
        theme::palette(cx)
    } else {
        &theme::DARK
    };
    let uploading = kept.reason.is_none();
    let reason = kept.reason.as_ref().map_or_else(
        || HostSentence::new("voice-kept-reason").text(UPLOADING),
        |reason| reason.sentence(kept.maybe_uploaded, kept.incomplete),
    );
    let which = if kept.count > 1 {
        format!("1 of {} recordings", kept.count)
    } else {
        "Voice recording".to_owned()
    };
    let (place_saved, ink_saved) = if kept.saved {
        ("Saved on this computer", palette.fg_1)
    } else {
        ("Not saved: it will be lost if Farhelm quits", palette.warn)
    };
    let mut detail = format!(
        "{which} · {} · {place_saved}",
        recordings::clock(kept.length)
    );
    // Nothing else says that a prompt sent after this one is still on its way.
    match kept.uploading {
        0 => {}
        // "More" only makes sense while the one shown is uploading too.
        n if uploading => detail.push_str(&format!(" · {n} more uploading")),
        1 => detail.push_str(" · 1 other recording uploading"),
        n => detail.push_str(&format!(" · {n} other recordings uploading")),
    }
    // The bar takes the place of every window notice for this session. "Saved on this computer" can be
    // true of the recording shown while quitting would lose another one.
    let warning = match kept.unsaved_others {
        0 => None,
        1 => Some("Another recording isn't saved. It will be lost if Farhelm quits.".to_owned()),
        n => Some(format!(
            "{n} other recordings aren't saved. They will be lost if Farhelm quits."
        )),
    };
    // The hover help repeats the whole text, so a host's words need the same isolation there (R-95RYK).
    let mut help = reason.clone().with_id("voice-kept-help");
    if let Some(warning) = &warning {
        help = help.text(format!(" {warning}"));
    }
    let help = help.text(format!(" {detail}"));
    let words = help.accessible_name();
    // An error or note that ends a recording shows here instead of in the pill once audio had arrived, so it is
    // announced here as [`readiness`] announces it there (R-EF4P7). An upload's words, an old reason and the
    // warning about other recordings are only readable, in the status's name.
    let reason = if kept.announce {
        reason.announced(Live::Polite)
    } else {
        reason.named_by_parent()
    };
    let text = div()
        .id("voice-kept-status")
        .role(Role::Status)
        .aria_label(words.clone())
        .min_w_0()
        .line_height(px(HINT_LINE))
        .when(terminal, |text| text.text_center())
        .child(div().font_weight(FontWeight::SEMIBOLD).child(reason))
        .when_some(warning, |text, warning| {
            text.child(
                div()
                    .debug_selector(|| "voice-kept-others".into())
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.warn))
                    .child(warning),
            )
        })
        .child(
            div()
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(ink_saved))
                .child(detail),
        );
    let id = kept.id;
    // The per-recording ID below protects a press across a redraw. Discard, Continue and Send also have to
    // ignore a whole second click on the bar that took this one's place (R-6V6DF).
    let button = |name: &'static str,
                  label: &'static str,
                  help: &str,
                  tier: Tier,
                  allowed: &Result<(), String>| {
        // A button that can't work now explains what to do instead of what it would have done.
        let help = allowed.as_ref().err().map_or(help, String::as_str);
        Button::new(
            name,
            label,
            HoverHelp::tooltip(help.to_owned()),
            Role::Button,
        )
        .compact()
        .on_dark(!terminal)
        .tier(tier)
        .first_click_only(true)
        .disabled(allowed.is_err())
    };
    let accepts = accepts.map_err(Refusal::help);
    // The microphone may still be finishing an earlier prompt that the user has already sent.
    let records = match &accepts {
        Ok(()) if controller::draining(cx) => {
            Err("Wait for the previous recording to finish".to_owned())
        }
        accepts => accepts.clone().and(model_ready),
    };
    let ink = palette.fg_0;
    // The next recording's bar can take this one's place while a button is held down. A press counts only if it began
    // and ended on the same element, parents included, so with the recording in a parent's ID the release then does
    // nothing. Otherwise a press on this Discard would throw away the other recording (R-G9KB0).
    let whole = SharedString::from(format!("voice-kept-bar-{}", kept.id));
    let bar = shell("voice-kept", terminal, compact, ink, palette).child(
        div().w_full().min_w_0().child(if terminal {
            text.into_any_element()
        } else {
            ScrollBox::new(
                "voice-kept-message",
                words.clone(),
                HoverHelp::sentence(help),
                Role::Region,
                text,
            )
            .on_dark(true)
            .max_height(px(if compact {
                KEPT_TEXT_COMPACT
            } else {
                KEPT_TEXT
            }))
            .into_any_element()
        }),
    );
    if uploading {
        return place(bar, terminal, None, 1.).id(whole);
    }
    let bar = bar
        .child(
            button(
                "voice-discard",
                "Discard",
                "Delete this recording permanently",
                Tier::Neutral,
                &Ok(()),
            )
            .discards(true)
            .on_click(move |_, _, cx| {
                recordings::discard(id, cx);
            }),
        )
        // At ten minutes there is nothing left to record.
        .when(!kept.full, |bar| {
            bar.child(Picker::Kept {
                on_dark: !terminal,
                refused: records.clone().err(),
                continues: kept
                    .reason
                    .as_ref()
                    .is_some_and(Stopped::microphone)
                    .then_some(id),
            })
            .child(
                button(
                    "voice-continue",
                    "Continue",
                    "Record more and add it to this recording",
                    Tier::Neutral,
                    &records,
                )
                .on_click(move |_, _, cx| controller::resume(id, cx)),
            )
        })
        .child(
            button(
                "voice-kept-send",
                "Send",
                // The reason says so too, but beside a question its last lines can be scrolled out of view.
                if kept.maybe_uploaded {
                    "Send again (may add a second copy on the host)"
                } else {
                    "Send this recording as a voice prompt"
                },
                Tier::Primary,
                &accepts,
            )
            .on_click(move |_, window, cx| controller::send_kept(id, window, cx)),
        );
    place(bar, terminal, None, 1.).id(whole)
}

/// One microphone menu, opened from three places. Drawing never queries CoreAudio, and the menu always follows the
/// window appearance.
#[derive(IntoElement)]
pub(crate) enum Picker {
    /// The compact opener in the session details bar.
    Details,
    /// The chip names the expected input until the recorder reports which one it opened.
    Recording { label: Line, on_dark: bool },
    /// The button on a kept recording's bar. No input is open, so it names none. `refused` says why the agent can't
    /// take the recording. When choosing a microphone would continue this recording ([`Stopped::microphone`]),
    /// say so in the help and carry its ID through the menu and the save. Another recording can take its place
    /// before the user chooses a device or the save finishes (R-G9KB0).
    Kept {
        on_dark: bool,
        refused: Option<String>,
        continues: Option<RecordingId>,
    },
}

impl RenderOnce for Picker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = match &self {
            Self::Details => DETAILS_ID,
            Self::Recording { .. } => "voice-input",
            Self::Kept { .. } => "voice-kept-input",
        };
        let anchor =
            Anchor::for_element(SharedString::from(format!("{id}-anchor")), window, cx).above();
        let opener = focus::control_handle(SharedString::from(format!("{id}-handle")), window, cx);
        let state =
            window.use_keyed_state(SharedString::from(format!("{id}-layer")), cx, |_, _| {
                None::<LayerId>
            });
        let opened = state.read(cx).filter(|id| layers::is_open(*id, window, cx));
        let name = match &self {
            Self::Recording { label, .. } => Line::from("Microphone: ").followed_by(label),
            Self::Details | Self::Kept { .. } => "Choose microphone".into(),
        };
        let (refused, continues) = match &self {
            Self::Kept {
                refused, continues, ..
            } => (refused.clone(), *continues),
            Self::Details | Self::Recording { .. } => (None, None),
        };
        let disabled = refused.is_some();
        let help = HoverHelp::line(match refused {
            Some(refused) => refused.into(),
            None if continues.is_some() => "Choose a microphone and continue recording".into(),
            None => name.clone(),
        });
        let mut button = Button::new(id, "Mic", help, Role::Button)
            .icon(Icon::Microphone)
            .accessible_name(name.accessible_text())
            .expanded(opened.is_some())
            .focus(&opener)
            .compact();
        match self {
            Self::Details => {}
            Self::Recording { label, on_dark } => {
                button = button.on_dark(on_dark).tier(Tier::Chip).content(
                    div()
                        .max_w(px(134.))
                        .truncate()
                        .child(label.label_element("voice-input-name")),
                );
            }
            Self::Kept { on_dark, .. } => {
                button = button
                    .on_dark(on_dark)
                    .tier(Tier::Neutral)
                    .disabled(disabled);
            }
        }
        let tracked = anchor.track();
        div()
            .relative()
            .flex_none()
            .child(button.on_click(move |_, window, cx| {
                if let Some(id) = opened {
                    layers::close(id, window, cx);
                    return;
                }
                let layer = open_menu(anchor.clone(), opener.clone(), continues, window, cx);
                state.update(cx, |current, _| *current = layer);
            }))
            .child(tracked)
    }
}

/// Keep the UID for selection. A name can contain invisible characters
/// or be shared by several devices, including the current default.
pub(crate) struct ListedDevice {
    pub uid: String,
    pub name: HostText,
    pub default: bool,
}

/// Each picker gets the default and the devices it can pin in one query.
pub(crate) fn devices(cx: &App) -> Result<Vec<ListedDevice>, String> {
    let recorder = super::recorder(cx).ok_or("Voice dictation is unavailable.")?;
    Ok(recorder
        .devices()?
        .into_iter()
        .map(|device| ListedDevice {
            uid: device.uid,
            name: HostText::from_host(device.name),
            default: device.default,
        })
        .collect())
}

/// In a picker the choice comes first. The name only describes where
/// System Default points as of this query.
pub(crate) fn system_default_sentence(
    id: &'static str,
    default: Option<&HostText>,
) -> HostSentence {
    let label = HostSentence::new(id).text("System Default");
    match default {
        Some(name) if !name.raw().is_empty() => label.text(" (").host(name).text(")"),
        _ => label,
    }
}

/// Lead with the device name so the narrow chip can truncate the suffix
/// and still tell the user which microphone is recording.
pub(crate) fn pill_default_label(default: Option<&HostText>) -> Line {
    match default {
        Some(name) if !name.raw().is_empty() => HostSentence::new("voice-mic")
            .host(name)
            .text(" (System Default)")
            .into(),
        _ => "System Default".into(),
    }
}

/// Each open snapshots the available inputs. The current selection still
/// follows the helm while this list is open, including a pending save.
struct Menu {
    continues: Option<RecordingId>,
    items: Vec<(Option<String>, HostSentence, FocusHandle)>,
    layer: Option<LayerId>,
    scroll: ScrollHandle,
}

/// A menu checkmark represents the saved pin. A pending switch does not
/// move it ahead of the other pickers.
fn selected(cx: &App) -> Option<String> {
    session::current_store(cx)?
        .read(cx)
        .collections()
        .get::<Preferences>(PREFERENCES_KEY)?
        .voice_input_device_uid
        .clone()
}

/// System Default stays available even if enumeration fails. This lets
/// the user clear a disconnected pin.
fn open_menu(
    anchor: Anchor,
    opener: FocusHandle,
    continues: Option<RecordingId>,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let mark = Mark::take(cx);
    let first = cx.focus_handle().tab_stop(true);
    let devices = devices(cx).unwrap_or_else(|reason| {
        picker_error("Only System Default is available here.", reason, cx);
        Vec::new()
    });
    let default = devices.iter().find(|d| d.default).map(|d| &d.name);
    let label = system_default_sentence("voice-default", default);
    let mut items = vec![(None, label, first.clone())];
    items.extend(devices.into_iter().map(|device| {
        let name = HostSentence::new("voice-device").host(&device.name);
        (Some(device.uid), name, cx.focus_handle().tab_stop(true))
    }));
    let menu = cx.new(|_| Menu {
        continues,
        items,
        layer: None,
        scroll: ScrollHandle::new(),
    });
    let layer = layers::open_popover(
        Popover::menu(menu.clone(), cx.focus_handle(), anchor, first)
            .returns_to(focus::ReturnTo::Control(opener)),
        &mark,
        window,
        cx,
    )?;
    menu.update(cx, |menu, _| menu.layer = Some(layer));
    Some(layer)
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = selected(cx);
        let layer = self.layer;
        let continues = self.continues;
        let items = self.items.iter().map(|(uid, name, handle)| {
            let id = uid.as_ref().map_or_else(
                || "voice-default".to_string(),
                |uid| format!("voice-device-{uid}"),
            );
            let uid = uid.clone();
            MenuItem::choice(
                id,
                name.accessible_name(),
                HoverHelp::sentence(name.clone()),
                Role::MenuListOption,
                uid == selected,
            )
            .drawn_label(name.clone())
            .focus(handle)
            .on_click(move |_, window, cx| {
                if let Some(layer) = layer {
                    layers::close(layer, window, cx);
                }
                save(uid.clone(), continues, cx);
            })
        });
        let panel = layers::panel(cx)
            .id("voice-input-menu")
            .role(Role::MenuListPopup)
            .aria_label("Microphone")
            .w(px(300.))
            .max_h(crate::notices_bell::window_cap(window))
            .overflow_y_scroll()
            .children(items);
        focus::scroll_region(panel, &self.scroll)
    }
}

/// The opener, or even its session, may be gone by the time a reply arrives.
/// The picker closes before a save can fail. The window can still show the reason.
fn failed(reason: String, cx: &mut App) {
    picker_error("Couldn’t change the microphone.", reason, cx);
}

/// The reason can include host text. Keep it separate from the action that failed.
fn picker_error(action: &'static str, reason: String, cx: &mut App) {
    let reason = HostText::from_host(reason);
    notices::post(Notice::MicrophoneNotChanged(action, reason), cx);
}

/// Save through the same exclusion key as Settings. Nothing changes until
/// the helm accepts this choice, so a refusal leaves the live input alone.
fn save(uid: Option<String>, continues: Option<RecordingId>, cx: &mut App) {
    let Some(operations) = session::current_operations(cx) else {
        failed("Wait for Farhelm to reconnect and try again.".into(), cx);
        return;
    };
    let Ok(command) =
        crate::settings::preference_command(serde_json::json!({"voice_input_device_uid":uid}))
    else {
        failed("Try again.".into(), cx);
        return;
    };
    let result = operations.update(cx, |operations, cx| {
        operations.start(
            &OpKey::preferences(),
            command,
            cx,
            move |settled, cx| match &settled.outcome {
                Outcome::Refused(reason) => failed(reason.words.raw().to_owned(), cx),
                Outcome::Done(_) => controller::switch(uid.clone(), continues, cx),
                // Keep the input until the change is confirmed (R-JC44E, R-2SENP).
                Outcome::Accepted(_) => picker_error(
                    "Couldn’t confirm the microphone change.",
                    "Try again.".into(),
                    cx,
                ),
            },
        )
    });
    if let Err(error) = result {
        failed(
            match error {
                NotStarted::Busy(_) => "Another operation was in progress. Try again.",
                NotStarted::Retired => "Wait for Farhelm to reconnect and try again.",
                NotStarted::Path(_) => "Try again.",
            }
            .into(),
            cx,
        );
    }
}
