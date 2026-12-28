//! The in-process test harness: what every GUI test sets up, and the checks every test step runs.
//!
//! Two kinds of context, because GPUI's test context fakes text. [`TestAppContext`] (with `#[gpui::test]`) gives a
//! deterministic scheduler and simulated input, and is right for behavior: what redraws, where focus goes, which
//! command is sent. But its text system gives every character the same width, so anything about layout (wrapping,
//! truncation, what fits at the minimum window size, the terminal's cell grid) proves nothing there; for those,
//! [`headless`] gives a real text system with the bundled fonts and a real (software, on Linux) renderer, the same
//! setup the screenshot goldens use.
//!
//! [`check_invariants`] is the hook every test step calls: the focus coordinator's rules (with a layer open that keeps
//! Tab in, focus is inside the topmost one; with a home set, something holds focus) and the layer manager's (every open
//! popover's anchor was drawn, and a popover that never takes focus does not hold it). GPUI cannot hold two focused
//! elements in one window, so "exactly one" needs only the "at least one" half, which the rules give wherever R-8GH0R
//! requires it.
//!
//! For behavior tests, [`open`] is the harness: a window built the way the app builds its own, and step helpers
//! ([`keys`], [`press`], [`release`], [`click`], [`redraw`], [`advance`], [`settle`]) that each end with [`check`],
//! so a test written with them runs the invariant checks after every step. A test that drives the window with its
//! own input, a mouse move, a scroll or a resize calls [`settle`] or [`check`] itself after its step. A test
//! that needs a root view [`open`]'s scene cannot give (one with state of its own, or action handlers on the root
//! element, where an action dispatched with nothing else focused still reaches them) builds that view through
//! [`root::attach`] and [`root::wrap`] and opens it with [`open_view`], or [`another_window`] for a second window, so
//! that its window and its checks are the same as everyone else's. The self-tests at the end of this file make every
//! step helper prove that it checks.
//!
//! A test that asks what color something was painted in reads [`painted_boxes`], not GPUI's own list of quads, which
//! holds pieces of boxes.
//!
//! Between the step helpers and the self-tests sit the fixtures that several test modules share: the focus handles,
//! buttons, dialogs, menus and questions that the focus, layer and prompt tests open, and the fake helm with the app
//! serving it, which the UI-session, store and layer tests use and the operation store's and the areas' tests build on
//! (`started`, `sessions`, `meta`, `session_entry`). A fixture that only one test module uses stays in that module.
//! After them, a section that areas may append to holds the helpers several tests share (`frame`, `focused_id`), with
//! the rule for adding one; the helpers above it change only by request.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use farhelm_helm_client::collections::decode_state;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::fake::terminal::{FakeTerminal, FakeTerminalRequest};
use farhelm_helm_client::{ChannelState, PushedState};
use farhelm_proto::grid::GridOutput;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionMeta, CollectionState, KeyedEntry,
};
use gpui::{
    AnyElement, App, AppContext as _, Background, Bounds, Context, Edges, Entity, FocusHandle,
    HeadlessAppContext, Hsla, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    ParentElement as _, Pixels, Point, Render, ScaledPixels, Styled as _, TestAppContext,
    VisualTestContext, Window, div, px,
};
use gpui_component::Root;

use crate::components::{Button, HoverHelp, Role, Tier};
use crate::focus::Mark;
use crate::layers::{Anchor, Dialog, LayerId, Popover};
use crate::main_view::MainView;
use crate::prompt::{Answer, Question};
use crate::session::{self, Connection, UiSession};
use crate::{assets, bootstrap, focus, layers, render_count, root};

/// Install the app-wide state a test needs, as the real bootstrap does, on a fake-platform test context, with one
/// exception: Linux's click rule is in force (a click focuses the control it lands on) whatever OS the suite runs on.
///
/// The app's own default is the platform's rule ([`focus::CLICK_FOCUSES_CONTROLS`]), and on macOS a click focuses no
/// button. Tests written on Linux took Linux's rule for granted without setting it, so on a Mac their clicks left focus
/// where it was and they failed for reasons that had nothing to do with what they test. With the rule fixed here, a
/// test that does not choose one runs the same everywhere. A test of the Mac rule sets it after this, with
/// [`focus::set_click_focuses_controls`] and `false`, as many already do; calling this again resets it.
///
/// The rule is set through the focus coordinator's existing test seam, so nothing changes in the app outside tests.
pub fn install(cx: &mut TestAppContext) {
    cx.update(|cx| {
        if let Err(error) = bootstrap::install(cx) {
            panic!("bootstrap failed in a test: {error:#}");
        }
        focus::set_click_focuses_controls(true, cx);
    });
}

/// A headless app with a real text system that knows only the bundled fonts (so a font installed on the machine can
/// never change a result) and the platform's headless renderer, bootstrapped like the real app.
///
/// A machine without a headless renderer fails at capture time; the screenshot goldens treat that as a failure, not a
/// skip.
///
/// Like [`install`], it puts Linux's click rule in force on every OS, for the same reason.
pub fn headless() -> anyhow::Result<HeadlessAppContext> {
    let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        assets::UI_FONT,
    ));
    let mut cx = HeadlessAppContext::with_platform(
        text_system,
        Arc::new(assets::Assets),
        gpui_platform::current_headless_renderer,
    );
    cx.update(bootstrap::install)?;
    cx.update(|cx| focus::set_click_focuses_controls(true, cx));
    Ok(cx)
}

/// The checks every test step runs against `window`, called from inside an update of that window. Panics with what
/// was wrong, so the failing step is the one that broke the invariant, not a later assertion that tripped over its
/// consequences.
pub fn check_invariants(window: &mut Window, cx: &mut App) {
    if let Some(problem) =
        focus::invariant_violation(window, cx).or_else(|| layers::invariant_violation(window, cx))
    {
        panic!("invariant broken: {problem}");
    }
}

// ---- What a frame painted -------------------------------------------------------------------------------------------

/// A box the last frame painted: its fill, its edges, or both, put back together by [`painted_boxes`].
#[derive(Clone, Debug, PartialEq)]
pub struct PaintedBox {
    /// The whole box in scaled pixels, not clipped.
    pub bounds: Bounds<ScaledPixels>,
    /// What fills it. `None` for a box that paints only edges, such as a focus ring.
    pub fill: Option<Background>,
    /// The color and widths of its edges, when it paints any.
    pub edges: Option<(Hsla, Edges<ScaledPixels>)>,
}

/// The boxes of the last drawn frame, as the elements painted them, for tests that ask what color a control's own box
/// has or whether it wears a ring.
///
/// `Window::painted_quads` alone does not answer that. GPUI hands its renderer one box as up to five quads, an interior
/// and the strips around it, all with the box's full bounds and told apart by their content masks, so a test that
/// counts quads counts pieces. Worse, the strips of a square-cornered edge are plain fills in the edge's color with no
/// border widths, so a test that looks for a border finds none, and one asserting there is no ring would pass over a
/// painted ring.
///
/// GPUI's elements paint their fill and their edges as two boxes, so expect one entry for each. Two identical boxes at
/// the same place come back as one. The widths of a square edge are read from its strips, which are clipped with the
/// box: ask about boxes that are in view.
pub fn painted_boxes(window: &Window) -> Vec<PaintedBox> {
    let none = Edges::default();
    let mut boxes: Vec<PaintedBox> = Vec::new();
    for quad in window.painted_quads() {
        let edged = !quad.border_color.is_transparent();
        let strip = edged
            && quad.border_widths == none
            && quad.background == Background::from(quad.border_color);
        let mut widths = quad.border_widths;
        if strip {
            // Which side this strip is: GPUI gives the top and bottom ones the box's full width.
            let (mask, bounds) = (quad.content_mask.bounds, quad.bounds);
            if mask.size.width == bounds.size.width && mask.size.height < bounds.size.height {
                if mask.top() == bounds.top() {
                    widths.top = mask.size.height;
                } else {
                    widths.bottom = mask.size.height;
                }
            } else if mask.left() == bounds.left() {
                widths.left = mask.size.width;
            } else {
                widths.right = mask.size.width;
            }
        }
        let fill = (!strip && !quad.background.is_transparent()).then_some(quad.background);
        let color = edged.then_some(quad.border_color);
        let whole = boxes.iter_mut().find(|whole| {
            whole.bounds == quad.bounds
                && whole.edges.as_ref().map(|(color, _)| *color) == color
                && (whole.fill == fill || whole.fill.is_none() || fill.is_none())
        });
        match whole {
            Some(whole) => {
                whole.fill = whole.fill.or(fill);
                if let Some((_, edges)) = &mut whole.edges {
                    edges.top = edges.top.max(widths.top);
                    edges.right = edges.right.max(widths.right);
                    edges.bottom = edges.bottom.max(widths.bottom);
                    edges.left = edges.left.max(widths.left);
                }
            }
            None => boxes.push(PaintedBox {
                bounds: quad.bounds,
                fill,
                edges: color.map(|color| (color, widths)),
            }),
        }
    }
    // A fill whose element named an edge color but no edge width paints no edge.
    for whole in &mut boxes {
        whole.edges = whole.edges.filter(|(_, widths)| *widths != none);
    }
    boxes
}

// ---- The behavior harness --------------------------------------------------------------------------------------------

/// What a test draws in its window, called on every render of the scene.
type Draw = dyn Fn(&mut Window, &mut App) -> AnyElement;

/// The root view [`open`] draws a test's content in, wired through [`root`] exactly as the main view is: Farhelm's key
/// context and focus actions, the layer stack, the focus coordinator and the overlay on top. The content is laid out as
/// a column from the top-left corner, inside 20 pixels of padding, so a point near the window's corner is empty space a
/// test can move or click to. It records its renders as `"scene"` (see [`render_count`]).
struct Scene {
    draw: Box<Draw>,
    root: root::Attachment,
}

impl Render for Scene {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_count::record("scene", cx);
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .gap(px(8.))
            .child((self.draw)(window, cx));
        root::wrap(content, &self.root, window, cx)
    }
}

/// Open a bootstrapped, active window drawing `draw` in a [`Scene`] inside GPUI Kit's `Root`, as the app does, and
/// check it once its first frame has settled.
///
/// `draw` is called again on every render, so it may read state the test changes later; after a change that notifies
/// nothing (a plain cell), call [`redraw`].
pub fn open(
    cx: &mut TestAppContext,
    draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    install(cx);
    let (_, cx) = open_view(cx, |window, cx| Scene {
        draw: Box::new(draw),
        root: root::attach(window, cx),
    });
    cx
}

/// [`open`] for a root view of the test's own, which `build` makes and which must wire itself through
/// [`root::attach`] and [`root::wrap`] as every root view does: the view goes inside GPUI Kit's `Root`, and the window
/// is activated and checked once its first frame has settled, exactly as [`open`] does. Returns the view, for a test
/// that reads or changes its state, with the window's context.
///
/// Unlike [`open`], this does not bootstrap the app: call [`install`] first, which leaves room for a test that needs
/// app state before its window exists (a UI session its view is made for).
pub fn open_view<V: Render>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
) -> (Entity<V>, &mut VisualTestContext) {
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let made = cx.new(|cx| build(window, cx));
        view = Some(made.clone());
        Root::new(made, window, cx)
    });
    activate_and_check(cx);
    (built(view), cx)
}

/// A second window in an app [`open`] or [`open_view`] already bootstrapped, for a test about more than one window:
/// `build` makes its root view as for [`open_view`], and the window is activated (so it becomes the active window, and
/// the one before it inactive) and checked the same way. Owned rather than borrowed from `cx`, so the test can keep
/// driving its first window's context beside it.
pub fn another_window<V: Render>(
    cx: &VisualTestContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
) -> (Entity<V>, VisualTestContext) {
    let mut app = cx.cx.clone();
    let mut view = None;
    let window = app.add_window(|window, cx| {
        let made = cx.new(|cx| build(window, cx));
        view = Some(made.clone());
        Root::new(made, window, cx)
    });
    let mut other = VisualTestContext::from_window(window.into(), &cx.cx);
    activate_and_check(&mut other);
    (built(view), other)
}

/// The root view a window builder made. GPUI runs the builder before `add_window` returns, so a missing view is a
/// broken harness.
fn built<V>(view: Option<Entity<V>>) -> Entity<V> {
    match view {
        Some(view) => view,
        None => panic!("the window builder did not run"),
    }
}

/// Activate a newly opened window, let its first frame settle, and check it.
///
/// The window is activated because simulated windows start inactive, and an inactive window has no focus path for keys
/// to follow: without it a key test would pass or fail for reasons that have nothing to do with the app.
fn activate_and_check(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    settle(cx);
}

/// Run the per-step checks ([`check_invariants`]) against the test's window.
pub fn check(cx: &mut VisualTestContext) {
    cx.update(check_invariants);
}

/// Run whatever is queued until the app is idle (output a fake stream delivered, a raw event's handlers, a deferred
/// focus move), and check. Unlike [`redraw`], this asks for no frame of its own, so a test that counts renders sees only
/// the ones its step caused.
pub fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    check(cx);
}

/// Send a raw key-down with no native or IME data. Set `held` to
/// exercise auto-repeat at the current focus. Settle the event's own
/// work so tests can inspect it before sending the release.
pub(crate) fn press(cx: &mut VisualTestContext, chord: &'static str, held: bool) {
    cx.simulate_event(gpui::KeyDownEvent {
        native_key: None,
        keystroke: gpui::Keystroke::parse(chord).unwrap(),
        is_held: held,
        prefer_character_input: false,
    });
    settle(cx);
}

/// Send the matching raw key-up and settle its effects. GPUI can turn
/// the release of Enter or Space into a click on the focused control.
pub(crate) fn release(cx: &mut VisualTestContext, chord: &'static str) {
    cx.simulate_event(gpui::KeyUpEvent {
        native_key: None,
        keystroke: gpui::Keystroke::parse(chord).unwrap(),
    });
    settle(cx);
}

/// Redraw after a change the scene's draw function reads from a plain cell, which notifies nothing, and check.
pub fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    settle(cx);
}

/// Press keys against the presented UI and check (GPUI's keystroke syntax, space-separated: `"tab shift-tab"`).
/// Use raw input to model a key that beats the next frame.
pub fn keys(cx: &mut VisualTestContext, keystrokes: &str) {
    show_next_frame(cx);
    cx.simulate_keystrokes(keystrokes);
    check(cx);
}

/// Select the whole value of the focused text field to prepare it for replacement. Dispatch the same action as
/// the Edit menu so test setup can replace multi-line text on either platform.
///
/// Do not replace this with a keystroke: Linux text fields have no Select All key (Ctrl+A moves to the line's start,
/// R-SM9VF), so a test pressing it there would quietly type at the start instead of replacing.
pub(crate) fn select_all_text(cx: &mut VisualTestContext) {
    show_next_frame(cx);
    cx.update(|window, cx| {
        window.dispatch_action(crate::components::EditCommand::SelectAll.action(), cx)
    });
    settle(cx);
}

/// Let `duration` pass on the executor's clock (a pointer resting for the hover delay, a deadline expiring), run
/// whatever that wakes until the app is idle, and check.
pub fn advance(cx: &mut VisualTestContext, duration: Duration) {
    cx.executor().advance_clock(duration);
    cx.run_until_parked();
    check(cx);
}

/// Click the center of the presented element under `selector` and check. Panics if it was absent. Use raw input to
/// model a click against a frame superseded in the store.
pub fn click(cx: &mut VisualTestContext, selector: &'static str) {
    show_next_frame(cx);
    let at = center(cx, selector);
    cx.simulate_click(at, Modifiers::none());
    check(cx);
}

/// Deliver GPUI's first-mouse mark only on the press, as on macOS. Present a frame
/// before release so a filter that forgets its gesture on redraw cannot pass.
pub(crate) fn activation_click(cx: &mut VisualTestContext, at: Point<Pixels>, to: Point<Pixels>) {
    let button = MouseButton::Left;
    let modifiers = Modifiers::none();
    cx.simulate_event(gpui::MouseDownEvent {
        button,
        position: at,
        modifiers,
        click_count: 1,
        first_mouse: true,
    });
    show_next_frame(cx);
    if to != at {
        cx.simulate_mouse_move(to, button, modifiers);
    }
    cx.simulate_event(gpui::MouseUpEvent {
        button,
        position: to,
        modifiers,
        click_count: 0,
    });
    settle(cx);
}

/// Move a held pointer one pixel and present the frame, returning where it now rests.
///
/// GPUI counts no hitbox as hovered while the last input was a key, until the pointer moves or presses again, so a
/// release straight after a key finishes no click on any button, and a test of a held press would pass without the
/// guard it exists for. A person holding the button rarely keeps the pointer perfectly still, so the nudge is the
/// realistic case as well.
pub(crate) fn nudge_held_pointer(cx: &mut VisualTestContext, at: Point<Pixels>) -> Point<Pixels> {
    let nudged = at + gpui::point(px(1.), px(0.));
    cx.simulate_mouse_move(nudged, MouseButton::Left, Modifiers::none());
    show_next_frame(cx);
    nudged
}

/// The second click of a double-click at `at`, against the presented UI, and check. A real one comes back to the same
/// spot whatever is there by then, so this takes a point rather than a selector.
///
/// Its release has the click count 0 that macOS reports when the button was held for a while. Linux repeats the press's
/// count there, so a guard that reads the release would pass on Linux and miss such a click on a Mac.
pub(crate) fn click_again(cx: &mut VisualTestContext, at: Point<Pixels>) {
    show_next_frame(cx);
    for event in counted_click_at(at, 2, 0) {
        cx.update(|window, cx| window.dispatch_event(event, cx));
        settle(cx);
    }
}

/// Where the element drawn under `selector` (its `debug_selector`, or a component's id) was last drawn. Panics if
/// nothing was, since every caller's next step would otherwise act on a point that is not the element.
pub fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    match cx.debug_bounds(selector) {
        Some(bounds) => bounds,
        None => panic!("{selector} was not drawn"),
    }
}

/// The center of the element drawn under `selector`; see [`bounds`].
pub fn center(cx: &mut VisualTestContext, selector: &'static str) -> Point<Pixels> {
    bounds(cx, selector).center()
}

// ---- Shared fixtures of the focus, layer and prompt tests -----------------------------------------------------------

/// Release outside the button to focus it without running the action under test.
pub(crate) fn focus_without_pressing(cx: &mut VisualTestContext, button: &str) {
    show_next_frame(cx);
    let at = frame(cx)
        .iter()
        .find(|node| node.element_id.as_deref() == Some(button))
        .expect("action to focus")
        .bounds
        .center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.simulate_mouse_up(
        gpui::point(px(1.), px(1.)),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    settle(cx);
    assert!(focus_in(cx, button), "{button}");
}

/// A tab-stop focus handle the test owns, to give a control and then ask whether it is focused.
pub(crate) fn handle(cx: &mut VisualTestContext) -> FocusHandle {
    cx.update(|_, cx| cx.focus_handle().tab_stop(true))
}

/// Whether `handle` holds the window's focus now.
pub(crate) fn focused(cx: &mut VisualTestContext, handle: &FocusHandle) -> bool {
    cx.update(|window, _| handle.is_focused(window))
}

/// The accessible description a screen reader gets for the one menu command named `label`, or `None` when it has none.
/// Only menu commands count, since a button on the page can have the same name (the session header's Clone). Connects a
/// screen reader first, since there is no accessibility tree without one: the driver record that [`frame`] returns has
/// no descriptions.
pub(crate) fn spoken_description(cx: &mut VisualTestContext, label: &str) -> Option<String> {
    cx.simulate_accessibility_activation();
    redraw(cx);
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    let tree: serde_json::Value =
        serde_json::from_str(&tree.expect("the premise: a screen reader")).unwrap();
    let nodes = tree["nodes"].as_object().expect("the tree has nodes");
    let mut named = nodes
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == "MenuItem" && aria["label"] == label);
    let found = named
        .next()
        .unwrap_or_else(|| panic!("no menu command is named {label}"));
    assert!(
        named.next().is_none(),
        "more than one menu command is named {label}"
    );
    found["description"].as_str().map(str::to_owned)
}

/// Force a move to `target` and let recovery settle. This bypasses the accessibility focus filter
/// so a test can still exercise recovery even when a real request would be rejected.
pub(crate) fn request_focus(cx: &mut VisualTestContext, target: &FocusHandle) {
    cx.update(|window, cx| focus::force_focus(target, window, cx));
    settle(cx);
}

/// What holds the window's focus now, for a test that needs the handle of a control only the app holds (a terminal's).
/// Panics when nothing does.
pub(crate) fn focused_handle(cx: &mut VisualTestContext) -> FocusHandle {
    match cx.update(|window, cx| window.focused(cx)) {
        Some(focused) => focused,
        None => panic!("the premise: something holds focus"),
    }
}

/// Check that the keyboard scrolls the entries of the notification list just opened: Tab reaches a region named
/// "Notification list", End shows the end of `scrolled`, the element that scrolls them, and Page Up moves back.
///
/// The end is read from the last thing painted inside the list, not from an entry's id, so that the session bell's list
/// and the sidebar's panel share the check.
pub(crate) fn entries_scroll_by_keyboard(cx: &mut VisualTestContext, scrolled: &str) {
    // The lowest edge of what the scrolling element holds, and its own bottom edge.
    let edges = |cx: &mut VisualTestContext| {
        let nodes = frame(cx);
        let list = nodes
            .iter()
            .position(|node| node.element_id.as_deref() == Some(scrolled))
            .expect("the entries are drawn");
        let lowest = nodes
            .iter()
            .filter(|node| node.parent == Some(list))
            .map(|node| node.bounds.bottom())
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
            .expect("the list holds entries");
        (lowest, nodes[list].bounds.bottom())
    };
    let (start, bottom) = edges(cx);
    assert!(start > bottom, "the premise: the entries overflow the list");
    keys(cx, "tab");
    let stop = frame(cx)
        .into_iter()
        .find(|node| node.flags.focused)
        .map(|node| (node.role, node.label));
    assert_eq!(
        stop,
        Some((Some(gpui::Role::Region), Some("Notification list".into())))
    );
    keys(cx, "end");
    let (end, bottom) = edges(cx);
    assert!(
        end <= bottom,
        "End shows the last entry: {end:?} {bottom:?}"
    );
    keys(cx, "pageup");
    assert!(edges(cx).0 > end, "Page Up scrolls back");
}

/// A button the test can find (`id` is its selector) and whose focus handle it holds.
pub(crate) fn button(id: &'static str, focus: &FocusHandle) -> Button {
    Button::new(id, id, HoverHelp::tooltip("A test control"), Role::Button).focus(focus)
}

/// A dialog's content view: some buttons, drawn under its own selector.
pub(crate) struct Panel {
    pub(crate) controls: Vec<(&'static str, FocusHandle)>,
    pub(crate) shown: Rc<Cell<bool>>,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let shown = self.shown.get();
        div()
            .debug_selector(|| "panel".into())
            .w(px(300.))
            .p(px(20.))
            .flex()
            .gap(px(8.))
            .children(
                self.controls
                    .iter()
                    // The last control can be taken away, to test a focused control disappearing.
                    .enumerate()
                    .filter(|(index, _)| shown || *index + 1 < self.controls.len())
                    .map(|(_, (id, focus))| button(id, focus)),
            )
    }
}

/// Open a dialog of `controls`, starting on `start`, for a mark taken now.
pub(crate) fn open_dialog(
    cx: &mut VisualTestContext,
    controls: Vec<(&'static str, FocusHandle)>,
    start: &FocusHandle,
) -> (LayerId, FocusHandle, Rc<Cell<bool>>) {
    open_dialog_returning(cx, controls, start, focus::ReturnTo::Opener)
}

/// [`open_dialog`], returning focus where `returns_to` says when it closes.
pub(crate) fn open_dialog_returning(
    cx: &mut VisualTestContext,
    controls: Vec<(&'static str, FocusHandle)>,
    start: &FocusHandle,
    returns_to: focus::ReturnTo,
) -> (LayerId, FocusHandle, Rc<Cell<bool>>) {
    let shown = Rc::new(Cell::new(true));
    let container = handle(cx);
    let (start, kept, panel_shown) = (start.clone(), container.clone(), shown.clone());
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| Panel {
            controls,
            shown: panel_shown,
        });
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: kept,
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    match id {
        Some(id) => (id, container, shown),
        None => panic!("the dialog did not open"),
    }
}

/// Whether the layer `id` is still open.
pub(crate) fn is_open(cx: &mut VisualTestContext, id: LayerId) -> bool {
    cx.update(|window, cx| layers::is_open(id, window, cx))
}

/// Make the coordinator follow `reach` for which controls Tab reaches, as the bootstrap does with the host's answer.
pub(crate) fn follow(cx: &mut VisualTestContext, reach: &Rc<Cell<focus::TabReach>>) {
    let reach = reach.clone();
    cx.update(move |_, cx| focus::follow_tab_reach(Rc::new(move || reach.get()), cx));
}

/// What a test dialog or question is about.
pub(crate) struct Thing {
    pub(crate) name: String,
}

/// A popover menu's own content: its items.
struct Menu {
    items: Vec<(&'static str, FocusHandle)>,
}

impl Render for Menu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        layers::panel(cx)
            .debug_selector(|| "menu".into())
            .w(px(160.))
            .children(self.items.iter().map(|(id, focus)| button(id, focus)))
    }
}

/// Draw an anchor element under `selector` and hand its anchor out through `out`, as a row's menu button will.
pub(crate) fn anchor_element(
    selector: &'static str,
    out: &Rc<RefCell<Option<Anchor>>>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let anchor = Anchor::for_element(format!("{selector}-anchor"), window, cx);
    out.replace(Some(anchor.clone()));
    div()
        .relative()
        .debug_selector(move || selector.into())
        .w(px(80.))
        .child(div().h(px(24.)))
        .child(anchor.track())
}

/// Open a menu of `items` below `anchor`, starting on the first, for a mark taken now.
pub(crate) fn open_menu(
    cx: &mut VisualTestContext,
    anchor: Anchor,
    items: Vec<(&'static str, FocusHandle)>,
) -> LayerId {
    let start = items[0].1.clone();
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| Menu { items });
        let mark = Mark::take(cx);
        layers::open_popover(
            Popover::menu(view, cx.focus_handle(), anchor, start),
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    match id {
        Some(id) => id,
        None => panic!("the menu did not open"),
    }
}

/// A question about a thing, frozen at `name`.
pub(crate) fn question(name: &str) -> Question<String> {
    Question::new(
        "Delete it?",
        Answer::new(
            "Delete",
            HoverHelp::tooltip("Delete it for good"),
            Tier::Danger,
        ),
        name.to_string(),
    )
    .summary(name.to_string())
    .line("Its history is removed.")
}

// ---- The fake helm, and the app serving it --------------------------------------------------------------------------

/// The sessions collection's metadata for a complete, available listing in the order `order`.
pub(crate) fn meta(order: &[&str]) -> CollectionMeta {
    CollectionMeta {
        availability: Availability::Available,
        order: order.iter().map(|key| key.to_string()).collect(),
        counts: None,
        selected_outside_query: None,
        selected_cut: false,
        session_groups: Vec::new(),
        late_rename: None,
    }
}

/// A session row under `key`: the helm's own pinned list fixture, so the test follows the wire shape the helm serves.
pub(crate) fn session_entry(key: &str) -> KeyedEntry {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../farhelm-helm/http-contract/session-list.json"
    ))
    .unwrap();
    let mut value = fixture["sessions"][0].clone();
    // The HTTP example covers viewer metadata. The common GUI fixture
    // starts unmuted and ungrouped until a test names either choice, and
    // with no seen mark time, so its seen state is the activity stamp's alone.
    value["mute"] = serde_json::Value::Null;
    value["group"] = serde_json::Value::Null;
    value["seen_marked_at"] = serde_json::Value::Null;
    KeyedEntry {
        key: key.into(),
        value,
    }
}

/// The sessions collection holding rows under `keys`, in that order.
pub(crate) fn sessions(keys: &[&str]) -> CollectionState {
    CollectionState {
        collection: Collection::Sessions,
        meta: meta(keys),
        entries: keys.iter().map(|key| session_entry(key)).collect(),
    }
}

/// The app, bootstrapped as for real, serving the fake helm's channel. The channel starts `Connecting`.
pub(crate) fn started(cx: &mut TestAppContext) -> (FakeHelm, Entity<Connection>) {
    install(cx);
    let (fake, handle, events) = FakeHelm::new();
    let connection = cx.update(|cx| session::start(handle, events, None, cx));
    cx.run_until_parked();
    (fake, connection)
}

/// The connection's channel state now.
pub(crate) fn state(connection: &Entity<Connection>, cx: &mut TestAppContext) -> ChannelState {
    cx.update(|cx| connection.read(cx).state().clone())
}

/// The connection's current UI session; `None` while the window is inert (before the first snapshot, after a reset).
pub(crate) fn current(
    connection: &Entity<Connection>,
    cx: &mut TestAppContext,
) -> Option<Entity<UiSession>> {
    cx.update(|cx| connection.read(cx).session().cloned())
}

/// The quiet-point consistency check: the current session's store must equal a fresh decode of `expected`, the whole
/// state the helm holds now.
pub(crate) fn check_store(
    connection: &Entity<Connection>,
    expected: &[CollectionState],
    cx: &mut TestAppContext,
) {
    let fresh: Vec<PushedState> = expected
        .iter()
        .cloned()
        .map(|state| decode_state(state).unwrap())
        .collect();
    let differences = cx.update(|cx| {
        let session = connection.read(cx).session().unwrap().clone();
        let store = session.read(cx).store().clone();
        store.read(cx).collections().check_against(&fresh)
    });
    assert_eq!(
        differences,
        Vec::<String>::new(),
        "the store matches a fresh snapshot"
    );
}

// ---- Shared helpers, appended on request ------------------------------------------------------------------------------
//
// The extension point for a helper several tests share (docs/gpui/foundation-ownership.md, Test harness row): an area
// appends it here, with a docstring, and its test in `shared_helper_tests` below, adding lines only. A `use` the helper
// needs goes in a `use` line of its own (or the type is named by path), because extending a grouped `use` rewraps it,
// which the extension point does not admit. The helpers above this section and the per-step checks change only by request.

/// One fresh frame's driver record: every element drawn, with its role, accessible name, state, flags and the lines of
/// text it painted, as assistive technology and the agent bridge see it. Turns the window's driver record on (it stays
/// on for the window and changes nothing it draws), redraws, and reads the nodes. Turning the record on and the redraw
/// each render the window, which a test that counts renders must allow for.
pub(crate) fn frame(cx: &mut VisualTestContext) -> Vec<gpui::DriverNode> {
    cx.update(|window, _| window.set_driver_enabled(true));
    redraw(cx);
    cx.update(|window, _| window.driver_nodes().to_vec())
}

/// The `index`th typed launcher search result in `nodes`, in list order. A result's id names its choice rather than its
/// slot (R-SAMRN), so a test or golden that means "the first result" asks by position here instead of spelling an id.
/// Only the rows themselves count: their text and help carry longer ids under the same prefix but no option role.
pub(crate) fn search_option(nodes: &[gpui::DriverNode], index: usize) -> Option<&gpui::DriverNode> {
    list_option(nodes, "launcher-search-option-", index)
}

/// The `index`th recent setup in the launcher's side column in `nodes`, in list order. Its id names the setup, as a
/// search result's does ([`search_option`]), so a test that means "the first recent setup" asks by position here.
pub(crate) fn recent_row(nodes: &[gpui::DriverNode], index: usize) -> Option<&gpui::DriverNode> {
    list_option(nodes, "launcher-recent-", index)
}

/// The folder dropdown includes two headings. Count only actual choices in keyboard order.
pub(crate) fn folder_row(nodes: &[gpui::DriverNode], index: usize) -> Option<&gpui::DriverNode> {
    list_option(nodes, "launcher-folder-option-", index)
}

/// The `index`th list option in `nodes` whose id starts with `prefix`, leaving out the parts of a row and the section
/// titles, which share the prefix but are no options.
fn list_option<'a>(
    nodes: &'a [gpui::DriverNode],
    prefix: &str,
    index: usize,
) -> Option<&'a gpui::DriverNode> {
    nodes
        .iter()
        .filter(|node| {
            node.role == Some(gpui::Role::ListBoxOption)
                && node
                    .element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with(prefix))
        })
        .nth(index)
}

/// Whether the last frame recorded debug bounds for `selector`, the same record that [`bounds`] reads.
/// Use this when absence is expected or forcing a redraw would advance the state the test is observing.
pub(crate) fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

/// The id of the first element holding focus, among those with an id, in a fresh [`frame`]. Unlike [`focused`], which
/// asks whether a handle the test holds has focus, this names whatever has it, for a test that holds no handle (a GPUI
/// Kit field's, a row's own).
pub(crate) fn focused_id(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.flags.focused && node.element_id.is_some())
        .and_then(|node| node.element_id.map(|id| id.to_string()))
}

/// Whether focus is inside the control `id`, from a fresh [`frame`]: the focused element or one around it has that id.
/// GPUI Kit's text inputs share one inner focus id (`input-state`), so [`focused_id`] cannot tell one field from
/// another; the field's own id is on an element around that one.
pub(crate) fn focus_in(cx: &mut VisualTestContext, id: &str) -> bool {
    let nodes = frame(cx);
    nodes.iter().filter(|node| node.flags.focused).any(|node| {
        let mut at = Some(node);
        while let Some(node) = at {
            if node.element_id.as_deref() == Some(id) {
                return true;
            }
            at = node.parent.map(|parent| &nodes[parent]);
        }
        false
    })
}

/// Whether any dialog or popover is open in the window, as the app's shortcuts that refuse while one is open ask it
/// ([`layers::any_open`]): a popover that never takes focus counts, and the pill does not.
pub(crate) fn any_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| layers::any_open(window, cx))
}

/// Whether focus is inside a session terminal: the focused element's key context path, in the last drawn frame,
/// includes the terminal's context ([`crate::actions::TERMINAL_CONTEXT`]), which is where the terminal's key bindings
/// apply. Call it after a step helper, which draws; a focus change since the last frame is judged against that frame.
///
/// It asks the keymap's own constant rather than an element id (`terminal-grid`) or a handle: a renamed id would let
/// every "focus is not on the terminal" assertion pass without checking anything, while the constant is the one the
/// terminal sets, and a handle needs the terminal view, which a test of another area does not hold.
pub(crate) fn terminal_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| {
        window
            .context_stack()
            .iter()
            .any(|context| context.contains(crate::actions::TERMINAL_CONTEXT))
    })
}

/// The text a screen reader gets for `node`: a plain label's accessible value, and every other role's accessible name.
/// The accessibility library reads a `Role::Label` from its value alone, so a label with a name and no value is silent,
/// and this returns `None` for it. Never fall back to the name there: tests that read names passed on notes and
/// warnings no screen reader could read (R-R6TZG).
pub(crate) fn spoken(node: &gpui::DriverNode) -> Option<&str> {
    match node.role {
        Some(gpui::Role::Label) => node.value.as_deref(),
        _ => node.label.as_deref(),
    }
}

/// The [`spoken`] text of what is drawn under element id `id` in a fresh [`frame`], or `None` when nothing with that id
/// was drawn or a screen reader gets nothing from it. For a test that reads a line the app wrote (a refusal, a status, a
/// host value drawn through a host sentence, whose text is escaped) or a control's label, by the id the view gave it.
pub(crate) fn label(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .and_then(|node| spoken(&node).map(str::to_owned))
}

/// What a screen reader gets for the newest window notice's words, or `None` when no notice is posted or its banner
/// isn't drawn. The words' element id is the post's own number (`main_view::banner`), which a test can't know.
pub(crate) fn notice_words(cx: &mut VisualTestContext) -> Option<String> {
    let (sequence, _) = cx.update(|_, cx| crate::notices::posted_with_sequence(cx).pop())?;
    label(cx, &format!("notice-words-{sequence}"))
}

/// The one command the fake helm received since its commands were last taken, which must be `method` on `path`: its
/// envelope id, to reply to, and its body (`null` when it had none). Panics when anything else, or more or less than one
/// command, was sent, so a test that expects one request also proves nothing else went out.
pub(crate) fn one_command(
    helm: &mut FakeHelm,
    method: farhelm_helm_client::Method,
    path: &str,
) -> (u64, serde_json::Value) {
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one command was sent: {sent:?}");
    assert_eq!((sent[0].method, sent[0].path.as_str()), (method, path));
    (sent[0].id, sent[0].body.clone().unwrap_or_default())
}

/// The real main view over the fake helm, in an active window, with the helm's side of every terminal stream its pane
/// opened. Made by [`open_main`]; [`MainWindow::terminal_live`] gives it a live, focused terminal, the starting point of
/// a test about a key pressed from the terminal (a chord that must open something and never reach the program).
///
/// A test module adds steps of its own as inherent methods in its own file (`impl MainWindow<'_>`, usually through a
/// local `type Main<'a> = MainWindow<'a>`), so its call sites read `main.step()`. NOTE: Those methods share one
/// namespace across the crate: two modules that pick the same name fail to compile, and the later one renames its own.
pub(crate) struct MainWindow<'a> {
    /// The window's context, for the step helpers.
    pub(crate) cx: &'a mut VisualTestContext,
    /// The helm's side of the channel: the commands the window sent, and the replies and pushes the test makes.
    pub(crate) helm: FakeHelm,
    /// The helm's side of each terminal stream the pane opened, in the order it opened them. The first is the terminal
    /// of the session open at startup.
    pub(crate) terminals: Rc<RefCell<Vec<FakeTerminal>>>,
}

/// The main view connected to the fake helm with `snapshot` (the app bootstrapped as for real, through [`started`]),
/// its connection serving fake terminal streams, open in an active window and checked once settled.
///
/// On return the channel is connected with `snapshot` taken in. If the snapshot's preferences open a session (the last
/// visited) on a host the helm reaches, its pane has opened that session's terminal stream, recorded first in
/// `terminals`, which is still attaching: no socket is open and nothing is replayed; a stale session mounts the
/// unavailable card instead, and opens no stream. Focus is wherever the main view puts it at startup, which with a
/// reachable session open is that terminal. Nothing else is assumed about the snapshot, so a test of the
/// state before the preferences arrive passes a snapshot without them.
pub(crate) fn open_main(cx: &mut TestAppContext, snapshot: Vec<CollectionState>) -> MainWindow<'_> {
    let (mut helm, connection) = started(cx);
    let terminals: Rc<RefCell<Vec<FakeTerminal>>> = Rc::default();
    let record = terminals.clone();
    cx.update(|cx| {
        connection.update(cx, |connection, _| {
            connection.serve_terminals(move |attach| {
                let (terminal, handle, events) = FakeTerminal::open(&attach);
                record.borrow_mut().push(terminal);
                (handle, events)
            })
        })
    });
    helm.connect(snapshot);
    cx.run_until_parked();
    let (_, cx) = open_view(cx, MainView::new);
    MainWindow {
        cx,
        helm,
        terminals,
    }
}

impl MainWindow<'_> {
    /// Bring the first terminal the pane opened live: its socket opens, it replays a [`blank_screen`] at the size its
    /// attach asked for and ends the replay, and the window settles.
    ///
    /// On return the attachment is live, so input the terminal sends is delivered; the terminal holds focus, which is
    /// asserted here because every caller's test rests on it; and [`MainWindow::program_input`] counts from this point
    /// (whatever the terminal sent before is taken). Panics when the pane opened no terminal or focus is elsewhere.
    pub(crate) fn terminal_live(&mut self) {
        {
            let mut terminals = self.terminals.borrow_mut();
            let Some(terminal) = terminals.first_mut() else {
                panic!("the premise: the pane opened a terminal");
            };
            let asked = terminal.attach();
            for message in blank_screen(asked.cols, asked.rows) {
                terminal.output(message);
            }
            terminal.replay_complete();
        }
        settle(self.cx);
        assert!(
            terminal_focused(self.cx),
            "the premise: the open session's terminal has focus"
        );
        self.program_input();
    }

    /// How many input requests the first terminal the pane opened sent its program since the last call (or since
    /// [`MainWindow::terminal_live`]), delivered or not: a key the app should have kept counts even when the stream
    /// dropped it. Takes everything else the terminal sent too (a resize, a take-control), which it does not count.
    pub(crate) fn program_input(&mut self) -> usize {
        self.terminals.borrow_mut()[0]
            .received()
            .into_iter()
            .filter(|request| matches!(request, FakeTerminalRequest::Input { .. }))
            .count()
    }
}

/// A complete first screen of `cols` by `rows` with nothing on it, as the supervisor replays one to a new attachment:
/// the stream's hello (no history), the terminal's modes (no mouse or focus reporting, the main screen, nothing trimmed,
/// no exit) and one frame with a visible, steady block cursor at the top left. A test that needs text on the screen
/// inserts its `rows` message before the frame.
pub(crate) fn blank_screen(cols: u16, rows: u16) -> Vec<GridOutput> {
    [
        serde_json::json!({"t":"hello","cols":cols,"rows":rows,"history_cap":0}),
        serde_json::json!({"t":"state","mouse":"off","focus":false,"alt_screen":false,
            "default_fg":null,"default_bg":null,"history_trimmed":false,"exit":null}),
        serde_json::json!({"t":"frame","rev":1,"cols":cols,"rows":rows,
            "cursor":{"x":0,"y":0,"visible":true,"shape":"block","blink":false}}),
    ]
    .into_iter()
    .map(|message| serde_json::from_value(message).unwrap())
    .collect()
}

/// Show the frame drawn last, as the platform's frame loop does: let whatever is queued run and draw, run the window's
/// next-frame callbacks (which GPUI runs at the next frame it shows, when the frame drawn last is on screen or goes up
/// right after them, with no input in between), and let what they queued run.
/// Tests have no frame loop, so without this nothing that waits for a frame to be shown ever learns it was. A question's
/// answers other than Cancel wait for that (R-45WFZ), when it opens and again after a reword or a refusal, so a test that
/// answers one without [`click`] or [`keys`], which call this themselves, calls it first.
pub(crate) fn show_next_frame(cx: &mut VisualTestContext) {
    settle(cx);
    cx.update(|window, cx| {
        window.simulate_next_frame(cx);
    });
    settle(cx);
}

/// Dispatch a full click without advancing the frame. Use within the same update as a fixture's store change when
/// testing a press that reaches the old listeners.
pub(crate) fn click_before_redraw(position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    for event in click_at(position) {
        window.dispatch_event(event, cx);
    }
}

/// What a screen reader has to read in the frame drawn last, node by node, and at last which node has focus. Each is as
/// GPUI's own dump gives it (`Window::debug_a11y_tree_json`), with the node's place in the dump as its `id`, and an
/// `element_id` spelled as [`frame`] spells it (the dump has the id's `Debug` form). Only a plain or a numbered name is
/// spelled that way, and not one with a character that `Debug` escapes, such as a quote.
///
/// Unlike [`frame`], this is what the platform is handed, so it also holds what an element writes only there, such as
/// its live setting. GPUI builds it only once a screen reader connects (`simulate_accessibility_activation`), and this
/// panics without one.
pub(crate) fn accessibility_tree(cx: &mut VisualTestContext) -> Vec<serde_json::Value> {
    let tree = cx.update(|window, _| window.debug_a11y_tree_json());
    let mut tree: serde_json::Value =
        serde_json::from_str(&tree.expect("the premise: a screen reader")).unwrap();
    let nodes = tree["nodes"].as_object_mut().unwrap();
    let mut nodes: Vec<_> = std::mem::take(nodes)
        .into_iter()
        .map(|(id, mut node)| {
            node["id"] = id.into();
            if let Some(spelled) = node["element_id"].as_str().and_then(spelled_id) {
                node["element_id"] = spelled.into();
            }
            node
        })
        .collect();
    nodes.push(tree["gpui_focus"].take());
    nodes
}

/// An element id as `Display` spells it, from its `Debug` form: a name, or a name with a number. `None` for any other
/// kind, which no test looks up.
fn spelled_id(debug: &str) -> Option<String> {
    if let Some(name) = debug.strip_prefix("Name(\"") {
        return name.strip_suffix("\")").map(str::to_owned);
    }
    let numbered = debug.strip_prefix("NamedInteger(\"")?.strip_suffix(')')?;
    let (name, number) = numbered.rsplit_once("\", ")?;
    Some(format!("{name}-{number}"))
}

/// The words a screen reader is told when the element `id` appears, and whether politely or by interrupting, from a
/// fresh frame. A screen reader is connected first if none is.
///
/// `None` when nothing is announced: no element with that id, no live setting of its own, or words that one of the
/// platforms cannot get at. macOS announces an element's value. Linux announces its name, which for a plain label is
/// its value too. A role alone never announces, so a test that looks at the role proves nothing.
pub(crate) fn announced(
    cx: &mut VisualTestContext,
    id: &str,
) -> Option<(String, gpui::accesskit::Live)> {
    use gpui::accesskit::Live;

    if !cx.update(|window, _| window.is_a11y_active()) {
        cx.simulate_accessibility_activation();
    }
    redraw(cx);
    let tree = accessibility_tree(cx);
    let aria = &tree.iter().find(|node| node["element_id"] == id)?["aria"];
    let words = aria["value"].as_str()?;
    let named = aria["role"] == "Label" || aria["label"] == words;
    let live = match aria["live"].as_str()? {
        "Polite" => Live::Polite,
        "Assertive" => Live::Assertive,
        "Off" => return None,
        other => panic!("{id} has an unknown live setting: {other}"),
    };
    named.then(|| (words.to_owned(), live))
}

/// The node the element `id` is in the tree the platform gets, in the frame on screen; `None` when it is not drawn. A
/// screen reader is told only of new words, or of an element it has not seen: the same node with the same words is
/// silent, and the same words on a new node are read out again. Panics, like [`accessibility_tree`], with no screen
/// reader connected.
pub(crate) fn accessible_node(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    let tree = accessibility_tree(cx);
    let node = tree.iter().find(|node| node["element_id"] == id)?;
    Some(node["accesskit_id"].as_str().unwrap().to_owned())
}

/// Withdraw an entry after the frame that offered it. Dispatching in the same update lets the old row's handler
/// see a missing entry, which a fake helm event followed by settling would have removed from the screen first.
pub(crate) fn withdraw_presented_choice<T: farhelm_helm_client::collections::Pushed>(
    key: &str,
    cx: &mut App,
) {
    use farhelm_helm_client::collections::decode_changes;
    use farhelm_proto::ui_channel::CollectionChanges;

    let store = crate::session::current_store(cx).unwrap();
    let collections = store.read(cx).collections();
    assert!(collections.get::<T>(key).is_some(), "{key} was offered");
    let mut meta = collections.meta(T::COLLECTION).unwrap().clone();
    meta.order.retain(|entry| entry != key);
    let changes = decode_changes(CollectionChanges {
        collection: T::COLLECTION,
        meta,
        upsert: Vec::new(),
        remove: vec![key.into()],
    })
    .unwrap();
    store.update(cx, |store, cx| store.apply(&changes, cx));
    assert!(store.read(cx).collections().get::<T>(key).is_none());
}

/// The pair of platform events for a left click. Tests can put several of these in the same frame.
pub(crate) fn click_at(position: Point<Pixels>) -> [gpui::PlatformInput; 2] {
    counted_click_at(position, 1, 1)
}

/// [`click_at`] with the click counts the platform reports on the press and the release: a press's 2 is the second
/// click of a double-click.
fn counted_click_at(
    position: Point<Pixels>,
    pressed: usize,
    released: usize,
) -> [gpui::PlatformInput; 2] {
    use gpui::{MouseDownEvent, MouseUpEvent, PlatformInput};

    [
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count: pressed,
            first_mouse: false,
        }),
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count: released,
        }),
    ]
}

/// A rectangle from its left, top, width and height, in pixels: how placement tests write anchors, areas and the
/// bounds they expect.
pub(crate) fn rect(left: f32, top: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(
        gpui::point(px(left), px(top)),
        gpui::size(px(width), px(height)),
    )
}

/// The surface of the 1642 by 1076 Linux window the 2026-11-15 reports measured (settings-and-hosts' host progress
/// card, templates' launcher), the window [`linux_content_area`] is the content area of.
pub(crate) fn linux_window() -> gpui::Size<Pixels> {
    gpui::size(px(1642.), px(1076.))
}

/// The content area of [`linux_window`] when the compositor leaves the decorations to the window, as Mutter does: 21,
/// 55, 1600 by 1000 (right edge 1621, bottom edge 1055), inside GPUI Kit's 20-pixel shadow margin and 1-pixel border
/// and below the window's own 34-pixel title bar. No test window reports client decorations, so tests of what is kept
/// inside this area call their placement or sizing rule as a pure function with it.
pub(crate) fn linux_content_area() -> Bounds<Pixels> {
    crate::desktop::linux_title_bar::content_area_in(
        linux_window(),
        gpui::Decorations::Client {
            tiling: gpui::Tiling::default(),
        },
        Some(px(20.)),
        crate::desktop::linux_title_bar::HEIGHT,
    )
}

/// Whether, in a fresh [`frame`], the element with id `upper` is drawn over the one with id `lower`: each is exposed
/// exactly once, and `upper` later. The frame's record is filled in the order elements are prepared, which for the
/// layer manager's overlays is the z-order ladder's.
pub(crate) fn drawn_over(cx: &mut VisualTestContext, upper: &str, lower: &str) -> bool {
    let nodes = frame(cx);
    let index = |id: &str| {
        let mut found = nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.element_id.as_deref() == Some(id));
        let (index, _) = found.next().unwrap_or_else(|| panic!("{id} was drawn"));
        assert!(found.next().is_none(), "{id} was exposed only once");
        index
    };
    index(upper) > index(lower)
}

/// Arm the quick-launch sequence as its prefix does in the main view, its pill centered over `anchor` as the main view
/// centers it over the main area, and draw it; returns the pill's capsule as drawn. A press ends the sequence only in
/// a window that draws [`crate::templates::watch_sequence_presses`], as the main view does.
pub(crate) fn arm_sequence(cx: &mut VisualTestContext, anchor: Anchor) -> Bounds<Pixels> {
    cx.update(|window, cx| crate::templates::begin_sequence(Some(anchor), window, cx));
    redraw(cx);
    assert!(
        drawn(cx, "sequence-pill"),
        "the premise: the sequence is armed and its pill drawn"
    );
    bounds(cx, "sequence-capsule")
}

/// [`label`], read from the last frame the window drew rather than a fresh one: so it can differ from what an earlier
/// read saw only if something the app did by itself drew the window again. For a test that a change (a push, say)
/// redraws what shows it without the test asking for a frame. The window's driver record must already be on, which
/// any earlier [`frame`] or [`label`] turned on; with it off this finds nothing.
pub(crate) fn last_label(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    cx.update(|window, _| {
        window
            .driver_nodes()
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .and_then(|node| spoken(node).map(str::to_owned))
    })
}

/// Tests of the shared helpers above, one per helper, appended with it.
mod shared_helper_tests {
    use gpui::{IntoElement as _, ParentElement as _, TestAppContext, div};

    use super::{any_open, handle, open_dialog, settle, terminal_focused};
    use super::{button, focused, focused_id, keys, open};
    use crate::theme;
    use gpui::px;
    use gpui::{InteractiveElement as _, Styled as _};
    use std::cell::Cell;
    use std::rc::Rc;

    /// Why this matters: tests of what is announced rest on [`super::announced`] telling a live label from one that is
    /// only readable, and from words that one platform would leave out.
    ///
    /// Specified: a live label, one with a numbered id included, and a live status whose value is its name are
    /// announced, each with its own setting. A label without a live setting, a live status without a value, one named
    /// otherwise than its value, and an id that is not drawn are not.
    #[gpui::test]
    fn announced_needs_a_live_setting_and_words_on_both_platforms(cx: &mut TestAppContext) {
        use crate::host_text::announced;
        use gpui::{Role, StatefulInteractiveElement as _, accesskit::Live};

        let cx = open(cx, |_, _| {
            let status = |id| div().id(id).role(Role::Status).aria_label("Ready");
            let label = |id| div().id(id).role(Role::Label).aria_label("Ready");
            div()
                .child(announced(label("label"), Live::Polite))
                .child(announced(
                    status("status").aria_value("Ready"),
                    Live::Assertive,
                ))
                .child(announced(
                    div()
                        .id(("numbered", 7usize))
                        .role(Role::Label)
                        .aria_label("Ready"),
                    Live::Polite,
                ))
                .child(label("readable"))
                .child(announced(status("no-value"), Live::Polite))
                .child(announced(
                    status("other-value").aria_value("1"),
                    Live::Polite,
                ))
                .into_any_element()
        });
        let ready = |live| Some(("Ready".to_owned(), live));
        assert_eq!(super::announced(cx, "label"), ready(Live::Polite));
        assert_eq!(super::announced(cx, "numbered-7"), ready(Live::Polite));
        assert_eq!(super::announced(cx, "status"), ready(Live::Assertive));
        for id in ["readable", "no-value", "other-value", "not-drawn"] {
            assert_eq!(super::announced(cx, id), None, "{id}");
        }
    }

    /// Absence checks rely on the last presented frame. A predicate that redraws could settle the state being tested.
    /// Specified: removing a recorded element from the fixture leaves it drawn until the next frame records its absence.
    #[gpui::test]
    fn drawn_reads_the_last_frames_debug_bounds(cx: &mut TestAppContext) {
        let show = Rc::new(Cell::new(true));
        let drawn_show = show.clone();
        let cx = open(cx, move |_, _| {
            let mut root = div();
            if drawn_show.get() {
                root = root.child(div().debug_selector(|| "drawn-check".into()).size(px(20.)));
            }
            root.into_any_element()
        });
        assert_eq!(super::bounds(cx, "drawn-check").size.width, px(20.));
        assert!(super::drawn(cx, "drawn-check"));

        show.set(false);
        assert!(
            super::drawn(cx, "drawn-check"),
            "the previous frame is still recorded"
        );
        super::redraw(cx);
        assert!(!super::drawn(cx, "drawn-check"));
    }

    /// Why this matters: tests that a control wears no focus ring pass if [`super::painted_boxes`] misses one, and it
    /// has to recognize edges GPUI paints as plain strips. Specified: a square box with a fill and edges of four
    /// different widths, a rounded one with edges, and a box with only a fill each come back with exactly their own
    /// fill and edges, and a box that names an edge color but no width comes back without edges.
    #[gpui::test]
    fn painted_boxes_gives_back_each_boxs_fill_and_edges(cx: &mut TestAppContext) {
        let (fill, edge) = (
            theme::color(theme::DARK.warn),
            theme::color(theme::DARK.fg_0),
        );
        let cx = open(cx, move |_, _| {
            let base = || div().size(px(40.)).flex_none();
            let named = |id: &'static str| base().debug_selector(move || id.into());
            div()
                .flex()
                .gap(px(10.))
                .child(
                    named("square")
                        .bg(fill)
                        .border_color(edge)
                        .border_t(px(1.))
                        .border_r(px(2.))
                        .border_b(px(3.))
                        .border_l(px(4.)),
                )
                .child(
                    named("rounded")
                        .rounded(px(6.))
                        .border_2()
                        .border_color(edge),
                )
                .child(named("plain").bg(fill))
                .child(named("no-width").bg(fill).border_color(edge))
                .into_any_element()
        });
        let of = |cx: &mut gpui::VisualTestContext, id: &'static str| {
            let bounds = super::bounds(cx, id);
            cx.update(|window, _| {
                let scaled = bounds.scale(window.scale_factor());
                let boxes: Vec<_> = super::painted_boxes(window)
                    .into_iter()
                    .filter(|painted| painted.bounds == scaled)
                    .collect();
                let fills: Vec<_> = boxes.iter().filter_map(|painted| painted.fill).collect();
                let edges: Vec<_> = boxes
                    .iter()
                    .filter_map(|painted| painted.edges)
                    .map(|(color, widths)| {
                        assert_eq!(color, edge);
                        widths
                    })
                    .collect();
                (fills, edges)
            })
        };
        // Top, right, bottom, left, in the window's scaled pixels.
        let widths = |cx: &mut gpui::VisualTestContext, [top, right, bottom, left]: [f32; 4]| {
            let scale = cx.update(|window, _| window.scale_factor());
            gpui::Edges {
                top: px(top).scale(scale),
                right: px(right).scale(scale),
                bottom: px(bottom).scale(scale),
                left: px(left).scale(scale),
            }
        };
        let filled = gpui::Background::from(fill);
        assert_eq!(
            of(cx, "square"),
            (vec![filled], vec![widths(cx, [1., 2., 3., 4.])])
        );
        assert_eq!(of(cx, "rounded"), (vec![], vec![widths(cx, [2.; 4])]));
        assert_eq!(of(cx, "plain"), (vec![filled], vec![]));
        assert_eq!(of(cx, "no-width"), (vec![filled], vec![]));
    }

    /// Why this matters: tests that hold no focus handle (a GPUI Kit field's, a list row's own) name the focused
    /// element by its id, and a helper that named nothing, or an element other than the focused one, would let a focus
    /// bug pass. Specified: with nothing focused there is no id; when Tab has put focus on the first of two buttons
    /// (checked through its handle) its id is named, and after one more Tab the second's.
    #[gpui::test]
    fn focused_id_names_the_element_holding_focus(cx: &mut TestAppContext) {
        let first = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let second = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let (drawn_first, drawn_second) = (first.clone(), second.clone());
        let cx = open(cx, move |_, _| {
            div()
                .child(button("first", &drawn_first))
                .child(button("second", &drawn_second))
                .into_any_element()
        });
        assert!(
            !focused(cx, &first) && !focused(cx, &second),
            "the premise: neither button has focus yet"
        );
        assert_eq!(focused_id(cx), None, "nothing is named");
        keys(cx, "tab");
        assert!(
            focused(cx, &first),
            "the premise: Tab reached the first button"
        );
        assert_eq!(focused_id(cx).as_deref(), Some("first"));
        keys(cx, "tab");
        assert!(
            focused(cx, &second),
            "the premise: Tab reached the second button"
        );
        assert_eq!(focused_id(cx).as_deref(), Some("second"));
    }

    /// Why this matters: the tests of Rename, Delete, Settings, Add host and the quick switcher ask whether anything is
    /// open to check that a shortcut opened, or refused to open, its dialog, and a helper that always said no (or yes)
    /// would let either bug pass. Specified: with nothing open it says no; with a dialog open (checked by its id) it
    /// says yes; once Escape has closed the dialog it says no again.
    #[gpui::test]
    fn any_open_says_whether_a_dialog_is_open(cx: &mut TestAppContext) {
        let opener = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let drawn = opener.clone();
        let cx = open(cx, move |_, _| button("opener", &drawn).into_any_element());
        assert!(!any_open(cx), "nothing is open yet");
        let start = handle(cx);
        let (id, _, _) = open_dialog(cx, vec![("inside", start.clone())], &start);
        assert!(super::is_open(cx, id), "the premise: the dialog is open");
        assert!(any_open(cx), "the open dialog counts");
        keys(cx, "escape");
        assert!(
            !super::is_open(cx, id),
            "the premise: Escape closed the dialog"
        );
        assert!(!any_open(cx), "nothing is open once it closed");
    }

    /// Why this matters: tests across areas check that a closed dialog or a switched session hands focus back to the
    /// terminal, and that a shortcut leaves it there; a helper that answered from anything but the focused element's
    /// place would let focus land elsewhere unnoticed. Specified, with a stand-in in the terminal's key context beside an
    /// ordinary button: with nothing focused it says no; with the button focused (checked through its handle) no; once
    /// the stand-in is chosen as a session view chooses its terminal (checked the same way) yes.
    #[gpui::test]
    fn terminal_focused_says_whether_focus_is_in_a_terminal(cx: &mut TestAppContext) {
        let other = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let terminal = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let (drawn_other, drawn_terminal) = (other.clone(), terminal.clone());
        let cx = open(cx, move |_, _| {
            let stand_in = div()
                .key_context(crate::actions::TERMINAL_CONTEXT)
                .size(gpui::px(40.));
            div()
                .child(button("other", &drawn_other))
                .child(crate::focus::track(
                    stand_in,
                    &drawn_terminal,
                    crate::focus::OnPress::Focus,
                ))
                .into_any_element()
        });
        assert!(
            !focused(cx, &other) && !focused(cx, &terminal),
            "the premise: nothing is focused yet"
        );
        assert!(!terminal_focused(cx), "nothing focused is not the terminal");
        keys(cx, "tab");
        assert!(focused(cx, &other), "the premise: Tab reached the button");
        assert!(
            !terminal_focused(cx),
            "a button outside it is not the terminal"
        );
        cx.update(|window, cx| {
            let mark = crate::focus::Mark::take(cx);
            crate::focus::choose_terminal(&terminal, &mark, window, cx);
        });
        settle(cx);
        assert!(
            focused(cx, &terminal),
            "the premise: the stand-in took focus"
        );
        assert!(terminal_focused(cx), "the terminal's own element is");
    }

    /// Why this matters: tests read the app's lines and controls' names by id, and a helper that read another element's
    /// name, or answered for an id that was not drawn, would let a wrong or missing line pass. Specified: a button drawn
    /// under `named` with the label "Shown words" reads as that label; an id nothing drew reads as `None`.
    #[gpui::test]
    fn label_reads_the_name_drawn_under_an_id(cx: &mut TestAppContext) {
        let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let cx = open(cx, move |_, _| {
            div()
                .child(
                    crate::components::Button::new(
                        "named",
                        "Shown words",
                        crate::components::HoverHelp::tooltip("Help"),
                        crate::components::Role::Button,
                    )
                    .focus(&focus),
                )
                .into_any_element()
        });
        assert_eq!(super::label(cx, "named").as_deref(), Some("Shown words"));
        assert_eq!(super::label(cx, "never-drawn"), None);
    }

    /// Why this matters: tests that expect exactly one request use this to read its id and body, and a helper that
    /// returned a stale command, or let a second one pass unseen, would hide a duplicate or missing request.
    /// Specified: after one keyless send of `{"a": 1}` on `POST /api/example` through a live UI session, it returns that
    /// command's body and an id whose reply reaches the send's callback, and the fake's command list is empty
    /// afterwards.
    #[gpui::test]
    fn one_command_takes_the_single_command_sent(cx: &mut TestAppContext) {
        let (mut helm, _connection) = super::started(cx);
        helm.connect(Vec::new());
        cx.run_until_parked();
        let answered = Rc::new(Cell::new(false));
        let noted = answered.clone();
        let sent = cx.update(|cx| {
            let path = farhelm_helm_client::ApiPath::api(&["example"]).unwrap();
            crate::operations::send(
                farhelm_helm_client::Method::Post,
                path,
                Some(serde_json::json!({ "a": 1 })),
                "POST /api/example",
                cx,
                move |_, _| noted.set(true),
            )
        });
        assert!(sent, "the premise: a live UI session sent it");
        cx.run_until_parked();
        let (id, body) =
            super::one_command(&mut helm, farhelm_helm_client::Method::Post, "/api/example");
        assert_eq!(body, serde_json::json!({ "a": 1 }));
        assert!(helm.commands().is_empty(), "the command was taken");
        helm.reply(id, 200, None);
        cx.run_until_parked();
        assert!(
            answered.get(),
            "the id is the command's: its reply reached the send"
        );
    }

    /// Why this matters: the tests of the chords that work from a focused terminal (the quick switcher's, the launch
    /// sequence's prefix) start here and read "never reached the program" off the input count. A terminal that is not
    /// live sends its program nothing, so a helper that left it attaching would make every zero vacuous, and one that
    /// left it unfocused, or miscounted, would let a leaking chord pass. Specified: over sessions a and b with a the
    /// last visited, the pane opens one terminal, focused while it attaches; once live it still has focus and nothing
    /// is counted; a typed letter is delivered as one input request, counted once, and the next count is zero.
    #[gpui::test]
    fn open_main_and_terminal_live_give_a_focused_terminal_that_takes_input(
        cx: &mut TestAppContext,
    ) {
        use farhelm_helm_client::fake::terminal::FakeTerminalRequest;
        use farhelm_proto::ui_channel::{
            Collection, CollectionState, KeyedEntry, ListCounts, PREFERENCES_KEY, Preferences,
        };

        // Built from this file's own fixtures, so the harness's test depends on no area's: the helm's session rows
        // under ids a and b with complete counts, and preferences with a last visited, which opens a at startup.
        let mut listing = super::sessions(&["a", "b"]);
        for entry in &mut listing.entries {
            entry.value["id"] = serde_json::json!(entry.key);
            // No terminal tabs, whatever the helm fixture lists: each tab of the open session attaches a terminal of
            // its own, and this test counts a's agent terminal alone.
            entry.value["tabs"] = serde_json::json!([]);
            // On a host the helm reaches: the fixture's row is on one it cannot, which opens no terminal.
            entry.value["stale"] = serde_json::json!(false);
        }
        listing.meta.counts = Some(ListCounts {
            total: 2,
            matching: None,
            truncated: false,
        });
        let preferences = Preferences {
            visit_history: vec!["a".to_owned()],
            // Inert since the startup Welcome card was removed; kept to avoid churning fixtures.
            welcome_seen: Some(true),
            ..Preferences::default()
        };
        let preferences = CollectionState {
            collection: Collection::Preferences,
            meta: super::meta(&[PREFERENCES_KEY]),
            entries: vec![KeyedEntry {
                key: PREFERENCES_KEY.into(),
                value: serde_json::to_value(preferences).unwrap(),
            }],
        };
        let mut main = super::open_main(cx, vec![listing, preferences]);
        assert_eq!(main.terminals.borrow().len(), 1, "a's terminal alone");
        assert!(terminal_focused(main.cx), "focused while it attaches");
        main.terminal_live();
        assert!(terminal_focused(main.cx), "focused once live");
        assert_eq!(main.program_input(), 0, "nothing counted yet");
        keys(main.cx, "x");
        let sent = main.terminals.borrow_mut()[0].received();
        assert!(
            matches!(
                sent.as_slice(),
                [FakeTerminalRequest::Input {
                    delivered: true,
                    ..
                }]
            ),
            "the letter was delivered: {sent:?}"
        );
        keys(main.cx, "y");
        assert_eq!(main.program_input(), 1, "one letter, one request");
        assert_eq!(main.program_input(), 0, "counted since the last call");
    }

    /// Why this matters: about thirty tests click a control and then act from it without choosing a click rule, and
    /// they hold only under Linux's rule. If the harness left the platform's own rule in force, they would fail on a
    /// Mac for a reason unrelated to what they test, as they once did; and if setting the Mac rule after the harness
    /// stopped working, the tests of the Mac rule would quietly test Linux's. Specified, on every OS: in a fresh
    /// [`open`] window with Tab's focus on the first of two buttons, a click on the second moves focus to it (Linux's
    /// rule); once a test sets the Mac rule, a click on the first leaves focus on the second. Only a Mac build can
    /// catch a lost default, since Linux's own rule is already Linux's.
    #[gpui::test]
    fn a_fresh_harness_clicks_by_linuxs_rule_on_every_os(cx: &mut TestAppContext) {
        let first = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let second = cx.update(|cx| cx.focus_handle().tab_stop(true));
        let (drawn_first, drawn_second) = (first.clone(), second.clone());
        let cx = open(cx, move |_, _| {
            div()
                .child(button("first", &drawn_first))
                .child(button("second", &drawn_second))
                .into_any_element()
        });
        keys(cx, "tab");
        assert!(
            focused(cx, &first),
            "the premise: Tab put focus on the first button"
        );
        super::click(cx, "second");
        assert!(focused(cx, &second), "the click focused the second button");
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
        super::click(cx, "first");
        assert!(
            focused(cx, &second),
            "under the Mac rule the click left focus where it was"
        );
    }

    /// Why this matters: placement tests compare the bounds they expect with [`super::rect`], so a helper that swapped
    /// width and height, or took a right edge for a width, would pass a wrong expectation silently.
    ///
    /// Specification: `rect(10, 20, 30, 40)` has its left at 10, its top at 20, its right at 40 and its bottom at 60.
    #[test]
    fn rect_takes_left_top_width_and_height() {
        let drawn = super::rect(10., 20., 30., 40.);
        let edges = (drawn.left(), drawn.top(), drawn.right(), drawn.bottom());
        assert_eq!(edges, (px(10.), px(20.), px(40.), px(60.)));
    }

    /// Why this matters: tests of what stays inside the Linux content area state their numbers against these edges,
    /// and their window premises against [`super::linux_window`]; the helpers must be the area and window those
    /// numbers were worked out for.
    ///
    /// Specification: the area is 21, 55, 1600 by 1000, and lies inside the 1642 by 1076 window with 21 pixels of frame
    /// to its right and below it.
    #[test]
    fn the_linux_content_area_is_the_measured_windows_inside_its_frame_and_bar() {
        let (area, window) = (super::linux_content_area(), super::linux_window());
        assert_eq!(area, super::rect(21., 55., 1600., 1000.));
        let frame = (window.width - area.right(), window.height - area.bottom());
        assert_eq!(frame, (px(21.), px(21.)));
    }

    /// Why this matters: tests have no frame loop, so a drawn frame is never shown unless a test asks for it, and a
    /// reworded question answers with Confirm only once a frame showing its new words is on screen. A helper that drew
    /// without showing would leave such a test's Enter doing nothing, and the test would pass or fail on something
    /// else. Specified: a question on screen with focus on Confirm, reworded from "alpha" to "beta", takes no Enter
    /// before the helper runs; after it, Enter confirms once, on "beta".
    #[gpui::test]
    fn show_next_frame_lets_a_reworded_question_answer(cx: &mut TestAppContext) {
        use super::{question, show_next_frame};
        use crate::focus::Mark;
        use crate::prompt;
        use std::cell::RefCell;

        let cx = open(cx, |_, _| div().into_any_element());
        let ran = Rc::new(RefCell::new(Vec::<String>::new()));
        let record = ran.clone();
        let asked = cx.update(|window, cx| {
            let mark = Mark::take(cx);
            prompt::ask_rewordable(
                question("alpha"),
                None,
                &mark,
                move |frozen, _, _| record.borrow_mut().push(frozen),
                window,
                cx,
            )
        });
        settle(cx);
        let asked = asked.expect("the premise: the question opened");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("prompt-confirm"),
            "the premise: focus starts on Confirm"
        );
        // On screen first, so that only the reword can refuse the Enter below.
        show_next_frame(cx);
        let reworded = cx.update(|window, cx| asked.reword(question("beta"), window, cx));
        assert!(reworded, "the premise: the question was reworded");
        cx.simulate_keystrokes("enter");
        super::check(cx);
        assert!(
            ran.borrow().is_empty(),
            "before the frame was shown, Enter did nothing: {:?}",
            ran.borrow()
        );
        show_next_frame(cx);
        keys(cx, "enter");
        assert_eq!(
            *ran.borrow(),
            ["beta"],
            "after it, Enter confirmed the new value"
        );
    }

    /// Link-cover tests prove that a display-only surface was really drawn over a link's display with this helper, so
    /// it must tell the two orders apart rather than merely find both elements.
    /// Specified: of two exposed elements drawn one after the other, the later is over the earlier and not the reverse.
    #[gpui::test]
    fn drawn_over_reads_the_order_elements_are_drawn_in(cx: &mut TestAppContext) {
        use gpui::{Role, StatefulInteractiveElement as _};

        let exposed = |id: &'static str| div().id(id).role(Role::Status).size(px(20.));
        let cx = open(cx, move |_, _| {
            div()
                .child(exposed("drawn-first"))
                .child(exposed("drawn-later"))
                .into_any_element()
        });
        assert!(super::drawn_over(cx, "drawn-later", "drawn-first"));
        assert!(!super::drawn_over(cx, "drawn-first", "drawn-later"));
    }

    /// Terminal and transcript tests arm the quick-launch sequence through this helper and take its capsule as the
    /// area the pill hides, so it must leave the sequence armed and return the capsule where it was drawn.
    /// Specified: with a UI session up (a sequence arms only then), arming over an anchor draws the sequence pill, and
    /// the capsule returned is the one drawn, centered across the anchor.
    #[gpui::test]
    fn arm_sequence_draws_the_pill_and_returns_its_capsule(cx: &mut TestAppContext) {
        use crate::layers::Anchor;
        use std::cell::RefCell;

        let (mut helm, _connection) = super::started(cx);
        helm.connect(Vec::new());
        cx.run_until_parked();
        let anchors: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
        let out = anchors.clone();
        // [`super::open`] would bootstrap the app a second time, so the scene is opened as it opens one.
        let (_, cx) = super::open_view(cx, move |window, cx| super::Scene {
            draw: Box::new(move |window, cx| {
                let anchor = Anchor::for_element("arm-check-anchor", window, cx);
                out.replace(Some(anchor.clone()));
                div()
                    .debug_selector(|| "arm-check-area".into())
                    .w(px(600.))
                    .h(px(300.))
                    .child(anchor.track())
                    .into_any_element()
            }),
            root: crate::root::attach(window, cx),
        });
        let anchor = anchors.borrow().clone().expect("the scene was drawn");
        let capsule = super::arm_sequence(cx, anchor);
        assert!(super::drawn(cx, "sequence-pill"), "the sequence is armed");
        assert_eq!(capsule, super::bounds(cx, "sequence-capsule"));
        let area = super::bounds(cx, "arm-check-area");
        assert!(
            (capsule.center().x - area.center().x).abs() <= px(1.),
            "the capsule {capsule:?} is centered across the anchor {area:?}"
        );
    }

    /// Why this matters: tests across the crate ask this helper what a user of a screen reader gets. When it read every
    /// element's name, they passed on dozens of notes and warnings that no screen reader could read, because a plain
    /// label is read from its value (R-R6TZG).
    ///
    /// Specified: a label whose value and name differ reads as its value; a label with no name reads as nothing, whatever
    /// it draws; a button reads as its name; an id that was not drawn reads as nothing.
    #[gpui::test]
    fn label_reads_a_labels_value_and_any_other_roles_name(cx: &mut TestAppContext) {
        use gpui::{Role, StatefulInteractiveElement as _};

        let cx = open(cx, |_, _| {
            div()
                .child(
                    div()
                        .id("size")
                        .role(Role::Label)
                        .aria_label("Size")
                        .aria_value("2 CPUs"),
                )
                .child(div().id("unnamed").role(Role::Label).child("drawn only"))
                .child(div().id("allow").role(Role::Button).aria_label("Allow"))
                .into_any_element()
        });
        assert_eq!(super::label(cx, "size").as_deref(), Some("2 CPUs"));
        assert_eq!(super::label(cx, "unnamed"), None);
        assert_eq!(super::label(cx, "allow").as_deref(), Some("Allow"));
        assert_eq!(super::label(cx, "never-drawn"), None);
    }

    /// Rename tests prove with this helper that a pushed change redrew what shows it by itself, so it must read the
    /// frame last drawn and never draw one: a helper that drew would let a view that missed the change pass.
    /// Specified: a status and a label drawn and then changed with no notification still read as drawn until a frame is
    /// drawn, after which they read the new words, the label by its value; an id that was not drawn reads as `None`.
    #[gpui::test]
    fn last_label_reads_the_last_drawn_frame_without_drawing(cx: &mut TestAppContext) {
        use gpui::{Role, StatefulInteractiveElement as _};

        let words = Rc::new(Cell::new("before"));
        let drawn_words = words.clone();
        let cx = open(cx, move |_, _| {
            div()
                .child(
                    div()
                        .id("last-label-check")
                        .role(Role::Status)
                        .aria_label(drawn_words.get())
                        .size(px(20.)),
                )
                .child(
                    div()
                        .id("last-label-value")
                        .role(Role::Label)
                        .aria_label("the name, never read")
                        .aria_value(drawn_words.get())
                        .size(px(20.)),
                )
                .into_any_element()
        });
        assert_eq!(
            super::label(cx, "last-label-check").as_deref(),
            Some("before"),
            "the premise: a frame drew the first words, with the driver record on"
        );
        words.set("after");
        for id in ["last-label-check", "last-label-value"] {
            assert_eq!(
                super::last_label(cx, id).as_deref(),
                Some("before"),
                "{id}: no frame was drawn since the change"
            );
        }
        super::redraw(cx);
        for id in ["last-label-check", "last-label-value"] {
            assert_eq!(
                super::last_label(cx, id).as_deref(),
                Some("after"),
                "{id}: the next frame's words"
            );
        }
        assert_eq!(super::last_label(cx, "never-drawn"), None);
    }
}

// ---- Self-tests: every step helper checks ----------------------------------------------------------------------------

/// Proof that each step helper runs the invariant checks. Nothing else would notice a helper losing its [`check`]: the
/// checks fail only when the code under test breaks an invariant, and in a passing suite nothing does. So each test
/// breaks one on purpose, with a popover whose anchor never draws its tracker (which [`layers::invariant_violation`]
/// reports), at a moment when only the step under test can see it: the window is clean when [`open`] checks it, and the
/// popover is opened without a check, or by the step itself. Each test therefore panics in that step's check or not at
/// all.
mod self_tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::time::Duration;

    use gpui::{
        AnyElement, App, AppContext as _, Context, IntoElement, Render, TestAppContext,
        VisualTestContext, Window, div,
    };

    use super::{
        Scene, advance, another_window, click, focused_id, keys, open, press, redraw, release,
        settle,
    };
    use crate::components::{Button, HoverHelp, Role};
    use crate::focus::Mark;
    use crate::layers::{self, Anchor, Popover};
    use crate::root;

    /// The anchor the scene drew last, shared with the test and the scene's button.
    type Shared = Rc<RefCell<Option<Anchor>>>;

    /// A popover's content: nothing, since only its anchor matters here.
    struct Empty;

    impl Render for Empty {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    /// Open the harness on a scene drawn by [`breaking_draw`].
    fn scene(cx: &mut TestAppContext, at_first_draw: bool) -> (&mut VisualTestContext, Shared) {
        let (draw, anchor) = breaking_draw(at_first_draw);
        (open(cx, draw), anchor)
    }

    /// A scene's draw function holding an anchor whose tracker it never draws, and a button, `opener`, that opens a
    /// popover on that anchor when clicked. With `at_first_draw`, the first frame also opens one (deferred, as no view
    /// may open a layer while it draws), so the window is already broken when it is first checked.
    fn breaking_draw(
        at_first_draw: bool,
    ) -> (
        impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
        Shared,
    ) {
        let anchor: Shared = Rc::new(RefCell::new(None));
        let (drawn, first) = (anchor.clone(), Cell::new(at_first_draw));
        let draw = move |window: &mut Window, cx: &mut App| {
            drawn.replace(Some(Anchor::for_element("untracked-anchor", window, cx)));
            if first.replace(false) {
                let deferred = drawn.clone();
                window.defer(cx, move |window, cx| open_popover_on(&deferred, window, cx));
            }
            let clicked = drawn.clone();
            Button::new(
                "opener",
                "Open",
                HoverHelp::tooltip("Opens the test popover"),
                Role::Button,
            )
            .on_click(move |_, window, cx| open_popover_on(&clicked, window, cx))
            .into_any_element()
        };
        (draw, anchor)
    }

    /// Open a popover on the scene's untracked anchor. Its premises panic with their own messages, which never match a
    /// test's expected one, so a broken fixture fails its test instead of passing it.
    fn open_popover_on(anchor: &Shared, window: &mut Window, cx: &mut App) {
        let Some(anchor) = anchor.borrow().clone() else {
            panic!("the premise: the scene drew its anchor");
        };
        let view = cx.new(|_| Empty);
        let mark = Mark::take(cx);
        let popover = Popover::menu(view, cx.focus_handle(), anchor, cx.focus_handle());
        if layers::open_popover(popover, &mark, window, cx).is_none() {
            panic!("the premise: the popover opened");
        }
    }

    /// Break the invariant without checking: what a step the harness does not wrap would do.
    fn break_unchecked(cx: &mut VisualTestContext, anchor: &Shared) {
        cx.update(|window, cx| open_popover_on(anchor, window, cx));
    }

    /// [`open`] checks the window once its first frame has settled, so a scene broken from the start fails there
    /// rather than at some later step that tripped over it.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn open_checks_the_first_frame(cx: &mut TestAppContext) {
        scene(cx, true);
    }

    /// [`redraw`] checks after the frame it asked for.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn redraw_checks(cx: &mut TestAppContext) {
        let (cx, anchor) = scene(cx, false);
        break_unchecked(cx, &anchor);
        redraw(cx);
    }

    /// [`keys`] checks after the keys are handled: here Enter on the scene's button is what breaks the invariant. A
    /// window broken beforehand would prove nothing, because [`keys`] first shows the next frame, which checks too.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn keys_checks(cx: &mut TestAppContext) {
        let (cx, _) = scene(cx, false);
        keys(cx, "tab");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("opener"),
            "the premise: Tab reached the button"
        );
        keys(cx, "enter");
    }

    /// A test can stop after key-down to inspect focus before releasing the
    /// key, so the press step must check the window on its own.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn press_checks(cx: &mut TestAppContext) {
        let (cx, anchor) = scene(cx, false);
        break_unchecked(cx, &anchor);
        press(cx, "a", false);
    }

    /// A raw key-up may be its own test step. It must check the window
    /// even when GPUI has no matching press to turn into a click.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn release_checks(cx: &mut TestAppContext) {
        let (cx, anchor) = scene(cx, false);
        break_unchecked(cx, &anchor);
        release(cx, "a");
    }

    /// [`click`] checks after the click is handled: here the click itself breaks the invariant.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn click_checks(cx: &mut TestAppContext) {
        let (cx, _) = scene(cx, false);
        click(cx, "opener");
    }

    /// [`advance`] checks after what the clock woke has run.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn advance_checks(cx: &mut TestAppContext) {
        let (cx, anchor) = scene(cx, false);
        break_unchecked(cx, &anchor);
        advance(cx, Duration::from_millis(1));
    }

    /// [`settle`] checks once what was queued has run.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn settle_checks(cx: &mut TestAppContext) {
        let (cx, anchor) = scene(cx, false);
        break_unchecked(cx, &anchor);
        settle(cx);
    }

    /// [`another_window`] checks the window it opens once its first frame has settled, as [`open`] does for the first:
    /// here the second window is the broken one, and the first is clean.
    #[gpui::test]
    #[should_panic(expected = "invariant broken")]
    fn another_window_checks_its_first_frame(cx: &mut TestAppContext) {
        let (cx, _) = scene(cx, false);
        let (draw, _) = breaking_draw(true);
        another_window(cx, |window, cx| Scene {
            draw: Box::new(draw),
            root: root::attach(window, cx),
        });
    }
}
