//! Drive range sweeps through the same pointer dispatch as the existing grip drags. The painted marks and the
//! stored selection distinguish canceled gestures from a row click that merely happened to open the same session.

use std::time::Duration;

use farhelm_proto::ui_channel::{Preferences, SIDEBAR_WIDTH_RANGE};
use gpui::{
    InputEvent, KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseUpEvent, Pixels, Point,
    TestAppContext, VisualTestContext, point, px,
};

use super::environment_tests::{Provider, connected, environment_host};
use super::groups_tests::{group, grouped_snapshot};
use super::marking::{CLEAR_ID, COUNT_ID, MENU_ID, MENU_TOGGLE_ID};
use super::marking_tests::{click_with, count, ctrl, fleet, markers, open_list, stored};
use super::tests::{
    acknowledge_commands, change, listing, listing_meta, preferences_state, row_order, selected,
    session,
};
use super::{bulk, delete_notice};
use crate::hosts::tests::{host, hosts};
use crate::launcher::view_tests::with_real_text_system;
use crate::test_support::{self, drawn, frame};

fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..Modifiers::default()
    }
}

/// Rest the pointer before pressing. That lets the list enter its normal order hold, as it does for a user.
fn press(cx: &mut VisualTestContext, selector: &'static str, mods: Modifiers) -> Point<Pixels> {
    let at = test_support::center(cx, selector);
    cx.simulate_mouse_move(at, None, mods);
    cx.simulate_mouse_down(at, MouseButton::Left, mods);
    test_support::settle(cx);
    at
}

/// Read the current element position on each move, including after a push or a scroll.
fn drag_to(cx: &mut VisualTestContext, selector: &'static str, mods: Modifiers) -> Point<Pixels> {
    let at = test_support::center(cx, selector);
    cx.simulate_mouse_move(at, Some(MouseButton::Left), mods);
    test_support::settle(cx);
    at
}

fn release(cx: &mut VisualTestContext, at: Point<Pixels>, mods: Modifiers) {
    cx.simulate_mouse_up(at, MouseButton::Left, mods);
    test_support::settle(cx);
}

/// A sweep owns the range until release. Letting go of Shift while still holding the mouse must not let M
/// remove the focused row from that range.
#[gpui::test]
fn m_leaves_a_sweep_alone(cx: &mut TestAppContext) {
    let (_fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d"]));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    press(cx, "session-row-b", shift());
    let at = drag_to(cx, "session-row-d", Modifiers::none());
    assert_eq!(markers(cx), ["b", "c", "d"]);
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-row-b")
    );
    test_support::keys(cx, "m");
    assert_eq!(markers(cx), ["b", "c", "d"]);
    release(cx, at, Modifiers::none());
    assert_eq!(markers(cx), ["b", "c", "d"]);
}

/// The press is the anchor, even when a different session is open. Moving back shrinks the range and returning to
/// the source ends with that row alone. A later press outside the rows must not revive the original button click.
#[gpui::test]
fn a_sweep_shrinks_back_to_its_start_without_leaving_a_click(cx: &mut TestAppContext) {
    let (_fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d"]));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    click_with(cx, "session-row-a", ctrl());
    assert_eq!(markers(cx), ["a"]);
    press(cx, "session-row-b", shift());
    drag_to(cx, "session-row-d", shift());
    assert_eq!(markers(cx), ["b", "c", "d"]);
    drag_to(cx, "session-row-c", shift());
    assert_eq!(markers(cx), ["b", "c"]);
    let at = drag_to(cx, "session-row-b", shift());
    assert_eq!(markers(cx), ["b"]);
    release(cx, at, Modifiers::none());
    assert_eq!(markers(cx), ["b"]);
    assert_eq!(selected(cx).as_deref(), Some("a"));

    // The original press was over b. A later click from the list's empty space to b has no row press to finish.
    let view = test_support::bounds(cx, "session-rows");
    let empty = point(view.center().x, view.bottom() - px(10.));
    assert!(empty.y > test_support::bounds(cx, "session-row-d").bottom());
    cx.simulate_mouse_move(empty, None, Modifiers::none());
    cx.simulate_mouse_down(empty, MouseButton::Left, Modifiers::none());
    release(cx, at, Modifiers::none());
    assert_eq!(markers(cx), ["b"], "there was no leftover click");
    assert_eq!(selected(cx).as_deref(), Some("a"));
}

/// A sandbox adds a line to the marked bar at minimum width. Starting at each of the three heights in this fixture
/// (title, ordinary bar, wrapped bar), the sweep keeps that height until release, even as the sandbox enters and
/// leaves the range. Otherwise the bar itself can change which row the user ends up marking.
#[test]
fn a_sweep_keeps_the_heading_height_until_release() {
    with_real_text_system(|cx| {
        let preferences = preferences_state(Preferences {
            sidebar_width: Some(*SIDEBAR_WIDTH_RANGE.start()),
            ..Preferences::default()
        });
        let registry = hosts(&[
            host(1, "local", connected()),
            environment_host(Provider::Sandbox, connected()),
        ]);
        let rows = [
            session("a").host(1),
            session("b").host(1),
            session("c").host(2),
        ];
        let (_fake, _list, cx) = open_list(
            cx,
            vec![listing(&["a", "b", "c"], &rows), preferences, registry],
        );
        let rows = |cx: &mut VisualTestContext| {
            ["session-row-a", "session-row-b", "session-row-c"]
                .map(|id| test_support::bounds(cx, id))
        };
        let title = rows(cx);
        click_with(cx, "session-row-b", ctrl());
        let ordinary = rows(cx);
        click_with(cx, "session-row-c", ctrl());
        let wrapped = rows(cx);
        let suspend = "session-marked-suspend";
        assert!(drawn(cx, suspend));
        assert!(
            wrapped[0].top() > ordinary[0].top(),
            "the sandbox buttons wrap"
        );
        assert_ne!(title, wrapped);
        // Clear only accepts a press once the marked bar has been shown.
        test_support::show_next_frame(cx);
        click_with(cx, CLEAR_ID, Modifiers::none());
        assert_eq!(rows(cx), title);

        // One pixel into c, where even a small change of height can turn c into b.
        let at = point(title[2].center().x, title[2].top() + px(1.));
        press(cx, "session-row-b", shift());
        cx.simulate_mouse_move(at, Some(MouseButton::Left), shift());
        test_support::settle(cx);
        assert_eq!(rows(cx), title);
        assert_eq!(markers(cx), ["b", "c"]);
        assert_eq!(count(cx).as_deref(), Some("2 marked"));
        for id in [
            super::NEW_ID,
            suspend,
            bulk::STOP_ID,
            bulk::DELETE_ID,
            MENU_TOGGLE_ID,
            CLEAR_ID,
        ] {
            assert!(!drawn(cx, id), "only the count should show, found {id}");
        }
        release(cx, at, shift());
        assert_eq!(markers(cx), ["b", "c"]);
        assert_eq!(rows(cx), wrapped);
        assert!(drawn(cx, suspend));

        press(cx, "session-row-b", shift());
        drag_to(cx, "session-row-a", shift());
        assert_eq!(rows(cx), wrapped);
        assert!(drawn(cx, suspend));
        assert_eq!(markers(cx), ["a", "b"]);
        test_support::keys(cx, "escape");
        assert_eq!(markers(cx), ["b", "c"]);
        assert_eq!(rows(cx), wrapped);
        release(cx, wrapped[0].center(), shift());

        click_with(cx, "session-row-c", ctrl());
        assert_eq!(markers(cx), ["b"]);
        assert_eq!(rows(cx), ordinary);
        assert!(!drawn(cx, suspend));
        press(cx, "session-row-b", shift());
        let at = drag_to(cx, "session-row-c", shift());
        assert_eq!(markers(cx), ["b", "c"]);
        assert_eq!(rows(cx), ordinary);
        assert!(!drawn(cx, suspend));
        release(cx, at, shift());
        assert_eq!(markers(cx), ["b", "c"]);
        assert_eq!(rows(cx), wrapped);
        assert!(drawn(cx, suspend));
    });
}

/// Even with the bar's height fixed, a wider count could move controls onto a clipped line. Every button keeps
/// its original bounds through the extra digit. The ordinary bar uses the new text width again on release.
#[test]
fn a_longer_count_moves_no_marked_bar_control() {
    with_real_text_system(|cx| {
        let keys = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
        let (_fake, _list, cx) = super::bulk_tests::open_list(cx, fleet(&keys));
        cx.simulate_resize(gpui::size(px(1200.), px(1400.)));
        test_support::settle(cx);
        assert_eq!(selected(cx).as_deref(), Some("a"));
        click_with(cx, "session-row-i", shift());
        assert_eq!(count(cx).as_deref(), Some("9 marked"));
        let layout = |cx: &mut VisualTestContext| {
            [
                COUNT_ID,
                bulk::STOP_ID,
                bulk::DELETE_ID,
                MENU_TOGGLE_ID,
                CLEAR_ID,
                "session-row-a",
                "session-row-j",
            ]
            .map(|id| test_support::bounds(cx, id))
        };
        let before = layout(cx);
        press(cx, "session-row-a", shift());
        let at = drag_to(cx, "session-row-j", shift());
        assert_eq!(count(cx).as_deref(), Some("10 marked"));
        assert_eq!(layout(cx), before);
        release(cx, at, shift());
        assert_eq!(count(cx).as_deref(), Some("10 marked"));
        assert!(test_support::bounds(cx, COUNT_ID).size.width > before[0].size.width);
    });
}

/// A press alone is still a possible Shift-click. If the only marked row goes away before movement, the
/// sweep must hold the restored title's height and show only the count, even though the press saw a bar.
#[gpui::test]
fn a_sweep_uses_the_heading_at_first_movement(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d"]));
    click_with(cx, "session-row-d", ctrl());
    press(cx, "session-row-b", shift());
    assert!(drawn(cx, CLEAR_ID));
    fake.push(change(
        listing_meta(&["a", "b", "c"], 3, false),
        &[],
        &["d"],
    ));
    test_support::settle(cx);
    assert!(drawn(cx, super::NEW_ID));
    let row = test_support::bounds(cx, "session-row-c");
    let at = drag_to(cx, "session-row-c", shift());
    assert_eq!(test_support::bounds(cx, "session-row-c"), row);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert!(!drawn(cx, CLEAR_ID));
    release(cx, at, shift());
    assert!(drawn(cx, CLEAR_ID));
    assert_eq!(markers(cx), ["b", "c"]);
}

/// A Delete notice can arrive without any change to the listing. The range must still track the row the notice
/// pushes under the pointer, including a row already visited on the way down.
#[gpui::test]
fn a_notice_moves_the_rows_under_a_still_sweep(cx: &mut TestAppContext) {
    let (_fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d", "e"]));
    assert!(!drawn(cx, delete_notice::BAND_ID));
    press(cx, "session-row-a", shift());
    drag_to(cx, "session-row-c", shift());
    drag_to(cx, "session-row-d", shift());
    let at = drag_to(cx, "session-row-e", shift());
    assert_eq!(markers(cx), ["a", "b", "c", "d", "e"]);
    cx.update(|_, cx| super::delete_notice_tests::text_only("Checkout kept".into(), None, cx));
    test_support::settle(cx);
    assert!(drawn(cx, delete_notice::BAND_ID));
    let ids = [
        "session-row-a",
        "session-row-b",
        "session-row-c",
        "session-row-d",
    ];
    let end = ids
        .into_iter()
        .position(|id| test_support::bounds(cx, id).contains(&at))
        .expect("an earlier row moved under the pointer");
    let expected = &["a", "b", "c", "d"][..=end];
    assert_eq!(markers(cx), expected);
    release(cx, at, shift());
    assert_eq!(markers(cx), expected);
}

/// Keeping a button mounted must neither lose focus nor run its old action on the changing selection. Start
/// with focus on each control before the first movement, and check both the local actions and the helm traffic.
#[gpui::test]
fn a_sweep_keeps_the_focused_bar_control_inert(cx: &mut TestAppContext) {
    const SUSPEND_ID: &str = "session-marked-suspend";
    for (id, tab) in [
        (MENU_TOGGLE_ID, None),
        (CLEAR_ID, Some("tab")),
        (bulk::DELETE_ID, Some("shift-tab")),
        (SUSPEND_ID, Some("shift-tab shift-tab")),
    ] {
        let mut state = fleet(&["a", "b", "c"]);
        if id == SUSPEND_ID {
            // All three sessions share the sandbox. Suspend applies to either selection, so a missing
            // activity check during the sweep cannot be explained by the host no longer being marked.
            state.push(super::environment_tests::registry(&environment_host(
                Provider::Sandbox,
                connected(),
            )));
        }
        let (mut fake, list, cx) = super::bulk_tests::open_list(cx, state);
        click_with(cx, "session-row-a", ctrl());
        assert_eq!(markers(cx), ["a"]);
        press(cx, "session-row-b", shift());
        let menu = cx.update(|_, cx| list.read(cx).marking.menu_focus().clone());
        test_support::request_focus(cx, &menu);
        if let Some(tab) = tab {
            test_support::keys(cx, tab);
        }
        assert_eq!(test_support::focused_id(cx).as_deref(), Some(id));
        acknowledge_commands(&mut fake);
        let at = drag_to(cx, "session-row-c", shift());
        assert_eq!(markers(cx), ["b", "c"]);
        for key in ["enter", "space", "down"] {
            assert_eq!(test_support::focused_id(cx).as_deref(), Some(id));
            test_support::keys(cx, key);
            assert_eq!(test_support::focused_id(cx).as_deref(), Some(id));
            assert_eq!(markers(cx), ["b", "c"]);
            assert!(!drawn(cx, MENU_ID) && !drawn(cx, "prompt"));
            assert!(fake.commands().is_empty(), "{key} on {id}");
        }
        release(cx, at, shift());
        assert_eq!(markers(cx), ["b", "c"]);
        test_support::keys(cx, "enter");
        match id {
            MENU_TOGGLE_ID => assert!(drawn(cx, MENU_ID)),
            CLEAR_ID => assert!(markers(cx).is_empty()),
            bulk::DELETE_ID => assert!(drawn(cx, "prompt")),
            SUSPEND_ID => {
                super::environment_tests::one(
                    &mut fake,
                    farhelm_helm_client::Method::Get,
                    "/api/sessions?host=2",
                );
            }
            _ => unreachable!(),
        }
    }
}

/// A key can reach the released bar before the user sees it. Even when the final selection matches the one
/// shown before the sweep, Clear and both ways of opening ⋯ must wait for a new presentation (R-AE8SZ).
#[gpui::test]
fn a_sweeps_clear_and_menu_wait_for_the_released_bar_to_be_shown(cx: &mut TestAppContext) {
    for (id, key) in [
        (CLEAR_ID, "enter"),
        (MENU_TOGGLE_ID, "enter"),
        (MENU_TOGGLE_ID, "down"),
    ] {
        let (_fake, list, cx) = open_list(cx, fleet(&["a", "b", "c"]));
        click_with(cx, "session-row-b", ctrl());
        click_with(cx, "session-row-c", ctrl());
        test_support::show_next_frame(cx);
        assert_eq!(markers(cx), ["b", "c"]);
        press(cx, "session-row-b", shift());
        let menu = cx.update(|_, cx| list.read(cx).marking.menu_focus().clone());
        test_support::request_focus(cx, &menu);
        if id == CLEAR_ID {
            test_support::keys(cx, "tab");
        }
        drag_to(cx, "session-row-a", shift());
        assert_eq!(markers(cx), ["a", "b"]);
        let at = drag_to(cx, "session-row-c", shift());
        test_support::show_next_frame(cx);
        assert_eq!(markers(cx), ["b", "c"]);
        assert_eq!(test_support::focused_id(cx).as_deref(), Some(id));

        // MouseUp redraws the ordinary bar. Raw keys leave its presentation callbacks pending.
        release(cx, at, shift());
        test_support::press(cx, key, false);
        test_support::release(cx, key);
        assert_eq!(markers(cx), ["b", "c"], "early {key} on {id}");
        assert!(!drawn(cx, MENU_ID), "early {key} on {id}");
        assert_eq!(test_support::focused_id(cx).as_deref(), Some(id));

        test_support::keys(cx, key);
        if id == CLEAR_ID {
            assert!(markers(cx).is_empty());
        } else {
            assert!(drawn(cx, MENU_ID), "presented {key} on {id}");
        }
    }
}

/// A failed host lookup normally disables Stop, dropping its focus. During a sweep the last bar stays in
/// place, including its focus and appearance. Only the bar drawn for the released selection shows the failure.
#[gpui::test]
fn a_sweep_defers_disabling_the_focused_stop_button(cx: &mut TestAppContext) {
    let stop_disabled = |cx: &mut VisualTestContext| {
        frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(bulk::STOP_ID))
            .expect("the bar still offers Stop")
            .disabled
    };
    let mut state = fleet(&["a", "b", "c"]);
    state.push(super::menu_tests::plain_hosts());
    let (mut fake, list, cx) = open_list(cx, state);
    click_with(cx, "session-row-a", ctrl());
    assert_eq!(markers(cx), ["a"]);
    press(cx, "session-row-b", shift());
    let menu = cx.update(|_, cx| list.read(cx).marking.menu_focus().clone());
    test_support::request_focus(cx, &menu);
    test_support::keys(cx, "shift-tab shift-tab");
    assert_eq!(test_support::focused_id(cx).as_deref(), Some(bulk::STOP_ID));
    assert!(!stop_disabled(cx));
    let at = drag_to(cx, "session-row-c", shift());
    assert_eq!(markers(cx), ["b", "c"]);
    super::environment_delete_tests::push_failed_hosts_read(&mut fake, cx);
    assert!(!stop_disabled(cx));
    assert_eq!(test_support::focused_id(cx).as_deref(), Some(bulk::STOP_ID));
    release(cx, at, shift());
    assert!(stop_disabled(cx), "the failed registry now withholds Stop");
}

/// Why this matters: the wheel moves the rows under a held, still pointer too. A range that did not follow it covered
/// other sessions than the ones the pointer had passed.
///
/// Specified: the pointer rests in the middle of a row during a sweep, and each turn of the wheel moves the list by one
/// row. The range goes up to the row then under the pointer every time, also on the way back over rows it already had.
#[gpui::test]
fn the_wheel_moves_the_range_under_a_still_pointer(cx: &mut TestAppContext) {
    let keys: Vec<&'static str> = (0..40)
        .map(|index| -> &'static str { format!("s{index:02}").leak() })
        .collect();
    let (_fake, list, cx) = open_list(cx, fleet(&keys));
    press(cx, "session-row-s01", shift());
    let at = drag_to(cx, "session-row-s04", shift());
    let row = test_support::bounds(cx, "session-row-s04").top()
        - test_support::bounds(cx, "session-row-s03").top();
    let mut wheel = |rows: f32, last: usize| {
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), row * -rows)),
            ..Default::default()
        });
        test_support::settle(cx);
        let marked: Vec<_> = keys
            .iter()
            .copied()
            .filter(|key| stored(&list, key, cx))
            .collect();
        assert_eq!(marked, keys[1..=last], "up to s{last:02}");
    };
    wheel(0., 4);
    wheel(1., 5);
    wheel(1., 6);
    wheel(1., 7);
    wheel(-1., 6);
    wheel(-1., 5);
}

/// GPUI can still have an unrelated plain press pending after a lost release. Ending a sweep on that old row must
/// preserve the range and the open session, even if the stale press would otherwise open the old row.
#[gpui::test]
fn a_sweep_release_cannot_finish_an_older_plain_press(cx: &mut TestAppContext) {
    let (_fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c"]));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    press(cx, "session-row-c", Modifiers::none());
    // The first MouseUp never reaches the window. Pressing again at b does not replace c's native pending press.
    press(cx, "session-row-b", shift());
    let at = drag_to(cx, "session-row-c", shift());
    assert_eq!(markers(cx), ["b", "c"]);
    release(cx, at, Modifiers::none());
    assert_eq!(markers(cx), ["b", "c"]);
    assert_eq!(selected(cx).as_deref(), Some("a"));
}

/// A lost press on Clear or ⋯ can survive redraws. The sweep's release must both leave the bar alone and
/// retire the old press. Otherwise the next unrelated release over the button can still finish the click.
#[gpui::test]
fn a_sweep_release_on_the_bar_cannot_finish_an_older_clear_press(cx: &mut TestAppContext) {
    for (selector, cancelled) in [(CLEAR_ID, false), (MENU_TOGGLE_ID, false), (CLEAR_ID, true)] {
        let (_fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c"]));
        click_with(cx, "session-row-a", ctrl());
        assert_eq!(markers(cx), ["a"]);
        press(cx, selector, Modifiers::none());
        press(cx, "session-row-b", shift());
        drag_to(cx, "session-row-c", shift());
        assert_eq!(markers(cx), ["b", "c"]);
        drag_to(cx, selector, shift());
        assert_eq!(markers(cx), ["a", "b"], "the top edge clamped to a");
        let expected: &[_] = if cancelled {
            test_support::keys(cx, "escape");
            assert_eq!(
                markers(cx),
                ["a"],
                "Escape restored the marks before MouseUp"
            );
            &["a"]
        } else {
            &["a", "b"]
        };
        let at = test_support::center(cx, selector);
        release(cx, at, Modifiers::none());
        assert_eq!(
            markers(cx),
            expected,
            "the release did not activate {selector}"
        );
        assert!(!drawn(cx, MENU_ID));
        assert_eq!(selected(cx).as_deref(), Some("a"));

        // No intervening MouseUp. Even one elsewhere would clear the pending press and hide the bug.
        press(cx, "session-row-c", Modifiers::none());
        let at = test_support::center(cx, selector);
        release(cx, at, Modifiers::none());
        assert_eq!(
            markers(cx),
            expected,
            "the next release did not activate {selector}"
        );
        assert!(!drawn(cx, MENU_ID));
        assert_eq!(selected(cx).as_deref(), Some("a"));
    }
}

/// With no crossing, Shift still ranges from the open session. Dragging without Shift has no marking behavior.
#[gpui::test]
fn a_press_that_stays_in_its_row_is_a_shift_click_and_plain_drag_is_inert(cx: &mut TestAppContext) {
    let (_fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d"]));
    let at = press(cx, "session-row-c", shift());
    let at = at + point(px(2.), px(0.));
    cx.simulate_mouse_move(at, Some(MouseButton::Left), shift());
    release(cx, at, shift());
    assert_eq!(markers(cx), ["a", "b", "c"]);
    for mods in [Modifiers::none(), ctrl()] {
        press(cx, "session-row-b", mods);
        let at = drag_to(cx, "session-row-d", mods);
        release(cx, at, mods);
        assert_eq!(markers(cx), ["a", "b", "c"]);
        assert_eq!(selected(cx).as_deref(), Some("a"));
    }
}

/// Escape, a lost release and disappearance of the source all roll back to the same previously marked row. The
/// late MouseUp over the source after cancellation must never toggle a mark or open the source session.
#[gpui::test]
fn an_interrupted_sweep_restores_marks_and_rejects_the_late_release(cx: &mut TestAppContext) {
    for cancel in ["escape", "shift-escape", "lost release", "deleted source"] {
        let (mut fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d"]));
        click_with(cx, "session-row-d", ctrl());
        assert_eq!(markers(cx), ["d"]);
        press(cx, "session-row-b", shift());
        let at = drag_to(cx, "session-row-c", shift());
        assert_eq!(markers(cx), ["b", "c"], "{cancel}: the sweep started");
        match cancel {
            "escape" => {
                assert_eq!(
                    test_support::focused_id(cx).as_deref(),
                    Some("session-row-b")
                );
                test_support::keys(cx, "escape");
                cx.simulate_event(KeyDownEvent {
                    native_key: None,
                    keystroke: Keystroke::parse("escape").unwrap(),
                    is_held: true,
                    prefer_character_input: false,
                });
            }
            "shift-escape" => test_support::keys(cx, "shift-escape"),
            "lost release" => cx.simulate_mouse_move(at, None, shift()),
            "deleted source" => {
                fake.push(change(
                    listing_meta(&["a", "c", "d"], 3, false),
                    &[],
                    &["b"],
                ));
            }
            _ => unreachable!(),
        }
        test_support::settle(cx);
        assert_eq!(markers(cx), ["d"], "{cancel}: restored the earlier marks");
        let late = test_support::center(
            cx,
            if cancel == "deleted source" {
                "session-row-c"
            } else {
                "session-row-b"
            },
        );
        release(cx, late, shift());
        assert_eq!(markers(cx), ["d"], "{cancel}: the late release was inert");
        assert_eq!(selected(cx).as_deref(), Some("a"));
    }
}

/// A release is judged against the current listing even while dispatch still uses the frame that showed the source.
#[gpui::test]
fn a_sweep_restores_its_marks_if_the_store_loses_the_source_before_the_frame(
    cx: &mut TestAppContext,
) {
    use farhelm_helm_client::collections::decode_changes;
    for deleted in [true, false] {
        let (_fake, _list, cx) = open_list(
            cx,
            grouped_snapshot(
                &[
                    session("a").pinned(1),
                    session("b").grouped(10),
                    session("c"),
                    session("d"),
                ],
                vec![group(10, "Project", 1, false)],
            ),
        );
        click_with(cx, "session-row-d", ctrl());
        assert_eq!(markers(cx), ["d"]);
        press(cx, "session-row-b", shift());
        let at = drag_to(cx, "session-row-c", shift());
        assert_eq!(markers(cx), ["b", "c"]);
        assert_eq!(row_order(&frame(cx)), ["a", "b", "c", "d"]);
        let pushed = if deleted {
            change(listing_meta(&["a", "c", "d"], 3, false), &[], &["b"])
        } else {
            let mut meta = listing_meta(&["a", "b", "c", "d"], 4, false);
            meta.session_groups = vec![group(10, "Project", 1, true)];
            change(meta, &[], &[])
        };
        let pushed = decode_changes(pushed).unwrap();
        // Dispatch within the same update as the push so the platform driver cannot redraw between them.
        cx.update(|window, cx| {
            let store = crate::session::current_store(cx).unwrap();
            store.update(cx, |store, cx| store.apply(&pushed, cx));
            assert_eq!(row_order(window.driver_nodes()), ["a", "b", "c", "d"]);
            window.dispatch_event(
                MouseUpEvent {
                    button: MouseButton::Left,
                    position: at,
                    modifiers: shift(),
                    click_count: 1,
                }
                .to_platform_input(),
                cx,
            );
        });
        test_support::settle(cx);
        assert_eq!(markers(cx), ["d"], "deleted={deleted}");
    }
}

/// Crossing a collapsed header keeps the previous endpoint, and the hidden member is outside the range. A Shift
/// press on the header itself still toggles it and never becomes a sweep.
#[gpui::test]
fn a_sweep_crosses_collapsed_groups_without_marking_hidden_members(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        grouped_snapshot(
            &[
                session("a").pinned(1),
                session("b").pinned(2),
                session("c").grouped(10),
                session("d"),
            ],
            vec![group(10, "Folded", 1, true)],
        ),
    );
    assert_eq!(row_order(&frame(cx)), ["a", "b", "d"]);
    let row = test_support::center(cx, "session-row-b");
    cx.simulate_mouse_move(row, None, Modifiers::none());
    test_support::settle(cx);
    press(cx, "session-pin-grip-b:shown", shift());
    let at = drag_to(cx, "session-row-a", shift());
    assert!(
        cx.debug_bounds("session-pin-lifted-b").is_some(),
        "Shift on a grip still lifts the row"
    );
    assert!(markers(cx).is_empty());
    test_support::keys(cx, "escape");
    release(cx, at, shift());

    press(cx, "session-row-b", shift());
    drag_to(cx, "session-group-10-toggle", shift());
    assert_eq!(
        markers(cx),
        ["b"],
        "the header keeps the starting row as endpoint"
    );
    let at = drag_to(cx, "session-row-b", shift());
    release(cx, at, shift());
    assert_eq!(
        markers(cx),
        ["b"],
        "a return from the header remains a sweep"
    );

    press(cx, "session-row-a", shift());
    drag_to(cx, "session-row-b", shift());
    assert_eq!(markers(cx), ["a", "b"]);
    drag_to(cx, "session-group-10-toggle", shift());
    assert_eq!(markers(cx), ["a", "b"]);
    assert_eq!(
        row_order(&frame(cx)),
        ["a", "b", "d"],
        "sweeping over the header kept it collapsed"
    );
    let at = drag_to(cx, "session-row-d", shift());
    release(cx, at, shift());
    assert_eq!(markers(cx), ["a", "b", "d"]);
    assert!(!stored(&list, "c", cx));
    acknowledge_commands(&mut fake);
    click_with(cx, "session-group-10-toggle", shift());
    assert!(
        fake.commands()
            .iter()
            .any(|cmd| cmd.path == "/api/session-groups/10"),
        "the header still sent its own command"
    );
    assert_eq!(markers(cx), ["a", "b", "d"]);
}

/// A new listing can move a different row under a stationary pointer. Recompute the live range after the new frame
/// and pick up the newly displayed member on a later release at the original endpoint's new position.
#[gpui::test]
fn a_sweep_includes_a_member_revealed_between_unchanged_endpoints(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        grouped_snapshot(
            &[
                session("a").pinned(1),
                session("b").pinned(2),
                session("c").grouped(10),
                session("d"),
            ],
            vec![group(10, "Project", 1, true)],
        ),
    );
    assert_eq!(row_order(&frame(cx)), ["a", "b", "d"]);
    press(cx, "session-row-b", shift());
    let stationary = drag_to(cx, "session-row-d", shift());
    assert_eq!(markers(cx), ["b", "d"]);
    let mut meta = listing_meta(&["a", "b", "c", "d"], 4, false);
    meta.session_groups = vec![group(10, "Project", 1, false)];
    fake.push(change(meta, &[], &[]));
    test_support::settle(cx);
    assert_eq!(
        row_order(&frame(cx)),
        ["a", "b", "c", "d"],
        "the member became visible"
    );
    assert!(test_support::bounds(cx, "session-row-c").contains(&stationary));
    test_support::settle(cx);
    assert_eq!(
        markers(cx),
        ["b", "c"],
        "the pointer did not move but the endpoint did"
    );
    let at = test_support::center(cx, "session-row-d");
    release(cx, at, shift());
    assert_eq!(markers(cx), ["b", "c", "d"]);
}

/// GPUI may keep an offscreen focused row in the tree. Its clipped bounds say whether it is visible.
fn row_visible(cx: &mut VisualTestContext, id: &str) -> bool {
    frame(cx).iter().any(|node| {
        node.element_id.as_deref() == Some(id) && node.visible_bounds.size.height > px(0.)
    })
}

/// The shared edge timer brings an undrawn row under a stationary pointer. Clipping the original row cannot change
/// the range's anchor or turn the release into a click.
#[gpui::test]
fn a_sweep_scrolls_to_more_rows_while_its_anchor_is_clipped(cx: &mut TestAppContext) {
    let mut keys = vec!["a"];
    keys.extend((0..24).map(|index| -> &'static str { format!("filler-{index}").leak() }));
    keys.push("e");
    let (_fake, list, cx) = open_list(cx, fleet(&keys));
    assert!(!row_visible(cx, "session-row-e"));
    press(cx, "session-row-a", shift());
    let view = test_support::bounds(cx, "session-rows");
    let edge = point(view.center().x, view.bottom() + px(4.));
    cx.simulate_mouse_move(edge, Some(MouseButton::Left), shift());
    test_support::settle(cx);
    assert!(stored(&list, "a", cx));
    assert!(!stored(&list, "e", cx), "the endpoint starts out of sight");
    let reached = (0..100).any(|_| {
        test_support::advance(cx, Duration::from_millis(32));
        stored(&list, "e", cx)
    });
    assert!(
        reached,
        "the stationary pointer stopped extending the sweep at {:?}",
        row_order(&frame(cx))
    );
    assert!(!row_visible(cx, "session-row-a"), "the anchor is clipped");
    assert!(keys.iter().all(|key| stored(&list, key, cx)));
    release(cx, edge, shift());
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert!(stored(&list, "e", cx));
}

/// An active range keeps its displayed order even after the ordinary stillness deadline. Once the button comes up,
/// the waiting server order can take effect without changing the selection by key.
#[gpui::test]
fn a_sweep_keeps_the_order_held_after_pointer_stillness(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d"]));
    assert_eq!(row_order(&frame(cx)), ["a", "b", "c", "d"]);
    press(cx, "session-row-b", shift());
    drag_to(cx, "session-row-c", shift());
    assert_eq!(markers(cx), ["b", "c"]);
    fake.push(change(
        listing_meta(&["a", "b", "d", "c"], 4, false),
        &[],
        &[],
    ));
    test_support::settle(cx);
    test_support::advance(cx, super::hold::STILLNESS + Duration::from_secs(1));
    assert_eq!(row_order(&frame(cx)), ["a", "b", "c", "d"]);
    let at = test_support::center(cx, "session-row-c");
    release(cx, at, shift());
    assert_eq!(row_order(&frame(cx)), ["a", "b", "d", "c"]);
    assert_eq!(markers(cx), ["b", "c"]);
}

/// Captured moves over the neighbouring pane never renew the order hold. The outside release can apply the
/// waiting order immediately while keeping the same marked keys.
#[gpui::test]
fn a_sweep_released_outside_the_rows_releases_the_order(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, fleet(&["a", "b", "c", "d"]));
    press(cx, "session-row-b", shift());
    let at = drag_to(cx, "session-row-c", shift());
    let rows = test_support::bounds(cx, "session-rows");
    let outside = point(rows.right() + px(4.), at.y);
    cx.simulate_mouse_move(outside, Some(MouseButton::Left), shift());
    fake.push(change(
        listing_meta(&["a", "b", "d", "c"], 4, false),
        &[],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(markers(cx), ["b", "c"]);
    assert_eq!(row_order(&frame(cx)), ["a", "b", "c", "d"]);
    release(cx, outside, shift());
    assert_eq!(row_order(&frame(cx)), ["a", "b", "d", "c"]);
    assert_eq!(markers(cx), ["b", "c"]);
}
