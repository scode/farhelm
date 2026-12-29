//! Tests of hover help, the layer's shared rule in `components/mod.rs` (`HoverHelp` and `with_hover_help`): when a
//! control's tooltip shows and goes, whose help wins when one control sits inside another, how a press affects it,
//! help that names a host value or comes in paragraphs, and help shown by keyboard focus. The tooltip itself is the
//! layer manager's; how paragraph help is laid out is pinned in `layers/tooltip_tests.rs`.

use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    InteractiveElement as _, IntoElement, Modifiers, MouseButton, ParentElement as _, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px,
};

use crate::components::{Button, HoverHelp, MarkToggle, OptionRow, RadioGroup, RadioOption, Role};
use crate::host_text::tests::{painted_words, paints_isolated};
use crate::host_text::{HostSentence, HostText};
use crate::layers;
use crate::test_support::{
    advance, bounds, center, check, focused, focused_id, frame, handle, keys, open, open_dialog,
    redraw,
};

use super::{reports_unavailable, tooltip, wait_hover_delay};

/// A dialog answer shares its footer placement between pointer hover and keyboard focus. The specimen uses the
/// real frame so the test covers the policy assigned by the footer as well as the overlay's focus dispatch.
#[gpui::test]
fn dialog_footer_help_appears_below_with_pointer_and_keyboard(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        crate::components::DialogFrame::new(
            "footer-help",
            "Confirm",
            div().child("The dialog content remains visible"),
            vec![Button::new(
                "continue",
                "Continue",
                HoverHelp::tooltip("Keep going"),
                Role::Button,
            )],
        )
        .into_any_element()
    });
    let answer = bounds(cx, "continue");
    let shown_below = |cx: &mut VisualTestContext| {
        let shown = cx
            .update(|window, cx| layers::shown_tooltip(window, cx))
            .unwrap();
        assert_eq!(shown.text.as_ref(), "Keep going");
        assert_eq!(shown.side(), layers::TooltipSide::Below);
        assert!(bounds(cx, "tooltip-card").top() > answer.bottom());
    };
    cx.simulate_mouse_move(answer.center(), None, Modifiers::none());
    wait_hover_delay(cx);
    shown_below(cx);

    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    assert!(tooltip(cx).is_none(), "the pointer left the button");
    keys(cx, "tab");
    assert_eq!(
        crate::test_support::focused_id(cx).as_deref(),
        Some("continue")
    );
    wait_hover_delay(cx);
    shown_below(cx);
}

/// Hovering a control shows its help through the layer manager once the pointer has rested for the old app's hover
/// delay, and leaving it takes the help down. This is the old app's "every control has hover help" rule, now carried
/// by the constructor instead of a page-walking test; the delay is what keeps a pointer crossing the window from
/// flashing a tooltip on every control it passes.
#[gpui::test]
fn hovering_shows_the_controls_help_after_the_hover_delay_and_leaving_hides_it(
    cx: &mut TestAppContext,
) {
    let cx = open(cx, |_, _| {
        Button::new(
            "save",
            "Save",
            HoverHelp::tooltip("Save the title"),
            Role::Button,
        )
        .into_any_element()
    });

    let save = center(cx, "save");
    cx.simulate_mouse_move(save, None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None, "nothing shows before the hover delay");
    advance(
        cx,
        layers::HOVER_DELAY - std::time::Duration::from_millis(1),
    );
    assert_eq!(
        tooltip(cx),
        None,
        "still nothing just before the delay ends"
    );
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), Some("Save the title".into()));

    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None, "leaving to empty space hid it");
}

/// Moving straight from one control onto its neighbor shows the neighbor's help at once, whichever hover event GPUI
/// delivers first: a user scanning a row of controls does not wait the hover delay at each (the old app's rule). If the
/// first control's leave could take down any tooltip, the neighbor's help would vanish the moment it appeared, and it
/// would also do so for two controls that merely share an id in different parts of the window.
#[gpui::test]
fn one_controls_leave_never_hides_anothers_tooltip(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .flex()
            .child(Button::new(
                "same",
                "Save",
                HoverHelp::tooltip("Save the title"),
                Role::Button,
            ))
            // A second "same" in another part of the window: an id is unique only among siblings, so it may repeat
            // under a different parent. (Under the same element path GPUI would treat the two as one element.)
            .child(
                div()
                    .id("panel")
                    .debug_selector(|| "panel".into())
                    .child(Button::new(
                        "same",
                        "Rename",
                        HoverHelp::tooltip("Give it a new title"),
                        Role::Button,
                    )),
            )
            .into_any_element()
    });
    // Two controls share the selector "same", so locate them through the panel that holds the second: the first sits
    // immediately left of it, with no gap.
    let panel = bounds(cx, "panel");
    let first = point(panel.left() - px(4.), panel.center().y);
    let second = point(panel.left() + px(4.), panel.center().y);
    cx.simulate_mouse_move(first, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        Some("Save the title".into()),
        "the premise: the first control's help shows"
    );

    cx.simulate_mouse_move(second, None, Modifiers::none());
    check(cx);
    assert_eq!(
        tooltip(cx),
        Some("Give it a new title".into()),
        "the neighbor's help shows at once, and the first control's leave did not take it down"
    );
}

/// A tooltip closes when its control is gone, though no hover-leave ever fires for a control that simply stops being
/// drawn (a dialog closing on Enter, a deleted row). R-SH3DN: an overlay closes when its subject is gone.
#[gpui::test]
fn a_tooltip_closes_when_its_control_is_no_longer_drawn(cx: &mut TestAppContext) {
    let shown = Rc::new(Cell::new(true));
    let drawn = shown.clone();
    let cx = open(cx, move |_, _| {
        div()
            .size(px(200.))
            .when(drawn.get(), |area| {
                area.child(Button::new(
                    "gone",
                    "Delete",
                    HoverHelp::tooltip("Delete it"),
                    Role::Button,
                ))
            })
            .into_any_element()
    });
    let at = center(cx, "gone");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        Some("Delete it".into()),
        "the premise: its help shows"
    );

    // The harness draws from a plain cell that notifies nothing, so redraw it the way a view's own change would.
    shown.set(false);
    redraw(cx);
    assert!(
        cx.debug_bounds("gone").is_none(),
        "the premise: the control is no longer drawn"
    );
    assert_eq!(tooltip(cx), None, "its tooltip went with it");
}

// ---- Nested hover help ----------------------------------------------------------------------------------------------

/// The row's help in the nested hover help tests.
const ROW_HELP: &str = "Open this session";
/// The row's help once its session has changed (a session row's help follows its status).
const ROW_HELP_LATER: &str = "Stopped; open this session";
/// The help of the mark inside that row.
const MARK_HELP: &str = "Last activity 12:00";

/// A session row's shape, for the nested hover help tests: a row control with help of its own, holding a mark with
/// its own after a title, as the session list's age and live dot sit inside their row. The row is drawn while `row`
/// holds and the mark while `mark` does, and the row's help is whatever `row_help` holds when it is drawn. The row
/// stands 40 pixels in from the window's corner, so (1, 1) is over neither, and its 12-pixel left padding is over the
/// row alone.
fn nested_help(
    row: Rc<Cell<bool>>,
    mark: Rc<Cell<bool>>,
    row_help: Rc<Cell<&'static str>>,
) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyElement + 'static {
    move |_, _| {
        let line = div()
            .flex()
            .gap(px(8.))
            .child("Title")
            .when(mark.get(), |line| {
                line.child(crate::components::StatusMark::new(
                    "age",
                    "Age",
                    HoverHelp::tooltip(MARK_HELP),
                    Role::Status,
                    "2m",
                ))
            });
        div()
            .pt(px(40.))
            .pl(px(40.))
            .w(px(340.))
            .when(row.get(), |area| {
                area.child(
                    crate::components::ListRow::new(
                        "row",
                        "Session",
                        HoverHelp::tooltip(row_help.get()),
                        Role::Button,
                    )
                    .line(line),
                )
            })
            .into_any_element()
    }
}

/// The row's help as a cell [`nested_help`] reads, starting at [`ROW_HELP`].
fn row_help() -> Rc<Cell<&'static str>> {
    Rc::new(Cell::new(ROW_HELP))
}

/// Open [`nested_help`] with the row and its mark drawn, the row's help read from `help`, and the pointer resting over
/// neither.
fn open_nested<'a>(
    cx: &'a mut TestAppContext,
    help: Rc<Cell<&'static str>>,
) -> &'a mut VisualTestContext {
    let cx = open(
        cx,
        nested_help(Rc::new(Cell::new(true)), Rc::new(Cell::new(true)), help),
    );
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    cx
}

/// The mark's center, after checking the fixture's premise that the mark lies inside its row, without which the tests
/// would no longer be about nesting.
fn on_mark_in_row(cx: &mut VisualTestContext) -> gpui::Point<gpui::Pixels> {
    let on_mark = center(cx, "age");
    assert!(
        bounds(cx, "row").contains(&on_mark),
        "the premise: the mark lies inside the row"
    );
    on_mark
}

/// A point over the row alone: in its left padding, level with the mark.
fn on_row_only(cx: &mut VisualTestContext) -> gpui::Point<gpui::Pixels> {
    let (row, mark) = (bounds(cx, "row"), center(cx, "age"));
    assert!(
        mark.x > row.left() + px(12.),
        "the premise: the mark is clear of the row's padding"
    );
    point(row.left() + px(4.), mark.y)
}

/// A pointer that lands on a mark inside a row in one move (a fast mouse, the bridge's hover) makes the row and the
/// mark hovered on the same frame, and GPUI tells the row last. The mark's help is what the user pointed at: with the
/// last news winning, the row's help covered every mark's (the session row's live dot, age and stale cause).
/// Specified: from outside both, one move onto the mark shows the mark's help after the hover delay, and one move from
/// the mark back out of both takes it down.
#[gpui::test]
fn a_pointer_landing_on_a_mark_inside_a_row_shows_the_marks_help(cx: &mut TestAppContext) {
    let cx = open_nested(cx, row_help());
    assert_eq!(tooltip(cx), None, "the premise: no help shows");

    let on_mark = on_mark_in_row(cx);
    cx.simulate_mouse_move(on_mark, None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None, "nothing shows before the hover delay");
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some(MARK_HELP),
        "the mark's help, not the row's"
    );

    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None, "leaving both hid it");
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), None, "and nothing came back");
}

/// Moving between a mark and the row around it shows the help of whichever is under the pointer. The way back is the
/// case GPUI does not announce: the row was hovered all along, so only the mark hears that the pointer left it, and the
/// row's help never came back. The row's help on the way back is what it says then, not what it said when the pointer
/// first came onto it: a session row's help follows its status, which can change while the pointer rests on a mark.
/// Specified: resting on the row alone shows the row's help; moving onto the mark shows the mark's at once (a tooltip
/// is already showing); moving back onto the row alone shows the row's at once; and after the row's help changes
/// while the pointer is on the mark, moving back onto the row shows the new help.
#[gpui::test]
fn moving_between_a_mark_and_its_row_shows_the_help_under_the_pointer(cx: &mut TestAppContext) {
    let help = row_help();
    let cx = open_nested(cx, help.clone());
    let on_row = on_row_only(cx);
    cx.simulate_mouse_move(on_row, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some(ROW_HELP),
        "the premise: the row's help shows"
    );

    let on_mark = on_mark_in_row(cx);
    cx.simulate_mouse_move(on_mark, None, Modifiers::none());
    check(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some(MARK_HELP),
        "row to mark: the mark's help, at once"
    );

    cx.simulate_mouse_move(on_row, None, Modifiers::none());
    check(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some(ROW_HELP),
        "mark to row: the row's help, at once"
    );

    cx.simulate_mouse_move(on_mark, None, Modifiers::none());
    check(cx);
    help.set(ROW_HELP_LATER);
    redraw(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some(MARK_HELP),
        "the premise: the mark's help shows while the row's changes"
    );
    cx.simulate_mouse_move(on_row, None, Modifiers::none());
    check(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some(ROW_HELP_LATER),
        "mark to row: the row's help as it is now"
    );
}

/// A pointer move, a press and a release can reach the app in one update, before the move's hover news has settled:
/// the test bridge sends a click that way. The press must still put away the help of the control it lands on, the
/// innermost one, not the one around it; an in-app drive found a radio option's help showing right after a bridge
/// click on it. Specified: a move from outside onto a mark inside a row, a press and a release sent in one update leave
/// no help showing after the hover delay.
#[gpui::test]
fn a_press_in_the_same_update_as_the_move_onto_a_mark_puts_the_marks_help_away(
    cx: &mut TestAppContext,
) {
    let cx = open_nested(cx, row_help());
    let on_mark = on_mark_in_row(cx);
    move_and_click(cx, on_mark);
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), None, "the press put the mark's help away");
}

/// Send the move and click together, as the bridge does, so the move alone can't settle the
/// hover and replace a previous tooltip before the press arrives.
fn move_and_click(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>) {
    cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: at,
                pressed_button: None,
                modifiers: Modifiers::none(),
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::none(),
                click_count: 1,
            }),
            cx,
        );
    });
    check(cx);
}

/// A frame that brings a row and its mark under a still pointer (a scroll, a row appearing) tells GPUI's hover
/// listeners in drawing order, row first: the reverse of a pointer move's order, so a rule built for one alone gets the
/// other wrong. Specified: with the pointer resting where the mark will be, drawing the row shows the mark's help after
/// the hover delay.
#[gpui::test]
fn a_mark_drawn_under_a_still_pointer_shows_its_help_over_its_rows(cx: &mut TestAppContext) {
    let row = Rc::new(Cell::new(true));
    let cx = open(
        cx,
        nested_help(row.clone(), Rc::new(Cell::new(true)), row_help()),
    );
    let on_mark = center(cx, "age");
    row.set(false);
    redraw(cx);
    cx.simulate_mouse_move(on_mark, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        None,
        "the premise: nothing is under the pointer"
    );

    row.set(true);
    redraw(cx);
    assert!(
        bounds(cx, "age").contains(&on_mark),
        "the premise: the mark is drawn under the pointer"
    );
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some(MARK_HELP));
}

/// A mark that stops being drawn while the pointer rests on it (a session's live dot going when it stops) takes its
/// help with it, and no hover event says the pointer is now over the row alone. The same frame changes the row's help
/// (the row's words follow the session's status), and with the pointer still no move brings the new words, so the
/// row's help that comes back must be the one it was drawn with. Specified: the mark's help goes when the mark does,
/// and the row's new help shows after the hover delay.
#[gpui::test]
fn a_mark_no_longer_drawn_under_the_pointer_gives_its_row_its_help_back(cx: &mut TestAppContext) {
    let mark = Rc::new(Cell::new(true));
    let help = row_help();
    let cx = open(
        cx,
        nested_help(Rc::new(Cell::new(true)), mark.clone(), help.clone()),
    );
    let on_mark = center(cx, "age");
    cx.simulate_mouse_move(on_mark, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some(MARK_HELP),
        "the premise: the mark's help shows"
    );

    mark.set(false);
    help.set(ROW_HELP_LATER);
    redraw(cx);
    assert!(
        cx.debug_bounds("age").is_none() && bounds(cx, "row").contains(&on_mark),
        "the premise: the mark is gone and the pointer is over the row"
    );
    assert_eq!(tooltip(cx), None, "the mark's help went with it");
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some(ROW_HELP_LATER));
}

/// Two buttons side by side with help of their own, for the tests of a pointer moving inside one control.
fn two_buttons() -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyElement + 'static {
    |_, _| {
        div()
            .flex()
            .gap(px(8.))
            .child(Button::new(
                "save",
                "Save",
                HoverHelp::tooltip("Save the title"),
                Role::Button,
            ))
            .child(Button::new(
                "rename",
                "Rename",
                HoverHelp::tooltip("Give it a new title"),
                Role::Button,
            ))
            .into_any_element()
    }
}

/// Points inside the control drawn under `selector`, a few pixels either side of its center, for a pointer moving
/// within it.
fn inside(cx: &mut VisualTestContext, selector: &'static str) -> [gpui::Point<gpui::Pixels>; 3] {
    let at = bounds(cx, selector);
    let center = at.center();
    let points = [
        center,
        point(center.x + px(3.), center.y),
        point(center.x - px(3.), center.y),
    ];
    assert!(
        points.iter().all(|point| at.contains(point)),
        "the premise: every point is inside {selector}"
    );
    points
}

/// Every pointer move over a control with help reaches the layer manager now, and what keeps a move inside the same
/// control from acting is that its help is still the one the pointer calls for. Without that, each move over a showing
/// tooltip would show it again and redraw the window, the cost the cached list's tests guard against at another level.
/// Specified: moving inside a control while its help shows keeps that help and draws no frame.
#[gpui::test]
fn moving_inside_a_control_whose_help_shows_redraws_nothing(cx: &mut TestAppContext) {
    let cx = open(cx, two_buttons());
    let [first, _, third] = inside(cx, "save");
    cx.simulate_mouse_move(first, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some("Save the title"),
        "the premise: its help shows"
    );

    cx.update(|_, cx| crate::render_count::reset(cx));
    cx.simulate_mouse_move(third, None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Save the title"));
    assert_eq!(
        cx.update(|_, cx| crate::render_count::count("scene", cx)),
        0,
        "a move inside the control drew no frame"
    );
}

/// Why this matters: the old app's tooltip started its wait again on every pointer move inside a control, so help
/// shows only once the pointer has come to rest, not while the user is still moving across a wide control (a list row,
/// a long button) on the way to something else.
///
/// Specification: with the pointer resting inside a control for less than the hover delay, a move to another point of
/// the same control starts the delay again: nothing shows a full delay after the first rest began, and the help shows
/// once the pointer has rested a full delay after the move.
#[gpui::test]
fn moving_inside_a_control_while_its_help_waits_starts_the_wait_again(cx: &mut TestAppContext) {
    let cx = open(cx, two_buttons());
    let [first, _, third] = inside(cx, "save");
    let part = std::time::Duration::from_millis(200);
    cx.simulate_mouse_move(first, None, Modifiers::none());
    advance(cx, part);
    assert_eq!(tooltip(cx), None, "nothing shows yet");

    cx.simulate_mouse_move(third, None, Modifiers::none());
    advance(cx, layers::HOVER_DELAY - part);
    assert_eq!(
        tooltip(cx),
        None,
        "a full delay after the first rest, the move inside started the wait again"
    );
    advance(cx, part - std::time::Duration::from_millis(1));
    assert_eq!(tooltip(cx), None, "nothing just before the new wait ends");
    advance(cx, std::time::Duration::from_millis(1));
    assert_eq!(tooltip(cx).as_deref(), Some("Save the title"));
}

/// Why this matters: the old app placed ordinary help against its control, and below it with a gap that clears the
/// pointer's body when there is no room above (R-RKT1Z: the version at the top edge gets its
/// tooltip below, clear of the cursor). Help placed from the pointer instead lands wherever the pointer stopped, at the
/// top edge right under the cursor. Centering above a control with room is pinned by the beside tests' no-edge case.
///
/// Specification: with the pointer resting 3 pixels inside the top-left corner of `save`, which sits at the window's
/// top, its help shows below the button, the card's top 28 pixels (within 1) below the button's box inside its 1-pixel
/// border.
#[gpui::test]
fn pointer_help_at_the_top_edge_sits_below_its_control_clear_of_the_pointer(
    cx: &mut TestAppContext,
) {
    let cx = open(cx, two_buttons());
    let save = bounds(cx, "save");
    cx.simulate_mouse_move(save.origin + point(px(3.), px(3.)), None, Modifiers::none());
    wait_hover_delay(cx);
    redraw(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some("Save the title"),
        "the premise: its help shows"
    );
    let shown = cx.update(|window, cx| layers::shown_tooltip(window, cx));
    assert_eq!(
        shown.map(|shown| shown.side()),
        Some(layers::TooltipSide::Below)
    );
    let gap = bounds(cx, "tooltip-card").top() - (save.bottom() - px(1.));
    assert!(
        (gap - px(28.)).abs() <= px(1.),
        "a 28-pixel gap, not {gap:?}"
    );
}

/// How many bounds trackers ([`layers::TRACKER`]) the next frame draws.
fn trackers_in_next_frame(cx: &mut VisualTestContext) -> usize {
    cx.update(|_, cx| crate::render_count::reset(cx));
    redraw(cx);
    cx.update(|_, cx| crate::render_count::count(layers::TRACKER, cx))
}

/// Why this matters: every control with help is drawn in every frame, about 54 of them in the app, and an idle frame's
/// cost is being cut, so the tracker that records a control's bounds for placing its help must cost nothing on a
/// control whose help is not in play. The coordinator ruled on 2026-11-16 that an unhovered control draws exactly what
/// it drew before ordinary help was anchored to its control.
///
/// Specification: with two buttons with ordinary help drawn and the pointer on neither, a frame draws no bounds
/// tracker. With the pointer resting on one until its help shows, a frame draws exactly one, that control's.
#[gpui::test]
fn only_the_control_whose_help_waits_or_shows_draws_a_bounds_tracker(cx: &mut TestAppContext) {
    let cx = open(cx, two_buttons());
    assert_eq!(
        trackers_in_next_frame(cx),
        0,
        "no tracker while no help is in play"
    );

    let save = center(cx, "save");
    cx.simulate_mouse_move(save, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some("Save the title"),
        "the premise: its help shows"
    );
    assert_eq!(
        trackers_in_next_frame(cx),
        1,
        "only the showing help's control tracks"
    );
}

/// A press puts an enabled control's help away, as the old app's `tooltip.js` did on any `pointerdown`. It stays away while
/// the pointer rests there: a Settings section button's tooltip otherwise came back over the section it had just
/// opened. Specified: with a control's help showing, a click takes it down; a move inside the control and the hover
/// delay show nothing; moving onto the other control shows that one's help after the delay.
#[gpui::test]
fn a_press_puts_a_controls_help_away_while_the_pointer_rests_on_it(cx: &mut TestAppContext) {
    let cx = open(cx, two_buttons());
    let [first, second, _] = inside(cx, "save");
    cx.simulate_mouse_move(first, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some("Save the title"),
        "the premise: its help shows"
    );

    cx.simulate_click(first, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None, "the press put it away");
    cx.simulate_mouse_move(second, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        None,
        "resting on the control brought nothing back"
    );

    let on_rename = center(cx, "rename");
    cx.simulate_mouse_move(on_rename, None, Modifiers::none());
    check(cx);
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Give it a new title"));
}

/// A disabled button can't answer the click any other way. Show the reason on press, before
/// the delay or even the release. Moving within the button and pressing again keep it up.
#[gpui::test]
fn pressing_a_disabled_button_shows_its_reason_immediately(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Button::new(
            "save",
            "Save",
            HoverHelp::tooltip("Name required"),
            Role::Button,
        )
        .disabled(true)
        .into_any_element()
    });
    assert!(reports_unavailable(cx, "save"));
    let [first, second, _] = inside(cx, "save");
    cx.simulate_mouse_move(first, None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None, "the hover delay hasn't elapsed");
    cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Name required"));
    cx.simulate_mouse_up(first, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(second, None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Name required"));
    cx.simulate_click(second, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Name required"));
    key(cx, "escape");
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), None, "Escape cancelled even the original wait");
}

/// A busy button can still take focus. Keep it first in Tab order, with a different disabled
/// control beside it so a test can distinguish whose help is showing.
fn busy_scene(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let cx = open(cx, |_, _| {
        div()
            .flex()
            .child(
                Button::new("save", "Save", HoverHelp::tooltip("Saving"), Role::Button).busy(true),
            )
            .child(
                Button::new(
                    "remove",
                    "Remove",
                    HoverHelp::tooltip("Wait for Save"),
                    Role::Button,
                )
                .disabled(true),
            )
            .into_any_element()
    });
    assert!(reports_unavailable(cx, "save"));
    cx
}

/// Linux focuses a busy button on the primary press. That must neither dismiss a reason
/// the user was reading nor keep the reason on screen once the pointer leaves.
#[gpui::test]
fn pressing_a_busy_button_keeps_pointer_help_even_when_the_click_focuses_it(
    cx: &mut TestAppContext,
) {
    let cx = busy_scene(cx);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    let save = center(cx, "save");
    cx.simulate_mouse_move(save, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Saving"));
    assert_ne!(focused_id(cx).as_deref(), Some("save"));
    cx.simulate_click(save, Modifiers::none());
    redraw(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("save"));
    assert_eq!(tooltip(cx).as_deref(), Some("Saving"));
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), None);
}

/// After Tab the pointer may already be over the disabled button. A press there still needs
/// its explanation before the normal hover delay, without requiring another mouse move.
#[gpui::test]
fn a_stationary_press_after_tab_shows_the_disabled_buttons_help(cx: &mut TestAppContext) {
    let cx = busy_scene(cx);
    let remove = center(cx, "remove");
    cx.simulate_mouse_move(remove, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Wait for Save"));
    key(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("save"));
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Saving"));
    assert!(bounds(cx, "remove").contains(&remove));
    assert_eq!(cx.update(|window, _| window.mouse_position()), remove);
    cx.simulate_click(remove, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Wait for Save"));
    redraw(cx);
    let [_, nearby, _] = inside(cx, "remove");
    cx.simulate_mouse_move(nearby, None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Wait for Save"));
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None);
}

/// A press carries its own position. If the last move was on another button, showing that
/// button's help instead would tell the user why a different action isn't available.
#[gpui::test]
fn the_press_position_wins_over_the_last_hover(cx: &mut TestAppContext) {
    let cx = busy_scene(cx);
    let save = center(cx, "save");
    cx.simulate_mouse_move(save, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Saving"));
    let remove = center(cx, "remove");
    assert!(!bounds(cx, "save").contains(&remove));
    cx.simulate_mouse_down(remove, MouseButton::Left, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Wait for Save"));
}

/// With no hover yet GPUI may never report the leave. Send the move in the press's own
/// update so a redraw can't begin the hover in between and mask a stranded tooltip.
#[gpui::test]
fn leaving_before_the_first_hover_cancels_the_explanation(cx: &mut TestAppContext) {
    let cx = busy_scene(cx);
    let remove = center(cx, "remove");
    key(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("save"));
    assert!(bounds(cx, "remove").contains(&remove));
    let outside = point(px(1.), px(1.));
    assert!(!bounds(cx, "remove").contains(&outside));
    cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                button: MouseButton::Left,
                position: remove,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position: outside,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::none(),
            }),
            cx,
        );
    });
    check(cx);
    assert_eq!(cx.update(|window, _| window.mouse_position()), outside);
    assert_eq!(tooltip(cx), None);
}

/// An unavailable row's capture runs before its child's. The child takes the click,
/// so the parent must never show its reason, even briefly.
#[gpui::test]
fn pressing_an_enabled_child_dismisses_an_unavailable_rows_help(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        OptionRow::new(
            "row",
            "Open",
            HoverHelp::tooltip("Offline"),
            Role::ListBoxOption,
        )
        .disabled(true)
        .child(
            Button::new(
                "retry",
                "Retry",
                HoverHelp::tooltip("Connect again"),
                Role::Button,
            )
            .on_click(|_, _, _| {}),
        )
        .into_any_element()
    });
    assert!(reports_unavailable(cx, "row"));
    let retry = center(cx, "retry");
    assert!(bounds(cx, "row").contains(&retry));
    cx.simulate_mouse_move(retry, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Connect again"));
    cx.simulate_mouse_down(retry, MouseButton::Left, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx), None);
}

/// A press hands keyboard help to the pointer. Leaving the button must hide it even though
/// the keyboard is still there, unlike a move over the button without a press.
#[gpui::test]
fn pressing_a_busy_button_takes_over_its_focus_help(cx: &mut TestAppContext) {
    let cx = busy_scene(cx);
    key(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("save"));
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Saving"));
    let save = center(cx, "save");
    cx.simulate_mouse_move(save, None, Modifiers::none());
    cx.simulate_click(save, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Saving"));
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("save"));
    assert_eq!(tooltip(cx), None);
}

/// A disabled button can't take keyboard focus, but its reason must replace the other button's
/// focus help immediately, even when the move and click arrive together.
#[gpui::test]
fn pressing_a_disabled_button_replaces_another_buttons_focus_help(cx: &mut TestAppContext) {
    let cx = busy_scene(cx);
    key(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("save"));
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Saving"));
    let remove = center(cx, "remove");
    move_and_click(cx, remove);
    assert_eq!(tooltip(cx).as_deref(), Some("Wait for Save"));
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("save"));
    assert_eq!(tooltip(cx), None);
}

/// The first press dismisses help and starts the work. With no new hover or even a change
/// of wording to prompt a refresh, the second press must still see the busy state.
#[gpui::test]
fn pressing_again_after_save_became_busy_shows_help(cx: &mut TestAppContext) {
    let busy = Rc::new(Cell::new(false));
    let cx = open(cx, move |_, _| {
        let started = busy.clone();
        Button::new(
            "save",
            "Save",
            HoverHelp::tooltip("Save the title"),
            Role::Button,
        )
        .busy(busy.get())
        .on_click(move |_, _, _| started.set(true))
        .into_any_element()
    });
    let save = center(cx, "save");
    cx.simulate_mouse_move(save, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Save the title"));
    cx.simulate_click(save, Modifiers::none());
    redraw(cx);
    assert!(reports_unavailable(cx, "save"));
    assert!(bounds(cx, "save").contains(&save));
    assert_eq!(tooltip(cx), None);
    cx.simulate_click(save, Modifiers::none());
    check(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Save the title"));
}

/// A row can open a menu on the same press that requests an explanation. Opening the
/// menu must cancel that request before the deferred card can cover the menu.
#[gpui::test]
fn a_surrounding_menu_cancels_the_pressed_buttons_help(cx: &mut TestAppContext) {
    use crate::test_support::{button, drawn};
    use gpui::{AppContext as _, Context, FocusHandle, Render};

    struct Menu(FocusHandle);
    impl Render for Menu {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            layers::panel(cx)
                .w(px(160.))
                .child(button("action", &self.0))
        }
    }
    let cx = open(cx, |window, cx| {
        let anchor = layers::Anchor::for_element("row-menu", window, cx);
        div()
            .relative()
            .debug_selector(|| "row".into())
            .w(px(240.))
            .child(anchor.track())
            .child(
                Button::new("save", "Save", HoverHelp::tooltip("Offline"), Role::Button)
                    .disabled(true),
            )
            .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                let start = cx.focus_handle();
                let view = cx.new(|_| Menu(start.clone()));
                let menu = layers::Popover::menu(view, cx.focus_handle(), anchor.clone(), start);
                layers::open_popover(menu, &crate::focus::Mark::take(cx), window, cx)
                    .expect("menu opens");
            })
            .into_any_element()
    });
    let at = center(cx, "save");
    assert!(reports_unavailable(cx, "save"));
    assert!(bounds(cx, "row").contains(&at));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    check(cx);
    assert!(drawn(cx, "action"));
    assert_eq!(tooltip(cx), None);
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    wait_hover_delay(cx);
    assert!(drawn(cx, "action"));
    assert_eq!(tooltip(cx), None);
}

/// Each disabled control wires its own availability into shared help. A radio option
/// must win over the group's own help, including on a secondary press.
#[gpui::test]
fn disabled_controls_show_their_own_help_on_press(cx: &mut TestAppContext) {
    use crate::assets::Icon;
    use crate::components::{Checkbox, IconButton, MenuItem, Select};
    let cx = open(cx, |_, _| {
        div()
            .flex()
            .flex_col()
            .w(px(240.))
            .child(
                IconButton::new(
                    "add",
                    Icon::Add,
                    "Add",
                    HoverHelp::tooltip("Full"),
                    Role::Button,
                )
                .disabled(true),
            )
            .child(
                Checkbox::new(
                    "resume",
                    "Resume",
                    HoverHelp::tooltip("Stopped"),
                    Role::CheckBox,
                )
                .disabled(true),
            )
            .child(
                Select::new(
                    "mode",
                    "Mode",
                    HoverHelp::tooltip("No modes"),
                    Role::ComboBox,
                )
                .disabled(true),
            )
            .child(
                MenuItem::new(
                    "adjust",
                    Icon::Adjust,
                    "Adjust",
                    HoverHelp::tooltip("Locked"),
                    Role::MenuItem,
                )
                .disabled(true),
            )
            .child(
                OptionRow::new(
                    "row",
                    "Open",
                    HoverHelp::tooltip("Offline"),
                    Role::ListBoxOption,
                )
                .disabled(true)
                .child(div().child("Open")),
            )
            .child(
                MarkToggle::new(
                    "mark",
                    "Mark read",
                    HoverHelp::tooltip("Ended"),
                    Role::Button,
                )
                .mark(div().size(px(12.))),
            )
            .child(
                RadioGroup::new(
                    "theme",
                    "Theme",
                    HoverHelp::tooltip("Choose"),
                    Role::RadioGroup,
                )
                .option(RadioOption::new(
                    "Light",
                    HoverHelp::tooltip("Use light"),
                    false,
                ))
                .option(
                    RadioOption::new("Dark", HoverHelp::tooltip("Loading"), true).disabled(true),
                ),
            )
            .into_any_element()
    });
    for (id, reason) in [
        ("add", "Full"),
        ("resume", "Stopped"),
        ("mode", "No modes"),
        ("adjust", "Locked"),
        ("row", "Offline"),
        ("mark", "Ended"),
        ("theme-Dark", "Loading"),
    ] {
        assert!(reports_unavailable(cx, id));
        let at = center(cx, id);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        check(cx);
        assert_eq!(tooltip(cx), None, "cold hover over {id}");
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        check(cx);
        assert_eq!(tooltip(cx).as_deref(), Some(reason), "{id}");
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        wait_hover_delay(cx);
        assert_eq!(tooltip(cx), None);
    }
}

/// Launch on an incomplete form looks unavailable but answers a click itself. Its tooltip
/// must get out of the way of the explanation the handler gives.
#[gpui::test]
fn a_refused_button_answers_the_click_and_hides_help(cx: &mut TestAppContext) {
    let clicked = Rc::new(Cell::new(false));
    let seen = clicked.clone();
    let cx = open(cx, move |_, _| {
        let answered = seen.clone();
        Button::new(
            "launch",
            "Launch",
            HoverHelp::tooltip("Pick a host"),
            Role::Button,
        )
        .refused(true)
        .on_click(move |_, _, _| answered.set(true))
        .into_any_element()
    });
    let launch = center(cx, "launch");
    cx.simulate_mouse_move(launch, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some("Pick a host"));
    cx.simulate_click(launch, Modifiers::none());
    wait_hover_delay(cx);
    assert!(clicked.get());
    assert_eq!(tooltip(cx), None);
}

/// The value the host-sentence help tests below name: a direction override, markup-like text and a newline, which
/// would reverse, pose as formatting or forge a second line if they reached the tooltip raw.
const SPOOFED_HOST: &str = "a\u{202E}<b>\n";

/// [`SPOOFED_HOST`] as host text shows it: hidden characters escaped, the markup-like text left as the letters it is.
const SPOOFED_HOST_SHOWN: &str = "a<U+202E><b><U+000A>";

/// Hover help may name a host value (the agent mark's, the permission shield's), and R-07RYQ wants every host value the
/// GUI shows outside a terminal escaped, in accessible names too; a tooltip is the one surface the layer manager draws
/// on its own, so without a host form there a view would have to format a raw value into help text. Specified: hovering
/// a control whose help is a host sentence shows that help after the hover delay, drawn in the tooltip as one `Label`
/// node under the sentence's id, named with the host value escaped, and painting the value as a host sentence does,
/// whole and escaped inside its isolate, with no presentation-unsafe character anywhere else in the frame (an isolate
/// is one, but it is the sentence's own and draws as nothing); the tooltip's text, and `HoverHelp::description` (what
/// `with_hover_help` gives the control as its accessible description), are the sentence's accessible text. The
/// description the drawn control carries is not checked: GPUI's driver record has no description field, and the test
/// platform cannot switch on accessibility to read the tree.
#[gpui::test]
fn help_naming_a_host_value_draws_it_escaped_in_the_tooltip(cx: &mut TestAppContext) {
    let help = || {
        HoverHelp::sentence(
            HostSentence::new("agent-help")
                .text("Agent on ")
                .host(&HostText::from_host(SPOOFED_HOST)),
        )
    };
    let expected = format!("Agent on {SPOOFED_HOST_SHOWN}");
    assert_eq!(
        help().description().as_ref(),
        expected,
        "the description the control is given is the sentence's accessible text"
    );
    assert_eq!(
        HoverHelp::tooltip("Save it").description().as_ref(),
        "Save it",
        "and the app's own help describes the control as it always did"
    );

    let cx = open(cx, move |_, _| {
        Button::new("agent", "Agent", help(), Role::Button).into_any_element()
    });
    let at = center(cx, "agent");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some(expected.as_str()));

    let nodes = frame(cx);
    let Some(sentence) = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some("agent-help"))
    else {
        let ids: Vec<_> = nodes.iter().map(|node| &node.element_id).collect();
        panic!("the tooltip drew no host sentence; recorded ids: {ids:?}");
    };
    assert_eq!(nodes[sentence].role, Some(Role::Label));
    assert_eq!(nodes[sentence].label.as_deref(), Some(expected.as_str()));
    // Every node recorded below the sentence, at any depth: its text element.
    let inside = |mut index: usize| loop {
        match nodes[index].parent {
            Some(parent) if parent == sentence => return true,
            Some(parent) => index = parent,
            None => return false,
        }
    };
    let painted: Vec<String> = (0..nodes.len())
        .filter(|&index| inside(index))
        .flat_map(|index| nodes[index].texts.iter().map(|text| text.text.to_string()))
        .collect();
    assert!(
        painted
            .iter()
            .any(|text| paints_isolated(text, SPOOFED_HOST_SHOWN)),
        "the host value was painted whole and escaped, isolated: {painted:?}"
    );
    let unsafe_text: Vec<String> = nodes
        .iter()
        .flat_map(|node| node.texts.iter().map(|text| painted_words(&text.text)))
        .filter(|text| {
            text.chars()
                .any(farhelm_proto::text::is_presentation_unsafe)
        })
        .collect();
    assert!(
        unsafe_text.is_empty(),
        "no raw hidden character was painted: {unsafe_text:?}"
    );
}

/// Paragraph help is the agent mark's and the permission shield's form (CONTRACT/session-status-row.md), whose whole
/// text is also what a screen reader hears for those marks; a description that kept only the first paragraph would drop
/// the permission's meaning and the stored command, and a tooltip that merged the paragraphs into one node would read
/// as a run-on. How the paragraphs are laid out (wider, unclamped, a blank line apart) is pinned with the real text
/// system in `layers/tooltip_tests.rs`. Specified: hovering a control whose help is `HoverHelp::paragraphs` shows,
/// after the hover delay, every paragraph in the tooltip as a `Label` node of its own under its sentence's id, named
/// with its host values escaped, in the order given; the tooltip's text and the control's description are every
/// paragraph's accessible text, a blank line between each.
#[gpui::test]
fn help_in_paragraphs_shows_every_paragraph_and_describes_the_control_with_all_of_them(
    cx: &mut TestAppContext,
) {
    let help = || {
        HoverHelp::paragraphs([
            HostSentence::new("agent-help-mode").text("Codex — Guarded · Codex sandboxed auto"),
            HostSentence::new("agent-help-caveat").text("Your own allow rules can loosen it."),
            HostSentence::new("agent-help-command")
                .text("Launched with: ")
                .mono(&HostText::from_host(SPOOFED_HOST)),
        ])
    };
    let names = [
        "Codex — Guarded · Codex sandboxed auto".to_owned(),
        "Your own allow rules can loosen it.".to_owned(),
        format!("Launched with: {SPOOFED_HOST_SHOWN}"),
    ];
    let whole = names.join("\n\n");
    assert_eq!(
        help().description().as_ref(),
        whole,
        "the description the control is given is every paragraph, a blank line apart"
    );

    let cx = open(cx, move |_, _| {
        Button::new("agent", "Agent", help(), Role::Button).into_any_element()
    });
    let at = center(cx, "agent");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx).as_deref(), Some(whole.as_str()));

    let nodes = frame(cx);
    let drawn: Vec<usize> = ["agent-help-mode", "agent-help-caveat", "agent-help-command"]
        .iter()
        .map(|id| {
            match nodes
                .iter()
                .position(|node| node.element_id.as_deref() == Some(*id))
            {
                Some(index) => index,
                None => panic!("the tooltip drew no paragraph {id}"),
            }
        })
        .collect();
    for (index, name) in drawn.iter().zip(&names) {
        assert_eq!(nodes[*index].role, Some(Role::Label));
        assert_eq!(nodes[*index].label.as_deref(), Some(name.as_str()));
    }
    assert!(
        drawn.windows(2).all(|pair| pair[0] < pair[1]),
        "the paragraphs are drawn in the order given: {drawn:?}"
    );
}

// ---- Help on keyboard focus -----------------------------------------------------------------------------------------

/// Two buttons with help ("First help", "Second help"), then a plain keyboard stop on `plain` that has no help, in
/// that Tab order.
fn focus_scene(
    plain: gpui::FocusHandle,
) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyElement {
    move |_, _| {
        let stop = div().id("plain").size(px(20.));
        let stop = crate::focus::track(stop, &plain, crate::focus::OnPress::Control);
        div()
            .flex()
            .gap(px(8.))
            .child(Button::new(
                "first",
                "First",
                HoverHelp::tooltip("First help"),
                Role::Button,
            ))
            .child(Button::new(
                "second",
                "Second",
                HoverHelp::tooltip("Second help"),
                Role::Button,
            ))
            .child(stop)
            .into_any_element()
    }
}

/// Press `chord` and draw the frame it changes, which is where a control sees focus arrive.
fn key(cx: &mut VisualTestContext, chord: &str) {
    keys(cx, chord);
    redraw(cx);
}

/// Why this matters: R-G2PSX shows the session summary card "on keyboard focus" too, and the old app showed every
/// focus-visible control's help, so a keyboard user learns what a control does; a click focusing a control is not that
/// (pointer focus is not `:focus-visible`), and help popping up after every click would cover what was clicked.
///
/// Specification: Tab onto a control shows nothing before the hover delay and its help once it ends, placed by the old
/// rule against the control: centered across it, and below it with a 28-pixel gap, since there is no room above a
/// control at the window's top (measured from the box inside its 1-pixel border, as the focus coordinator records it);
/// with clicks set to focus controls, as on Linux, a click on another control, with the pointer then moved off it,
/// focuses it and shows no help however long focus rests there.
#[gpui::test]
fn keyboard_focus_shows_a_controls_help_after_the_delay_and_a_click_does_not(
    cx: &mut TestAppContext,
) {
    let plain = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let cx = open(cx, focus_scene(plain));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    key(cx, "tab");
    advance(
        cx,
        layers::HOVER_DELAY - std::time::Duration::from_millis(1),
    );
    assert_eq!(tooltip(cx), None, "nothing before the delay");
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), Some("First help".into()));
    let (first, card) = (bounds(cx, "first"), bounds(cx, "tooltip-card"));
    assert!(
        (card.center().x - first.center().x).abs() <= px(1.)
            && card.top() == (first.bottom() - px(1.) + px(28.)).round(),
        "centered below the control: {card:?} {first:?}"
    );

    let second = center(cx, "second");
    cx.simulate_click(second, Modifiers::none());
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    redraw(cx);
    wait_hover_delay(cx);
    wait_hover_delay(cx);
    let second_focused = crate::test_support::focused_id(cx).as_deref() == Some("second");
    assert!(
        second_focused,
        "the premise: the click focused the second control"
    );
    assert_eq!(tooltip(cx), None, "a click shows no focus help");
}

/// Why this matters: a pointer move inside a control starts its help's wait again only when the pointer began that
/// wait. Help keyboard focus asked for is focus's: it shows a delay after focus landed, and it stays when the pointer
/// leaves, as the old `tooltip.js` kept focus-owned help. A restart there would delay the help a keyboard user asked
/// for, and, begun again by the pointer, the help would no longer be focus's, so the pointer leaving would take it
/// down.
///
/// Specification: Tab onto a control starts its help's wait; the pointer coming onto the control 100 ms later and
/// moving inside it at 200 ms leaves that wait alone: nothing shows just before a full delay after the Tab, the help
/// shows then, and it stays when the pointer moves off to empty space.
#[gpui::test]
fn a_pointer_moving_over_a_control_leaves_a_wait_keyboard_focus_began(cx: &mut TestAppContext) {
    let plain = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let cx = open(cx, focus_scene(plain));
    let [onto, _, within] = inside(cx, "first");
    let part = std::time::Duration::from_millis(100);
    key(cx, "tab");
    assert_eq!(
        crate::test_support::focused_id(cx).as_deref(),
        Some("first"),
        "the premise: Tab focused the first control"
    );
    advance(cx, part);
    assert_eq!(tooltip(cx), None, "nothing shows yet");

    cx.simulate_mouse_move(onto, None, Modifiers::none());
    advance(cx, part);
    cx.simulate_mouse_move(within, None, Modifiers::none());
    advance(
        cx,
        layers::HOVER_DELAY - part - part - std::time::Duration::from_millis(1),
    );
    assert_eq!(tooltip(cx), None, "nothing just before the Tab's wait ends");
    advance(cx, std::time::Duration::from_millis(1));
    assert_eq!(
        tooltip(cx).as_deref(),
        Some("First help"),
        "shown a full delay after the Tab, the pointer's moves notwithstanding"
    );

    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    check(cx);
    assert_eq!(
        tooltip(cx).as_deref(),
        Some("First help"),
        "the help is still focus's: the pointer leaving keeps it"
    );
}

/// Why this matters: help a keyboard user called up must go with the focus that called it, as in the old app, and
/// once put away with Escape it must not keep coming back while the user stays on the control.
///
/// Specification: with focus help showing, Tab on to the next control shows that control's help at once (the grace a
/// hide leaves); Tab on to a stop without help takes it down; Shift+Tab back shows the help again; Escape puts it away,
/// and it stays away through further frames and delays while focus rests there; Shift+Tab to another control brings
/// that control's help back.
#[gpui::test]
fn focus_help_goes_with_focus_and_escape_keeps_it_down_until_focus_moves(cx: &mut TestAppContext) {
    let plain = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let cx = open(cx, focus_scene(plain));
    key(cx, "tab");
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), Some("First help".into()), "the premise");
    key(cx, "tab");
    assert_eq!(
        tooltip(cx),
        Some("Second help".into()),
        "the next control's, at once"
    );
    key(cx, "tab");
    assert_eq!(tooltip(cx), None, "focus left for a stop without help");
    key(cx, "shift-tab");
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        Some("Second help".into()),
        "back on the control"
    );

    key(cx, "escape");
    wait_hover_delay(cx);
    redraw(cx);
    assert_eq!(tooltip(cx), None, "Escape keeps it down while focus rests");
    key(cx, "shift-tab");
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        Some("First help".into()),
        "focus moving on brings help back"
    );
}

/// Why this matters: a press on empty space reaches no control, so help keyboard focus had called up used to stay over
/// the page after the user had gone back to the mouse. It shows wherever such a press leaves focus alone, as in a
/// dialog that keeps focus on it; where the press moves focus, the help goes with it.
///
/// Specification: in such a dialog, a press on its empty space takes down the focused control's help, and focus stays;
/// the help stays down however long focus rests there. The same press while the next control's help still waits keeps
/// that from showing. Focus landing on either control once more shows its help again.
#[gpui::test]
fn a_press_on_empty_space_puts_focus_help_away(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let (one, two) = (handle(cx), handle(cx));
    let controls = vec![("one", one.clone()), ("two", two.clone())];
    open_dialog(cx, controls, &one);
    // Inside the panel's padding, over neither button.
    let empty = bounds(cx, "panel").origin + point(px(4.), px(4.));
    let press_empty = |cx: &mut VisualTestContext, holder: &gpui::FocusHandle| {
        cx.simulate_click(empty, Modifiers::none());
        redraw(cx);
        assert!(focused(cx, holder), "the dialog kept focus");
        assert_eq!(tooltip(cx), None, "the press put the help away");
        wait_hover_delay(cx);
        redraw(cx);
        assert_eq!(tooltip(cx), None, "resting focus brings nothing back");
    };
    key(cx, "tab");
    wait_hover_delay(cx);
    assert!(tooltip(cx).is_some(), "the premise: focus shows help");
    press_empty(cx, &two);

    key(cx, "shift-tab");
    advance(cx, layers::HOVER_DELAY / 2);
    assert_eq!(tooltip(cx), None, "nothing shows before the delay ends");
    press_empty(cx, &one);

    for (landing, holder) in [("tab", &two), ("shift-tab", &one)] {
        key(cx, landing);
        wait_hover_delay(cx);
        assert!(focused(cx, holder));
        assert!(tooltip(cx).is_some(), "focus landing again shows help");
    }
}

/// Why this matters: the pointer and keyboard focus can each call for help at once, and two tooltips would cover each
/// other; the old app kept one, the latest call's, and kept focus-called help when the pointer merely left.
///
/// Specification: with the pointer's help showing for the second control, Tab onto the first shows the first's help in
/// its place; the pointer resting on the first and then leaving it for empty space keeps that help (focus owns it);
/// the pointer coming onto the second control shows the second's instead. One tooltip shows throughout.
#[gpui::test]
fn pointer_and_focus_help_share_one_tooltip_and_the_latest_call_wins(cx: &mut TestAppContext) {
    let plain = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let cx = open(cx, focus_scene(plain));
    let second = center(cx, "second");
    cx.simulate_mouse_move(second, None, Modifiers::none());
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        Some("Second help".into()),
        "the premise: pointer help"
    );
    key(cx, "tab");
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        Some("First help".into()),
        "focus help took its place"
    );
    let first = center(cx, "first");
    cx.simulate_mouse_move(first, None, Modifiers::none());
    wait_hover_delay(cx);
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
    redraw(cx);
    assert_eq!(
        tooltip(cx),
        Some("First help".into()),
        "the pointer leaving the focused control keeps its help"
    );
    let second = center(cx, "second");
    cx.simulate_mouse_move(second, None, Modifiers::none());
    redraw(cx);
    assert_eq!(
        tooltip(cx),
        Some("Second help".into()),
        "the pointer's call is the latest"
    );
}

/// Why this matters: a button can be disabled under the user's focus by its own action (Send while sending, Clear
/// while clearing), and focus then moves on without any key; help it called up must not stay behind, owned by focus
/// nothing holds any more; and focus coming back to it once it is enabled must count as a landing, which it would not
/// if the layer manager still took the button for the control last holding focus.
///
/// Specification: with a button's focus help showing, the button becoming disabled sends focus to the stop beside it,
/// the window's home, which has no help, and the help goes; then, with no key pressed since the Tab, the button
/// enabled again and given focus from code in the same update (as an owner hands focus back to the control it
/// re-enables) shows its help after the delay.
#[gpui::test]
fn focus_help_goes_when_its_control_is_disabled_under_focus(cx: &mut TestAppContext) {
    let (plain, disabled) = (
        cx.update(|cx| cx.focus_handle().tab_stop(true)),
        Rc::new(Cell::new(false)),
    );
    let first_focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let (off, home, owned) = (disabled.clone(), plain.clone(), first_focus.clone());
    let cx = open(cx, move |_, _| {
        let stop = crate::focus::track(
            div().id("plain").size(px(20.)),
            &plain,
            crate::focus::OnPress::Control,
        );
        let first = Button::new(
            "first",
            "First",
            HoverHelp::tooltip("First help"),
            Role::Button,
        )
        .focus(&owned);
        div()
            .flex()
            .child(first.disabled(off.get()))
            .child(stop)
            .into_any_element()
    });
    key(cx, "tab");
    wait_hover_delay(cx);
    assert_eq!(tooltip(cx), Some("First help".into()), "the premise");
    // Home, so that focus lost by the disabled button recovers there rather than to nothing.
    cx.update(|window, cx| crate::focus::set_home(Some(&home), window, cx));
    disabled.set(true);
    redraw(cx);
    redraw(cx);
    assert_eq!(
        crate::test_support::focused_id(cx).as_deref(),
        Some("plain"),
        "the premise: focus moved to the stop without help"
    );
    assert_eq!(tooltip(cx), None, "the help went with the focus");

    cx.update(|window, cx| {
        disabled.set(false);
        let mark = crate::focus::Mark::take(cx);
        crate::focus::focus_control(&first_focus, &mark, window, cx);
    });
    redraw(cx);
    wait_hover_delay(cx);
    assert_eq!(
        tooltip(cx),
        Some("First help".into()),
        "focus back on the enabled button lands"
    );
}
