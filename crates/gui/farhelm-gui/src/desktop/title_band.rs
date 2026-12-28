//! The macOS title band: the sidebar's app bar and the session pane's top row together behave like a classic title bar
//! (R-N25GD), ported from the old app's `window_chrome.rs` and `assets/click-detail.js` at
//! reference commit `24bc0580`.
//!
//! R-N25GD's rule: pressing anywhere on the band's empty background and moving drags the window, and double-clicking
//! there zooms it (repeating restores the prior frame); a single click without movement never zooms. Empty background is
//! everything in the band but its controls (buttons, tabs, the version readout, the sidebar's resize edge) and its text;
//! the wordmark, the gaps and the band's top and bottom edges count as background, and so does the main pane's half with
//! no session open. Controls, text and the terminal keep their own interactions.
//!
//! The old app had to classify each press in JavaScript and carry the verdict across Dioxus's event transport. Here the
//! ordinary press reaches the band's rows through GPUI's own propagation, after everything inside them.
//! A dialog blocks that path. Its backdrop recognizes the same empty background by the clipped
//! bounds of the rows and their exclusions, after the window has counted the press as user input.
//! A press that activates a Mac window stops at [`Activation`] before it can reach any of them (R-RXA7R).
//! The row, its buttons and its text mark their bounds for activation and for dialog backdrops. A new control that
//! doesn't use Button must mark itself with [`claims_presses`] too. Preventing the default
//! in a press handler only claims ordinary presses.
//!
//! - **Controls claim a press by preventing its default**, which every Farhelm control already does (the focus
//!   coordinator prevents the default on every control it tracks, so GPUI never focuses one by itself, and GPUI Kit's
//!   buttons prevent it too). A row sees that in the bubble phase and leaves the press alone.
//! - **Text claims a press through [`claims_presses`]**, which marks the press without preventing its default: a press
//!   on text is still an ordinary press on the page's empty space for the focus rules, so focus goes home as on any
//!   other empty press, but it does not move the window.
//! - **What a press does is [`decide`]**, the old `decide_press`: a primary press on empty background drags; a repeat
//!   (GPUI's click count, which on macOS is AppKit's, so it follows the system's double-click speed) zooms, but only when
//!   the press before it, anywhere in the window, was also a primary press on the same row's empty background, so a
//!   press on a tab followed quickly by one beside it neither zooms nor drags (the old "eligibility"). No repeat ever
//!   drags, so a triple-click cannot fling the window. Nothing acts in native fullscreen, where the window has no frame
//!   to move or zoom. A zoom is always a zoom, whatever the system's "double-click a window's title bar to" setting,
//!   because the old app's band toggled the window's maximized state the same way and R-N25GD says the double-click
//!   zooms (GPUI's `titlebar_double_click`, which follows that setting, is not used).
//! - **Text has to opt in.** Anything in a band row that is text, not a control, must be wrapped in
//!   [`claims_presses`], or a press on it moves the window; a new row's text is the easy one to miss.
//!
//! Which press came before is seen by a window-wide listener the main view draws once ([`watch_presses`]): a press
//! anywhere first clears the record, and a press the band acts on records its row again, so any other press in between
//! breaks the pair. The same listeners start an armed drag once the pointer has moved past a small threshold.
//!
//! The band is macOS only; on Linux the rows are drawn without it (R-ZF97Y). The same press rule also serves the title
//! bar the Linux window draws for itself where the compositor draws none ([`title_bar_row`]; `linux_title_bar`,
//! R-8DCBW), which is not part of the app's layout but a stand-in for the compositor's own bar.

use gpui::{
    App, Global, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Styled, Window, canvas, px,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

/// Whether this build has the band at all: the macOS window only.
pub const ON: bool = cfg!(target_os = "macos");

/// The band's height in the macOS window: the sidebar's app bar and the session's top row are both this tall there
/// (the old macOS window's `--sidebar-title-height`), and the strips that stand in for the top row are too.
pub const HEIGHT: Pixels = px(48.);

/// The app bar's left padding in the macOS window, which keeps the traffic lights clear of the wordmark: the old
/// `.macos-window .app-bar { padding-left: 88px }`, from the lights' place at 12 by 16 points and their width.
const TRAFFIC_LIGHT_ROOM: Pixels = px(88.);

/// Where AppKit draws the traffic lights in the macOS window: 12 points from the left and 16 from the top, vertically
/// centered in the 48-point band, as the old app placed them (`set_traffic_light_inset(12, 16)` at reference commit
/// `24bc0580`). The bootstrap's window options ask for it.
pub const TRAFFIC_LIGHTS: gpui::Point<Pixels> = gpui::point(px(12.), px(16.));

/// The app bar's left padding that keeps the traffic lights clear, or `None` where there are none to keep clear: off
/// macOS, and in native fullscreen, which hides them (the inset goes with them, as in the GPUI prototype's shell).
pub fn traffic_light_room(window: &Window) -> Option<Pixels> {
    (ON && !window.is_fullscreen()).then_some(TRAFFIC_LIGHT_ROOM)
}

/// One of the rows that make up the band. Two presses pair up for a zoom only on the same row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// The sidebar's app bar (the wordmark and the version readout).
    AppBar,
    /// The open session's top row (tabs and session actions).
    SessionTop,
    /// A strip with nothing else in it: over the main pane's top with no session open, standing in for the session's top
    /// row, and across the connection screens' top.
    EmptyPane,
    /// The strip above the notice banners, which keeps a posted notice clear of the traffic lights.
    AboveBanners,
    /// The title bar the Linux window draws for itself under a compositor that draws none (`linux_title_bar`).
    LinuxTitleBar,
}

/// What one press on the band does. Exactly one of these per press: no press both drags and zooms. A drag starts only
/// once the pointer moves with the button held (see [`band`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressAction {
    /// Start the window's native move; it moves only if the pointer moves, so a click alone does nothing.
    Drag,
    /// Zoom the window, or restore it from zoom.
    Zoom,
    /// Leave the press to whatever else handles it.
    None,
}

/// What a primary press does, from what is known about it: whether it landed on the band's empty background (nothing
/// inside the row claimed it), its click count, whether the press before it was a primary press on the same row's
/// empty background, and whether the window is in native fullscreen. Presses with another button never reach it: the
/// row listens for the primary button only.
///
/// A repeat with no such predecessor does nothing at all, not even a drag: its pair partner was somewhere else, so this
/// press starts no gesture. It still counts as the predecessor of the next press, so two background presses in a row
/// always pair up whatever came before them.
pub fn decide(background: bool, click_count: usize, paired: bool, fullscreen: bool) -> PressAction {
    if !background || fullscreen {
        return PressAction::None;
    }
    if click_count < 2 {
        PressAction::Drag
    } else if paired {
        PressAction::Zoom
    } else {
        PressAction::None
    }
}

/// The press record the band keeps across presses, for pairing a repeat with the press before it.
#[derive(Default)]
struct Presses {
    /// The row whose empty background the previous press was a primary press on, if it was one.
    previous: Option<Row>,
    /// The same for the press being handled now, once a row has acted on it.
    current: Option<Row>,
    /// Whether something inside a row claimed the press being handled now ([`claims_presses`]).
    claimed: bool,
    /// What starts the window's move, armed by a press that decided to drag and waiting for the pointer to move with
    /// the button still held (see [`band`]). Run by [`watch_presses`], which sees every move in the window, so a drag
    /// that leaves the row at once (one started on its bottom edge, moving down) still starts.
    armed: Option<(Act, gpui::Point<Pixels>)>,
    /// Rows and controls painted after the current root's capture listener. Each window's listener
    /// owns its own list, so drawing another window cannot replace the first window's targets.
    painting: Weak<RefCell<Vec<Region>>>,
}

/// How far the pointer must move with the button held before a band press becomes a drag: a click that wobbles by a
/// pixel or two stays a click, so it can still be the first half of a double-click (once AppKit's window move starts,
/// it takes the release, and the next press no longer counts as a second click). GPUI's own drag start uses the same
/// distance.
const DRAG_THRESHOLD: Pixels = px(2.);

/// What a decided press does: the window's move or zoom in the app, a recorder in tests.
type Act = std::rc::Rc<dyn Fn(PressAction, &mut Window, &mut App)>;

impl Global for Presses {}

/// The veil hides the page from GPUI hit testing. Keep each clipped region as well as its live
/// hitbox so we can recognize a window gesture without delivering the press to the page.
struct Region {
    hitbox: gpui::Hitbox,
    target: Target,
}

/// A veil can pass a gesture to a background, but never through a control or another surface.
enum Target {
    Background(Row, Act),
    Control,
    Veil,
}

/// Only look through a veil which itself has the pointer. A dialog, menu or approval card above
/// it must still win, even when it covers part of a row. The drawn Linux bar sits outside the veil.
fn veiled_background(regions: &[Region], window: &Window) -> Option<(Row, Act)> {
    if !regions
        .iter()
        .any(|r| matches!(r.target, Target::Veil) && r.hitbox.is_hovered(window))
    {
        return None;
    }
    let at = window.mouse_position();
    let mut background = None;
    for region in regions {
        if !region.hitbox.bounds.contains(&at) || !region.hitbox.content_mask.bounds.contains(&at) {
            continue;
        }
        match &region.target {
            Target::Control => return None,
            Target::Background(Row::LinuxTitleBar, _) | Target::Veil => {}
            Target::Background(row, act) => background = Some((*row, act.clone())),
        }
    }
    background
}

/// Paint before the dialog body so the body's occlusion masks this marker too.
pub(crate) fn veil_region() -> impl IntoElement {
    region(Target::Veil, px(0.))
}

/// Use the same frame's clipped hitboxes for activating presses and ordinary window gestures.
fn region(target: Target, edge: Pixels) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |_, hitbox, window, cx| {
            if let Some(regions) = presses(cx).painting.upgrade() {
                // Wait for the bubble phase. By then the root has counted the press (R-APRGK, R-8E0C9)
                // and an open menu, question or result list over the dialog has closed for a press
                // outside it (R-GQ2XD, R-RWZ0K). Stopping the press any earlier would leave
                // that popover up while the window moves.
                if matches!(target, Target::Veil) {
                    let id = hitbox.id;
                    let frame = regions.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase == gpui::DispatchPhase::Bubble
                            && !window.is_fullscreen()
                            && id.is_hovered(window)
                            && let Some((row, act)) = veiled_background(&frame.borrow(), window)
                        {
                            // The backdrop listens to every button, including a Mac Control-click.
                            if event.button == MouseButton::Left {
                                background_press(row, &act, event, window, cx);
                            }
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    });
                }
                regions.borrow_mut().push(Region { hitbox, target });
            }
        },
    )
    .absolute()
    .inset(edge)
}

/// A surface below a second veil may obscure the band even when none of its controls
/// are under the pointer. Its entire footprint is unavailable for window gestures.
pub(crate) fn exclusion() -> impl IntoElement {
    region(Target::Control, px(0.))
}

/// Even disabled buttons own their borders. A drag starting there must leave the window still.
pub(crate) fn button_region(bordered: bool) -> impl IntoElement {
    region(Target::Control, px(if bordered { -1. } else { 0. }))
}

/// A window retains the activating button through release and remembers the click series
/// after that. A redraw between the press and release must not hand half a click to a terminal.
#[derive(Default)]
struct Activation {
    held: Rc<Cell<Option<MouseButton>>>,
    series: Rc<Cell<Option<MouseButton>>>,
}

/// Kit paints its own text selection listener before the app's view. Wrap the entire Kit
/// surface so that raising the window leaves an existing selection alone too. Every platform draws it, so that tests
/// draw what users get. On Linux [`crate::focus::click_focuses_controls`] makes it let every press through.
pub(crate) fn install_activation_filter(cx: &mut App) {
    gpui_base::Root::register_plugin(cx, |_, _| Activation::default());
}

impl gpui::Render for Activation {
    /// This plugin only decorates the surface. It has no overlay of its own.
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

impl gpui_base::RootPlugin for Activation {
    fn has_open_layers(&self, _: &App) -> bool {
        false
    }

    fn decorate(
        &self,
        surface: gpui::AnyElement,
        _: &gpui_base::Root,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        // Capture listeners run in paint order.
        gpui::div().size_full().child(self.filter()).child(surface)
    }
}

/// A Control-click is delivered as a right press, but motion and a release after
/// letting go of Control still name the physical left button.
fn matches_press(held: Option<MouseButton>, button: MouseButton) -> bool {
    held == Some(button) || (held == Some(MouseButton::Right) && button == MouseButton::Left)
}

impl Activation {
    /// AppKit has already activated the window. Consume the gesture before it can start a
    /// control press, selection or mouse report. Wayland uses the same flag for a different
    /// purpose and keeps ordinary click delivery.
    fn filter(&self) -> impl IntoElement + use<> {
        let held = self.held.clone();
        let series = self.series.clone();
        canvas(
            |_, _, _| (),
            move |_, _, window, cx| {
                let regions = Rc::new(RefCell::new(Vec::<Region>::new()));
                presses(cx).painting = Rc::downgrade(&regions);
                let down = held.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != gpui::DispatchPhase::Capture
                        || crate::focus::click_focuses_controls(cx)
                    {
                        return;
                    }
                    // A native drag may take the release. A fresh press always starts over. The count of a
                    // Control-click is always one, so a second one starts over too.
                    let repeat = event.click_count > 1 && matches_press(series.get(), event.button);
                    if !event.first_mouse && !repeat {
                        down.set(None);
                        series.set(None);
                        return;
                    }
                    down.set(Some(event.button));
                    series.set(Some(event.button));
                    let presses = presses(cx);
                    presses.current = None;
                    presses.armed = None;
                    if event.button == MouseButton::Left && !repeat && !window.is_fullscreen() {
                        let regions = regions.borrow();
                        let hits = regions.iter().filter(|r| r.hitbox.is_hovered(window));
                        let visible = hits.clone().find_map(|r| match &r.target {
                            Target::Background(_, act) => Some(act.clone()),
                            _ => None,
                        });
                        if !hits.clone().any(|r| matches!(r.target, Target::Control))
                            && let Some(act) = visible
                                .or_else(|| veiled_background(&regions, window).map(|(_, act)| act))
                        {
                            presses.armed = Some((act, event.position));
                        }
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                });
                let moving = held.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Capture
                        && event
                            .pressed_button
                            .is_some_and(|button| matches_press(moving.get(), button))
                    {
                        if cx.has_active_drag() {
                            // An external file drag enters as a held move with no new press.
                            moving.set(None);
                            presses(cx).armed = None;
                            return;
                        }
                        if drag(event, window, cx) {
                            // AppKit owns the remainder of the gesture, including its release.
                            moving.set(None);
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == gpui::DispatchPhase::Capture
                        && matches_press(held.get(), event.button)
                    {
                        held.set(None);
                        presses(cx).armed = None;
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

/// The record, created on first use (it is the band's own state, not app-wide state the bootstrap installs).
fn presses(cx: &mut App) -> &mut Presses {
    cx.default_global::<Presses>()
}

/// The window-wide listeners the band needs, drawn once by the main view, anywhere in its tree (a listener a frame
/// registers through `on_mouse_event` sees every event in the window whatever is under the pointer): every press first
/// clears the press record, in the capture phase so it runs before any row handles the press; the first move with the
/// primary button held starts a drag a row's press armed; and a release disarms it.
pub fn watch_presses() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, _, window, _| {
            window.on_mouse_event(|_: &MouseDownEvent, phase, _, cx| {
                if phase == gpui::DispatchPhase::Capture {
                    let presses = presses(cx);
                    presses.previous = presses.current.take();
                    presses.claimed = false;
                    presses.armed = None;
                }
            });
            window.on_mouse_event(|event: &MouseMoveEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
                drag(event, window, cx);
            });
            window.on_mouse_event(|_: &MouseUpEvent, _, _, cx| presses(cx).armed = None);
        },
    )
    .absolute()
    .size_0()
}

/// Return whether the platform took over the gesture. The same movement threshold applies
/// whether the window was active or the press raised it.
fn drag(event: &MouseMoveEvent, window: &mut Window, cx: &mut App) -> bool {
    let presses = presses(cx);
    if event.pressed_button != Some(MouseButton::Left) {
        presses.armed = None;
        return false;
    }
    let far = |from: gpui::Point<Pixels>| {
        let d = event.position - from;
        let (dx, dy, limit) = (f32::from(d.x), f32::from(d.y), f32::from(DRAG_THRESHOLD));
        dx * dx + dy * dy > limit * limit
    };
    if presses.armed.as_ref().is_some_and(|(_, from)| far(*from))
        && let Some((act, _)) = presses.armed.take()
    {
        act(PressAction::Drag, window, cx);
        return true;
    }
    false
}

/// Mark `element` (text in the band: the version readout until it becomes a control, a label) as keeping its presses:
/// a press on it neither drags nor zooms the window. Its default is left alone, so the focus rules treat the press as
/// any other press on the page's empty space.
pub fn claims_presses<E: InteractiveElement + ParentElement>(element: E) -> E {
    element
        .child(region(Target::Control, px(0.)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| presses(cx).claimed = true)
}

/// Make `element` one of the band's rows: a press on its empty background drags the window, and a double-click there
/// zooms it (see the module docs). Only on macOS; elsewhere the row is returned as it was.
pub fn row<E: InteractiveElement + ParentElement>(element: E, row: Row) -> E {
    if ON {
        band(element, row, move |action, window, cx| {
            act(row, action, window, cx)
        })
    } else {
        element
    }
}

/// Make `element` the Linux window's drawn title bar: the band's press rule on every platform (the bar is drawn only on
/// Linux, but tests run its rule everywhere), so a press on its background and a move drag the window and a
/// double-click maximizes or restores it, as a compositor's own title bar does.
pub(crate) fn title_bar_row<E: InteractiveElement + ParentElement>(element: E) -> E {
    band(element, Row::LinuxTitleBar, move |action, window, cx| {
        act(Row::LinuxTitleBar, action, window, cx)
    })
}

/// [`row`] on every platform, with what a decided press does passed in (`act` in the app), so tests on GPUI's fake
/// platform see each decision instead of a native drag that platform cannot make.
pub(super) fn band<E: InteractiveElement + ParentElement>(
    element: E,
    row: Row,
    act: impl Fn(PressAction, &mut Window, &mut App) + 'static,
) -> E {
    // A press that decides to drag only arms the move; the first move of the pointer with the button still held starts
    // it. Starting AppKit's window move on the press itself hands the rest of the click to AppKit's drag loop, which
    // takes the release, and the next press then never counts as the second click of a double-click: on the test Mac
    // (2026-11-14) no double-click on the band ever zoomed that way. Arming on the press and moving on motion is how
    // the GPUI prototype's band did it, and a click without motion now does nothing at all, as R-N25GD asks. The motion
    // is watched window-wide ([`watch_presses`]), not on the row, since the pointer may leave the row with its first move.
    let act: Act = std::rc::Rc::new(act);
    element
        .child(region(Target::Background(row, act.clone()), px(0.)))
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            if window.default_prevented() || presses(cx).claimed {
                act(PressAction::None, window, cx);
            } else {
                background_press(row, &act, event, window, cx);
            }
        })
}

/// Share click pairing and drag arming across direct and veiled presses. In particular, a
/// double-click cannot start on one row and zoom on the other.
fn background_press(
    row: Row,
    act: &Act,
    event: &MouseDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let presses = presses(cx);
    let paired = presses.previous == Some(row);
    presses.current = Some(row);
    let action = decide(true, event.click_count, paired, window.is_fullscreen());
    if action == PressAction::Drag {
        presses.armed = Some((act.clone(), event.position));
    } else {
        act(action, window, cx);
    }
}

/// A strip of the band with nothing in it, [`HEIGHT`] tall and as wide as its container: what stands in for the
/// session's top row with no session open (the old `.main-empty-titlebar`), laid over the top of the empty pane, and
/// the room above the notice banners. Only on macOS; `None` elsewhere.
pub fn strip(id: &'static str, which: Row) -> Option<impl IntoElement> {
    ON.then(|| row(gpui::div().id(id).w_full().h(HEIGHT).flex_none(), which))
}

/// Where tests of the real app's rows see what the band decided (`desktop::tests::mac`): GPUI's test platform cannot
/// move or zoom a window, so with this installed a decided press is recorded instead of performed. Test builds only.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct Decisions(pub(crate) Vec<(Row, PressAction)>);

#[cfg(test)]
impl Global for Decisions {}

/// Perform a press `row` decided on the real window (or, in a test that installed [`Decisions`], record it).
fn act(row: Row, action: PressAction, window: &mut Window, cx: &mut App) {
    #[cfg(test)]
    if cx.has_global::<Decisions>() {
        cx.default_global::<Decisions>().0.push((row, action));
        return;
    }
    #[cfg(not(test))]
    let _ = (row, cx);
    match action {
        PressAction::Drag => window.start_window_move(),
        PressAction::Zoom => window.zoom_window(),
        PressAction::None => {}
    }
}
