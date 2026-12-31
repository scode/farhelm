//! Behavior tests for the focus coordinator, on GPUI's simulated platform: Tab and the dialog trap, restoring focus
//! when a layer closes, home, choosing a terminal, which controls Tab reaches and which press focuses one, and what
//! counts as the user moving on.
//!
//! Each test opens its window through the shared harness ([`crate::test_support::open`]: GPUI Kit's `Root` around a
//! root view wired as the app's), drives it through simulated keys and clicks, so key bindings resolve as they do in
//! the app, and runs the harness's invariant checks after every step. The dialogs, menus and questions these tests trap
//! focus in use the harness's shared fixtures where possible. The placed dialog and scrolling menu below need their
//! own layout. The layer manager's and the prompt's own rules are tested in `layers_tests.rs` and `prompt_tests.rs`.
//! The rules come from `CONTRACT/keyboard-focus.md` and `crates/gui/farhelm-gui/src/focus/CONTRACT.md`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, ParentElement, Render,
    ScrollDelta, ScrollEvent, ScrollHandle, StatefulInteractiveElement as _, Styled,
    TestAppContext, VisualTestContext, WeakFocusHandle, Window, div, point, px, size,
};

use crate::components::{
    Button, DialogFrame, HoverHelp, Select, SelectOption, TextInput, TextInputState,
};
use crate::focus::{self, Mark, OnPress};
use crate::layers::{self, Anchor, Dialog};
use crate::prompt::{self, Presentation};
use crate::test_support::{
    Panel, advance, anchor_element, bounds, button, center, check, click, click_before_redraw,
    focused, focused_id, follow, handle, is_open, keys, open, open_dialog, open_dialog_returning,
    open_menu, question, redraw, request_focus, settle,
};

// ---- Helpers on top of the shared harness ----------------------------------------------------------------------------

/// A control in a [`Placed`] dialog: a button with a focus handle the test holds, a text field, or an element a press
/// focuses whose handle is not a tab stop, so the coordinator records no position for it (as for a control that tracks
/// its own focus and records none).
enum PlacedKind {
    Button(FocusHandle),
    Field,
    Pressable(FocusHandle),
}

/// A dialog's content view whose controls sit at fixed horizontal positions, in the order given, which is their tab
/// order. That lets a test put the control nearest to another somewhere other than next to it in tab order. The last
/// control can be taken away. The field's state is made on first draw and kept, so what it holds can be read back.
struct Placed {
    controls: Vec<(&'static str, f32, PlacedKind)>,
    shown: Rc<Cell<bool>>,
    field: FieldState,
}

impl Render for Placed {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.shown.get();
        let count = self.controls.len();
        let mut panel = div()
            .debug_selector(|| "panel".into())
            .w(px(600.))
            .h(px(60.));
        for (index, (id, x, kind)) in self.controls.iter().enumerate() {
            if !shown && index + 1 == count {
                continue;
            }
            // Buttons carry their own selector (their id); the field's wrapper carries the field's.
            let placed = div().absolute().left(px(*x)).top(px(10.));
            panel = panel.child(match kind {
                PlacedKind::Button(focus) => placed.child(button(id, focus)),
                PlacedKind::Pressable(focus) => {
                    let selector = *id;
                    focus::track(
                        placed.debug_selector(move || selector.into()).size(px(30.)),
                        focus,
                        OnPress::Focus,
                    )
                }
                PlacedKind::Field => {
                    let selector = *id;
                    let placed = placed.debug_selector(move || selector.into());
                    let state = self
                        .field
                        .borrow_mut()
                        .get_or_insert_with(|| TextInputState::new(window, cx))
                        .clone();
                    placed.w(px(80.)).child(TextInput::new(
                        *id,
                        &state,
                        "Field",
                        HoverHelp::tooltip("A test field"),
                    ))
                }
            });
        }
        panel
    }
}

/// A [`Placed`] field's state, filled in when the field is first drawn.
type FieldState = Rc<RefCell<Option<TextInputState>>>;

/// Open a [`Placed`] dialog starting on `start`; returns the dialog's container, whether its last control is shown,
/// and its field's state once drawn.
fn open_placed_dialog(
    cx: &mut VisualTestContext,
    controls: Vec<(&'static str, f32, PlacedKind)>,
    start: &FocusHandle,
) -> (FocusHandle, Rc<Cell<bool>>, FieldState) {
    open_placed_dialog_with(cx, controls, start, true)
}

/// [`open_placed_dialog`] with the dialog's empty-space rule given: `keeps` is
/// [`Dialog::keeps_focus_on_empty_click`].
fn open_placed_dialog_with(
    cx: &mut VisualTestContext,
    controls: Vec<(&'static str, f32, PlacedKind)>,
    start: &FocusHandle,
    keeps: bool,
) -> (FocusHandle, Rc<Cell<bool>>, FieldState) {
    let shown = Rc::new(Cell::new(true));
    let field = Rc::new(RefCell::new(None));
    let container = handle(cx);
    let (start, kept, view_shown, view_field) = (
        start.clone(),
        container.clone(),
        shown.clone(),
        field.clone(),
    );
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| Placed {
            controls,
            shown: view_shown,
            field: view_field,
        });
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: kept,
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: keeps,
                returns_to: focus::ReturnTo::Opener,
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
    assert!(id.is_some(), "the placed dialog did not open");
    (container, shown, field)
}

// ---- Focus: Tab, the trap, restore, home ----------------------------------------------------------------------------

/// Tab and Shift+Tab move through the controls in order, and Farhelm's coordinator handles them rather than GPUI Kit's
/// `Root`, which binds the same keys one context up. If Kit's handler ran instead, the dialog trap below would never
/// apply, because Kit knows nothing of Farhelm's layers.
#[gpui::test]
fn tab_and_shift_tab_move_through_the_controls_in_order(cx: &mut TestAppContext) {
    let handles = Rc::new(RefCell::new(Vec::new()));
    let drawn = handles.clone();
    let cx = open(cx, move |_, _| {
        div()
            .flex()
            .gap(px(8.))
            .children(
                drawn
                    .borrow()
                    .iter()
                    .zip(["one", "two", "three"])
                    .map(|(focus, id)| button(id, focus)),
            )
            .into_any_element()
    });
    let made: Vec<FocusHandle> = (0..3).map(|_| handle(cx)).collect();
    handles.replace(made.clone());
    redraw(cx);

    keys(cx, "tab");
    assert!(
        focused(cx, &made[0]),
        "the first Tab reaches the first control"
    );
    keys(cx, "tab");
    assert!(focused(cx, &made[1]));
    keys(cx, "shift-tab");
    assert!(focused(cx, &made[0]), "Shift+Tab goes back");
}

/// R-FSJA7: "Every modal dialog keeps Tab and Shift+Tab within its visible, enabled controls", and the page behind it
/// cannot receive focus (R-1Q5TH). Tab from the dialog's last control wraps to its first, never out to the page.
#[gpui::test]
fn tab_stays_inside_the_topmost_dialog(cx: &mut TestAppContext) {
    let page = Rc::new(RefCell::new(None));
    let drawn = page.clone();
    let cx = open(cx, move |_, _| {
        div()
            .flex()
            .children(drawn.borrow().clone().map(|focus| button("page", &focus)))
            .into_any_element()
    });
    let behind = handle(cx);
    page.replace(Some(behind.clone()));
    redraw(cx);
    let (first, second) = (handle(cx), handle(cx));
    open_dialog(
        cx,
        vec![("first", first.clone()), ("second", second.clone())],
        &first,
    );
    assert!(
        focused(cx, &first),
        "the premise: focus starts on the dialog's first control"
    );

    for _ in 0..3 {
        keys(cx, "tab");
        assert!(
            !focused(cx, &behind),
            "Tab never reaches the page behind the dialog"
        );
    }
    assert!(
        focused(cx, &second),
        "three Tabs over two controls land on the second"
    );
    keys(cx, "tab");
    assert!(
        focused(cx, &first),
        "Tab from the last control wraps to the first"
    );
    keys(cx, "shift-tab");
    assert!(
        focused(cx, &second),
        "Shift+Tab from the first wraps to the last"
    );
}

/// Closing something the user opened returns focus to where it was before it opened (R-DK175),
/// and Escape closes only the topmost layer (R-X7RG1).
#[gpui::test]
fn escape_closes_the_dialog_and_focus_returns_to_its_opener(cx: &mut TestAppContext) {
    let page = Rc::new(RefCell::new(None));
    let drawn = page.clone();
    let cx = open(cx, move |_, _| {
        div()
            .children(drawn.borrow().clone().map(|focus| button("opener", &focus)))
            .into_any_element()
    });
    let opener = handle(cx);
    page.replace(Some(opener.clone()));
    redraw(cx);
    keys(cx, "tab");
    assert!(focused(cx, &opener), "the premise: the opener has focus");

    let inside = handle(cx);
    let (outer, _, _) = open_dialog(cx, vec![("inside", inside.clone())], &inside);
    let nested = handle(cx);
    let (inner, _, _) = open_dialog(cx, vec![("nested", nested.clone())], &nested);
    assert!(focused(cx, &nested));

    keys(cx, "escape");
    assert!(!is_open(cx, inner), "Escape closed the topmost dialog");
    assert!(is_open(cx, outer), "and only that one");
    assert!(
        focused(cx, &inside),
        "focus went back to what held it when the top dialog opened"
    );

    keys(cx, "escape");
    assert!(!is_open(cx, outer));
    assert!(focused(cx, &opener), "and then back to the page's opener");
}

/// R-KR9GC: inside a dialog or menu, "when the focused control goes, focus moves to the closest remaining control
/// there, never out", and "Never out to the page or a terminal behind it." Tab order here is `near`, `far`, `going`,
/// but `near` sits right beside `going` and `far` across the dialog, so the control that takes focus when `going`
/// vanishes tells closest-by-position apart from "the previous tab stop" (`far`), and from the dialog itself (where a
/// plain Enter would press the dialog's main action).
#[gpui::test]
fn a_control_vanishing_inside_a_dialog_moves_focus_to_the_closest_remaining_one(
    cx: &mut TestAppContext,
) {
    let cx = open(cx, |_, _| div().into_any_element());
    let (far, near, going) = (handle(cx), handle(cx), handle(cx));
    let (container, shown, _) = open_placed_dialog(
        cx,
        vec![
            ("near", 380., PlacedKind::Button(near.clone())),
            ("far", 10., PlacedKind::Button(far.clone())),
            ("going", 480., PlacedKind::Button(going.clone())),
        ],
        &going,
    );
    assert!(
        focused(cx, &going),
        "the premise: the control about to vanish has focus"
    );
    let (far_at, near_at, going_at) = (center(cx, "far"), center(cx, "near"), center(cx, "going"));
    assert!(
        (going_at.x - near_at.x).abs() < (going_at.x - far_at.x).abs(),
        "the premise: `near` is the closer one"
    );
    keys(cx, "shift-tab");
    assert!(
        focused(cx, &far),
        "the premise: `far`, not `near`, is the tab stop before `going`"
    );
    keys(cx, "tab");
    assert!(focused(cx, &going), "the premise: back on `going`");

    shown.set(false);
    redraw(cx);
    assert!(
        cx.debug_bounds("going").is_none(),
        "the premise: the control is gone"
    );
    assert!(
        focused(cx, &near),
        "focus moved to the closest remaining control"
    );
    assert!(
        !focused(cx, &container),
        "not to the dialog itself, which only takes focus when no control is left"
    );
}

/// The same rule with a text field as the closest control: GPUI Kit tracks a field's focus itself, so the coordinator
/// knows where it is only because the field records its position. When the focused button beside the field vanishes,
/// typing lands in the field, not in the farther button.
#[gpui::test]
fn a_text_field_beside_a_vanishing_control_takes_focus(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let (far, going) = (handle(cx), handle(cx));
    let (_, shown, field) = open_placed_dialog(
        cx,
        vec![
            ("far", 10., PlacedKind::Button(far.clone())),
            ("field", 380., PlacedKind::Field),
            ("going", 480., PlacedKind::Button(going.clone())),
        ],
        &going,
    );
    assert!(
        focused(cx, &going),
        "the premise: the control about to vanish has focus"
    );
    let (far_at, field_at, going_at) =
        (center(cx, "far"), center(cx, "field"), center(cx, "going"));
    assert!(
        (going_at.x - field_at.x).abs() < (going_at.x - far_at.x).abs(),
        "the premise: the field is the closer one"
    );

    shown.set(false);
    redraw(cx);
    assert!(
        cx.debug_bounds("going").is_none(),
        "the premise: the control is gone"
    );
    assert!(!focused(cx, &far), "focus did not go to the farther button");
    keys(cx, "z");
    let text = {
        let state = field.borrow().clone();
        cx.update(|_, cx| state.map(|state| state.text(cx).to_string()))
    };
    assert_eq!(
        text.as_deref(),
        Some("z"),
        "the field took focus: typing landed in it"
    );
}

/// R-FSJA7: "Every modal dialog keeps Tab and Shift+Tab within its visible, enabled controls." A disabled button is not
/// a tab stop, and a click on it does not focus it on a platform where a click focuses controls. In a question whose
/// confirming answer is disabled, Tab from Cancel stays on Cancel, so a following Enter cancels instead of landing on
/// a dead button.
#[gpui::test]
fn a_disabled_control_takes_no_focus(cx: &mut TestAppContext) {
    let handles = Rc::new(RefCell::new(Vec::new()));
    let drawn = handles.clone();
    let cx = open(cx, move |_, _| {
        let drawn = drawn.borrow();
        div()
            .flex()
            .gap(px(8.))
            .children(
                drawn
                    .iter()
                    .zip(["first", "off", "last"])
                    .map(|(focus, id)| button(id, focus).disabled(id == "off")),
            )
            .into_any_element()
    });
    let made: Vec<FocusHandle> = (0..3).map(|_| handle(cx)).collect();
    handles.replace(made.clone());
    redraw(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));

    keys(cx, "tab");
    assert!(
        focused(cx, &made[0]),
        "the premise: the first control has focus"
    );
    keys(cx, "tab");
    assert!(focused(cx, &made[2]), "Tab skipped the disabled control");
    click(cx, "off");
    assert!(
        focused(cx, &made[2]),
        "a click on the disabled control left focus where it was"
    );

    let sent = Rc::new(Cell::new(false));
    let record = sent.clone();
    let asked = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        prompt::ask_for_test(
            Presentation::Centered,
            question("alpha").confirm_enabled(false),
            None,
            &mark,
            move |_, _, _| record.set(true),
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    let asked = asked.expect("the question opened");
    keys(cx, "tab");
    keys(cx, "enter");
    assert!(!sent.get(), "nothing was confirmed");
    assert!(
        !is_open(cx, asked.layer),
        "Tab stayed on Cancel, so Enter answered Cancel and closed the question"
    );
}

/// The selected session's terminal is home: whenever nothing holds focus and nothing is open, focus goes there, but
/// home never takes focus from a control that holds it (R-S0XCJ, R-QTNR6). A click on the page's empty
/// space leaves nothing focused, as on a web page, so focus goes home then too. There is no terminal yet, so a plain
/// focusable element tracked the way a terminal will be stands in for it.
#[gpui::test]
fn focus_goes_home_when_nothing_holds_it_and_never_takes_it_from_a_control(
    cx: &mut TestAppContext,
) {
    let state = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let control_shown = Rc::new(Cell::new(true));
    let (drawn, shown) = (state.clone(), control_shown.clone());
    let cx = open(cx, move |_, _| {
        let Some((home, control)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        div()
            .flex()
            .gap(px(8.))
            .child(focus::track(
                div()
                    .relative()
                    .debug_selector(|| "home".into())
                    .size(px(40.)),
                &home,
                OnPress::Focus,
            ))
            .children(shown.get().then(|| button("control", &control)))
            .into_any_element()
    });
    let (home, control) = (handle(cx), handle(cx));
    state.replace(Some((home.clone(), control.clone())));
    redraw(cx);

    keys(cx, "tab");
    keys(cx, "tab");
    assert!(focused(cx, &control), "the premise: a control holds focus");
    cx.update(|window, cx| focus::set_home(Some(&home), window, cx));
    cx.run_until_parked();
    check(cx);
    assert!(
        focused(cx, &control),
        "setting home does not take focus from the control"
    );

    cx.simulate_click(point(px(600.), px(500.)), Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &home),
        "a click on the page's empty space sent focus home"
    );
    keys(cx, "tab");
    assert!(
        focused(cx, &control),
        "the premise: Tab from home reached the control again"
    );

    control_shown.set(false);
    redraw(cx);
    assert!(
        focused(cx, &home),
        "the control went away and focus went home"
    );
}

/// An upload can finish while an approval closes. Home is already on screen,
/// but the first uncovered frame supplies the neutral destination for the new draft.
#[gpui::test]
fn card_return_rechecks_a_visible_home_after_the_draft_changes(cx: &mut TestAppContext) {
    let page = Rc::new(RefCell::new(
        None::<(FocusHandle, FocusHandle, FocusHandle)>,
    ));
    let drawn = page.clone();
    let draft = Rc::new(Cell::new(false));
    let ready = draft.clone();
    let cx = open(cx, move |window, cx| {
        let Some((home, neutral, opener)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let page = div().child(button("home", &home));
        if ready.get() {
            focus::card_home(&home, &neutral, window, cx);
            page.child(button("neutral", &neutral)).into_any_element()
        } else {
            focus::card_home(&home, &home, window, cx);
            page.child(button("opener", &opener)).into_any_element()
        }
    });
    let (home, neutral, opener) = (handle(cx), handle(cx), handle(cx));
    page.replace(Some((home.clone(), neutral.clone(), opener.clone())));
    redraw(cx);
    cx.update(|window, cx| focus::set_home(Some(&home), window, cx));
    request_focus(cx, &opener);
    let warning = crate::layers_tests::open_card_warning(cx);
    page.replace(Some((home.clone(), neutral.clone(), handle(cx))));
    redraw(cx);
    draft.set(true);
    cx.update(|window, cx| {
        assert_eq!(focus::drawn_home(window, cx), Some(home.clone()));
        layers::close(warning, window, cx);
        focus::set_home(Some(&home), window, cx);
    });
    settle(cx);
    assert!(focused(cx, &neutral));
}

/// A card dialog can close after its opener vanished but before the new chat drew
/// its draft. The root holds focus until that frame. Ordinary home would then send
/// Enter to the draft, so the first frame must honor the chat's neutral return.
#[gpui::test]
fn card_return_waits_for_the_first_drawn_chat_home(cx: &mut TestAppContext) {
    let opener = Rc::new(RefCell::new(None::<FocusHandle>));
    let previous = opener.clone();
    let page = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let drawn = page.clone();
    let cx = open(cx, move |window, cx| {
        if let Some(handle) = previous.borrow().as_ref() {
            return button("opener", handle).into_any_element();
        }
        let Some((home, neutral)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        focus::card_home(&home, &neutral, window, cx);
        div()
            .child(button("home", &home))
            .child(button("neutral", &neutral))
            .into_any_element()
    });
    let (home, neutral, control) = (handle(cx), handle(cx), handle(cx));
    opener.replace(Some(control.clone()));
    redraw(cx);
    request_focus(cx, &control);
    let warning = crate::layers_tests::open_card_warning(cx);
    opener.take();
    redraw(cx);
    page.replace(Some((home.clone(), neutral.clone())));
    cx.update(|window, cx| {
        focus::set_home(Some(&home), window, cx);
        assert!(focus::drawn_home(window, cx).is_none());
        layers::close(warning, window, cx);
    });
    settle(cx);
    assert!(focused(cx, &neutral));
}

/// A home the frame on screen does not draw counts as no home, and focus reaches it once a frame draws it. Focus given
/// to an undrawn handle takes no keys: GPUI reports it focused, so nothing recovers it, and key dispatch starts above
/// the root's key context. Desktop-integration found that with New as home while New was disabled during a launch, or
/// hidden behind the Hosts panel: Tab, Escape and every binding did nothing.
///
/// Specified: with home set while it is not drawn, focus is not on it but stays on the root; the first frame that
/// draws home, with nothing else holding focus, sends focus there; and when home stops being drawn while it holds
/// focus, focus moves to the root, where Tab reaches a control. The harness's invariant (focus is on something the
/// frame draws) holds after every step.
#[gpui::test]
fn a_home_the_frame_does_not_draw_is_no_home_until_a_frame_draws_it(cx: &mut TestAppContext) {
    let state = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let home_shown = Rc::new(Cell::new(false));
    let (drawn, home_drawn) = (state.clone(), home_shown.clone());
    let cx = open(cx, move |_, _| {
        let Some((home, control)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        div()
            .flex()
            .gap(px(8.))
            .children(home_drawn.get().then(|| {
                focus::track(
                    div()
                        .relative()
                        .debug_selector(|| "home".into())
                        .size(px(40.)),
                    &home,
                    OnPress::Focus,
                )
            }))
            .child(button("control", &control))
            .into_any_element()
    });
    let (home, control) = (handle(cx), handle(cx));
    state.replace(Some((home.clone(), control.clone())));
    redraw(cx);

    cx.update(|window, cx| focus::set_home(Some(&home), window, cx));
    redraw(cx);
    assert!(
        cx.debug_bounds("home").is_none(),
        "the premise: home is not drawn"
    );
    assert!(!focused(cx, &home), "an undrawn home does not take focus");
    assert!(
        !focused(cx, &control),
        "the premise: focus rests on the root, not on the control"
    );

    // Nothing loses focus here, so GPUI reports nothing: only the frame that draws home sends focus there.
    home_shown.set(true);
    redraw(cx);
    assert!(
        cx.debug_bounds("home").is_some(),
        "the premise: home is drawn"
    );
    assert!(focused(cx, &home), "focus went home once a frame drew it");

    home_shown.set(false);
    redraw(cx);
    assert!(
        cx.debug_bounds("home").is_none(),
        "the premise: home is no longer drawn"
    );
    assert!(
        !focused(cx, &home),
        "focus left the home that is no longer drawn"
    );
    keys(cx, "tab");
    assert!(
        focused(cx, &control),
        "focus left the undrawn home for the root, where Tab reached the control"
    );
}

/// The per-step invariant that focus is on something the frame on screen draws is what turns every other dead-keys
/// path into a failing step, not only the home this module guards: a move through the coordinator to a control that
/// is not drawn (here [`focus::focus_control`], which moves at once) is one such path. Specified: after such a move,
/// the invariant reports focus on an undrawn element.
#[gpui::test]
fn the_invariant_catches_focus_on_an_element_the_frame_does_not_draw(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let undrawn = handle(cx);
    redraw(cx);
    // Judged before the next frame: once one is drawn, GPUI sees the focused element missing from a frame whose
    // predecessor drew focus and reports focus lost, which recovers it. The dead state is the one that report misses,
    // when the frame before drew nothing focused either; the invariant must catch it whichever way it arose.
    let (premise, problem) = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        focus::focus_control(&undrawn, &mark, window, cx);
        (
            undrawn.is_focused(window),
            focus::invariant_violation(window, cx),
        )
    });
    assert!(premise, "the premise: the undrawn handle holds focus");
    assert_eq!(
        problem.as_deref(),
        Some("focus is on an element the frame on screen does not draw")
    );
}

/// A button whose own click removes it (the connection-lost banner's Dismiss) hands focus home in a frame of its own,
/// with nothing else redrawing. GPUI reports the lost focus while it finishes a frame and draws no new one for a focus
/// move made then, so without the coordinator asking for one the window kept drawing "nothing focused" until some
/// unrelated redraw: no focus events, and the test bridge reported no focus after Dismiss in the running app. The
/// focus-in event on home is what tells the drawn frame caught up from the focus merely being recorded.
#[gpui::test]
fn a_control_that_removes_itself_on_click_hands_focus_home_in_a_drawn_frame(
    cx: &mut TestAppContext,
) {
    let state = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let control_shown = Rc::new(Cell::new(true));
    let (drawn, shown) = (state.clone(), control_shown.clone());
    let cx = open(cx, move |_, _| {
        let Some((home, control)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let hide = shown.clone();
        div()
            .flex()
            .gap(px(8.))
            .child(focus::track(
                div()
                    .relative()
                    .debug_selector(|| "home".into())
                    .size(px(40.)),
                &home,
                OnPress::Focus,
            ))
            .children(shown.get().then(|| {
                button("dismiss", &control).on_click(move |_, window, _| {
                    hide.set(false);
                    window.refresh();
                })
            }))
            .into_any_element()
    });
    let (home, control) = (handle(cx), handle(cx));
    state.replace(Some((home.clone(), control.clone())));
    redraw(cx);
    cx.update(|window, cx| focus::set_home(Some(&home), window, cx));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    redraw(cx);
    let entered = Rc::new(Cell::new(0));
    let counted = entered.clone();
    let _entered = cx.update(|window, cx| {
        window.on_focus_in(&home, cx, move |_, _| counted.set(counted.get() + 1))
    });
    keys(cx, "tab");
    assert!(focused(cx, &control), "the premise: the button holds focus");
    entered.set(0);

    click(cx, "dismiss");
    cx.run_until_parked();
    assert!(
        !control_shown.get(),
        "the premise: the click removed the button"
    );
    assert!(focused(cx, &home), "focus went home");
    assert_eq!(
        entered.get(),
        1,
        "home's focus-in arrived, so a frame was drawn with home focused"
    );
}

/// Why this matters: a dialog's empty-space rule runs after the controls under the press have handled it, and it used
/// to take focus for the dialog from a text field that had just focused itself for the click, so a click into the
/// Rename title left it unfocused and typing went nowhere. The rule now asks what the press did to focus
/// ([`OnPress::Focus`]), which covers every control, not only GPUI Kit's field, while a press on empty space still
/// focuses the dialog.
///
/// Specification: in a dialog without the rule that keeps focus on an empty-space click, with focus on a button, a
/// click into the field and then typing lands in the field, and so does a second click into the field that already
/// has focus. A click on empty space focuses the dialog. A click on a button leaves it focused where a click focuses
/// controls (Linux), and focuses the dialog where the button takes no focus (macOS, as in WebKit), even when the
/// button already had focus. A click on an element that focuses itself on a press keeps it focused whether or not
/// the coordinator knows where it is drawn.
#[gpui::test]
fn a_click_into_a_dialogs_text_field_leaves_the_field_focused(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let control = handle(cx);
    let pressable = cx.update(|_, cx| cx.focus_handle());
    let (container, _, field) = open_placed_dialog_with(
        cx,
        vec![
            ("control", 10., PlacedKind::Button(control.clone())),
            ("field", 200., PlacedKind::Field),
            ("pressable", 400., PlacedKind::Pressable(pressable.clone())),
        ],
        &control,
        false,
    );
    assert!(focused(cx, &control), "the premise: the button has focus");

    click(cx, "field");
    keys(cx, "a");
    assert_eq!(
        field_text(cx, &field).as_deref(),
        Some("a"),
        "the click focused the field and typing landed in it"
    );
    click(cx, "field");
    keys(cx, "b");
    assert_eq!(
        field_text(cx, &field).as_deref(),
        Some("ab"),
        "a second click into the focused field kept focus there"
    );

    let panel = bounds(cx, "panel");
    cx.simulate_click(
        point(panel.right() - px(4.), panel.bottom() - px(4.)),
        Modifiers::none(),
    );
    check(cx);
    assert!(
        focused(cx, &container),
        "a click on empty space still focused the dialog itself"
    );

    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    click(cx, "control");
    assert!(
        focused(cx, &control),
        "the Linux rule: the click focused the button, and the dialog left it there"
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    click(cx, "control");
    assert!(
        focused(cx, &container),
        "the macOS rule: the button took no focus from the click, so the dialog did"
    );

    click(cx, "pressable");
    assert!(
        focused(cx, &pressable),
        "an element that focused itself on the press, with no position recorded, kept focus"
    );
}

// ---- Focus: choosing a terminal, and a tab's exit --------------------------------------------------------------------

/// One thing a terminal test draws: a terminal stand-in (tracked as a terminal is, so a press focuses it) or a button,
/// drawn while `shown` is set.
struct Drawn {
    id: &'static str,
    focus: FocusHandle,
    terminal: bool,
    shown: Rc<Cell<bool>>,
}

/// Open a window drawing `controls` (buttons) and then `terminals` (terminal stand-ins), in that order, which is also
/// their tab order. Nothing holds focus but the root, and no home is set.
fn open_terminals<'a>(
    cx: &'a mut TestAppContext,
    controls: &[&'static str],
    terminals: &[&'static str],
) -> (&'a mut VisualTestContext, Rc<RefCell<Vec<Drawn>>>) {
    let drawn = Rc::new(RefCell::new(Vec::<Drawn>::new()));
    let reading = drawn.clone();
    let cx = open(cx, move |_, _| {
        div()
            .flex()
            .gap(px(8.))
            .children(
                reading
                    .borrow()
                    .iter()
                    .filter(|item| item.shown.get())
                    .map(|item| {
                        let id = item.id;
                        if item.terminal {
                            focus::track(
                                div()
                                    .relative()
                                    .debug_selector(move || id.into())
                                    .size(px(40.)),
                                &item.focus,
                                OnPress::Focus,
                            )
                            .into_any_element()
                        } else {
                            button(id, &item.focus).into_any_element()
                        }
                    }),
            )
            .into_any_element()
    });
    let kinds = controls
        .iter()
        .map(|id| (*id, false))
        .chain(terminals.iter().map(|id| (*id, true)));
    let mut made = Vec::new();
    for (id, terminal) in kinds {
        made.push(Drawn {
            id,
            focus: handle(cx),
            terminal,
            shown: Rc::new(Cell::new(true)),
        });
    }
    drawn.replace(made);
    redraw(cx);
    (cx, drawn)
}

/// The focus handle and the shown flag of what [`open_terminals`] drew under `id`.
fn drawn(items: &RefCell<Vec<Drawn>>, id: &str) -> (FocusHandle, Rc<Cell<bool>>) {
    match items.borrow().iter().find(|item| item.id == id) {
        Some(item) => (item.focus.clone(), item.shown.clone()),
        None => panic!("nothing was drawn under {id}"),
    }
}

/// The user chooses the session whose terminal is `terminal`, now: the mark is taken in the same step, as a click or
/// key handler that chooses takes it.
fn choose_now(cx: &mut VisualTestContext, terminal: &FocusHandle) {
    let terminal = terminal.clone();
    cx.update(move |window, cx| {
        let mark = Mark::take(cx);
        focus::choose_terminal(&terminal, &mark, window, cx);
    });
    cx.run_until_parked();
    check(cx);
}

/// R-CAC7H: "Choosing a session, including the one already selected, focuses its terminal." The
/// choice takes focus from whatever control held it (here the session's row), and the terminal is home from then on,
/// so a click on the page's empty space sends focus back to it. Without the public move, a view could only set home,
/// which never takes focus from a control.
#[gpui::test]
fn choosing_a_session_focuses_its_terminal_and_makes_it_home(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["row"], &["terminal"]);
    let ((row, _), (terminal, _)) = (drawn(&items, "row"), drawn(&items, "terminal"));
    keys(cx, "tab");
    assert!(
        focused(cx, &row),
        "the premise: the session's row holds focus"
    );

    choose_now(cx, &terminal);
    assert!(
        focused(cx, &terminal),
        "choosing the session focused its terminal"
    );
    choose_now(cx, &terminal);
    assert!(
        focused(cx, &terminal),
        "choosing the session already selected keeps its terminal focused"
    );

    keys(cx, "shift-tab");
    assert!(
        focused(cx, &row),
        "the premise: Shift+Tab went back to the row"
    );
    cx.simulate_click(point(px(600.), px(500.)), Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &terminal),
        "the terminal is home: a click on empty space sent focus there"
    );
}

/// A right or middle press on the page's empty space sends focus home, as a primary one does. GPUI focuses the window's
/// root on a press of any mouse button that reaches it, so with the empty-space rule on the primary button alone, a
/// right press on the list's title in the running app moved focus off the terminal to the root, and the keys typed next
/// reached nothing. A dialog's veil takes such a press before the page does, so focus stays in the dialog.
///
/// Specified, with the terminal home: with the terminal focused, a right and then a middle press on empty space leave
/// it focused; with a button focused, a right press on empty space sends focus to the terminal; and with a dialog
/// open, a right press on the page behind it leaves focus on the dialog's control.
#[gpui::test]
fn a_right_or_middle_press_on_the_pages_empty_space_sends_focus_home(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["row"], &["terminal"]);
    let ((row, _), (terminal, _)) = (drawn(&items, "row"), drawn(&items, "terminal"));
    choose_now(cx, &terminal);
    assert!(
        focused(cx, &terminal),
        "the premise: the terminal is home and focused"
    );
    let empty = point(px(600.), px(500.));
    // Over the terminal stand-in, the press would be the terminal's own and test nothing of the page's rule.
    assert!(
        !bounds(cx, "terminal").contains(&empty) && !bounds(cx, "row").contains(&empty),
        "the premise: the press lands on empty space"
    );

    for button in [MouseButton::Right, MouseButton::Middle] {
        cx.simulate_mouse_down(empty, button, Modifiers::none());
        cx.simulate_mouse_up(empty, button, Modifiers::none());
        check(cx);
        assert!(
            focused(cx, &terminal),
            "a {button:?} press on empty space kept focus on the terminal"
        );
    }

    keys(cx, "shift-tab");
    assert!(focused(cx, &row), "the premise: Shift+Tab went to the row");
    cx.simulate_mouse_down(empty, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(empty, MouseButton::Right, Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &terminal),
        "a right press on empty space sent focus home"
    );

    let only = handle(cx);
    open_dialog(cx, vec![("only", only.clone())], &only);
    assert!(
        focused(cx, &only),
        "the premise: the dialog's control holds focus"
    );
    cx.simulate_mouse_down(empty, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(empty, MouseButton::Right, Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &only),
        "a right press behind the dialog left focus on its control"
    );
}

/// A press on a disabled control is that control's, though it takes no focus, so it is not a press on the page's empty
/// space and leaves focus where it was, whichever mouse button made it. The empty-space rule runs on every button, so a
/// disabled control that marked only its primary press as its own let a right press on it (the header's dimmed
/// Restart, say) move focus off the control in use, where a primary press on it moved nothing.
///
/// Specified: with an enabled button focused and a disabled one beside it, a right and then a middle press on the
/// disabled button leave the enabled one focused.
#[gpui::test]
fn a_right_or_middle_press_on_a_disabled_button_keeps_focus_where_it_was(cx: &mut TestAppContext) {
    let handles = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let drawn = handles.clone();
    let cx = open(cx, move |_, _| {
        let Some((on, off)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        div()
            .flex()
            .gap(px(8.))
            .child(button("on", &on))
            .child(button("off", &off).disabled(true))
            .into_any_element()
    });
    let (on, off) = (handle(cx), handle(cx));
    handles.replace(Some((on.clone(), off)));
    redraw(cx);
    keys(cx, "tab");
    assert!(
        focused(cx, &on),
        "the premise: the enabled button holds focus"
    );

    for button in [MouseButton::Right, MouseButton::Middle] {
        press_with(cx, "off", button);
        assert!(
            focused(cx, &on),
            "a {button:?} press on the disabled button left focus where it was"
        );
    }
}

/// R-QTNR6's settled case: "A user who selects a session and, before its terminal finishes loading, types in the
/// session filter keeps focus in the filter when the terminal arrives." A choice that completes later carries the mark
/// from when the user chose; once they moved on, the terminal only becomes home, and takes focus when nothing else
/// holds it.
#[gpui::test]
fn a_chosen_terminal_that_arrives_after_the_user_moved_on_only_becomes_home(
    cx: &mut TestAppContext,
) {
    let (cx, items) = open_terminals(cx, &["filter"], &["terminal"]);
    let ((filter, filter_shown), (terminal, _)) =
        (drawn(&items, "filter"), drawn(&items, "terminal"));
    let chosen = cx.update(|_, cx| Mark::take(cx));
    keys(cx, "tab");
    assert!(
        focused(cx, &filter),
        "the premise: the user went on into the filter"
    );
    assert!(
        cx.update(|_, cx| focus::has_moved_on(&chosen, cx)),
        "the premise: that counts as moving on"
    );

    let arrived = terminal.clone();
    cx.update(move |window, cx| focus::choose_terminal(&arrived, &chosen, window, cx));
    cx.run_until_parked();
    check(cx);
    assert!(
        focused(cx, &filter),
        "the filter kept focus when the terminal arrived"
    );

    filter_shown.set(false);
    redraw(cx);
    assert!(
        focused(cx, &terminal),
        "the terminal is home: once the filter went away, focus went there"
    );
}

/// A control the app returns focus to after the user's own action (the host rail's All once a filter clears, the
/// session header's Escape) must follow the same rules as choosing a session, without becoming home: it may take focus
/// only while the user has not moved on and no layer is open, or it would pull focus from where the user went next or
/// out from under a dialog, and a button that became home would take focus whenever nothing holds it. Specified: with
/// a terminal as home and a row focused, moving focus to a button takes it there, and a click on empty space then sends
/// focus home to the terminal, not to the button; with a mark taken before the user clicked the row again, it moves
/// nothing; under an open dialog it moves nothing.
#[gpui::test]
fn focus_control_moves_focus_unless_the_user_moved_on_or_a_layer_is_open(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["row", "target"], &["terminal"]);
    let ((row, _), (target, _), (terminal, _)) = (
        drawn(&items, "row"),
        drawn(&items, "target"),
        drawn(&items, "terminal"),
    );
    let home = terminal.clone();
    cx.update(move |window, cx| focus::set_home(Some(&home), window, cx));
    let move_to = |cx: &mut VisualTestContext, mark: Mark| {
        let target = target.clone();
        cx.update(move |window, cx| focus::focus_control(&target, &mark, window, cx));
        cx.run_until_parked();
        check(cx);
    };

    click(cx, "row");
    assert!(focused(cx, &row), "the premise: the row holds focus");
    let now = cx.update(|_, cx| Mark::take(cx));
    move_to(cx, now);
    assert!(focused(cx, &target), "the move took focus to the button");
    cx.simulate_click(point(px(600.), px(500.)), Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &terminal),
        "home is still the terminal: a click on empty space sent focus there, not to the button"
    );

    let earlier = cx.update(|_, cx| Mark::take(cx));
    click(cx, "row");
    assert!(
        focused(cx, &row) && cx.update(|_, cx| focus::has_moved_on(&earlier, cx)),
        "the premise: the user clicked the row, which counts as moving on"
    );
    move_to(cx, earlier);
    assert!(focused(cx, &row), "after the user moved on, nothing moved");

    let inside = handle(cx);
    open_dialog(cx, vec![("inside", inside.clone())], &inside);
    assert!(focused(cx, &inside), "the premise: the dialog holds focus");
    let now = cx.update(|_, cx| Mark::take(cx));
    move_to(cx, now);
    assert!(focused(cx, &inside), "under an open dialog, nothing moved");
}

/// Focus never leaves an open dialog for the page behind it (R-KR9GC), not even for a session
/// the user just chose. The terminal becomes home; closing the dialog returns focus to where it was before it opened,
/// which is why a dialog that chooses a session closes itself before choosing.
#[gpui::test]
fn choosing_a_terminal_while_a_dialog_is_open_leaves_focus_in_the_dialog(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["opener"], &["terminal"]);
    let ((opener, opener_shown), (terminal, _)) =
        (drawn(&items, "opener"), drawn(&items, "terminal"));
    keys(cx, "tab");
    assert!(focused(cx, &opener), "the premise: the opener holds focus");
    let inside = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("inside", inside.clone())], &inside);
    assert!(focused(cx, &inside), "the premise: the dialog holds focus");

    choose_now(cx, &terminal);
    assert!(focused(cx, &inside), "focus stayed inside the dialog");

    keys(cx, "escape");
    assert!(
        !is_open(cx, dialog),
        "the premise: Escape closed the dialog"
    );
    assert!(
        focused(cx, &opener),
        "closing the dialog returned focus to its opener, not to the terminal"
    );
    opener_shown.set(false);
    redraw(cx);
    assert!(focused(cx, &terminal), "the chosen terminal became home");
}

/// Why this matters: R-JV4T2 sends focus back to the terminal when the Rename editor opened
/// with its shortcut closes, and the shortcut may be pressed while a row reached with Tab holds focus, where returning
/// to the opener would land on the row. The dialog's opener names home instead; every other dialog keeps returning to
/// its opener, which the tests above cover.
///
/// Specification: with the terminal home and a row focused, a dialog opened returning home gives focus to the terminal
/// when it closes. Opened over another dialog, it gives focus back to that dialog, since focus never leaves an open
/// dialog for the page, and that dialog in turn returns it to the row.
#[gpui::test]
fn a_dialog_whose_opener_names_home_returns_focus_to_the_terminal(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["row"], &["terminal"]);
    let ((row, _), (terminal, _)) = (drawn(&items, "row"), drawn(&items, "terminal"));
    choose_now(cx, &terminal);
    keys(cx, "shift-tab");
    assert!(
        focused(cx, &row),
        "the premise: a row reached with Tab holds focus"
    );

    let inside = handle(cx);
    open_dialog_returning(
        cx,
        vec![("inside", inside.clone())],
        &inside,
        focus::ReturnTo::Home,
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &terminal),
        "closing it returned focus home, to the terminal"
    );

    keys(cx, "shift-tab");
    assert!(focused(cx, &row), "the premise: the row has focus again");
    let below = handle(cx);
    let (outer, _, _) = open_dialog(cx, vec![("below", below.clone())], &below);
    let above = handle(cx);
    open_dialog_returning(
        cx,
        vec![("above", above.clone())],
        &above,
        focus::ReturnTo::Home,
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &below),
        "with a dialog still open below it, focus went back into that dialog"
    );
    keys(cx, "escape");
    assert!(!is_open(cx, outer), "the premise: the dialog below closed");
    assert!(
        focused(cx, &row),
        "and that dialog returned focus to its own opener, the row"
    );
}

/// Why this matters: a dialog opened to return home may close when there is no home (no session is selected), and
/// focus must then still land somewhere a key reaches, rather than on the window's root.
///
/// Specification: with no home set, a dialog opened returning home gives focus back to its opener when it closes.
#[gpui::test]
fn a_dialog_returning_home_falls_back_to_its_opener_without_a_home(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["row"], &[]);
    let (row, _) = drawn(&items, "row");
    keys(cx, "tab");
    assert!(focused(cx, &row), "the premise: the row holds focus");
    let inside = handle(cx);
    open_dialog_returning(
        cx,
        vec![("inside", inside.clone())],
        &inside,
        focus::ReturnTo::Home,
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &row),
        "with no home, closing it returned focus to its opener"
    );
}

/// Why this matters: a dialog that returns focus home (the Rename editor opened with its shortcut) may close while
/// home is not drawn, and focus given to an undrawn home takes no keys. Returning to the opener instead would leave
/// focus on, say, a row reached with Tab, which nothing later corrects.
///
/// Specification: with home set but not drawn and a row focused, a dialog opened returning home leaves focus on
/// neither the row nor home when it closes, and Tab from there still reaches the row.
#[gpui::test]
fn a_dialog_returning_to_an_undrawn_home_leaves_focus_on_the_root(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["row"], &[]);
    let (row, _) = drawn(&items, "row");
    let home = handle(cx);
    cx.update(|window, cx| focus::set_home(Some(&home), window, cx));
    keys(cx, "tab");
    assert!(focused(cx, &row), "the premise: the row holds focus");
    let inside = handle(cx);
    open_dialog_returning(
        cx,
        vec![("inside", inside.clone())],
        &inside,
        focus::ReturnTo::Home,
    );
    keys(cx, "escape");
    assert!(!focused(cx, &home), "the undrawn home took no focus");
    assert!(!focused(cx, &row), "nor did the opener");
    keys(cx, "tab");
    assert!(
        focused(cx, &row),
        "keys still work there: Tab reached the row"
    );
}

/// A window with a row button, an element a menu can be anchored to, and a terminal stand-in below them, for the
/// menu-over-terminal tests. Returns the row's and the terminal's focus handles and the menu's anchor.
fn open_menu_over_terminal(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, FocusHandle, FocusHandle, Anchor) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let row_slot: Rc<RefCell<Option<FocusHandle>>> = Rc::new(RefCell::new(None));
    let terminal_slot: Rc<RefCell<Option<FocusHandle>>> = Rc::new(RefCell::new(None));
    let (out, rows, terminals) = (anchor_out.clone(), row_slot.clone(), terminal_slot.clone());
    let cx = open(cx, move |window, cx| {
        let row = rows
            .borrow_mut()
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone();
        let terminal = terminals
            .borrow_mut()
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone();
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(button("row", &row))
            .child(anchor_element("opener", &out, window, cx))
            // Room for the menu, so that it never covers the terminal.
            .child(div().h(px(120.)))
            .child(focus::track(
                div()
                    .relative()
                    .debug_selector(|| "terminal".into())
                    .size(px(40.)),
                &terminal,
                OnPress::Focus,
            ))
            .into_any_element()
    });
    let row = row_slot.borrow().clone().unwrap();
    let terminal = terminal_slot.borrow().clone().unwrap();
    let anchor = anchor_out.borrow().clone().unwrap();
    (cx, row, terminal, anchor)
}

/// Why this matters: a click into the terminal types into it (R-S0XCJ), also when it closes an
/// open menu. The menu's press-outside close returns focus to the menu's opener while the same press is still being
/// handled, before the terminal sees it; a terminal that counted any focus move during the press as a press taken by
/// something inside it left focus on the opener, where Space or Enter reopened the menu.
///
/// Specification, Linux click rule: with the row's menu open after a click on the row (so the row held focus), a click
/// into the terminal closes the menu and focuses the terminal.
#[gpui::test]
fn a_click_into_the_terminal_with_a_menu_open_focuses_it_under_the_linux_rule(
    cx: &mut TestAppContext,
) {
    let (cx, row, terminal, anchor) = open_menu_over_terminal(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    click(cx, "row");
    assert!(
        focused(cx, &row),
        "the premise: the clicked row holds focus"
    );
    let item = handle(cx);
    let menu = open_menu(cx, anchor, vec![("item", item.clone())]);
    assert!(focused(cx, &item), "the premise: the menu's item has focus");
    click(cx, "terminal");
    assert!(!is_open(cx, menu), "the press outside closed the menu");
    assert!(
        focused(cx, &terminal),
        "the click into the terminal focused the terminal"
    );
}

/// The macOS half of the test above: there a click does not focus the row, so the opener the menu returns focus to is
/// whatever held focus before (here the row, reached with Tab).
///
/// Specification, macOS click rule: with the row's menu open after Tab reached the row, a click into the terminal
/// closes the menu and focuses the terminal.
#[gpui::test]
fn a_click_into_the_terminal_with_a_menu_open_focuses_it_under_the_macos_rule(
    cx: &mut TestAppContext,
) {
    let (cx, row, terminal, anchor) = open_menu_over_terminal(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    keys(cx, "tab");
    assert!(
        focused(cx, &row),
        "the premise: the row reached with Tab holds focus"
    );
    let item = handle(cx);
    let menu = open_menu(cx, anchor, vec![("item", item.clone())]);
    assert!(focused(cx, &item), "the premise: the menu's item has focus");
    click(cx, "terminal");
    assert!(!is_open(cx, menu), "the press outside closed the menu");
    assert!(
        focused(cx, &terminal),
        "the click into the terminal focused the terminal"
    );
}

// ---- Which controls Tab reaches -------------------------------------------------------------------------------------

/// What the placed dialog's text field holds: typing after a focus step shows whether the field (and not the dialog
/// itself, the other place focus can land) took the step.
fn field_text(cx: &mut VisualTestContext, field: &FieldState) -> Option<String> {
    let state = field.borrow().clone();
    cx.update(|_, cx| state.map(|state| state.text(cx).to_string()))
}

/// On macOS with Keyboard navigation off (the system default), Tab reaches text fields and pop-ups only,
/// skipping buttons, and Option-Tab reaches every control; with it on, and on Linux, Tab reaches every control. A
/// keyboard-only Mac user who never turned the setting on must still get through a form with Tab, and one who turned it
/// on must reach the buttons; getting either wrong is what this guards.
#[gpui::test]
fn tab_skips_buttons_unless_every_control_is_reached_and_option_tab_reaches_them(
    cx: &mut TestAppContext,
) {
    let cx = open(cx, |_, _| div().into_any_element());
    let reach = Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups));
    follow(cx, &reach);
    let (first, last) = (handle(cx), handle(cx));
    let (_, _, field) = open_placed_dialog(
        cx,
        vec![
            ("first", 10., PlacedKind::Button(first.clone())),
            ("field", 200., PlacedKind::Field),
            ("last", 400., PlacedKind::Button(last.clone())),
        ],
        &first,
    );
    assert!(
        focused(cx, &first),
        "the premise: the first button has focus"
    );

    keys(cx, "tab");
    keys(cx, "q");
    assert_eq!(
        field_text(cx, &field).as_deref(),
        Some("q"),
        "Tab left the button for the field: typing landed in it"
    );

    keys(cx, "tab");
    keys(cx, "r");
    assert_eq!(
        field_text(cx, &field).as_deref(),
        Some("qr"),
        "with only one field to reach, Tab stayed on it and skipped both buttons"
    );

    keys(cx, "alt-tab");
    assert!(focused(cx, &last), "Option-Tab reached the next button");
    keys(cx, "alt-shift-tab");
    keys(cx, "s");
    assert_eq!(
        field_text(cx, &field).as_deref(),
        Some("qrs"),
        "Option-Shift-Tab went back to the field"
    );
    keys(cx, "alt-shift-tab");
    assert!(
        focused(cx, &first),
        "Option-Shift-Tab from the field reached the button before it"
    );

    keys(cx, "alt-tab");
    reach.set(focus::TabReach::EveryControl);
    keys(cx, "tab");
    assert!(
        focused(cx, &last),
        "with every control reached, Tab reached the button after the field"
    );
}

/// In a dialog of buttons only, with Tab reaching text fields only, Tab finds nothing to move to and focus stays where
/// it was. Moving it to the dialog itself instead would let a following Enter press the dialog's main action from a
/// Cancel the user had chosen.
#[gpui::test]
fn tab_in_a_dialog_of_buttons_stays_put_where_tab_skips_buttons(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let reach = Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups));
    follow(cx, &reach);
    let (cancel, confirm) = (handle(cx), handle(cx));
    open_dialog(
        cx,
        vec![("cancel", cancel.clone()), ("confirm", confirm.clone())],
        &cancel,
    );
    assert!(focused(cx, &cancel), "the premise: Cancel has focus");

    keys(cx, "tab");
    assert!(
        focused(cx, &cancel),
        "Tab found no field and left focus on Cancel"
    );
    keys(cx, "shift-tab");
    assert!(focused(cx, &cancel), "Shift+Tab too");
    keys(cx, "alt-tab");
    assert!(focused(cx, &confirm), "Option-Tab reached the other button");
}

/// The Keyboard navigation setting can change while the app runs, without the app ever losing focus (macOS flips it
/// with Control-F7), and the old app's WebKit followed it at once. The coordinator reads the setting on every Tab
/// press, so the next press after a change follows it, with no reread step in between.
#[gpui::test]
fn the_tab_setting_is_read_on_every_press(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let reach = Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups));
    follow(cx, &reach);
    let (cancel, confirm) = (handle(cx), handle(cx));
    open_dialog(
        cx,
        vec![("cancel", cancel.clone()), ("confirm", confirm.clone())],
        &cancel,
    );
    keys(cx, "tab");
    assert!(
        focused(cx, &cancel),
        "the premise: with Tab skipping buttons, Tab found nothing to move to"
    );

    reach.set(focus::TabReach::EveryControl);
    keys(cx, "tab");
    assert!(
        focused(cx, &confirm),
        "the next press after the setting changed reached the button"
    );
}

/// Whether a click focuses a button is the coordinator's platform rule: it does on Linux, not on macOS. Both rules
/// are applied here, whatever platform runs the suite, so the macOS rule (which also proves GPUI's own focus-on-press
/// is suppressed) is tested on Linux too. A click activates the button either way.
#[gpui::test]
fn a_click_focuses_a_button_only_where_the_platform_rule_says(cx: &mut TestAppContext) {
    let presses = Rc::new(Cell::new(0));
    let target = Rc::new(RefCell::new(None));
    let (counted, drawn) = (presses.clone(), target.clone());
    let cx = open(cx, move |_, _| {
        let counted = counted.clone();
        div()
            .children(drawn.borrow().clone().map(|focus| {
                button("press", &focus).on_click(move |_, _, _| counted.set(counted.get() + 1))
            }))
            .into_any_element()
    });
    let press = handle(cx);
    target.replace(Some(press.clone()));
    redraw(cx);

    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    click(cx, "press");
    assert!(
        !focused(cx, &press),
        "the macOS rule: a click does not focus it"
    );
    assert_eq!(presses.get(), 1, "the click activated it");

    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    click(cx, "press");
    assert!(focused(cx, &press), "the Linux rule: a click focuses it");
    assert_eq!(presses.get(), 2);
}

/// Press and release `button` at the center of what is drawn under `selector`, and check.
fn press_with(cx: &mut VisualTestContext, selector: &'static str, button: MouseButton) {
    let at = center(cx, selector);
    cx.simulate_mouse_down(at, button, Modifiers::none());
    cx.simulate_mouse_up(at, button, Modifiers::none());
    check(cx);
}

/// A terminal takes focus from a press of any button, as the old one did on every mousedown, while a button takes it
/// from a primary press only. The terminal half matters because under mouse reporting a right or middle click into a
/// full-screen program is the program's, and the keys typed next must reach it too, not the control that held focus.
/// The button half is the old app's rule (its buttons took no focus from a right click), and also proves GPUI's own
/// focus-on-press is suppressed for every button: it ignores which button went down, and once focused a button on a
/// right press under either platform rule. The Linux click rule is applied, where a primary press does focus a button,
/// so the right press not focusing it is the button rule and not the macOS one.
#[gpui::test]
fn a_right_or_middle_press_focuses_a_terminal_but_not_a_button(cx: &mut TestAppContext) {
    let (cx, items) = open_terminals(cx, &["button"], &["terminal"]);
    let ((button, _), (terminal, _)) = (drawn(&items, "button"), drawn(&items, "terminal"));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    assert!(
        !focused(cx, &button) && !focused(cx, &terminal),
        "the premise: only the root holds focus"
    );

    press_with(cx, "button", MouseButton::Right);
    assert!(
        !focused(cx, &button),
        "a right press does not focus a button"
    );
    press_with(cx, "terminal", MouseButton::Right);
    assert!(focused(cx, &terminal), "a right press focuses the terminal");
    press_with(cx, "button", MouseButton::Right);
    assert!(
        focused(cx, &terminal),
        "a right press on a button leaves focus where it was"
    );

    click(cx, "button");
    assert!(
        focused(cx, &button),
        "a primary press still focuses a button under the Linux rule"
    );
    press_with(cx, "terminal", MouseButton::Middle);
    assert!(
        focused(cx, &terminal),
        "a middle press focuses the terminal"
    );
    click(cx, "button");
    click(cx, "terminal");
    assert!(
        focused(cx, &terminal),
        "a primary press still focuses the terminal"
    );
}

/// A right press on a button inside a dialog that takes focus from its empty space passes through to the dialog, as a
/// primary press on a macOS button does: no button but the primary one focuses a control, so the press is not the
/// button's. Without this the outcome would hang on whether the button already held focus (a right press on the focused
/// one would count as the button keeping focus, on any other as the dialog's), under the Linux rule where a primary
/// press is the button's.
///
/// Specification: in such a dialog under the Linux click rule, with focus on a button, a right press on that button
/// focuses the dialog.
#[gpui::test]
fn a_right_press_on_a_focused_button_in_a_dialog_focuses_the_dialog(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let control = handle(cx);
    let (container, _, _) = open_placed_dialog_with(
        cx,
        vec![("control", 10., PlacedKind::Button(control.clone()))],
        &control,
        false,
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    assert!(focused(cx, &control), "the premise: the button has focus");

    press_with(cx, "control", MouseButton::Right);
    assert!(
        focused(cx, &container),
        "the right press was not the button's, so the dialog took focus"
    );
}

/// Enter and Space activate a focused button, but a held key does not repeat it: R-9K1CK, "A held or composing Enter
/// never answers a newly shown question". The ring shows only after keyboard input.
#[gpui::test]
fn enter_and_space_activate_a_focused_button_and_a_held_key_does_not(cx: &mut TestAppContext) {
    let presses = Rc::new(Cell::new(0));
    let target = Rc::new(RefCell::new(None));
    let (counted, drawn) = (presses.clone(), target.clone());
    let cx = open(cx, move |_, _| {
        let counted = counted.clone();
        div()
            .children(drawn.borrow().clone().map(|focus| {
                button("act", &focus).on_click(move |_, _, _| counted.set(counted.get() + 1))
            }))
            .into_any_element()
    });
    let act = handle(cx);
    target.replace(Some(act.clone()));
    redraw(cx);
    keys(cx, "tab");
    assert!(focused(cx, &act), "the premise: the button has focus");
    assert!(
        cx.update(|window, cx| focus::shows_ring(&act, window, cx)),
        "keyboard focus shows the ring"
    );

    keys(cx, "enter");
    keys(cx, "space");
    assert_eq!(presses.get(), 2, "Enter and Space each activated it once");
    cx.simulate_event(KeyDownEvent {
        native_key: None,
        keystroke: Keystroke::parse("enter").unwrap(),
        is_held: true,
        prefer_character_input: false,
    });
    check(cx);
    assert_eq!(presses.get(), 2, "a held Enter did not");
}

// ---- "The user moved on" ---------------------------------------------------------------------------------------------

/// A result that finishes later must respect each fresh tap or click, including a second one on the same control.
/// Held repeats, scrolling and pointer movement leave the original mark valid (R-8E0C9).
///
/// A key an input method takes counts the same way, though it is no key-down to GPUI, and its held repeats don't. Without
/// it, a launch that finished while the user wrote Japanese to another agent switched sessions in the middle of the
/// sentence.
///
/// "Any key press" includes the keys a binding handles, which GPUI never shows an ordinary key listener: Farhelm's own
/// Tab, Shift+Tab and Escape, and the editing keys GPUI Kit's text input binds (Backspace, the arrows). A user who
/// Tabs on, closes a dialog or edits a field after starting a launch has moved on, and the launch's result must not
/// take focus from them.
#[gpui::test]
fn what_counts_as_the_user_moving_on(cx: &mut TestAppContext) {
    let input: Rc<RefCell<Option<TextInputState>>> = Rc::new(RefCell::new(None));
    let page = Rc::new(RefCell::new(None::<FocusHandle>));
    let (drawn_input, drawn_page) = (input.clone(), page.clone());
    let cx = open(cx, move |window, cx| {
        let state = drawn_input
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new(window, cx))
            .clone();
        div()
            .size(px(300.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .w(px(200.))
                    .debug_selector(|| "field".into())
                    .child(TextInput::new(
                        "field",
                        &state,
                        "Field",
                        HoverHelp::tooltip("A test field"),
                    )),
            )
            .children(
                drawn_page
                    .borrow()
                    .clone()
                    .map(|focus| button("control", &focus)),
            )
            .into_any_element()
    });
    let control = handle(cx);
    page.replace(Some(control.clone()));
    redraw(cx);
    let moved =
        |cx: &mut VisualTestContext, mark: &Mark| cx.update(|_, cx| focus::has_moved_on(mark, cx));
    let mark = |cx: &mut VisualTestContext| cx.update(|_, cx| Mark::take(cx));

    let before = mark(cx);
    cx.simulate_mouse_move(point(px(50.), px(50.)), None, Modifiers::none());
    cx.simulate_event(ScrollEvent {
        position: point(px(50.), px(50.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-20.))),
        ..Default::default()
    });
    assert!(
        !moved(cx, &before),
        "pointer movement and scrolling are not moving on"
    );

    keys(cx, "a");
    assert!(moved(cx, &before), "a key press is");
    let after_key = mark(cx);
    keys(cx, "a");
    assert!(moved(cx, &after_key), "a fresh tap of the same key counts");
    let after_key = mark(cx);
    cx.simulate_event(KeyDownEvent {
        native_key: None,
        keystroke: Keystroke::parse("b").unwrap(),
        is_held: true,
        prefer_character_input: false,
    });
    assert!(!moved(cx, &after_key), "a held key is a repeat");

    cx.simulate_event(gpui::ImeConsumedKeyEvent { is_held: true });
    assert!(
        !moved(cx, &after_key),
        "so is a held key the input method takes"
    );
    cx.simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
    assert!(
        moved(cx, &after_key),
        "a fresh key the input method takes counts"
    );

    let before_click = mark(cx);
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(50.), px(50.)),
        click_count: 2,
        ..Default::default()
    });
    assert!(
        moved(cx, &before_click),
        "the second click of a double click counts"
    );
    let before_click = mark(cx);
    cx.simulate_click(point(px(50.), px(50.)), Modifiers::none());
    assert!(moved(cx, &before_click), "a click is moving on");

    // Keys Farhelm's own bindings handle.
    let before_tab = mark(cx);
    let focus_before_tab = cx.update(|window, cx| window.focused(cx));
    keys(cx, "tab");
    assert_ne!(
        cx.update(|window, cx| window.focused(cx)),
        focus_before_tab,
        "the premise: Tab moved focus"
    );
    assert!(moved(cx, &before_tab), "Tab is moving on");
    let before_back = mark(cx);
    keys(cx, "shift-tab");
    assert!(moved(cx, &before_back), "Shift+Tab is moving on");
    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    let before_escape = mark(cx);
    keys(cx, "escape");
    assert!(
        !is_open(cx, dialog),
        "the premise: Escape closed the dialog"
    );
    assert!(moved(cx, &before_escape), "Escape is moving on");

    // Keys GPUI Kit's text input binds for itself.
    click(cx, "field");
    keys(cx, "x y");
    let text = |cx: &mut VisualTestContext| {
        let state = input.borrow().clone();
        cx.update(|_, cx| state.map(|state| state.text(cx).to_string()))
    };
    assert_eq!(
        text(cx).as_deref(),
        Some("xy"),
        "the premise: the field took the typing"
    );
    let before_edit = mark(cx);
    keys(cx, "backspace");
    assert_eq!(
        text(cx).as_deref(),
        Some("x"),
        "the premise: Backspace edited the field"
    );
    assert!(
        moved(cx, &before_edit),
        "Backspace in a text field is moving on"
    );
    let before_arrow = mark(cx);
    keys(cx, "left");
    assert!(
        moved(cx, &before_arrow),
        "an arrow key in a text field is moving on"
    );
}

// ---- Repeats of a key press that closed a layer ----------------------------------------------------------------------

/// Every key-down that reached [`open_recording_terminal`]'s terminal stand-in, in order: its key, with " held" after
/// a held repeat.
type Typed = Rc<RefCell<Vec<String>>>;

/// Open a window drawing one terminal stand-in (tracked as a terminal is) that records every key-down reaching it, and
/// choose it, so it holds focus and is home. A layer opened now returns focus to it when it closes, as the launcher
/// returns focus to the terminal it was opened from.
fn open_recording_terminal(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, FocusHandle, Typed) {
    open_recording_surface(cx, crate::actions::TERMINAL_CONTEXT)
}

/// A terminal passes Escape through as a key. On the rest of the page, including a direct agent's controls, it
/// arrives as Dismiss. Record both so a missing binding can't look like a swallowed press.
fn open_recording_surface<'a>(
    cx: &'a mut TestAppContext,
    context: &'static str,
) -> (&'a mut VisualTestContext, FocusHandle, Typed) {
    let slot = Rc::new(RefCell::new(None::<FocusHandle>));
    let typed: Typed = Rc::default();
    let (drawn, record) = (slot.clone(), typed.clone());
    let cx = open(cx, move |_, _| {
        let record = record.clone();
        div()
            .children(drawn.borrow().clone().map(|terminal| {
                let dismissed = record.clone();
                focus::track(
                    div()
                        .key_context(context)
                        .on_action(move |_: &crate::actions::Dismiss, _, _| {
                            dismissed.borrow_mut().push("escape".into());
                        })
                        .debug_selector(|| "terminal".into())
                        .size(px(40.))
                        .on_key_down(move |event: &KeyDownEvent, _, _| {
                            let held = if event.is_held { " held" } else { "" };
                            record
                                .borrow_mut()
                                .push(format!("{}{held}", event.keystroke.key));
                        }),
                    &terminal,
                    OnPress::Focus,
                )
            }))
            .into_any_element()
    });
    let terminal = handle(cx);
    slot.replace(Some(terminal.clone()));
    redraw(cx);
    choose_now(cx, &terminal);
    assert!(
        focused(cx, &terminal),
        "the premise: the terminal holds focus"
    );
    (cx, terminal, typed)
}

/// Exercise the guard at the handoff, independent of which menu caused it. The menu tests cover those callers.
fn auto_closed(cx: &mut VisualTestContext, opener: &FocusHandle) -> Mark {
    let mark = cx.update(|window, cx| {
        focus::return_to(
            focus::ReturnTo::Opener,
            Some(&opener.downgrade()),
            false,
            None,
            focus::CloseGuard::AutoClosed,
            window,
            cx,
        );
        Mark::take(cx)
    });
    settle(cx);
    assert!(focused(cx, opener));
    mark
}

/// A vanished menu gives no warning. Both keys count as moving on even while caught, and a second tap must neither
/// leak into the terminal nor extend the interval measured from the close.
#[gpui::test]
fn auto_close_guards_the_terminal_through_half_a_second(cx: &mut TestAppContext) {
    assert_auto_close_interval(cx, crate::actions::TERMINAL_CONTEXT);
}

/// A direct agent has no terminal but the same keys can still submit or interrupt, even on a form.
#[gpui::test]
fn auto_close_guards_a_direct_agent_through_half_a_second(cx: &mut TestAppContext) {
    assert_auto_close_interval(cx, crate::actions::DIRECT_AGENT_CONTEXT);
}

/// Let any earlier key grow stale before the close. Timing from that key would miss even the first press.
fn assert_auto_close_interval(cx: &mut TestAppContext, context: &'static str) {
    let (cx, surface, typed) = open_recording_surface(cx, context);
    for key in ["escape", "enter"] {
        advance(cx, Duration::from_secs(2));
        let closed = auto_closed(cx, &surface);
        keys(cx, key);
        assert!(moved_on(cx, &closed));
        advance(cx, Duration::from_millis(500));
        keys(cx, "enter escape");
        assert!(typed.borrow().is_empty(), "{context} received {typed:?}");
        advance(cx, Duration::from_millis(1));
        keys(cx, key);
        assert_eq!(*typed.borrow(), [key], "{context}");
        typed.borrow_mut().clear();
    }
}

/// Continuing to type, clicking or composing commits the user to the session. The next Enter is theirs, including
/// when the intervening key was a modified form of one of the two guarded keys.
#[gpui::test]
fn other_input_ends_the_auto_close_guard(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_surface(cx, crate::actions::TERMINAL_CONTEXT);
    for chord in ["x", "tab", "shift-enter", "cmd-escape", "click", "ime"] {
        auto_closed(cx, &terminal);
        match chord {
            "click" => click(cx, "terminal"),
            "ime" => {
                cx.simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
            }
            key => {
                keys(cx, key);
                assert_eq!(
                    *typed.borrow(),
                    [key.rsplit('-').next().unwrap_or(key)],
                    "{key}"
                );
                typed.borrow_mut().clear();
            }
        }
        keys(cx, "enter");
        assert_eq!(*typed.borrow(), ["enter"], "{chord}");
        typed.borrow_mut().clear();
    }
}

/// Opening another dialog must retire the half second, while the rest of the press just swallowed still cannot
/// dismiss it. Closing that dialog by hand also leaves a fresh Enter alone.
#[gpui::test]
fn a_new_layer_ends_auto_close_for_fresh_keys_only(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_surface(cx, crate::actions::TERMINAL_CONTEXT);
    auto_closed(cx, &terminal);
    keys(cx, "escape");
    assert!(typed.borrow().is_empty());
    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    assert!(focused(cx, &only));
    held(cx, "escape");
    assert!(is_open(cx, dialog));
    keys(cx, "escape escape enter");
    assert!(!is_open(cx, dialog));
    assert_eq!(*typed.borrow(), ["enter"]);
}

/// Down can walk through non-text controls even when focus moves. A repeat aimed at a vanished menu must never
/// change a direct agent's highlighted answer, even after the interval for fresh presses ends.
#[gpui::test]
fn auto_close_stops_a_held_arrow(cx: &mut TestAppContext) {
    let surface = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let anchor = Rc::new(RefCell::new(None));
    let arrows = Rc::new(Cell::new(0));
    let (control, out, seen) = (surface.clone(), anchor.clone(), arrows.clone());
    let cx = open(cx, move |window, cx| {
        let seen = seen.clone();
        div()
            .child(anchor_element("opener", &out, window, cx))
            .child(focus::track(
                div()
                    .size(px(40.))
                    .key_context(crate::actions::DIRECT_AGENT_CONTEXT)
                    .on_key_down(move |event: &KeyDownEvent, _, _| {
                        if event.keystroke.key == "down" {
                            seen.set(seen.get() + 1);
                        }
                    }),
                &control,
                OnPress::Focus,
            ))
            .into_any_element()
    });
    choose_now(cx, &surface);
    let only = handle(cx);
    let menu = cx.update(|window, cx| {
        let panel = cx.new(|_| Panel {
            controls: vec![("only", only.clone())],
            shown: Rc::new(Cell::new(true)),
        });
        let anchor = anchor.borrow().clone().expect("the opener was drawn");
        let menu = layers::Popover::menu(panel, cx.focus_handle(), anchor, only.clone())
            .guards_auto_close();
        layers::open_popover(menu, &Mark::take(cx), window, cx).expect("the menu opened")
    });
    settle(cx);
    assert!(focused(cx, &only));
    keys(cx, "down");
    assert!(is_open(cx, menu));
    cx.update(|window, cx| layers::close_auto(menu, window, cx));
    settle(cx);
    assert!(focused(cx, &surface));
    advance(cx, Duration::from_millis(501));
    held(cx, "down");
    assert_eq!(arrows.get(), 0);
    keys(cx, "down");
    assert_eq!(arrows.get(), 1);
}

/// A direct agent can have focus on a button with keyboard help. An Escape aimed at the vanished menu must never
/// reach the binding that puts that help away.
#[gpui::test]
fn auto_close_leaves_focus_help_up(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .key_context(crate::actions::DIRECT_AGENT_CONTEXT)
            .child(Button::new(
                "answer",
                "Answer",
                HoverHelp::tooltip("Answer help"),
                gpui::Role::Button,
            ))
            .into_any_element()
    });
    keys(cx, "tab");
    redraw(cx);
    advance(cx, layers::HOVER_DELAY);
    let showing = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| layers::shown_tooltip(window, cx).is_some())
    };
    assert!(showing(cx));
    let opener = crate::test_support::focused_handle(cx);
    auto_closed(cx, &opener);
    keys(cx, "escape");
    assert!(showing(cx));
    advance(cx, Duration::from_millis(501));
    keys(cx, "escape");
    assert!(!showing(cx));
}

/// Send an auto-repeat of `key`, held down since its last press: a key-down with `is_held` set, spelled as a press
/// of the key is ([`keys`] adds the text a key types), and check. Whether Farhelm let the key go on is the answer: for
/// a letter or Space that is when the platform types it into the focused field, which this does not do, since GPUI's
/// test window types only for a simulated fresh press. So a test about a held letter has to look at the answer; the
/// field's text stays the same either way. For a key a binding handles, such as Backspace, the answer is `false`
/// whether the binding ran or the repeat was dropped, so a test looks at the text instead.
pub(crate) fn held(cx: &mut VisualTestContext, key: &'static str) -> bool {
    let keystroke = match Keystroke::parse(key) {
        Ok(keystroke) => keystroke.with_simulated_ime(),
        Err(error) => panic!("{key} is not a keystroke: {error}"),
    };
    let event = gpui::PlatformInput::KeyDown(KeyDownEvent {
        native_key: None,
        keystroke,
        is_held: true,
        prefer_character_input: false,
    });
    let result = cx.update(|window, cx| window.dispatch_event(event, cx));
    settle(cx);
    result.propagate
}

/// Whether the user has moved on since `mark`.
fn moved_on(cx: &mut VisualTestContext, mark: &Mark) -> bool {
    cx.update(|_, cx| focus::has_moved_on(mark, cx))
}

/// Close a question with a key and take the input mark once focus has returned to the page.
fn close_question_with(cx: &mut VisualTestContext, key: &str) -> Mark {
    let layer = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        prompt::ask(question("alpha"), None, &mark, |_, _, _| {}, window, cx)
    });
    settle(cx);
    let layer = layer.expect("the question opened");
    keys(cx, key);
    assert!(
        !is_open(cx, layer),
        "the premise: {key} closed the question"
    );
    cx.update(|_, cx| Mark::take(cx))
}

/// When Enter closes a question, a fresh tap reaches the focused terminal at once and counts as moving on, which matters
/// if the answer started work that is still pending. The held repeat of the answering Enter is swallowed: auto-repeat is
/// not a new press, and in a terminal it would submit whatever draft the agent's prompt holds.
#[gpui::test]
fn enter_after_answering_a_question_reaches_the_terminal(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    let answered = close_question_with(cx, "enter");
    assert!(
        focused(cx, &terminal),
        "the premise: closing the question returned focus to the terminal"
    );
    assert!(
        typed.borrow().is_empty(),
        "the premise: the answering Enter itself reached only the question"
    );

    held(cx, "enter");
    assert!(
        !moved_on(cx, &answered),
        "a held Enter does not count as moving on"
    );

    keys(cx, "enter");
    assert_eq!(
        *typed.borrow(),
        ["enter"],
        "only the fresh Enter reached the terminal, not the held repeat"
    );
    assert!(moved_on(cx, &answered), "and that Enter counted");
}

/// Dictation's protection across a modifier release must stay local
/// to dictation. A question dismissed by plain Escape leaves a fresh
/// Option+Escape for the program.
#[gpui::test]
fn a_layer_dismissal_still_matches_escape_modifiers(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    let dismissed = close_question_with(cx, "escape");
    assert!(focused(cx, &terminal));
    assert!(typed.borrow().is_empty());
    keys(cx, "alt-escape");
    assert_eq!(*typed.borrow(), ["escape"]);
    assert!(moved_on(cx, &dismissed));
}

/// A different key reaches the terminal and ends the Escape guard so the next Escape can reach the program.
#[gpui::test]
fn another_key_ends_the_escape_guard(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    let answered = close_question_with(cx, "escape");
    assert!(focused(cx, &terminal));
    keys(cx, "escape");
    assert!(typed.borrow().is_empty(), "the Escape guard is active");

    keys(cx, "a");
    assert_eq!(*typed.borrow(), ["a"], "the other key reached the terminal");
    assert!(moved_on(cx, &answered), "and counted as moving on");
    keys(cx, "escape");
    assert_eq!(
        *typed.borrow(),
        ["a", "escape"],
        "the next Escape reaches the program"
    );
}

/// Why this matters: on macOS an input method takes the keys of a composition, so the interceptor never sees them. A
/// user who answers a question with Enter, composes a word in the terminal and commits it with a held Enter would
/// otherwise lose that Enter's repeats to the guard of the first one (R-TJPYT).
///
/// Specified: Enter closes a question over the terminal, and a held repeat of it reaches nothing. Once an input method
/// has taken a key, a held Enter reaches the terminal.
#[gpui::test]
fn a_key_the_input_method_takes_ends_the_closing_guard(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    close_question_with(cx, "enter");
    assert!(focused(cx, &terminal));
    held(cx, "enter");
    assert!(typed.borrow().is_empty(), "the premise: the guard is up");

    cx.simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
    held(cx, "enter");
    assert_eq!(*typed.borrow(), ["enter held"]);
}

/// Why this matters: the rule covers every layer a key closes, and Escape closes the most. A held Escape must close one
/// layer, not every layer below it and then reach the terminal's program as Escapes (R-X7RG1: Escape closes the
/// topmost layer). But Escape pressed twice in quick succession is how a user backs out of two layers, so while a layer
/// holding focus is left open, a dismissal keeps its fresh presses for it. Once the last one has closed, a quick second
/// Escape reaches nothing.
///
/// Specified: with a dialog open over another over the terminal, Escape closes the top one, and a held repeat of it
/// leaves the lower one open; a fresh Escape at once closes that one, returning focus to the terminal, and neither a
/// held repeat of it nor a fresh Escape at once reaches the terminal.
#[gpui::test]
fn a_held_escape_closes_one_layer_and_a_second_press_the_next(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    let (outer, inner) = (handle(cx), handle(cx));
    let (lower, _, _) = open_dialog(cx, vec![("outer", outer.clone())], &outer);
    let (upper, _, _) = open_dialog(cx, vec![("inner", inner.clone())], &inner);

    keys(cx, "escape");
    assert!(
        !is_open(cx, upper) && is_open(cx, lower),
        "the premise: Escape closed the top dialog only"
    );
    held(cx, "escape");
    assert!(
        is_open(cx, lower),
        "a held Escape did not close the dialog below"
    );
    assert!(focused(cx, &outer), "focus stayed in the dialog below");

    keys(cx, "escape");
    assert!(
        !is_open(cx, lower),
        "a second press of Escape closed the dialog below"
    );
    assert!(
        focused(cx, &terminal),
        "and focus went back to the terminal"
    );
    held(cx, "escape");
    assert!(
        typed.borrow().is_empty(),
        "no held Escape reached the terminal: {:?}",
        typed.borrow()
    );
    keys(cx, "escape");
    assert!(
        typed.borrow().is_empty(),
        "a fresh Escape within 500 ms of the last dismissal did not reach the terminal: {:?}",
        typed.borrow()
    );
}

/// Why this matters: Escape is the key that interrupts an agent's turn in its terminal, and a user backing out of a
/// dialog often taps it twice. When the dialog was the last layer, focus is back on the terminal by the second tap, so
/// without this the second Escape would interrupt the agent the user never meant to touch. So a dismissal's quick
/// second press is swallowed, while an Escape pressed deliberately later still reaches the
/// program.
///
/// Specified: Escape closes the one dialog over the terminal and focus is back on it; a held repeat of that Escape, a
/// fresh Escape at once, a fresh Escape exactly 500 ms after it, and a held repeat after that are neither counted (a
/// mark taken after the dismissal still holds) nor delivered to the terminal. A fresh Escape 501 ms after the closing
/// one reaches the terminal and counts as usual, and so does its own held repeat.
#[gpui::test]
fn a_second_escape_after_the_last_layer_closed_reaches_nothing_within_the_interval(
    cx: &mut TestAppContext,
) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    keys(cx, "escape");
    assert!(
        !is_open(cx, dialog) && focused(cx, &terminal),
        "the premise: Escape closed the dialog and focus went back to the terminal"
    );
    assert!(
        typed.borrow().is_empty(),
        "the premise: the closing Escape itself reached only the dialog"
    );
    let dismissed = cx.update(|_, cx| Mark::take(cx));

    held(cx, "escape");
    keys(cx, "escape");
    advance(cx, Duration::from_millis(500));
    keys(cx, "escape");
    held(cx, "escape");
    assert!(
        !moved_on(cx, &dismissed),
        "no repeat of the closing Escape counted as moving on"
    );
    assert!(
        typed.borrow().is_empty(),
        "no repeat of the closing Escape reached the terminal: {:?}",
        typed.borrow()
    );

    advance(cx, Duration::from_millis(1));
    keys(cx, "escape");
    held(cx, "escape");
    assert_eq!(
        *typed.borrow(),
        ["escape", "escape held"],
        "a fresh Escape after the interval, and its own repeat, reached the terminal"
    );
    assert!(moved_on(cx, &dismissed), "and that Escape counted");
}

/// Why this matters: a key that closes one layer often opens the next, as a row's menu item opens its question, and
/// that layer starts on the answer the user asked for, so a new Enter goes ahead (R-YNKQ8: from
/// a row's menu, Delete then Enter deletes). Swallowing that Enter as a repeat would undo the start rule; a held one
/// still must not answer (R-9K1CK: "A held or composing Enter never answers a newly shown question").
///
/// Specified: Enter closes a question and another opens at once; a held repeat of that Enter leaves the new question
/// unanswered, and a fresh Enter at once, within 500 ms of the first, answers it.
#[gpui::test]
fn a_fresh_enter_answers_a_layer_that_opened_after_the_enter_that_closed_one(
    cx: &mut TestAppContext,
) {
    let (cx, _, typed) = open_recording_terminal(cx);
    close_question_with(cx, "enter");
    let answered = Rc::new(Cell::new(false));
    let record = answered.clone();
    let next = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        prompt::ask(
            question("beta"),
            None,
            &mark,
            move |_, _, _| record.set(true),
            window,
            cx,
        )
    });
    settle(cx);
    let next = next.expect("the premise: the next question opened");

    held(cx, "enter");
    assert!(
        is_open(cx, next) && !answered.get(),
        "a held Enter did not answer the new question"
    );
    keys(cx, "enter");
    assert!(
        answered.get() && !is_open(cx, next),
        "a fresh Enter answered it"
    );
    assert!(typed.borrow().is_empty(), "no Enter reached the terminal");
}

/// A dialog's content standing in for the launcher's form: a select whose closed control runs the dialog's main action
/// on Enter (as the launcher's selects launch), and a button. Each counts what reached it.
struct Composer {
    pick: FocusHandle,
    act: FocusHandle,
    chosen: Rc<RefCell<Option<gpui::SharedString>>>,
    launched: Rc<Cell<usize>>,
    acted: Rc<Cell<usize>>,
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (chosen, launched, acted) = (
            self.chosen.clone(),
            self.launched.clone(),
            self.acted.clone(),
        );
        let help = |words: &'static str| HoverHelp::tooltip(words);
        let select = Select::new("pick", "Pick", help("Pick one"), gpui::Role::ComboBox)
            .options([
                SelectOption::new("a", "A", help("The first")),
                SelectOption::new("b", "B", help("The second")),
            ])
            .on_choose(move |value, _, _| {
                chosen.replace(Some(value.clone()));
            })
            .on_enter(move |_, _| launched.set(launched.get() + 1))
            .focus(&self.pick);
        let select = match self.chosen.borrow().clone() {
            Some(value) => select.chosen(value),
            None => select,
        };
        div()
            .w(px(300.))
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(select)
            .child(button("act", &self.act).on_click(move |_, _, _| acted.set(acted.get() + 1)))
    }
}

/// What a test reads back from [`open_composer`].
struct Composed {
    pick: FocusHandle,
    act: FocusHandle,
    chosen: Rc<RefCell<Option<gpui::SharedString>>>,
    launched: Rc<Cell<usize>>,
    acted: Rc<Cell<usize>>,
}

/// Open a [`Composer`] dialog over the page, starting on its select, for a mark taken now.
fn open_composer(cx: &mut VisualTestContext) -> Composed {
    let composed = Composed {
        pick: handle(cx),
        act: handle(cx),
        chosen: Rc::default(),
        launched: Rc::default(),
        acted: Rc::default(),
    };
    let view = Composer {
        pick: composed.pick.clone(),
        act: composed.act.clone(),
        chosen: composed.chosen.clone(),
        launched: composed.launched.clone(),
        acted: composed.acted.clone(),
    };
    let (container, start) = (handle(cx), composed.pick.clone());
    let opened = cx.update(move |window, cx| {
        let view = cx.new(|_| view);
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container,
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    settle(cx);
    assert!(opened.is_some(), "the premise: the dialog opened");
    composed
}

/// Why this matters: inside the launcher, Enter chooses in a select's list, which closes the list and returns focus to
/// the select, and Enter on the closed select launches (R-YPHS5). Typed at normal speed, that second Enter
/// falls within 500 ms of the first; swallowing it would lose a deliberate launch without a sign. Choosing is not a
/// submit, and the old app's native select delivered that Return to the form. The same goes for a question answered over
/// a dialog: focus returns to a control the user is still working in.
///
/// Specified: in a dialog, Space opens a select's list and Enter chooses and closes it; a fresh Enter at once reaches
/// the select's main action. Then, with focus on a button of the dialog, a question asked over it is answered with
/// Enter, and a fresh Enter at once presses the button.
#[gpui::test]
fn a_fresh_enter_after_a_close_that_leaves_a_dialog_open_reaches_the_dialog(
    cx: &mut TestAppContext,
) {
    let (cx, _, typed) = open_recording_terminal(cx);
    let composed = open_composer(cx);
    assert!(
        focused(cx, &composed.pick),
        "the premise: the dialog starts on its select"
    );

    keys(cx, "space");
    assert!(
        !focused(cx, &composed.pick),
        "the premise: Space opened the list, which took focus"
    );
    keys(cx, "enter");
    assert_eq!(
        composed.chosen.borrow().as_deref(),
        Some("a"),
        "the premise: Enter chose the first option"
    );
    assert!(
        focused(cx, &composed.pick),
        "the premise: the list closed and focus went back to the select"
    );
    keys(cx, "enter");
    assert_eq!(
        composed.launched.get(),
        1,
        "the Enter right after choosing ran the main action"
    );

    keys(cx, "tab");
    assert!(
        focused(cx, &composed.act),
        "the premise: Tab reached the button"
    );
    let layer = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        prompt::ask(question("alpha"), None, &mark, |_, _, _| {}, window, cx)
    });
    settle(cx);
    let layer = layer.expect("the premise: the question opened");
    keys(cx, "enter");
    assert!(
        !is_open(cx, layer) && focused(cx, &composed.act),
        "the premise: Enter answered the question and focus went back to the button"
    );
    keys(cx, "enter");
    assert_eq!(
        composed.acted.get(),
        1,
        "the Enter right after the answer pressed the button"
    );
    assert!(typed.borrow().is_empty(), "nothing reached the terminal");
}

/// Why this matters: a click is a new gesture, so it ends a closing press's repeats ("Any other fresh key press or a
/// click ends it"), and a layer that a click closes was not closed by a key, so the key pressed before the click must
/// not be taken as the closing press.
///
/// After Escape closes a layer, a click on the terminal lets the next Escape reach it. When a click closes a
/// question after a key press, a held repeat of that key reaches the terminal too.
#[gpui::test]
fn a_click_ends_a_closing_press_and_a_layer_a_click_closes_swallows_nothing(
    cx: &mut TestAppContext,
) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    close_question_with(cx, "escape");
    assert!(focused(cx, &terminal));
    keys(cx, "escape");
    assert!(typed.borrow().is_empty(), "the Escape guard is active");
    click(cx, "terminal");
    keys(cx, "escape");
    assert_eq!(
        *typed.borrow(),
        ["escape"],
        "the Escape after the click reached the terminal"
    );

    let layer = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        prompt::ask(question("alpha"), None, &mark, |_, _, _| {}, window, cx)
    });
    settle(cx);
    let layer = layer.expect("the premise: the question opened");
    keys(cx, "x");
    click(cx, "prompt-cancel");
    assert!(
        !is_open(cx, layer) && focused(cx, &terminal),
        "the premise: the click closed the question and focus went back to the terminal"
    );
    held(cx, "x");
    assert_eq!(*typed.borrow(), ["escape", "x held"]);
}

/// Why this matters: a layer that closes on its own (a reply, its subject going) is taken as closed by the last key
/// press, because GPUI says nothing about when a key's handling ends. For an ordinary key like X, only a repeat
/// of the held key is suppressed.
///
/// Specified: a key pressed in a dialog over the terminal, then the dialog closed by its opener's code 501 ms later; a
/// held repeat of that key does not reach the terminal, and a fresh press of it does.
#[gpui::test]
fn a_layer_closed_without_a_key_swallows_only_a_key_still_held(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    let only = handle(cx);
    let (layer, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    keys(cx, "x");
    advance(cx, Duration::from_millis(501));
    cx.update(|window, cx| layers::close(layer, window, cx));
    settle(cx);
    assert!(
        focused(cx, &terminal),
        "the premise: closing the dialog returned focus to the terminal"
    );

    held(cx, "x");
    assert!(
        typed.borrow().is_empty(),
        "a key still held from the last press did not reach the terminal"
    );
    keys(cx, "x");
    assert_eq!(
        *typed.borrow(),
        ["x"],
        "a fresh press after the window reached the terminal"
    );
}

/// Why this matters: the key capture's handler runs inside the keystroke interceptor, before GPUI matches any binding
/// (a physical-key row's action, by contrast, is queued and runs once the key's handling is over). A layer the handler
/// closes must be taken as closed by the press being handled, not the one before it, or its repeats would leak into
/// whatever focus went back to.
///
/// Specified: with a dialog open over the terminal and a capture armed that closes the dialog on X, X closes it; a held
/// repeat of X is swallowed. A fresh X goes through.
#[gpui::test]
fn a_layer_the_key_capture_closes_is_taken_as_closed_by_that_press(cx: &mut TestAppContext) {
    let (cx, terminal, typed) = open_recording_terminal(cx);
    let only = handle(cx);
    let (layer, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    let armed = cx.update(move |_, cx| {
        crate::actions::arm_key_capture(
            move |down, window, cx| {
                if down.keystroke.key != "x" {
                    return crate::actions::Captured::Cancel;
                }
                crate::actions::disarm_key_capture(cx);
                layers::close(layer, window, cx);
                crate::actions::Captured::Consumed
            },
            |_| {},
            cx,
        )
    });
    assert!(armed, "the premise: the capture armed");

    keys(cx, "x");
    assert!(
        !is_open(cx, layer) && focused(cx, &terminal),
        "the premise: the capture closed the dialog and focus went back to the terminal"
    );
    held(cx, "x");
    keys(cx, "x");
    assert_eq!(*typed.borrow(), ["x"]);
}

// ---- A key held since before focus moved -----------------------------------------------------------------------------

/// Move focus to `target` as an action of the app's does, after the user's latest input.
fn move_focus(cx: &mut VisualTestContext, target: &FocusHandle) {
    let target = target.clone();
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        focus::focus_in_layer(&target, &mark, window, cx);
    });
    settle(cx);
    redraw(cx);
}

/// Why this matters: a held key's repeats were aimed at what the user pressed. If focus moves to a text field while the
/// key is down, a letter would type there and Backspace would eat what the user had written, one repeat at a time
/// (R-TJPYT: "A held key counts only where it was first pressed"). Letting go must be all it takes: a press after that
/// is ordinary input at once, and so are its own repeats, or a user could not hold Backspace in the field.
///
/// Specified: in a dialog with a button and a text field reading `ab`, a letter, Backspace, Space, Enter and Delete
/// each pressed on the button do nothing to the field when focus then moves to it and the key repeats. With no time
/// passing, a fresh press of Backspace or the letter edits the field, and so does a repeat of that press.
#[gpui::test]
fn a_key_held_from_elsewhere_never_edits_a_text_field(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let pressed = handle(cx);
    let (_, _, field) = open_placed_dialog(
        cx,
        vec![
            ("pressed", 0., PlacedKind::Button(pressed.clone())),
            ("field", 100., PlacedKind::Field),
        ],
        &pressed,
    );
    let state = field.borrow().clone().expect("the field was drawn");
    let target = cx.update(|_, cx| state.focus_handle(cx));
    let text = |cx: &mut VisualTestContext| cx.update(|_, cx| state.text(cx).to_string());
    click(cx, "field");
    keys(cx, "a b");
    assert_eq!(text(cx), "ab", "the premise: the field takes typing");

    for key in ["x", "backspace", "space", "enter", "delete"] {
        keys(cx, "left");
        move_focus(cx, &pressed);
        assert!(focused(cx, &pressed), "the premise: the button has focus");
        keys(cx, key);
        move_focus(cx, &target);
        assert!(
            focused(cx, &target),
            "the premise: focus moved to the field"
        );
        assert!(!held(cx, key), "held {key} goes no further");
        assert!(!held(cx, key), "nor does its next repeat");
        assert_eq!(text(cx), "ab", "held {key} edited nothing");
        keys(cx, "end");
    }

    keys(cx, "x");
    assert_eq!(text(cx), "abx", "a fresh letter types");
    assert!(held(cx, "x"), "and its repeat goes on to type");
    keys(cx, "backspace");
    held(cx, "backspace");
    assert_eq!(text(cx), "a", "a fresh Backspace and its repeats delete");
}

/// Why this matters: on macOS an input method takes the keys of a composition, so Farhelm never sees them go down. The
/// held-key guard (R-TJPYT) compares focus with where the last key was pressed. If it still went by a key pressed
/// before focus moved, a user who holds Backspace to clear a composition and the text before it would see the deleting
/// stop halfway.
///
/// Specified: Enter is pressed on a button, focus moves to a text field reading `ab`, and an input method takes a held
/// repeat of Backspace there. The repeats that follow delete from the field.
#[gpui::test]
fn backspace_held_through_a_composition_goes_on_deleting(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let pressed = handle(cx);
    let (_, _, field) = open_placed_dialog(
        cx,
        vec![
            ("pressed", 0., PlacedKind::Button(pressed.clone())),
            ("field", 100., PlacedKind::Field),
        ],
        &pressed,
    );
    let state = field.borrow().clone().expect("the field was drawn");
    let target = cx.update(|_, cx| state.focus_handle(cx));
    let text = |cx: &mut VisualTestContext| cx.update(|_, cx| state.text(cx).to_string());
    click(cx, "field");
    keys(cx, "a b");
    move_focus(cx, &pressed);
    keys(cx, "enter");
    move_focus(cx, &target);
    assert!(
        focused(cx, &target),
        "the premise: focus moved to the field"
    );
    held(cx, "backspace");
    assert_eq!(text(cx), "ab", "the premise: the guard is up");

    cx.simulate_event(gpui::ImeConsumedKeyEvent { is_held: true });
    held(cx, "backspace");
    assert_eq!(text(cx), "a", "the first repeat after the input method's");
    held(cx, "backspace");
    assert_eq!(text(cx), "", "and the next");
}

/// Why this matters: a click is a new gesture and says where the user wants to type. Someone who clicks into a field
/// with a key still down gets that key there, as in any other app, and a guard that outlived the click would drop input
/// aimed at exactly what has focus.
///
/// Specified: with a letter pressed on a dialog's button and held, the user clicks a text field, and the letter's
/// repeat goes on to be typed there.
#[gpui::test]
fn a_click_lets_a_held_key_act_where_it_landed(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let pressed = handle(cx);
    let (_, _, field) = open_placed_dialog(
        cx,
        vec![
            ("pressed", 0., PlacedKind::Button(pressed.clone())),
            ("field", 100., PlacedKind::Field),
        ],
        &pressed,
    );
    let state = field.borrow().clone().expect("the field was drawn");
    let target = cx.update(|_, cx| state.focus_handle(cx));
    keys(cx, "x");
    click(cx, "field");
    assert!(focused(cx, &target), "the premise: the click took focus");
    assert!(held(cx, "x"), "the repeat goes on to type there");
}

/// Why this matters: Tab and the arrows are held to go on past several controls, and each repeat arrives where the one
/// before it moved focus to. The guard for a key held since before focus moved would stop them after one step if it did
/// not know them (R-W4PPP, R-TJPYT).
///
/// Specified: in a dialog of a button, a text field and two more buttons, Tab pressed on the first and held walks one
/// control per repeat, through the field; Shift+Tab held walks back the same way. In a menu of four items, Down
/// pressed on the first and held walks one item per repeat, and Up held walks back.
#[gpui::test]
fn held_tab_and_arrows_walk_on_through_controls(cx: &mut TestAppContext) {
    let anchor: Rc<RefCell<Option<Anchor>>> = Rc::default();
    let drawn = anchor.clone();
    let cx = open(cx, move |window, cx| {
        anchor_element("opener", &drawn, window, cx).into_any_element()
    });
    let anchor = anchor.borrow().clone().expect("the anchor was drawn");
    let buttons = [handle(cx), handle(cx), handle(cx)];
    let (_, _, field) = open_placed_dialog(
        cx,
        vec![
            ("one", 0., PlacedKind::Button(buttons[0].clone())),
            ("two", 100., PlacedKind::Field),
            ("three", 200., PlacedKind::Button(buttons[1].clone())),
            ("four", 300., PlacedKind::Button(buttons[2].clone())),
        ],
        &buttons[0],
    );
    let state = field.borrow().clone().expect("the field was drawn");
    let walk = [
        buttons[0].clone(),
        cx.update(|_, cx| state.focus_handle(cx)),
        buttons[1].clone(),
        buttons[2].clone(),
    ];
    assert!(focused(cx, &walk[0]), "the premise: focus starts on one");
    keys(cx, "tab");
    held(cx, "tab");
    held(cx, "tab");
    assert!(focused(cx, &walk[3]), "held Tab walked to the last control");
    keys(cx, "shift-tab");
    held(cx, "shift-tab");
    held(cx, "shift-tab");
    assert!(focused(cx, &walk[0]), "held Shift+Tab walked back");

    let items = [handle(cx), handle(cx), handle(cx), handle(cx)];
    open_menu(
        cx,
        anchor,
        ["first", "second", "third", "fourth"]
            .into_iter()
            .zip(items.clone())
            .collect(),
    );
    assert!(
        focused(cx, &items[0]),
        "the premise: the menu starts on first"
    );
    keys(cx, "down");
    held(cx, "down");
    held(cx, "down");
    assert!(focused(cx, &items[3]), "held Down walked to the last item");
    keys(cx, "up");
    held(cx, "up");
    assert!(focused(cx, &items[1]), "held Up walked back");
}

// ---- Home and End in menus -----------------------------------------------------------------------------------------

/// A menu with a submenu trigger between its first and last stops. The first and last rows carry focus handles
/// but don't participate in keyboard navigation, as with unavailable dropdown options.
struct ScrollingMenu {
    trigger: FocusHandle,
    scroll: ScrollHandle,
}

impl Render for ScrollingMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::assets::Icon;
        use crate::components::{MenuItem, submenu};

        let item = |id: &'static str| {
            MenuItem::new(
                id,
                Icon::Pin,
                id,
                HoverHelp::tooltip(id),
                gpui::Role::MenuItem,
            )
        };
        let trigger = submenu(
            "trigger".into(),
            item("trigger"),
            &self.trigger,
            move |_| {
                vec![
                    item("child-first"),
                    item("child-middle"),
                    item("child-last"),
                ]
            },
            window,
            cx,
        );
        let menu = layers::panel(cx)
            .id("scrolling-menu")
            .debug_selector(|| "scrolling-menu".into())
            .w(px(200.))
            .h(px(160.))
            .overflow_y_scroll()
            .child(
                item("before")
                    .disabled(true)
                    .focus(&cx.focus_handle().tab_stop(false)),
            )
            .child(item("first"))
            .child(trigger)
            .child(div().flex_none().h(px(200.)))
            .child(item("last"))
            .child(
                item("after")
                    .disabled(true)
                    .focus(&cx.focus_handle().tab_stop(false)),
            );
        focus::scroll_region(menu, &self.scroll)
    }
}

/// Start with both the trigger and the first stop in view. Moving between them leaves the submenu anchor drawn.
fn open_scrolling_menu(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let (cx, _, _, anchor) = open_menu_over_terminal(cx);
    let trigger = handle(cx);
    cx.update(|window, cx| {
        let view = cx.new(|_| ScrollingMenu {
            trigger: trigger.clone(),
            scroll: ScrollHandle::new(),
        });
        let menu = layers::Popover::menu(view, cx.focus_handle(), anchor, trigger.clone());
        layers::open_popover(menu, &Mark::take(cx), window, cx).expect("menu opened");
    });
    settle(cx);
    assert!(focused(cx, &trigger));
    assert!(shows_whole(cx, "trigger", "scrolling-menu"));
    assert!(shows_whole(cx, "first", "scrolling-menu"));
    cx
}

/// Both jumps have to cross an offscreen gap. Checking the drawn rows catches a focus change that leaves
/// the user looking at the old end of the list.
#[gpui::test]
fn menu_home_and_end_skip_non_stops_and_reveal_the_destination(cx: &mut TestAppContext) {
    let cx = open_scrolling_menu(cx);
    assert!(!shows_whole(cx, "last", "scrolling-menu"));
    keys(cx, "end");
    assert_eq!(focused_id(cx).as_deref(), Some("last"));
    assert!(shows_whole(cx, "last", "scrolling-menu"));
    assert!(!shows_whole(cx, "first", "scrolling-menu"));
    keys(cx, "home");
    assert_eq!(focused_id(cx).as_deref(), Some("first"));
    assert!(shows_whole(cx, "first", "scrolling-menu"));
}

/// A visible child can still be a preview. Home in the parent must dismiss it even when its anchor stays
/// visible. Once Right gives the child focus, both jumps must stay in the child.
#[gpui::test]
fn menu_home_and_end_follow_submenu_focus(cx: &mut TestAppContext) {
    let cx = open_scrolling_menu(cx);
    assert!(cx.debug_bounds("child-first").is_none());
    let trigger = center(cx, "trigger");
    cx.simulate_mouse_move(trigger, None, Modifiers::none());
    settle(cx);
    assert!(cx.debug_bounds("child-first").is_some());
    assert_eq!(focused_id(cx).as_deref(), Some("trigger"));
    keys(cx, "home");
    assert_eq!(focused_id(cx).as_deref(), Some("first"));
    assert!(shows_whole(cx, "trigger", "scrolling-menu"));
    assert!(cx.debug_bounds("child-first").is_none());

    keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("trigger"));
    keys(cx, "right");
    assert_eq!(focused_id(cx).as_deref(), Some("child-first"));
    keys(cx, "end");
    assert_eq!(focused_id(cx).as_deref(), Some("child-last"));
    keys(cx, "home");
    assert_eq!(focused_id(cx).as_deref(), Some("child-first"));
}

// ---- Scrolling the focused control into view -------------------------------------------------------------------------

/// A dialog frame drawn on the page, as the component tests draw one, with `body` as its body and no answers. In a
/// window 400 pixels tall the frame keeps to 352, so a body much taller than that scrolls inside "tall-body".
fn tall_dialog(body: impl IntoElement) -> AnyElement {
    DialogFrame::new("tall", "A tall dialog", body, Vec::new()).into_any_element()
}

/// Whether the element drawn under `selector` lies wholly inside the element drawn under `region`, as last drawn.
fn shows_whole(cx: &mut VisualTestContext, selector: &'static str, region: &'static str) -> bool {
    let (inner, outer) = (bounds(cx, selector), bounds(cx, region));
    inner.top() >= outer.top() && inner.bottom() <= outer.bottom()
}

/// How far the element drawn under `selector` sits inside the edge of the element drawn under `region`: `top` from its
/// top edge, otherwise from its bottom edge. A reveal by the least distance leaves the control within a few pixels of
/// the edge (about the reveal margin, which the coordinator measures from inside the control's border).
fn gap_to_edge(
    cx: &mut VisualTestContext,
    selector: &'static str,
    region: &'static str,
    top: bool,
) -> f32 {
    let (inner, outer) = (bounds(cx, selector), bounds(cx, region));
    f32::from(if top {
        inner.top() - outer.top()
    } else {
        outer.bottom() - inner.bottom()
    })
}

/// Whether a gap from [`gap_to_edge`] is what a least-distance reveal leaves: the control inside the edge by four pixels
/// at most, a little more than the reveal margin.
fn at_edge(gap: f32) -> bool {
    (0. ..=4.).contains(&gap)
}

/// Tab onto controls below the fold of a dialog's body scrolls each into view, ending on a text field, and Shift+Tab
/// back scrolls up again. Without this, keyboard focus goes where the user cannot see it, and R-W4PPP
/// holds only for a user who also scrolls with the pointer. Going back up onto a control above
/// the view that is not the body's first, the body scrolls by the least distance: the control lands at the top edge,
/// not at the bottom, where an algorithm that always aligns one way would put it. The field is a GPUI Kit input, which
/// tracks its own focus and only records its position, so this also covers that path.
#[gpui::test]
fn tab_to_a_field_below_the_fold_scrolls_it_into_view_and_shift_tab_scrolls_back(
    cx: &mut TestAppContext,
) {
    let stops = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let field: FieldState = Rc::default();
    let (drawn, drawn_field) = (stops.clone(), field.clone());
    let cx = open(cx, move |window, cx| {
        let Some((top, middle)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let state = drawn_field
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new(window, cx))
            .clone();
        let help = HoverHelp::tooltip("A test field");
        tall_dialog(
            div()
                .child(button("top", &top))
                .child(div().h(px(600.)))
                .child(button("middle", &middle))
                .child(div().h(px(600.)))
                .child(
                    div()
                        .debug_selector(|| "field".into())
                        .w(px(200.))
                        .child(TextInput::new("field-input", &state, "Field", help)),
                ),
        )
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    let (top, middle) = (handle(cx), handle(cx));
    let field_focused = move |cx: &mut VisualTestContext| {
        let state = field.borrow().clone();
        cx.update(|window, cx| state.is_some_and(|state| state.focus_handle(cx).is_focused(window)))
    };
    stops.replace(Some((top.clone(), middle.clone())));
    redraw(cx);
    assert!(
        shows_whole(cx, "top", "tall-body")
            && bounds(cx, "middle").top() >= bounds(cx, "tall-body").bottom(),
        "the premise: the top control shows and the next one is below the fold"
    );

    keys(cx, "tab tab");
    assert!(
        focused(cx, &middle),
        "the premise: Tab reached the middle control"
    );
    assert!(
        shows_whole(cx, "middle", "tall-body"),
        "the body scrolled it into view"
    );
    keys(cx, "tab");
    assert!(field_focused(cx), "the premise: Tab reached the field");
    assert!(
        shows_whole(cx, "field", "tall-body"),
        "the body scrolled the whole field into view"
    );
    assert!(
        bounds(cx, "middle").bottom() <= bounds(cx, "tall-body").top(),
        "the premise of going back: the middle control is above the view"
    );

    keys(cx, "shift-tab");
    assert!(
        focused(cx, &middle),
        "the premise: Shift+Tab went back to the middle control"
    );
    let gap = gap_to_edge(cx, "middle", "tall-body", true);
    assert!(
        at_edge(gap),
        "the body scrolled up by the least distance: {gap} below the top edge"
    );
    keys(cx, "shift-tab");
    assert!(
        focused(cx, &top),
        "the premise: Shift+Tab went back to the top control"
    );
    assert!(
        shows_whole(cx, "top", "tall-body"),
        "the body scrolled back to show it"
    );
}

/// Focus moving down onto a control below the view scrolls it by the least distance, to the bottom edge, and focus
/// moving onto a control that already shows whole scrolls nothing, as in a browser. The body jumping on every Tab, to
/// put each control at one edge, would lose the user's place. The second half runs with the body already scrolled
/// partway, where a scroll in either direction could show.
#[gpui::test]
fn tab_scrolls_the_least_distance_and_not_at_all_for_a_control_already_in_view(
    cx: &mut TestAppContext,
) {
    let stops = Rc::new(RefCell::new(
        None::<(FocusHandle, FocusHandle, FocusHandle)>,
    ));
    let drawn = stops.clone();
    let cx = open(cx, move |_, _| {
        let Some((top, first, second)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        tall_dialog(
            div()
                .child(button("top", &top))
                .child(div().h(px(600.)))
                .child(button("first", &first))
                .child(button("second", &second))
                .child(div().h(px(600.))),
        )
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    let (top, first, second) = (handle(cx), handle(cx), handle(cx));
    stops.replace(Some((top.clone(), first.clone(), second.clone())));
    redraw(cx);
    keys(cx, "tab");
    assert!(
        focused(cx, &top),
        "the premise: the first Tab reaches the top control"
    );
    assert!(
        bounds(cx, "first").top() >= bounds(cx, "tall-body").bottom(),
        "the premise: the next control is below the fold"
    );

    keys(cx, "tab");
    assert!(
        focused(cx, &first),
        "the premise: Tab reached the first control below"
    );
    let gap = gap_to_edge(cx, "first", "tall-body", false);
    assert!(
        at_edge(gap),
        "the body scrolled down by the least distance: {gap} above the bottom edge"
    );
    keys(cx, "tab");
    assert!(
        focused(cx, &second),
        "the premise: Tab reached the control right under it"
    );
    let before = bounds(cx, "first");
    assert!(
        shows_whole(cx, "first", "tall-body") && before.top() > bounds(cx, "tall-body").top(),
        "the premise: the body is scrolled partway and the first control shows whole, below the top edge"
    );

    keys(cx, "shift-tab");
    assert!(
        focused(cx, &first),
        "the premise: Shift+Tab went back to it"
    );
    assert_eq!(bounds(cx, "first"), before, "the body did not scroll");
}

/// In a window so short that the dialog's whole card scrolls (the frame's mode for when even the title and answers do
/// not fit), the body sits at its floor and partly outside the card's visible box. Tab onto a control below the body's
/// fold must scroll both: the body to the control, then the card to the body's part that holds it. Scrolling only the
/// nearest region leaves the control cut off by the card.
///
/// Then two of the app's focus moves before a frame: the first, to the answer below the card's fold, scrolls the card,
/// which moves the body with it; the second, back to the body's control, must measure the body's box where the card's
/// scroll put it. Measured where the frame on screen drew it, the body would look misplaced by the card's scroll and
/// scroll the control out of its own view.
#[gpui::test]
fn tab_in_a_dialog_whose_card_scrolls_scrolls_body_and_card_until_the_control_shows(
    cx: &mut TestAppContext,
) {
    let stops = Rc::new(RefCell::new(
        None::<(FocusHandle, FocusHandle, FocusHandle)>,
    ));
    let drawn = stops.clone();
    let cx = open(cx, move |_, _| {
        let Some((top, deep, answer)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let body = div()
            .child(button("top", &top))
            .child(div().h(px(300.)))
            .child(button("deep", &deep));
        let answers = vec![button("answer", &answer)];
        DialogFrame::new("short", "A dialog in a very short window", body, answers)
            .summary("with a summary line under the title")
            .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(160.)));
    let (top, deep, answer) = (handle(cx), handle(cx), handle(cx));
    stops.replace(Some((top.clone(), deep.clone(), answer.clone())));
    redraw(cx);
    assert!(
        bounds(cx, "short-body").bottom() > bounds(cx, "short").bottom()
            && !shows_whole(cx, "deep", "short-body"),
        "the premise: the card scrolls, the body reaches below its visible box, and the control is below the body's fold"
    );

    keys(cx, "tab");
    assert!(
        focused(cx, &top),
        "the premise: the first Tab reaches the top control"
    );
    keys(cx, "tab");
    assert!(
        focused(cx, &deep),
        "the premise: Tab reached the control below the fold"
    );
    assert!(
        shows_whole(cx, "deep", "short-body"),
        "the body scrolled the control into its view"
    );
    assert!(
        shows_whole(cx, "deep", "short"),
        "the card scrolled so the control shows in the window too"
    );

    assert!(
        !shows_whole(cx, "answer", "short"),
        "the premise of the second half: the answer is below the card's fold, so moving to it scrolls the card"
    );
    let now = cx.update(|_, cx| Mark::take(cx));
    let (to_answer, to_deep) = (answer.clone(), deep.clone());
    cx.update(move |window, cx| {
        focus::focus_control(&to_answer, &now, window, cx);
        focus::focus_control(&to_deep, &now, window, cx);
    });
    settle(cx);
    assert!(
        focused(cx, &deep),
        "the premise: the second move took focus back to the control"
    );
    assert!(
        shows_whole(cx, "deep", "short-body") && shows_whole(cx, "deep", "short"),
        "the control still shows whole in the body and the card"
    );
}

/// A line in a control taller than either viewport must reach both bottom edges without taking focus. Revealing the
/// whole control would leave the line hidden. A second request before the next frame must count both scrolls already
/// made, and once the line shows, the request must stop causing frames.
#[gpui::test]
fn reveal_bounds_scrolls_only_for_the_requested_part_of_a_drawn_control(cx: &mut TestAppContext) {
    let target = Rc::new(RefCell::new(None::<FocusHandle>));
    let draws = Rc::new(Cell::new(0));
    let (drawn, renders) = (target.clone(), draws.clone());
    let (inner, outer) = (ScrollHandle::new(), ScrollHandle::new());
    let cx = open(cx, move |_, _| {
        renders.set(renders.get() + 1);
        // Keep the geometry when the control goes away, so a stale reveal would still have room to scroll.
        let mut field = div()
            .h(px(400.))
            .child(div().h(px(200.)))
            .child(div().debug_selector(|| "line".into()).h(px(20.)));
        if let Some(handle) = drawn.borrow().as_ref() {
            field = focus::track(field, handle, OnPress::Focus);
        }
        let region = |id: &'static str, height| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .w(px(200.))
                .h(px(height))
                .overflow_y_scroll()
        };
        let body = focus::scroll_region(region("body", 120.).child(field), &inner);
        // Leave room below the body. A card that scrolls first would use it to overshoot the line.
        let card = region("card", 80.).child(body).child(div().h(px(200.)));
        focus::scroll_region(card, &outer).into_any_element()
    });
    let field = handle(cx);
    target.replace(Some(field.clone()));
    redraw(cx);
    let line = bounds(cx, "line");
    let before = cx.update(|window, cx| window.focused(cx));
    assert!(before.is_some() && !focused(cx, &field));
    assert!(line.top() > bounds(cx, "body").bottom());
    assert!(bounds(cx, "body").bottom() > bounds(cx, "card").bottom());
    cx.update(|window, cx| {
        focus::reveal_bounds(&field, line, window, cx);
        focus::reveal_bounds(&field, line, window, cx);
    });
    settle(cx);
    for view in ["body", "card"] {
        assert_eq!(
            bounds(cx, view).bottom() - bounds(cx, "line").bottom(),
            focus::REVEAL_MARGIN
        );
    }
    assert_eq!(cx.update(|window, cx| window.focused(cx)), before);

    let visible = bounds(cx, "line");
    let count = draws.get();
    cx.update(|window, cx| focus::reveal_bounds(&field, visible, window, cx));
    settle(cx);
    assert_eq!(draws.get(), count, "a visible line needs no frame");

    // Reuse the offscreen coordinates to catch a request left over from the frame that drew the field.
    target.take();
    redraw(cx);
    assert_eq!(bounds(cx, "line"), visible);
    let count = draws.get();
    cx.update(|window, cx| focus::reveal_bounds(&field, line, window, cx));
    settle(cx);
    assert_eq!(draws.get(), count, "an undrawn control needs no frame");
    assert_eq!(bounds(cx, "line"), visible);
}

/// A pointer press that focuses a partly hidden control leaves the scroll where it is: browsers do the same, and
/// scrolling would move the very control under the pointer while the user clicks it. A focus move the app then makes
/// onto that control, which already holds focus, does scroll it into view, in a frame of its own: GPUI draws nothing
/// for a focus move onto the control that holds focus, so the scroll has to ask for that frame. The region is a plain
/// page region opted in through `scroll_region`, as the sidebar's host list is.
#[gpui::test]
fn a_press_leaves_a_partly_hidden_control_where_it_is_and_the_apps_focus_move_reveals_it(
    cx: &mut TestAppContext,
) {
    let scroll = ScrollHandle::new();
    let stops = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let (drawn, region) = (stops.clone(), scroll.clone());
    let cx = open(cx, move |_, _| {
        let Some((first, partial)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        // 100 pixels tall, with "partial" 80 pixels down: the region's bottom edge cuts through it.
        let content = div()
            .id("region")
            .debug_selector(|| "region".into())
            .w(px(200.))
            .h(px(100.))
            .overflow_y_scroll()
            .child(div().h(px(80.)).child(button("first", &first)))
            .child(button("partial", &partial))
            .child(div().h(px(300.)));
        focus::scroll_region(content, &region).into_any_element()
    });
    let (first, partial) = (handle(cx), handle(cx));
    stops.replace(Some((first, partial.clone())));
    redraw(cx);
    let (before, view) = (bounds(cx, "partial"), bounds(cx, "region"));
    assert!(
        before.top() < view.bottom() - px(10.) && before.bottom() > view.bottom(),
        "the premise: the region's edge cuts through the control: {before:?} in {view:?}"
    );

    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    cx.simulate_click(
        point(before.center().x, before.top() + px(5.)),
        Modifiers::none(),
    );
    check(cx);
    assert!(
        focused(cx, &partial),
        "the premise: the click focused the control"
    );
    assert_eq!(bounds(cx, "partial"), before, "the press scrolled nothing");

    let now = cx.update(|_, cx| Mark::take(cx));
    let target = partial.clone();
    cx.update(move |window, cx| focus::focus_control(&target, &now, window, cx));
    settle(cx);
    assert!(
        focused(cx, &partial),
        "the premise: focus stayed on the control"
    );
    assert!(
        shows_whole(cx, "partial", "region"),
        "the app's focus move scrolled the whole control into view"
    );
}

/// Two focus moves made before a frame is drawn measure the second control where it is, not where the frame on screen
/// shows it. A reveal scrolls without drawing, so after the first move scrolled the region down, the control at its top
/// is drawn as in view but no longer is; measuring it there would leave focus out of sight. Key presses handled back to
/// back during a slow frame do this in the app.
#[gpui::test]
fn a_second_focus_move_before_a_frame_measures_the_scroll_the_first_made(cx: &mut TestAppContext) {
    let scroll = ScrollHandle::new();
    let stops = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let (drawn, region) = (stops.clone(), scroll.clone());
    let cx = open(cx, move |_, _| {
        let Some((first, far)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let content = div()
            .id("region")
            .debug_selector(|| "region".into())
            .w(px(200.))
            .h(px(100.))
            .overflow_y_scroll()
            .child(button("first", &first))
            .child(div().h(px(300.)))
            .child(button("far", &far));
        focus::scroll_region(content, &region).into_any_element()
    });
    let (first, far) = (handle(cx), handle(cx));
    stops.replace(Some((first.clone(), far.clone())));
    redraw(cx);
    assert!(
        shows_whole(cx, "first", "region")
            && bounds(cx, "far").top() >= bounds(cx, "region").bottom(),
        "the premise: the first control shows and the far one is below the fold"
    );

    let now = cx.update(|_, cx| Mark::take(cx));
    let (to_far, to_first) = (far.clone(), first.clone());
    cx.update(move |window, cx| {
        focus::focus_control(&to_far, &now, window, cx);
        focus::focus_control(&to_first, &now, window, cx);
    });
    settle(cx);
    assert!(
        focused(cx, &first),
        "the premise: the second move took focus back to the first control"
    );
    assert!(
        shows_whole(cx, "first", "region"),
        "the region scrolled back up: the second move saw the first one's scroll"
    );
}

/// A dialog's content for the [`focus::focus_in_layer`] tests: a tall body that starts on `start`, at its top, with
/// `near` beside it and `target` far below the fold. `near` is drawn while `near_shown` holds and `target` while
/// `target_shown` does; neither cell notifies, so a test changes one and then redraws, which makes that frame the
/// first (or the last) to draw the control.
struct LayerContent {
    start: FocusHandle,
    near: FocusHandle,
    target: FocusHandle,
    near_shown: Rc<Cell<bool>>,
    target_shown: Rc<Cell<bool>>,
}

impl Render for LayerContent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tall_dialog(
            div()
                .child(button("start", &self.start))
                .children(self.near_shown.get().then(|| button("near", &self.near)))
                .child(div().h(px(600.)))
                .children(
                    self.target_shown
                        .get()
                        .then(|| button("target", &self.target)),
                ),
        )
    }
}

/// An open [`LayerContent`] dialog: its layer, its controls' handles, the page button behind it, the cells that show
/// `near` and `target`, and the slot the page draws its button from (empty, the page draws no button).
struct LayerDialog {
    id: layers::LayerId,
    start: FocusHandle,
    near: FocusHandle,
    target: FocusHandle,
    page: FocusHandle,
    near_shown: Rc<Cell<bool>>,
    target_shown: Rc<Cell<bool>>,
    page_slot: Rc<RefCell<Option<FocusHandle>>>,
}

/// Open a [`LayerContent`] dialog on a 400-pixel page holding a "page" button, starting on `start`, and check that
/// `target` is drawn below the body's fold. Returns the dialog, `start`, `target` and the page button.
fn open_layer_dialog(
    cx: &mut TestAppContext,
) -> (
    &mut VisualTestContext,
    layers::LayerId,
    FocusHandle,
    FocusHandle,
    FocusHandle,
) {
    let (cx, dialog) = open_layer_dialog_with(cx, true);
    assert!(
        bounds(cx, "target").top() >= bounds(cx, "tall-body").bottom(),
        "the premise: the target is drawn below the body's fold"
    );
    (cx, dialog.id, dialog.start, dialog.target, dialog.page)
}

/// [`open_layer_dialog`] with `target` drawn only if `target_shown`; `near` is drawn. Checks that the dialog holds
/// focus on its start and that `target` is drawn exactly when asked.
fn open_layer_dialog_with(
    cx: &mut TestAppContext,
    target_shown: bool,
) -> (&mut VisualTestContext, LayerDialog) {
    let page = Rc::new(RefCell::new(None::<FocusHandle>));
    let drawn = page.clone();
    let cx = open(cx, move |_, _| {
        div()
            .children(drawn.borrow().clone().map(|focus| button("page", &focus)))
            .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    let (start, near, target, container, on_page) =
        (handle(cx), handle(cx), handle(cx), handle(cx), handle(cx));
    page.replace(Some(on_page.clone()));
    redraw(cx);
    let (near_shown, shown) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(target_shown)));
    let content = LayerContent {
        start: start.clone(),
        near: near.clone(),
        target: target.clone(),
        near_shown: near_shown.clone(),
        target_shown: shown.clone(),
    };
    let first = start.clone();
    let opened = cx.update(move |window, cx| {
        let view = cx.new(|_| content);
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container,
                start: first,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    settle(cx);
    let Some(id) = opened else {
        panic!("the dialog did not open");
    };
    assert!(
        focused(cx, &start) && cx.debug_bounds("target").is_some() == target_shown,
        "the premise: the dialog holds focus on its start, and the target is drawn only if asked"
    );
    (
        cx,
        LayerDialog {
            id,
            start,
            near,
            target,
            page: on_page,
            near_shown,
            target_shown: shown,
            page_slot: page,
        },
    )
}

/// Move focus to `target` with [`focus::focus_in_layer`] for `mark`, then settle.
fn move_in_layer(cx: &mut VisualTestContext, target: &FocusHandle, mark: Mark) {
    let target = target.clone();
    cx.update(move |window, cx| focus::focus_in_layer(&target, &mark, window, cx));
    settle(cx);
}

/// A result that arrives later moves focus to a control already drawn in the open dialog, and scrolls it into view:
/// Settings opening agent trust from a trust hint, then moving focus to the agent's switch once its read answers
/// (R-7GS15: "trust hints open the agent's page at its trust switch"). [`focus::focus_control`] does
/// nothing while a dialog is open, so this is the call for it.
#[gpui::test]
fn focus_in_layer_moves_focus_inside_the_dialog_and_scrolls_the_control_into_view(
    cx: &mut TestAppContext,
) {
    let (cx, _, _, target, _) = open_layer_dialog(cx);
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &target, mark);
    assert!(focused(cx, &target), "focus moved to the control");
    assert!(
        shows_whole(cx, "target", "tall-body"),
        "the body scrolled the whole control into view"
    );
}

/// A pinned error can shrink the viewport around a drawn field. Wait for the new bounds before
/// scrolling to it, and respect a click between the request and the redraw even if focus stayed put.
#[gpui::test]
fn a_drawn_control_can_wait_for_fresh_bounds(cx: &mut TestAppContext) {
    let (cx, _, start, target, _) = open_layer_dialog(cx);
    let header = bounds(cx, "tall");
    let empty = point(header.center().x, header.top() + px(10.));
    for interrupt in [true, false] {
        cx.update(|window, cx| {
            let mark = Mark::take(cx);
            focus::focus_in_layer(focus::LayerTarget::AfterLayout(&target), &mark, window, cx);
            assert!(start.is_focused(window));
            if interrupt {
                click_before_redraw(empty, window, cx);
                assert!(focus::has_moved_on(&mark, cx));
            }
        });
        redraw(cx);
        assert!(focused(cx, if interrupt { &start } else { &target }));
        assert_eq!(shows_whole(cx, "target", "tall-body"), !interrupt);
    }
}

/// Once the user has pressed a key or clicked since the action whose result arrives, the result moves no focus
/// (R-V4P1S: "Once the user has moved on, a later result moves no focus"). Focus staying on the same
/// control does not show the user has not moved on: both the key and the click here leave it where it was.
#[gpui::test]
fn focus_in_layer_does_nothing_after_the_user_moved_on(cx: &mut TestAppContext) {
    let (cx, _, start, target, _) = open_layer_dialog(cx);
    let before = bounds(cx, "target");

    let mark = cx.update(|_, cx| Mark::take(cx));
    keys(cx, "x");
    assert!(
        focused(cx, &start),
        "the premise: the key left focus on the start control"
    );
    move_in_layer(cx, &target, mark);
    assert!(focused(cx, &start), "after a key press, nothing moved");

    let mark = cx.update(|_, cx| Mark::take(cx));
    let header = bounds(cx, "tall");
    cx.simulate_click(
        point(header.center().x, header.top() + px(10.)),
        Modifiers::none(),
    );
    check(cx);
    assert!(
        focused(cx, &start),
        "the premise: the click on the dialog's header left focus on the start control"
    );
    move_in_layer(cx, &target, mark);
    assert!(focused(cx, &start), "after a click, nothing moved");
    assert_eq!(bounds(cx, "target"), before, "and nothing scrolled");
}

/// A later result never takes focus out of where it now is: not into a dialog that another layer now covers, and not
/// out to the page while a dialog is open. Each would pull focus away from what the user is looking at, which
/// [`focus::focus_in_layer`]'s check of the topmost layer prevents. With no dialog open it moves no focus at all, not
/// even to a control drawn on the page: that is [`focus::focus_control`]'s job, which keeps the page's own rules.
#[gpui::test]
fn focus_in_layer_refuses_a_target_outside_the_topmost_dialog(cx: &mut TestAppContext) {
    let (cx, dialog, start, target, page) = open_layer_dialog(cx);

    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &page, mark);
    assert!(
        focused(cx, &start),
        "a control on the page behind the dialog is refused"
    );

    let above = handle(cx);
    let (covering, _, _) = open_dialog(cx, vec![("above", above.clone())], &above);
    assert!(
        focused(cx, &above),
        "the premise: another dialog opened above and holds focus"
    );
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &target, mark);
    assert!(
        focused(cx, &above),
        "a control in the covered dialog is refused"
    );

    cx.update(move |window, cx| {
        layers::close(covering, window, cx);
        layers::close(dialog, window, cx);
    });
    settle(cx);
    assert!(
        !is_open(cx, dialog) && !focused(cx, &page) && cx.debug_bounds("page").is_some(),
        "the premise: both dialogs closed, and the page's control is drawn and does not hold focus"
    );
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &page, mark);
    assert!(
        !focused(cx, &page),
        "with no dialog open, nothing moved, not even to a drawn control on the page"
    );
}

/// A dialog's content in the shape of the launcher's Custom choice: an "other" button, then a "custom" button whose
/// click shows a "flags" control far below the body's fold. The click takes the mark of the user's action (`chosen`),
/// makes the flags appear and calls [`focus::focus_in_layer`] for them right there, in the action, as area code does:
/// the flags are not drawn yet, and the coordinator waits for the frame that draws them. "other" is somewhere else for
/// focus to be when the click on "custom" leaves focus where it was (macOS).
struct CustomContent {
    other: FocusHandle,
    custom: FocusHandle,
    flags: FocusHandle,
    chosen: Rc<Cell<Option<Mark>>>,
}

impl Render for CustomContent {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.chosen.get().is_some();
        let (view, chosen, flags) = (cx.entity(), self.chosen.clone(), self.flags.clone());
        let custom = button("custom", &self.custom).on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            chosen.set(Some(mark));
            view.update(cx, |_, cx| cx.notify());
            focus::focus_in_layer(&flags, &mark, window, cx);
        });
        tall_dialog(
            div()
                .child(button("other", &self.other))
                .child(custom)
                .child(div().h(px(600.)))
                .children(shown.then(|| button("flags", &self.flags))),
        )
    }
}

/// An open [`CustomContent`] dialog: its controls' handles and the cell that receives the click's mark.
struct CustomDialog {
    other: FocusHandle,
    custom: FocusHandle,
    flags: FocusHandle,
    chosen: Rc<Cell<Option<Mark>>>,
}

/// Open a [`CustomContent`] dialog on a 400-pixel page, starting on "custom"; returns the flags control's handle and the
/// cell that receives the click's mark.
fn open_custom_dialog(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, FocusHandle, Rc<Cell<Option<Mark>>>) {
    let (cx, dialog) = open_custom_dialog_on(cx, false);
    (cx, dialog.flags, dialog.chosen)
}

/// [`open_custom_dialog`], starting on "other" when `on_other` and on "custom" otherwise, and checking that the
/// dialog holds focus there with the flags control not drawn.
fn open_custom_dialog_on(
    cx: &mut TestAppContext,
    on_other: bool,
) -> (&mut VisualTestContext, CustomDialog) {
    let cx = open(cx, |_, _| div().into_any_element());
    cx.simulate_resize(size(px(720.), px(400.)));
    settle(cx);
    let (other, custom, flags, container) = (handle(cx), handle(cx), handle(cx), handle(cx));
    let chosen = Rc::new(Cell::new(None));
    let content = CustomContent {
        other: other.clone(),
        custom: custom.clone(),
        flags: flags.clone(),
        chosen: chosen.clone(),
    };
    let start = if on_other {
        other.clone()
    } else {
        custom.clone()
    };
    let opened = cx.update(move |window, cx| {
        let view = cx.new(|_| content);
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container,
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    settle(cx);
    let started = if on_other { &other } else { &custom };
    assert!(
        opened.is_some() && focused(cx, started) && cx.debug_bounds("flags").is_none(),
        "the premise: the dialog opened on its start, and the flags control is not drawn"
    );
    (
        cx,
        CustomDialog {
            other,
            custom,
            flags,
            chosen,
        },
    )
}

/// A user's own action that makes a new control appear and moves focus into it, as choosing Custom in the launcher
/// moves focus into its flags field (R-17G3N: accepting Custom "moves focus to its flags editor"). The target is not
/// drawn while the click is handled, and the owner calls [`focus::focus_in_layer`] from the click all the same: the
/// coordinator moves focus once the frame that draws it is on screen, and the control, below the body's fold, scrolls
/// into view. On macOS a click does not focus the button, so no move that carries focus from the button would do.
#[gpui::test]
fn focus_in_layer_from_the_action_moves_to_a_control_the_action_showed(cx: &mut TestAppContext) {
    let (cx, flags, chosen) = open_custom_dialog(cx);
    click(cx, "custom");
    assert!(
        chosen.get().is_some(),
        "the premise: the click chose Custom"
    );
    assert!(
        focused(cx, &flags),
        "focus moved to the control the click showed"
    );
    assert!(
        shows_whole(cx, "flags", "tall-body"),
        "the body scrolled the whole control into view"
    );
    assert!(
        !shows_whole(cx, "custom", "tall-body"),
        "and the body really scrolled: the clicked button left the view"
    );
}

/// The macOS shape of the Custom choice, and of host settings' Edit: a click leaves the clicked button unfocused, so
/// focus stays on whatever other control of the dialog held it, and the click makes a control appear that focus must
/// move to. Nothing about the button's own focus can carry focus there; only the move the click asks for, which waits
/// for the frame that draws its target.
///
/// Specified: under macOS's click rule, with focus on another control of the dialog and the flags control not drawn,
/// a click on the custom button leaves the button unfocused, and focus then moves to the flags control the click
/// showed, which the body scrolls into view whole.
#[gpui::test]
fn focus_in_layer_from_a_click_that_leaves_its_button_unfocused_moves_to_the_control_it_showed(
    cx: &mut TestAppContext,
) {
    let (cx, dialog) = open_custom_dialog_on(cx, true);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    assert!(
        focused(cx, &dialog.other) && !focused(cx, &dialog.custom),
        "the premise: focus is on another control of the dialog, not the button"
    );
    click(cx, "custom");
    assert!(
        dialog.chosen.get().is_some(),
        "the premise: the click chose Custom"
    );
    assert!(
        !focused(cx, &dialog.custom),
        "the premise: the click left the button unfocused"
    );
    assert!(
        focused(cx, &dialog.flags),
        "focus moved to the control the click showed"
    );
    assert!(
        shows_whole(cx, "flags", "tall-body"),
        "and the body scrolled the whole control into view"
    );
}

/// A move to a control that is not drawn yet must still land once it is drawn, without its caller scheduling a frame
/// of its own: that obligation on every caller is what made area code pick the wrong move or queue `window.defer`
/// from its render. The coordinator waits for the first frame that draws the target inside the layer.
///
/// Specified: with the target not drawn, [`focus::focus_in_layer`] for a mark taken now leaves focus on the start
/// control, and so does a frame that draws the dialog without the target; the first frame that draws the target moves
/// focus to it and scrolls the body to show it whole.
#[gpui::test]
fn focus_in_layer_waits_for_the_frame_that_draws_its_target(cx: &mut TestAppContext) {
    let (cx, dialog) = open_layer_dialog_with(cx, false);
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.target, mark);
    assert!(
        focused(cx, &dialog.start),
        "nothing moved while the target is not drawn"
    );
    redraw(cx);
    assert!(
        focused(cx, &dialog.start),
        "a frame that does not draw the target moved nothing"
    );
    dialog.target_shown.set(true);
    redraw(cx);
    assert!(
        focused(cx, &dialog.target),
        "the frame that drew the target moved focus to it"
    );
    assert!(
        shows_whole(cx, "target", "tall-body"),
        "and the body scrolled the whole control into view"
    );
}

/// The user moving on cancels a waiting move as it cancels an immediate one (R-8E0C9, R-V4P1S): a key
/// pressed while the target is still on its way must not be followed by focus jumping away from where the user is.
///
/// Specified: after [`focus::focus_in_layer`] waits for an undrawn target, a key press that leaves focus on the start
/// control, then the frame that draws the target, leave focus on the start control and scroll nothing to the target.
#[gpui::test]
fn a_waiting_focus_in_layer_is_dropped_once_the_user_moved_on(cx: &mut TestAppContext) {
    let (cx, dialog) = open_layer_dialog_with(cx, false);
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.target, mark);
    keys(cx, "x");
    assert!(
        focused(cx, &dialog.start),
        "the premise: the key left focus on the start control"
    );
    dialog.target_shown.set(true);
    redraw(cx);
    assert!(
        focused(cx, &dialog.start),
        "the target drawn after the user moved on took no focus"
    );
    assert!(
        !shows_whole(cx, "target", "tall-body"),
        "and nothing scrolled to it"
    );
}

/// The window has one pending move, and a newer move wins over it: a result that moved focus elsewhere after the
/// action that is still waiting must not be undone when the older target finally draws.
///
/// Specified: with [`focus::focus_in_layer`] waiting for an undrawn target, a second one to a drawn control moves focus
/// there at once, and the frame that then draws the first target leaves focus on the second control.
#[gpui::test]
fn a_newer_focus_move_replaces_a_waiting_one(cx: &mut TestAppContext) {
    let (cx, dialog) = open_layer_dialog_with(cx, false);
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.target, mark);
    move_in_layer(cx, &dialog.near, mark);
    assert!(
        focused(cx, &dialog.near),
        "the premise: the newer move, to a drawn control, moved focus at once"
    );
    dialog.target_shown.set(true);
    redraw(cx);
    assert!(
        focused(cx, &dialog.near),
        "the older target, drawn later, took no focus"
    );
}

/// A waiting move belongs to the layer it was asked in, while focus stays there: once focus has left it (another
/// dialog opened above, here a result that needs no user input), the move is stale even after focus comes back, since
/// what the user sees has changed in between. Checking the layer only when the target draws would miss this.
///
/// Specified: with [`focus::focus_in_layer`] waiting for an undrawn target, another dialog opens above and closes
/// again, returning focus to the start control; the frame that then draws the target leaves focus on the start
/// control. No key or click happens, so only focus leaving the layer drops the move.
#[gpui::test]
fn a_waiting_focus_in_layer_is_dropped_once_focus_left_the_layer(cx: &mut TestAppContext) {
    let (cx, dialog) = open_layer_dialog_with(cx, false);
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.target, mark);
    let above = handle(cx);
    let (covering, _, _) = open_dialog(cx, vec![("above", above.clone())], &above);
    assert!(
        focused(cx, &above),
        "the premise: another dialog opened above and holds focus"
    );
    cx.update(move |window, cx| layers::close(covering, window, cx));
    settle(cx);
    assert!(
        focused(cx, &dialog.start),
        "the premise: closing it returned focus to the start control"
    );
    dialog.target_shown.set(true);
    redraw(cx);
    assert!(
        focused(cx, &dialog.start),
        "the target drawn after focus came back took no focus"
    );
}

/// An action may replace the control it was pressed on with the control focus should go to, as an inline question
/// takes the place of the button that asked it. In the frame that does that, the focused control vanishes and the
/// coordinator recovers focus to the closest control left before the waiting move runs; that recovery is the
/// coordinator keeping focus in place, not a newer move, and must not cancel it.
///
/// Specified: with focus on the near control and [`focus::focus_in_layer`] waiting for the undrawn target, a frame
/// that stops drawing the near control and draws the target leaves focus on the target.
#[gpui::test]
fn a_waiting_focus_in_layer_survives_recovery_from_a_control_that_vanished(
    cx: &mut TestAppContext,
) {
    let (cx, dialog) = open_layer_dialog_with(cx, false);
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.near, mark);
    assert!(
        focused(cx, &dialog.near),
        "the premise: the near control holds focus"
    );
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.target, mark);
    dialog.near_shown.set(false);
    dialog.target_shown.set(true);
    redraw(cx);
    assert!(
        cx.debug_bounds("near").is_none(),
        "the premise: the near control is no longer drawn"
    );
    assert!(
        focused(cx, &dialog.target),
        "focus moved to the target after the recovery from the vanished control"
    );
}

// ---- Where recovery goes for one frame ------------------------------------------------------------------------------

/// Open a [`LayerContent`] dialog with its far `target` drawn, put focus on `near` (beside `start`, so `start` is the
/// closest control once `near` goes), and ask that recovery go to `target` ([`focus::recover_in_layer_to`]). Returns
/// the dialog and the mark the preference was asked for. Nothing is drawn after the ask: the next frame is the test's.
fn near_focused_preferring_target(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, LayerDialog, Mark) {
    let (cx, dialog) = open_layer_dialog_with(cx, true);
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.near, mark);
    assert!(
        focused(cx, &dialog.near),
        "the premise: the near control holds focus"
    );
    let (preferred, mark) = (dialog.target.clone(), cx.update(|_, cx| Mark::take(cx)));
    cx.update(move |window, cx| focus::recover_in_layer_to(&preferred, &mark, window, cx));
    (cx, dialog, mark)
}

/// R-RW94D's recovery preference: an action that removes the focused control inside a dialog whose rule names where
/// focus goes then (the launcher's template shortcuts name its search box) states it with
/// [`focus::recover_in_layer_to`], and the coordinator, not area code, waits for the frame that shows whether the
/// control went. Without it, recovery goes to the closest
/// remaining control (R-KR9GC). Specified: with focus on the near control and recovery preferring the far target, a
/// frame that stops drawing the near control leaves focus on the target, scrolled into view, not on the start control
/// beside it.
#[gpui::test]
fn recovery_in_the_next_frame_goes_to_the_preferred_control(cx: &mut TestAppContext) {
    let (cx, dialog, _) = near_focused_preferring_target(cx);
    dialog.near_shown.set(false);
    redraw(cx);
    assert!(
        cx.debug_bounds("near").is_none(),
        "the premise: the near control is no longer drawn"
    );
    assert!(
        focused(cx, &dialog.target),
        "recovery went to the preferred control, not the closest one"
    );
    assert!(
        shows_whole(cx, "target", "tall-body"),
        "and scrolled it into view, as any recovery the app causes does"
    );
}

/// The preference speaks only for the frame that draws the action's result: an action whose control survives that
/// frame leaves nothing behind, so a control that goes later, for another reason, recovers to the closest control as
/// any control does (R-KR9GC), rather than jumping to a place an old action named. Specified: with recovery preferring
/// the far target, a frame that still draws the near control keeps focus there; a later frame that stops drawing it
/// sends focus to the start control beside it.
#[gpui::test]
fn a_recovery_preference_speaks_only_for_the_next_frame(cx: &mut TestAppContext) {
    let (cx, dialog, _) = near_focused_preferring_target(cx);
    redraw(cx);
    assert!(
        focused(cx, &dialog.near),
        "the near control survived the next frame and kept focus"
    );
    dialog.near_shown.set(false);
    redraw(cx);
    assert!(
        focused(cx, &dialog.start),
        "a control removed by a later frame recovered to the closest control"
    );
}

/// The same rule for a control that goes while a dialog covers it (R-RW94D). A snapshot build that finishes behind
/// Settings is why this exists: recovery to the closest control would put focus on Launch, which starts billing.
/// Specified: a dialog opens over one whose near control holds focus, and the far target is named to take that
/// control's place ([`layers::return_instead_to`]). Closing the upper dialog focuses the target when the near control
/// went in an earlier frame, and also when it goes in the same update as the close, so the frame on screen still shows
/// it. When the near control stays, it gets focus back, and going in a later frame it recovers to the closest control.
#[gpui::test]
fn closing_a_dialog_goes_to_the_control_named_for_one_that_went_under_it(cx: &mut TestAppContext) {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Goes {
        BeforeTheClose,
        WithTheClose,
        Later,
    }
    for goes in [Goes::BeforeTheClose, Goes::WithTheClose, Goes::Later] {
        let mut app = cx.new_app();
        let (cx, dialog) = open_layer_dialog_with(&mut app, true);
        let mark = cx.update(|_, cx| Mark::take(cx));
        move_in_layer(cx, &dialog.near, mark);
        let above = handle(cx);
        let (covering, _, _) = open_dialog(cx, vec![("above", above.clone())], &above);
        assert!(
            focused(cx, &above),
            "the premise: the upper dialog holds focus"
        );
        let (covered, target) = (dialog.id, dialog.target.clone());
        cx.update(move |window, cx| layers::return_instead_to(covered, &target, window, cx));
        if goes == Goes::BeforeTheClose {
            dialog.near_shown.set(false);
            redraw(cx);
        }
        let near_shown = dialog.near_shown.clone();
        // In one update, so no frame is drawn between the control going and the close.
        cx.update(move |window, cx| {
            near_shown.set(goes == Goes::Later);
            layers::close(covering, window, cx);
        });
        settle(cx);
        if goes == Goes::Later {
            assert!(focused(cx, &dialog.near), "a control still there");
            dialog.near_shown.set(false);
            redraw(cx);
            assert!(focused(cx, &dialog.start), "{goes:?}");
        } else {
            assert!(focused(cx, &dialog.target), "{goes:?}");
        }
    }
}

/// R-8E0C9: a key or click after the action and before the frame that shows its result means the user moved on, and
/// focus is then where the general rule puts it, as for any late move ([`focus::focus_in_layer`] refuses the same
/// way). Specified: with recovery preferring the far target, a click on the dialog's empty space before the next
/// frame, and that frame no longer drawing the near control, focus goes to the start control beside it.
///
/// The click lands on nothing because a press on a control moves focus, and a focus move drops the preference by
/// itself ([`a_recovery_preference_is_dropped_by_a_newer_focus_move`]).
///
/// NOTE: the near control is hidden inside the same update as the click. The test context draws a dirty window as the
/// update returns, and a frame that still shows the near control ends the preference without any recovery, so the test
/// would pass whether or not recovery asks if the user moved on. A key press can't stand in for the click, since
/// dispatching one draws a dirty window first.
#[gpui::test]
fn a_recovery_preference_is_refused_once_the_user_moved_on(cx: &mut TestAppContext) {
    let (cx, dialog, mark) = near_focused_preferring_target(cx);
    let near = bounds(cx, "near");
    let empty = point(near.center().x, near.bottom() + px(100.));
    assert!(
        bounds(cx, "tall-body").contains(&empty)
            && ["start", "near", "target"]
                .into_iter()
                .all(|control| !bounds(cx, control).contains(&empty)),
        "the premise: {empty:?} is empty space in the dialog's body"
    );
    let near_shown = dialog.near_shown.clone();
    let near = dialog.near.clone();
    let (moved_on, kept_focus) = cx.update(move |window, cx| {
        near_shown.set(false);
        click_before_redraw(empty, window, cx);
        (focus::has_moved_on(&mark, cx), near.is_focused(window))
    });
    assert!(
        moved_on,
        "the premise: the click before the frame counts as moving on"
    );
    assert!(
        kept_focus,
        "the premise: the click left focus on the near control"
    );
    redraw(cx);
    assert!(
        cx.debug_bounds("near").is_none(),
        "the premise: the near control is no longer drawn"
    );
    assert!(
        focused(cx, &dialog.start),
        "recovery went to the closest control, not the preferred one"
    );
}

/// R-RW94D: the moves that drop the pending move drop the recovery preference too, so a newer move the app makes wins
/// over an older action's preference just as it wins over an older pending move. Specified: with recovery preferring
/// the far target, a [`focus::focus_in_layer`] move for a fresh mark before the next frame (to the near control, so
/// focus stays where the frame then removes it) leaves the next frame's recovery to the start control beside it.
#[gpui::test]
fn a_recovery_preference_is_dropped_by_a_newer_focus_move(cx: &mut TestAppContext) {
    let (cx, dialog, _) = near_focused_preferring_target(cx);
    let near = dialog.near.clone();
    // In one update, so no frame is drawn between the preference and the newer move.
    cx.update(move |window, cx| {
        let fresh = Mark::take(cx);
        focus::focus_in_layer(&near, &fresh, window, cx);
    });
    assert!(
        focused(cx, &dialog.near),
        "the premise: the newer move left focus on the near control"
    );
    dialog.near_shown.set(false);
    redraw(cx);
    assert!(
        focused(cx, &dialog.start),
        "recovery went to the closest control, not the preferred one"
    );
}

/// R-RW94D: a layer closing drops the recovery preference asked in it, as it drops the pending move, and a layer
/// opening is a focus move that drops it too. Without that, a dialog closed and opened again before the next frame
/// (with the same container and controls, so nothing else tells them apart) would inherit a preference an action in
/// the closed one asked for. Specified: with recovery preferring the far target, the dialog closed and reopened on the
/// same container and controls, starting on the near control, with the near control no longer shown, all before the
/// next frame, focus goes to the start control beside the near one once that frame is drawn.
///
/// NOTE: the near control is hidden inside the same update as the close and reopening. Those mark the window dirty, so
/// the test context draws a frame as the update returns; were the near control still shown then, that frame would end
/// the preference without any recovery, and the test would pass whether or not the close and opening drop it.
#[gpui::test]
fn a_recovery_preference_is_dropped_when_its_layer_closes_and_reopens(cx: &mut TestAppContext) {
    let (cx, dialog, _) = near_focused_preferring_target(cx);
    let content = LayerContent {
        start: dialog.start.clone(),
        near: dialog.near.clone(),
        target: dialog.target.clone(),
        near_shown: dialog.near_shown.clone(),
        target_shown: dialog.target_shown.clone(),
    };
    let (closing, first, near_shown) = (dialog.id, dialog.near.clone(), dialog.near_shown.clone());
    // In one update, so no frame is drawn between the preference, the close and the reopening.
    let reopened = cx.update(move |window, cx| {
        let container = layers::top_container(window, cx).expect("the dialog's container");
        near_shown.set(false);
        layers::close(closing, window, cx);
        let view = cx.new(|_| content);
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container,
                start: first,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
        .is_some()
    });
    assert!(reopened, "the premise: the dialog reopened");
    redraw(cx);
    assert!(
        cx.debug_bounds("near").is_none(),
        "the premise: the near control is no longer drawn"
    );
    assert!(
        focused(cx, &dialog.start),
        "recovery went to the closest control, not the preferred one"
    );
}

// ---- A dialog naming its return target -------------------------------------------------------------------------------

/// Open a dialog of one "named-start" button that starts there and names `control` as where closing returns focus
/// ([`focus::ReturnTo::Control`]), for a mark taken now.
fn open_naming(
    control: &FocusHandle,
    start: &FocusHandle,
    window: &mut Window,
    cx: &mut gpui::App,
) -> Option<layers::LayerId> {
    open_returning(focus::ReturnTo::Control(control.clone()), start, window, cx)
}

/// [`open_naming`]'s dialog with any return rule, for the tests that need one other than the opening button's.
fn open_returning(
    returns_to: focus::ReturnTo,
    start: &FocusHandle,
    window: &mut Window,
    cx: &mut gpui::App,
) -> Option<layers::LayerId> {
    let view = cx.new(|_| Panel {
        controls: vec![("named-start", start.clone())],
        shown: Rc::new(Cell::new(true)),
    });
    let mark = Mark::take(cx);
    layers::open_dialog(
        Dialog {
            view: view.into(),
            container: cx.focus_handle(),
            start: start.clone(),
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
}

/// A button `id`, focusing `control`, whose click opens [`open_naming`]'s dialog naming it, starting on `start`: an
/// opener that, as the app's openers now do, does not focus itself before opening.
fn naming_button(id: &'static str, control: &FocusHandle, start: &FocusHandle) -> Button {
    let (named, first) = (control.clone(), start.clone());
    button(id, control).on_click(move |_, window, cx| {
        open_naming(&named, &first, window, cx);
    })
}

/// A dialog's content holding its start control and a [`naming_button`] beside it, for a dialog opened from inside a
/// dialog.
struct InnerOpener {
    start: FocusHandle,
    inner: FocusHandle,
    inner_start: FocusHandle,
}

impl Render for InnerOpener {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap(px(8.))
            .child(button("outer-start", &self.start))
            .child(naming_button("inner", &self.inner, &self.inner_start))
    }
}

/// R-DK175, as the spec tree settled it: closing returns focus to where it was before the dialog opened, "including
/// those where clicking the button that opened it did not move focus to the button". On macOS a click leaves a button
/// unfocused, so the button that opened a dialog is where focus was only when it held focus already; the old app's
/// return to the button on every platform (`RETURN_FOCUS`) is gone. The opener still names its button
/// ([`focus::ReturnTo::Control`]) rather than focusing it first, which would cost a whole-window refresh and is refused
/// inside another dialog, so this pins that the name alone never pulls focus to a button that did not hold it.
///
/// Specified: on the page, under macOS's click rule, with focus on another page control, a click on a button that
/// opens a dialog naming it leaves the button unfocused, and Escape returns focus to that other control; under Linux's
/// rule the same click focuses the button, and Escape returns focus to the button. Inside an open dialog, a click on a
/// button that opens a second dialog naming it gives focus back on Escape to the first dialog's control that held it
/// under macOS's rule, and to that button under Linux's. A dialog that names a page control while another dialog stays
/// open below it gives focus back to what held it when it opened, inside the dialog below.
#[gpui::test]
fn a_dialog_returns_focus_to_its_named_button_only_if_the_button_held_focus(
    cx: &mut TestAppContext,
) {
    let elsewhere = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let opener = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let start = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let (drawn_elsewhere, drawn_opener, drawn_start) =
        (elsewhere.clone(), opener.clone(), start.clone());
    let cx = open(cx, move |_, _| {
        div()
            .flex()
            .gap(px(8.))
            .child(button("elsewhere", &drawn_elsewhere))
            .child(naming_button("opener", &drawn_opener, &drawn_start))
            .into_any_element()
    });
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    keys(cx, "tab");
    assert!(
        focused(cx, &elsewhere),
        "the premise: focus is on a page control away from the opener"
    );
    click(cx, "opener");
    assert!(
        focused(cx, &start) && !focused(cx, &opener),
        "the premise: the click opened the dialog with focus on its start"
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &elsewhere),
        "under macOS's rule closing returned focus to what held it before the click, not to the button"
    );

    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    click(cx, "opener");
    assert!(
        focused(cx, &start),
        "the premise: the click opened the dialog with focus on its start"
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &opener),
        "under Linux's rule the click focused the button, so closing returned focus to it"
    );

    let (outer_start, inner, inner_start, container) =
        (handle(cx), handle(cx), handle(cx), handle(cx));
    let content = InnerOpener {
        start: outer_start.clone(),
        inner: inner.clone(),
        inner_start: inner_start.clone(),
    };
    let first = outer_start.clone();
    let outer = cx.update(move |window, cx| {
        let view = cx.new(|_| content);
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container,
                start: first,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    settle(cx);
    assert!(
        outer.is_some() && focused(cx, &outer_start),
        "the premise: the outer dialog opened on its start"
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    click(cx, "inner");
    assert!(
        focused(cx, &inner_start),
        "the premise: the inner button's click opened the second dialog"
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &outer_start),
        "under macOS's rule closing the second dialog returned focus to the first dialog's control that held it"
    );

    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    click(cx, "inner");
    assert!(
        focused(cx, &inner_start),
        "the premise: the inner button's click opened the second dialog"
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &inner),
        "under Linux's rule closing the second dialog returned focus to the button the click focused"
    );

    let named_page = opener.clone();
    let fallback = cx.update(move |window, cx| open_naming(&named_page, &start, window, cx));
    settle(cx);
    assert!(
        fallback.is_some(),
        "the premise: a dialog naming the page's button opened over the outer dialog"
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &inner),
        "with the outer dialog still open, focus went back to its opener there, not to the page"
    );
}

/// R-DK175 when nothing held focus as a layer opened (a shortcut pressed with focus on the window itself): there is no
/// "where it was" to go back to, and the button the opener names held no focus either, so closing must not land on
/// it. Focus recovers as from a control that vanished: home, or the window's root when there is none. Both click rules,
/// since no click is involved and the outcome must not depend on the platform.
///
/// Specified: with nothing focused, a dialog opened by the app naming a page button, under either click rule, leaves
/// focus on the window's root (this scene sets no home) when Escape closes it, not on that button.
#[gpui::test]
fn a_layer_opened_while_nothing_held_focus_does_not_return_to_its_named_button(
    cx: &mut TestAppContext,
) {
    let opener = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let start = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let (drawn_opener, drawn_start) = (opener.clone(), start.clone());
    let cx = open(cx, move |_, _| {
        div()
            .child(naming_button("opener", &drawn_opener, &drawn_start))
            .into_any_element()
    });
    for click_focuses in [false, true] {
        cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
        assert!(
            !focused(cx, &opener) && !focused(cx, &start),
            "the premise: no control holds focus (click rule focusing controls: {click_focuses})"
        );
        let (named, first) = (opener.clone(), start.clone());
        let opened = cx.update(move |window, cx| open_naming(&named, &first, window, cx));
        settle(cx);
        assert!(
            opened.is_some() && focused(cx, &start),
            "the premise: the dialog opened on its start"
        );
        keys(cx, "escape");
        let root = cx
            .update(|window, cx| focus::root_handle(window, cx))
            .expect("the scene has a root");
        assert!(
            focused(cx, &root) && !focused(cx, &opener),
            "closing left focus on the root, not on the named button, which never held it (click rule focusing \
             controls: {click_focuses})"
        );
    }
}

/// A feature may open a dialog and, in the same update, move focus to a control in it other than its start: Settings
/// opened at agent trust when the agent's read has already answered. Nothing of the dialog is drawn yet, focus
/// included, so judging the move then would refuse it, and whether it worked would hang on where the dialog starts.
///
/// Specified: a dialog of two buttons opened on the first, with [`focus::focus_in_layer`] asked for the second in the
/// same update for a mark taken there, has focus on the second once the first frame is drawn.
#[gpui::test]
fn focus_in_layer_asked_as_its_dialog_opens_moves_after_the_first_frame(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let (first, second, container) = (handle(cx), handle(cx), handle(cx));
    let (start, other) = (first.clone(), second.clone());
    let opened = cx.update(move |window, cx| {
        let view = cx.new(|_| Panel {
            controls: vec![("first", start.clone()), ("second", other.clone())],
            shown: Rc::new(Cell::new(true)),
        });
        let mark = Mark::take(cx);
        let id = layers::open_dialog(
            Dialog {
                view: view.into(),
                container,
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        );
        focus::focus_in_layer(&other, &mark, window, cx);
        id
    });
    settle(cx);
    assert!(opened.is_some(), "the premise: the dialog opened");
    assert!(
        focused(cx, &second),
        "focus moved to the second control once the dialog was drawn"
    );
    assert!(!focused(cx, &first), "and left the dialog's start");
}

/// A waiting move must not land anywhere but inside its layer: if the control it waits for first appears outside the
/// dialog (on the page behind it), moving there would pull focus out of the dialog the user is in. The immediate
/// refusal is tested above; this is the same rule for a move kept for later.
///
/// Specified: with the page's button not drawn, [`focus::focus_in_layer`] for it moves nothing; the frame that then
/// draws it on the page behind the dialog leaves focus on the dialog's start, and so does a later frame. The test does
/// not by itself show that the move waited rather than being refused at once: a mutant that moves on the waiting
/// path's refusal shows that it reaches that path.
#[gpui::test]
fn a_waiting_focus_in_layer_whose_target_draws_outside_the_layer_is_refused(
    cx: &mut TestAppContext,
) {
    let (cx, dialog) = open_layer_dialog_with(cx, true);
    let page = dialog.page_slot.take();
    redraw(cx);
    assert!(
        page.is_some() && cx.debug_bounds("page").is_none(),
        "the premise: the page's button is no longer drawn"
    );
    let mark = cx.update(|_, cx| Mark::take(cx));
    move_in_layer(cx, &dialog.page, mark);
    assert!(
        focused(cx, &dialog.start),
        "the premise: nothing moved while the button is not drawn"
    );
    dialog.page_slot.replace(page);
    redraw(cx);
    assert!(
        cx.debug_bounds("page").is_some(),
        "the premise: the button is drawn on the page again"
    );
    assert!(
        focused(cx, &dialog.start),
        "the button drawn outside the dialog took no focus"
    );
    redraw(cx);
    assert!(focused(cx, &dialog.start), "nor in a later frame");
}

/// A named return target can go while its dialog is open: focusing it then would lose focus on the next frame and send
/// it home, where R-DK175 returns focus "to where it was before it opened". The control a question names
/// ([`focus::ReturnTo::Always`], the Templates leave question's name field) is the case that reaches the drawn check: a
/// [`focus::ReturnTo::Control`] that did not hold focus as the dialog opened returns to the opener before the check, so
/// testing with one, as this test once did, never exercised it.
///
/// Specified, with a dialog naming a page control as its return target, which then stops being drawn: opened with focus
/// on another page control, Escape gives focus back to that control; opened with focus on the named control itself,
/// Escape does not leave focus on the undrawn control, whose handle only the name keeps alive, but recovers as from a
/// control that vanished (where recovery goes is pinned by the recovery tests).
#[gpui::test]
fn a_dialog_naming_a_control_no_longer_drawn_does_not_return_focus_to_it(cx: &mut TestAppContext) {
    let elsewhere = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let named = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let shown = Rc::new(Cell::new(true));
    let (drawn_elsewhere, drawn_named, drawn_shown) =
        (elsewhere.clone(), named.clone(), shown.clone());
    let cx = open(cx, move |_, _| {
        div()
            .flex()
            .gap(px(8.))
            .child(button("elsewhere", &drawn_elsewhere))
            .children(drawn_shown.get().then(|| button("named", &drawn_named)))
            .into_any_element()
    });
    for from_named in [false, true] {
        shown.set(true);
        redraw(cx);
        keys(cx, "tab");
        if from_named && !focused(cx, &named) {
            keys(cx, "tab");
        }
        let opener = if from_named { &named } else { &elsewhere };
        assert!(
            focused(cx, opener),
            "the premise: focus is on the page control the dialog opens over"
        );
        let start = handle(cx);
        let (target, first) = (named.clone(), start.clone());
        let opened = cx.update(move |window, cx| {
            open_returning(focus::ReturnTo::Always(target), &first, window, cx)
        });
        settle(cx);
        assert!(
            opened.is_some() && focused(cx, &start),
            "the premise: the dialog opened on its start"
        );
        shown.set(false);
        redraw(cx);
        assert!(
            cx.debug_bounds("named").is_none(),
            "the premise: the named control is no longer drawn"
        );
        keys(cx, "escape");
        redraw(cx);
        assert!(
            !focused(cx, &named),
            "focus is not left on the undrawn control"
        );
        if !from_named {
            assert!(
                focused(cx, &elsewhere),
                "closing returned focus to what held it before the dialog opened"
            );
        }
    }
}

// ---- A menu naming its return target ---------------------------------------------------------------------------------

/// A menu's content: its start, "menu-first", and "menu-close", whose click closes the menu as a chosen command does.
struct ClosingMenu {
    first: FocusHandle,
    close: FocusHandle,
    /// The menu's own layer, set once it opened.
    layer: Rc<Cell<Option<layers::LayerId>>>,
}

impl Render for ClosingMenu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layer = self.layer.clone();
        layers::panel(cx)
            .debug_selector(|| "closing-menu".into())
            .w(px(160.))
            .child(button("menu-first", &self.first))
            .child(
                button("menu-close", &self.close).on_click(move |_, window, cx| {
                    if let Some(id) = layer.get() {
                        layers::close(id, window, cx);
                    }
                }),
            )
    }
}

/// A page of a button "elsewhere" and a menu toggle "toggle", whose click opens a [`ClosingMenu`] below it, as a
/// session row's ⋯ does, and the handles a test checks focus against.
struct ToggleScene<'a> {
    cx: &'a mut VisualTestContext,
    elsewhere: FocusHandle,
    /// The toggle's focus handle as last drawn, held weakly. Like a real toggle's, the handle is element state
    /// ([`focus::control_handle`]) that goes when the toggle is no longer drawn, so a test holding it strongly would
    /// keep alive what the app lets die, and hide what happens when only the menu's return target holds it.
    toggle: Rc<RefCell<Option<WeakFocusHandle>>>,
    first: FocusHandle,
    /// Whether the toggle is drawn. The anchor around it stays drawn without it, so its open menu stays open.
    shown: Rc<Cell<bool>>,
}

/// Open a [`ToggleScene`] whose menu names the toggle when `names_toggle` ([`focus::ReturnTo::Control`]), and otherwise
/// returns focus to what held it when it opened ([`focus::ReturnTo::Opener`]), with focus on the page control away
/// from the toggle. `click_focuses` picks the click rule: Linux's (a click focuses the toggle) or macOS's (a click
/// leaves it unfocused). The toggle does not focus itself before opening, as the app's openers do not.
fn toggle_scene(
    cx: &mut TestAppContext,
    names_toggle: bool,
    click_focuses: bool,
) -> ToggleScene<'_> {
    let elsewhere = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let toggle: Rc<RefCell<Option<WeakFocusHandle>>> = Rc::new(RefCell::new(None));
    let first = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let close = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let shown = Rc::new(Cell::new(true));
    let (drawn_elsewhere, drawn_toggle, drawn_shown) =
        (elsewhere.clone(), toggle.clone(), shown.clone());
    let (menu_first, menu_close) = (first.clone(), close.clone());
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("toggle-anchor", window, cx);
        // Made only while the toggle is drawn, so its element state, and with it the handle, goes when it is not.
        let toggle_focus = drawn_shown
            .get()
            .then(|| focus::control_handle("toggle-focus", window, cx));
        drawn_toggle.replace(toggle_focus.as_ref().map(FocusHandle::downgrade));
        let toggle = toggle_focus.map(|toggle_focus| {
            let opens = anchor.clone();
            let (named, first, close) =
                (toggle_focus.clone(), menu_first.clone(), menu_close.clone());
            button("toggle", &toggle_focus).on_click(move |_, window, cx| {
                let layer = Rc::new(Cell::new(None));
                let view = cx.new(|_| ClosingMenu {
                    first: first.clone(),
                    close: close.clone(),
                    layer: layer.clone(),
                });
                let mark = Mark::take(cx);
                let returns_to = if names_toggle {
                    focus::ReturnTo::Control(named.clone())
                } else {
                    focus::ReturnTo::Opener
                };
                layer.set(layers::open_popover(
                    layers::Popover::menu(view, cx.focus_handle(), opens.clone(), first.clone())
                        .returns_to(returns_to),
                    &mark,
                    window,
                    cx,
                ));
            })
        });
        div()
            .flex()
            .gap(px(8.))
            .child(button("elsewhere", &drawn_elsewhere))
            .child(
                div()
                    .relative()
                    .w(px(80.))
                    .h(px(24.))
                    .children(toggle)
                    .child(anchor.track()),
            )
            .into_any_element()
    });
    cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
    keys(cx, "tab");
    assert!(
        focused(cx, &elsewhere),
        "the premise: focus is on a page control away from the toggle"
    );
    ToggleScene {
        cx,
        elsewhere,
        toggle,
        first,
        shown,
    }
}

/// Whether the scene's toggle holds focus. False once the toggle's handle is gone, which nothing focused can be.
fn toggle_focused(scene: &mut ToggleScene<'_>) -> bool {
    let toggle = scene
        .toggle
        .borrow()
        .as_ref()
        .and_then(WeakFocusHandle::upgrade);
    toggle.is_some_and(|toggle| focused(scene.cx, &toggle))
}

/// Whether the scene's menu was drawn in the last frame.
fn menu_drawn(scene: &mut ToggleScene<'_>) -> bool {
    scene.cx.debug_bounds("closing-menu").is_some()
}

/// Click the scene's toggle and check the premise: the menu opened on its first item, and the toggle never took focus.
fn open_from_toggle(scene: &mut ToggleScene<'_>) {
    click(scene.cx, "toggle");
    assert!(
        focused(scene.cx, &scene.first) && !toggle_focused(scene),
        "the premise: the click opened the menu with focus on its first item"
    );
}

/// R-DK175 and R-60DWB for a menu: closing returns focus to where it was before the menu opened, on every platform. On
/// macOS the click on a menu's toggle focuses nothing, so what held focus before the menu opened is whatever held it
/// before the click, and the toggle the menu names must not take focus it never had. Openers used to focus the toggle
/// first, which costs a whole-window refresh; now they name it, and this pins that the name returns focus to the
/// toggle only when the toggle held it.
///
/// Specified, under macOS's click rule: with focus on another page control, a click on a toggle that opens a menu
/// naming it leaves the toggle unfocused, and Escape returns focus to that page control. From the same start, a click
/// on the menu's item that closes it returns focus to that page control too. With focus moved to the toggle by Tab,
/// Enter opens the menu and Escape returns focus to the toggle.
#[gpui::test]
fn a_menu_opened_by_a_click_that_focuses_nothing_returns_focus_where_it_was(
    cx: &mut TestAppContext,
) {
    let mut scene = toggle_scene(cx, true, false);
    open_from_toggle(&mut scene);
    keys(scene.cx, "escape");
    assert!(
        focused(scene.cx, &scene.elsewhere) && !toggle_focused(&mut scene),
        "Escape returned focus to what held it before the click, not to the toggle"
    );

    open_from_toggle(&mut scene);
    click(scene.cx, "menu-close");
    assert!(
        !menu_drawn(&mut scene),
        "the premise: the item closed the menu"
    );
    assert!(
        focused(scene.cx, &scene.elsewhere) && !toggle_focused(&mut scene),
        "the item that closed the menu returned focus to what held it before the click"
    );

    keys(scene.cx, "tab");
    assert!(
        toggle_focused(&mut scene),
        "the premise: Tab moved focus to the toggle"
    );
    keys(scene.cx, "enter");
    assert!(
        focused(scene.cx, &scene.first),
        "the premise: Enter on the toggle opened its menu on its first item"
    );
    keys(scene.cx, "escape");
    assert!(
        toggle_focused(&mut scene),
        "Escape returned focus to the toggle, which held it as the menu opened"
    );
}

/// The other half of R-DK175's rule for a menu: under Linux's click rule the click on the toggle focuses it, so the
/// toggle is where focus was before the menu opened, and closing must return there (as it did before the decision);
/// the macOS fix must not have sent Linux back to the control before the toggle.
///
/// Specified, under Linux's click rule: with focus on another page control, a click on a toggle that opens a menu
/// naming it focuses the toggle, and Escape returns focus to the toggle; a click on the menu's item that closes it
/// returns focus to the toggle too.
#[gpui::test]
fn a_menu_opened_by_a_click_that_focuses_its_toggle_returns_focus_to_the_toggle(
    cx: &mut TestAppContext,
) {
    let mut scene = toggle_scene(cx, true, true);
    for close in ["escape", "menu-close"] {
        // Each pass starts away from the toggle, so the toggle holding focus afterwards is the click's doing; after
        // the first pass Shift-Tab takes focus back from the toggle to the page control before it.
        if toggle_focused(&mut scene) {
            keys(scene.cx, "shift-tab");
        }
        assert!(
            focused(scene.cx, &scene.elsewhere),
            "{close}: the premise: focus is on the other page control"
        );
        click(scene.cx, "toggle");
        assert!(
            focused(scene.cx, &scene.first),
            "{close}: the premise: the click opened the menu on its first item"
        );
        if close == "escape" {
            keys(scene.cx, "escape");
        } else {
            click(scene.cx, close);
        }
        assert!(
            !menu_drawn(&mut scene),
            "{close}: the premise: the menu closed"
        );
        assert!(
            toggle_focused(&mut scene),
            "{close} returned focus to the toggle the click focused"
        );
    }
}

/// The popovers that name no control (a select's list, a field's floating list) return to their opener, which after a
/// macOS click on the toggle is whatever held focus before it.
///
/// Specified, under macOS's click rule: with focus on a page control, a menu opened by a click on a toggle, returning
/// to its opener, gives focus back to that page control on Escape, not to the toggle.
#[gpui::test]
fn a_menu_returning_to_its_opener_returns_to_what_held_focus_before_the_click(
    cx: &mut TestAppContext,
) {
    let mut scene = toggle_scene(cx, false, false);
    open_from_toggle(&mut scene);
    keys(scene.cx, "escape");
    assert!(
        focused(scene.cx, &scene.elsewhere) && !toggle_focused(&mut scene),
        "Escape returned focus to what held it before the click"
    );
}

/// When the toggle that opened a menu held focus as it opened (reached with Tab, or a click on Linux, which focuses
/// it) and is gone by the time the menu closes (its row deleted), the fallback to the opener names the same vanished
/// control. The name's strong handle keeps that opener alive, so focus would land on a control nobody draws. GPUI
/// reports focus lost only on a frame that goes from drawing the focused element to not drawing it, and when the frame
/// on screen at the close already lacks the control (a row's removal closes its menu after the frame that drew
/// neither), nothing reports it: the handle then dies and the window is left with nothing focused. Here the frame on
/// screen still drew the toggle, so the next frame would report the loss and hide the wrong move; the check is made
/// right after the close, before any frame, to see the move itself.
///
/// Specified: a menu opened with Enter on a toggle reached with Tab, naming that toggle, whose toggle then stops being
/// drawn while the menu stays open, leaves focus, as Escape's dismissal closes it, on something still alive (home, or
/// the root when there is none, as in this scene), not on the toggle.
#[gpui::test]
fn a_menu_naming_a_vanished_toggle_that_was_its_opener_recovers_focus(cx: &mut TestAppContext) {
    let mut scene = toggle_scene(cx, true, false);
    keys(scene.cx, "tab");
    assert!(
        toggle_focused(&mut scene),
        "the premise: Tab moved focus to the toggle"
    );
    keys(scene.cx, "enter");
    assert!(
        focused(scene.cx, &scene.first),
        "the premise: Enter on the toggle opened its menu on its first item"
    );
    let toggle = scene.toggle.borrow().clone();
    scene.shown.set(false);
    redraw(scene.cx);
    assert!(
        scene.cx.debug_bounds("toggle").is_none() && menu_drawn(&mut scene),
        "the premise: the toggle is no longer drawn and its menu is still open"
    );
    let recovered = scene.cx.update(move |window, cx| {
        assert!(
            layers::dismiss_top(window, cx),
            "the premise: Escape took the menu"
        );
        let toggle = toggle.as_ref().and_then(WeakFocusHandle::upgrade);
        window
            .focused(cx)
            .is_some_and(|holder| Some(holder) != toggle)
    });
    assert!(
        recovered,
        "focus recovered rather than landing on the toggle nobody draws"
    );
    check(scene.cx);
}

// ---- Recovery after a forced focus move ---------------------------------------------------------------------------

/// Open a window with one page button drawn at `at`, `page` its selector, that counts its presses. Returns its handle.
fn open_page_button(
    cx: &mut TestAppContext,
    at: Rc<Cell<gpui::Point<gpui::Pixels>>>,
) -> (&mut VisualTestContext, FocusHandle, Rc<Cell<u32>>) {
    let page = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let presses = Rc::new(Cell::new(0));
    let (drawn, count) = (page.clone(), presses.clone());
    let cx = open(cx, move |_, _| {
        let count = count.clone();
        let page = button("page", &drawn).on_click(move |_, _, _| count.set(count.get() + 1));
        div()
            .child(
                div()
                    .absolute()
                    .left(at.get().x)
                    .top(at.get().y)
                    .child(page),
            )
            .into_any_element()
    });
    (cx, page, presses)
}

/// Force focus behind the dialog to test recovery separately from the window's accessibility guard.
/// Without recovery the page could receive the user's next keystroke (R-KR9GC, R-XBPQ5).
///
/// After a forced move to a page button, the dialog field regains focus and receives the next letter.
#[gpui::test]
fn a_request_for_a_control_behind_a_dialog_leaves_typing_in_the_dialog(cx: &mut TestAppContext) {
    let (cx, page, _) = open_page_button(cx, Rc::default());
    let start = handle(cx);
    let controls = vec![
        ("start", 10., PlacedKind::Button(start.clone())),
        ("field", 200., PlacedKind::Field),
        ("last", 400., PlacedKind::Button(handle(cx))),
    ];
    let (_, _, field) = open_placed_dialog(cx, controls, &start);
    keys(cx, "tab a");
    assert_eq!(
        field_text(cx, &field).as_deref(),
        Some("a"),
        "the premise: the field has focus"
    );
    request_focus(cx, &page);
    keys(cx, "b");
    assert_eq!(field_text(cx, &field).as_deref(), Some("ab"));
}

/// Why this matters: undoing the request by moving to the dialog's closest control could put focus on the destructive
/// answer, where a following Enter would act, although the user was on Cancel.
///
/// Force focus onto a page button under the destructive answer. Recovery must take it back to Cancel.
#[gpui::test]
fn a_request_behind_a_question_never_moves_focus_to_another_answer(cx: &mut TestAppContext) {
    let at = Rc::default();
    let (cx, page, _) = open_page_button(cx, Rc::clone(&at));
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        prompt::ask(question("alpha"), None, &mark, |_, _, _| {}, window, cx)
    })
    .expect("the question opened");
    settle(cx);
    at.set(bounds(cx, "prompt-confirm").origin);
    redraw(cx);
    if focused_id(cx).as_deref() != Some("prompt-cancel") {
        keys(cx, "tab");
    }
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-cancel"),
        "the premise: focus is on Cancel"
    );
    request_focus(cx, &page);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// Why this matters: a key can arrive before focus is back, and Enter then pressed the page's button behind the dialog,
/// a command the user never chose (R-2J825). The key's repeats belong to that same press, so they must not act in the
/// dialog either (R-TJPYT).
///
/// Force focus onto a page button behind the dialog and dispatch Enter in the same update.
/// Nothing fires, focus returns to the dialog and the held Enter goes no further. With the
/// dialog closed, the same move and Enter press the page button.
#[gpui::test]
fn a_key_right_after_a_request_behind_a_dialog_presses_nothing(cx: &mut TestAppContext) {
    let (cx, page, presses) = open_page_button(cx, Rc::default());
    let inside = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("inside", inside.clone())], &inside);
    let request_and_enter = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            focus::force_focus(&page, window, cx);
            let enter = gpui::PlatformInput::KeyDown(KeyDownEvent {
                native_key: None,
                keystroke: Keystroke::parse("enter").unwrap(),
                is_held: false,
                prefer_character_input: false,
            });
            window.dispatch_event(enter, cx);
        });
        settle(cx);
    };
    request_and_enter(cx);
    assert_eq!(presses.get(), 0, "Enter pressed nothing behind the dialog");
    assert!(focused(cx, &inside), "focus is back in the dialog");
    assert!(!held(cx, "enter"), "nor do the key's repeats go on");

    cx.update(|window, cx| layers::close(dialog, window, cx));
    settle(cx);
    request_and_enter(cx);
    assert_eq!(presses.get(), 1, "the premise: such an Enter can press it");
}

/// Why this matters: a menu keeps the keyboard as a dialog does (R-KR9GC), over the page and over a dialog alike, while
/// a list floating over a field never holds it (R-X9JFN), so there the request is the user's to make.
///
/// Force focus first outside a menu, then outside its parent dialog. Each recovers its prior
/// control while it is on top. A floating list lets the page keep focus through a frame and a key.
#[gpui::test]
fn a_menu_holds_focus_against_a_request_and_a_floating_list_does_not(cx: &mut TestAppContext) {
    let (cx, row, terminal, anchor) = open_menu_over_terminal(cx);
    let (inside, item) = (handle(cx), handle(cx));
    let (dialog, _, _) = open_dialog(cx, vec![("inside", inside.clone())], &inside);
    let menu = open_menu(cx, anchor.clone(), vec![("item", item.clone())]);
    for behind in [&terminal, &inside] {
        request_focus(cx, behind);
        assert!(focused(cx, &item), "the menu kept focus");
    }
    cx.update(|window, cx| layers::close(menu, window, cx));
    settle(cx);
    request_focus(cx, &terminal);
    assert!(focused(cx, &inside), "and so did the dialog");
    cx.update(|window, cx| layers::close(dialog, window, cx));
    settle(cx);

    let list = cx.update(|window, cx| {
        let shown = Rc::new(Cell::new(true));
        let view = cx.new(|_| Panel {
            controls: Vec::new(),
            shown,
        });
        let list = layers::Popover::floating(view, cx.focus_handle(), anchor);
        layers::open_popover(list, &Mark::take(cx), window, cx)
    });
    settle(cx);
    let list = list.expect("the list opened");
    request_focus(cx, &row);
    keys(cx, "x");
    assert!(focused(cx, &row), "focus may leave what never held it");
    assert!(is_open(cx, list), "the premise: the list is still open");
}
