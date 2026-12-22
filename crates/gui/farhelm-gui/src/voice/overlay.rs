//! The terminal draws the recording over its grid. A direct agent can give
//! the same controls a row without changing a remote program's screen size.
//! Both surfaces leave menus, keyboard focus and hover help to the usual owners.

use farhelm_proto::ui_channel::{PREFERENCES_KEY, Preferences};
use gpui::{
    App, AppContext as _, Context, Div, EntityId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, RenderOnce, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, relative,
};

use super::controller::{self, Phase, Status};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, MenuItem, Role, ScrollBox, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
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
/// Even a brief refusal can make a long draft scroll until it expires.
pub(crate) fn composer_room(status: &Status, asking: bool) -> f32 {
    if status.cancel_hint() {
        // A hold has just one button. Even at 320 px, readiness, meter and
        // time fit together, leaving the picker a row of its own. The compact
        // bar has 304 px for one line of Inter. Allow two in the padded bar.
        return if asking {
            3. + 17. + 27. + HINT_LINE
        } else {
            13. + 17. + 27. + 2. * 8. + 2. * HINT_LINE
        };
    }
    match (asking, &status.phase) {
        (true, Phase::Opening | Phase::Listening { .. }) => 57.,
        (true, _) => 78.,
        (false, Phase::Note(_)) => 13. + 48.,
        (false, Phase::Error(_)) => 13. + 48. + 8. + 27.,
        (false, Phase::Opening | Phase::Listening { .. }) => 13. + 3. * 27. + 2. * 8.,
    }
}

const CANCEL_HINT: &str = "Keep holding and press any other key to cancel.";
const HINT_LINE: f32 = 17.;

/// A held modifier and the hands-free buttons are mutually exclusive.
/// Other triggers need neither. A paused recording can still offer Cancel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Controls {
    Hint,
    Buttons,
    Neither,
}

/// The clocks we start live exactly as long as their elements are drawn.
/// Switching tabs can park the owner without ever rendering it again.
pub(crate) fn indicator(
    status: Status,
    placement: Placement<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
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
                meter.read(cx).rms
            } else {
                0.
            };
            audio = Some((elapsed, rms));
        }
        _ => {}
    }
    let controls = match &status.phase {
        _ if status.cancel_hint() => Controls::Hint,
        Phase::Opening | Phase::Listening { .. } if status.toggle => Controls::Buttons,
        // A failed switch can leave earlier audio waiting for a retry.
        Phase::Error(_) if controller::active(cx) => Controls::Buttons,
        _ => Controls::Neither,
    };
    // Changing microphones can't help with a refusal before device
    // selection (e.g. a shell tab), or on an unsupported desktop.
    let picker = match status.phase {
        Phase::Note(_) => None,
        Phase::Error(_) if status.label.is_empty() || !cfg!(target_os = "macos") => None,
        _ => Some(status.label),
    };
    draw(
        &status.phase,
        controls,
        picker,
        placement,
        opacity,
        audio,
        cx,
    )
}

/// The floating pill follows the app appearance. A direct agent's bar sits on the dark transcript
/// in either appearance, so tint that ground with the recording state and keep the ink light.
pub(crate) fn draw(
    phase: &Phase,
    controls: Controls,
    picker: Option<String>,
    placement: Placement<'_>,
    opacity: f32,
    audio: Option<(u64, f32)>,
    cx: &App,
) -> Div {
    let terminal = matches!(placement, Placement::Terminal);
    let compact = matches!(placement, Placement::AboveComposer { asking: true, .. });
    let chrome = theme::palette(cx);
    let palette = if terminal { chrome } else { &theme::DARK };
    let (text, ink, frame) = match phase {
        Phase::Opening => ("Opening microphone…", palette.warn, Some(theme::DARK.warn)),
        Phase::Listening { .. } => ("Listening — speak now", palette.ok, Some(theme::DARK.ok)),
        Phase::Error(reason) => (reason.as_str(), palette.danger, None),
        Phase::Note(note) => (note.as_str(), palette.fg_0, None),
    };
    // Announce the instruction with readiness, independently of meter and clock updates.
    let announcement = if controls == Controls::Hint {
        let stop = if matches!(phase, Phase::Listening { .. }) {
            "."
        } else {
            ""
        };
        format!("{text}{stop} {CANCEL_HINT}")
    } else {
        text.to_owned()
    };
    let readiness = div()
        .id("voice-readiness")
        .role(Role::Status)
        .aria_label(announcement)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.to_owned());
    let mut pill = div()
        .id("voice-status")
        .debug_selector(|| "voice-status".into())
        .occlude()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .max_w(relative(1.))
        .min_w_0()
        .py(px(6.))
        .px(px(10.))
        // The terminal floats the controls over text. Above a composer they have their own line,
        // with readiness in the same column as the prompt mark and the picker at the other end.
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
        .text_color(theme::color(ink));
    // A failed switch can include both the device error and instructions for
    // recovering earlier audio. Keep the whole message reachable by keyboard.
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
                .max_height(px(48.)),
            ),
        )
    } else {
        pill.child(readiness)
    };
    if let Some((elapsed, rms)) = audio {
        let elapsed = format!("{}:{:02}", elapsed / 60, elapsed % 60);
        // A square root gives quiet speech a visible share of the bar.
        pill = pill
            .child(
                div()
                    .id("voice-level")
                    .flex_none()
                    .w(px(52.))
                    .h(px(6.))
                    .rounded(px(3.))
                    .bg(theme::color(palette.border))
                    .child(
                        div()
                            .h_full()
                            .rounded(px(3.))
                            .w(relative(rms.sqrt()))
                            .bg(theme::color(ink)),
                    ),
            )
            .child(
                div()
                    .id("voice-elapsed")
                    .role(Role::Label)
                    .aria_label(elapsed.clone())
                    .flex_none()
                    .child(elapsed),
            );
    }
    if let Some(label) = picker {
        let picker = Picker(Some((label, !terminal)));
        pill = if terminal {
            pill.child(picker)
        } else {
            pill.child(div().flex_none().ml_auto().child(picker))
        };
    }
    if controls == Controls::Hint {
        // Take a separate flex line even in a wide terminal. The direct
        // agent's inherited monospace would wrap at the minimum pane width.
        pill = pill.child(
            div()
                .id("voice-cancel-hint")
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
    if controls == Controls::Buttons {
        let cancel = Button::new(
            "voice-cancel",
            "Cancel",
            HoverHelp::tooltip("Discard this recording"),
            Role::Button,
        )
        .compact()
        .on_dark(!terminal)
        .tier(Tier::Neutral)
        .on_click(|_, _, cx| controller::cancel(cx));
        pill = pill.child(cancel);
        // Only a hands-free recording has both Cancel and a live frame.
        // Paused audio must never be sent as a partial prompt.
        if frame.is_some() {
            pill = pill.child(
                Button::new(
                    "voice-send",
                    "Send",
                    HoverHelp::tooltip("Stop recording and send the voice prompt"),
                    Role::Button,
                )
                .compact()
                .on_dark(!terminal)
                .tier(Tier::Primary)
                .on_click(|_, window, cx| controller::send(window, cx)),
            );
        }
    }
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

/// None is the compact details-bar opener. The recording bar supplies the escaped
/// name saved at open time and whether the opener sits on dark ground. Drawing
/// never queries CoreAudio, and the menu always follows the window appearance.
#[derive(IntoElement)]
pub(crate) struct Picker(pub(crate) Option<(String, bool)>);

impl RenderOnce for Picker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = if self.0.is_some() {
            "voice-input"
        } else {
            DETAILS_ID
        };
        let anchor =
            Anchor::for_element(SharedString::from(format!("{id}-anchor")), window, cx).above();
        let opener = focus::control_handle(SharedString::from(format!("{id}-handle")), window, cx);
        let state =
            window.use_keyed_state(SharedString::from(format!("{id}-layer")), cx, |_, _| {
                None::<LayerId>
            });
        let opened = state.read(cx).filter(|id| layers::is_open(*id, window, cx));
        let name = self.0.as_ref().map_or_else(
            || "Choose microphone".to_string(),
            |(label, _)| format!("Microphone: {label}"),
        );
        let mut button = Button::new(id, "Mic", HoverHelp::tooltip(name.clone()), Role::Button)
            .icon(Icon::Microphone)
            .accessible_name(name)
            .expanded(opened.is_some())
            .focus(&opener)
            .compact();
        if let Some((label, on_dark)) = self.0 {
            button = button
                .on_dark(on_dark)
                .tier(Tier::Chip)
                .content(div().max_w(px(134.)).truncate().child(label));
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
                let layer = open_menu(anchor.clone(), opener.clone(), window, cx);
                state.update(cx, |current, _| *current = layer);
            }))
            .child(tracked)
    }
}

/// Settings and both menus keep UIDs out of the display text. A name can
/// contain invisible characters or be shared by several devices.
pub(crate) fn devices(cx: &App) -> Result<Vec<(String, String)>, String> {
    let recorder = super::recorder(cx).ok_or("Voice dictation is unavailable.")?;
    Ok(recorder
        .devices()?
        .into_iter()
        .map(|device| {
            let label = HostSentence::new("voice-device")
                .host(&HostText::from_host(device.name))
                .accessible_name();
            (device.uid, label.to_string())
        })
        .collect())
}

/// Each open snapshots the available inputs. The current selection still
/// follows the helm while this list is open, including a pending save.
struct Menu {
    items: Vec<(Option<String>, String, FocusHandle)>,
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
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let mark = Mark::take(cx);
    let first = cx.focus_handle().tab_stop(true);
    let mut items = vec![(None, "System Default".to_owned(), first.clone())];
    match devices(cx) {
        Ok(devices) => items.extend(
            devices
                .into_iter()
                .map(|(uid, label)| (Some(uid), label, cx.focus_handle().tab_stop(true))),
        ),
        Err(reason) => picker_error("Only System Default is available here.", reason, cx),
    }
    let menu = cx.new(|_| Menu {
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
        let items = self.items.iter().map(|(uid, label, handle)| {
            let id = uid.as_ref().map_or_else(
                || "voice-default".to_string(),
                |uid| format!("voice-device-{uid}"),
            );
            let uid = uid.clone();
            MenuItem::choice(
                id,
                label.clone(),
                HoverHelp::tooltip(label.clone()),
                Role::MenuListOption,
                uid == selected,
            )
            .focus(handle)
            .on_click(move |_, window, cx| {
                if let Some(layer) = layer {
                    layers::close(layer, window, cx);
                }
                save(uid.clone(), cx);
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
fn picker_error(action: &str, reason: String, cx: &mut App) {
    let reason = HostSentence::new("voice-failure")
        .host(&HostText::from_host(reason))
        .accessible_name();
    notices::post(
        Notice::VoiceInputFailed(format!("{action} {reason}").into()),
        cx,
    );
}

/// Save through the same exclusion key as Settings. Nothing changes until
/// the helm accepts this choice, so a refusal leaves the live input alone.
fn save(uid: Option<String>, cx: &mut App) {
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
                Outcome::Done(_) => controller::switch(uid.clone(), cx),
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
