//! Tests of the session list's context menus: a right press on a session row or a group header, or Shift+F10 on a
//! focused one, opens its actions menu (at the pointer, or beside the row for the key), one press moves the menu from
//! one row to another, and with two or more rows marked a right press or Shift+F10 on a marked row opens the marked
//! menu with the bar's lifecycle actions too (R-0R196, R-0SXN6, R-3VDST).
//!
//! The menus' commands are tested in `menu_tests`, `marking_tests` and `bulk_tests`. These tests pin the gestures,
//! which menu each opens and where, and the environment actions shared by the bar and combined menu. They run
//! the real main view over the helm client's fake, as those do, and read the menus from GPUI's driver record by their
//! ids: `session-menu` and `session-menu-items` for a row's, `session-group-menu-items` for a group's, and
//! `session-marked-menu` with its `session-marked-menu-*` items for the marked one. A right press is what GPUI delivers
//! for a macOS Ctrl+click too (its platform layer turns one into the other before any element sees it), so the right
//! press stands for both.

use farhelm_helm_client::fake::FakeHelm;
use gpui::{Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point, px};

use super::groups_tests::{group, grouped_snapshot};
use super::marking::{
    COUNT_ID, MENU_DELETE_ID, MENU_ID, MENU_START_ID, MENU_STOP_ID, MENU_TOGGLE_ID,
};
use super::marking_tests::{click_with, count, ctrl, open_list, requests};
use super::menu_tests::{any_layer, drawn, ended, label_of, push, snapshot};
use super::tests::{open_main, selected, session};
use crate::focus;
use crate::test_support::{self, focused_id, keys};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// A right press and release at `at`, as a secondary click delivers them, then a settle.
fn right_press(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    test_support::settle(cx);
}

/// A point inside row `key`'s open control, well left of its marks and its ⋯ button: a right press on the row's body.
fn on_row(cx: &mut VisualTestContext, key: &str) -> Point<Pixels> {
    let id = format!("session-row-{key}");
    let nodes = test_support::frame(cx);
    let row = super::row_tests::node(&nodes, &id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
        .bounds;
    point(row.left() + px(40.), row.center().y)
}

/// Whether the popover drawn under `id` has its top-left corner at `at`, to the pixel the layer manager snaps it to.
fn opens_at(cx: &mut VisualTestContext, id: &'static str, at: Point<Pixels>) -> bool {
    let origin = test_support::bounds(cx, id).origin;
    (origin.x - at.x).abs() < px(1.) && (origin.y - at.y).abs() < px(1.)
}

/// The accessible name of the open row menu's commands, which names its session.
fn row_menu(cx: &mut VisualTestContext) -> Option<String> {
    label_of(cx, "session-menu-items")
}

/// Mark each of `rows` (row selectors) with the Ctrl-click toggle.
fn mark(cx: &mut VisualTestContext, rows: &[&'static str]) {
    for row in rows {
        click_with(cx, row, ctrl());
    }
}

/// Even where a click focuses a control, a right press leaves focus in the terminal when the menu goes away.
#[gpui::test]
fn auto_close_on_linux_click_focus_rule(cx: &mut TestAppContext) {
    assert_sidebar_menu_guards(cx, true);
}

/// Under the macOS button rule a click can leave focus in the terminal too. Check the same handoff there.
#[gpui::test]
fn auto_close_on_macos_click_focus_rule(cx: &mut TestAppContext) {
    assert_sidebar_menu_guards(cx, false);
}

/// Exercise an offer change and a lost subject for each kind of sidebar menu. Give each click rule its own
/// listing, since reintroducing deleted rows while the pointer is over the list can leave its order held.
fn assert_sidebar_menu_guards(cx: &mut TestAppContext, focuses: bool) {
    use super::tests::{change, listing_meta};
    let groups = vec![group(10, "Project", 1, false), group(20, "Other", 1, false)];
    let state = grouped_snapshot(
        &[
            session("a"),
            session("b").grouped(10),
            session("c").grouped(20),
        ],
        groups.clone(),
    );
    let mut main = test_support::open_main(cx, state);
    main.terminal_live();
    let terminal = test_support::focused_handle(main.cx);
    main.cx
        .update(|_, cx| focus::set_click_focuses_controls(focuses, cx));
    let order = ["a", "b", "c"];
    let mut meta = listing_meta(&order, 3, false);
    meta.session_groups = groups;
    for row in [session("c"), session("b")] {
        super::pins_tests::away(main.cx);
        let at = test_support::center(main.cx, "session-group-10-toggle");
        right_press(main.cx, at);
        assert_eq!(
            label_of(main.cx, "session-group-menu-items").as_deref(),
            Some("Group actions")
        );
        // The last group going takes Move down away, then Project itself goes.
        meta.session_groups.pop();
        main.helm.push(change(meta.clone(), &[row], &[]));
        test_support::settle(main.cx);
        main.assert_menu_guard();
    }

    super::pins_tests::away(main.cx);
    mark(main.cx, &["session-row-b", "session-row-c"]);
    assert_eq!(count(main.cx).as_deref(), Some("2 marked"));
    test_support::request_focus(main.cx, &terminal);
    for remove in [false, true] {
        super::pins_tests::away(main.cx);
        let at = on_row(main.cx, "b");
        right_press(main.cx, at);
        assert!(drawn(main.cx, MENU_ID));
        if remove {
            main.helm
                .push(change(listing_meta(&["a", "b"], 2, false), &[], &["c"]));
        } else {
            main.helm.push(change(
                meta.clone(),
                &[session("b").pinned(1), session("c").pinned(2)],
                &[],
            ));
        }
        test_support::settle(main.cx);
        main.assert_menu_guard();
    }

    for remove in [false, true] {
        super::pins_tests::away(main.cx);
        let at = on_row(main.cx, "b");
        right_press(main.cx, at);
        assert!(row_menu(main.cx).is_some());
        if remove {
            main.helm
                .push(change(listing_meta(&["a"], 1, false), &[], &["b"]));
        } else {
            main.helm.push(change(
                listing_meta(&["a", "b"], 2, false),
                &[ended("b")],
                &[],
            ));
        }
        test_support::settle(main.cx);
        main.assert_menu_guard();
    }
}

// ---- One row -------------------------------------------------------------------------------------------------------

/// R-0R196: "A right press anywhere on a session row opens its actions menu at the pointer, inside the window, with
/// the ⋯ button's commands". A desktop list opens its context menu where the user pressed, and
/// the menu must belong to the row pressed, without opening that session or changing the marks, or a look at a row's
/// actions would move the user away from what they were working on. Specified: with a open and b listed, a right press
/// on b's body opens b's menu ("Session actions for b") with its top-left corner at the press (to the pixel the layer
/// manager snaps to) and focus on Rename, sends nothing and leaves a open; Escape closes it with focus back where it was
/// before the press, not on b's ⋯ button (R-WRNKE: a right press moves no focus, and R-DK175: closing returns
/// focus where it was); a right press on b's status dot opens b's menu too.
#[gpui::test]
fn a_right_press_on_a_row_opens_its_menu_at_the_pointer(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    requests(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"), "premise: a is open");
    let before = focused_id(cx);
    assert_ne!(
        before.as_deref(),
        Some("session-menu-b"),
        "premise: focus starts somewhere other than b's ⋯ button"
    );

    let at = on_row(cx, "b");
    right_press(cx, at);
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for b"));
    assert!(
        opens_at(cx, "session-menu", at),
        "the menu's corner is at the press"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    assert_eq!(requests(&mut fake), [], "opening the menu sent nothing");
    assert_eq!(selected(cx).as_deref(), Some("a"), "b was not opened");

    keys(cx, "escape");
    assert!(!any_layer(cx), "Escape closed the menu");
    assert_eq!(
        focused_id(cx),
        before,
        "focus is back where it was before the press, not on the ⋯ button"
    );

    let dot = test_support::center(cx, "session-seen-b");
    right_press(cx, dot);
    assert_eq!(
        row_menu(cx).as_deref(),
        Some("Session actions for b"),
        "a press on the row's status dot opens the row's menu"
    );
}

/// R-5MDE7: "A right press while another row's menu or the marked menu is open closes it and opens the new menu in
/// the same press". The layer manager leaves a press on a popover's own anchor (the row's ⋯ button) to the anchor, so
/// without the list closing the open menu itself a second right press could stack a second menu or need a second
/// press. A menu opened at the pointer covers the rows below the press, so the second press is on a row above it.
/// Specified: with b's menu open from a right press, a right press on a leaves exactly one row menu, a's, at that press
/// with focus on Rename; a right press on a's ⋯ button then leaves exactly one, a's again, now at that press, with focus
/// on Rename.
#[gpui::test]
fn one_right_press_moves_the_menu_to_another_row(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    requests(&mut fake);
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for b"));

    let at = on_row(cx, "a");
    right_press(cx, at);
    let menus = |cx: &mut VisualTestContext| {
        test_support::frame(cx)
            .into_iter()
            .filter(|node| node.element_id.as_deref() == Some("session-menu"))
            .count()
    };
    assert_eq!(menus(cx), 1, "one menu");
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for a"));
    assert!(
        opens_at(cx, "session-menu", at),
        "a's menu is at the second press"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));

    let button = test_support::center(cx, "session-menu-a");
    right_press(cx, button);
    assert_eq!(menus(cx), 1, "one menu after a press on its own anchor");
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for a"));
    assert!(
        opens_at(cx, "session-menu", button),
        "the menu moved to the press on the button: the open one closed first"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
}

/// R-0SXN6: "Shift+F10 on a focused row or group header, or a control inside it, opens its menu beside the row,
/// where ⋯ opens it". It is the platforms' keyboard chord for a context menu, so a keyboard user reaches the same
/// commands as a right press; only that chord, since F10 alone is some other shortcut's. Specified: with focus on b's ⋯
/// button, a control inside b's row (its menu opened and closed with Escape, which hands focus back to the button), F10
/// alone opens nothing; Shift+F10 opens b's menu with focus on Rename, its left edge 10 pixels past b's ⋯ button (the
/// beside placement's gap), and sends nothing.
#[gpui::test]
fn shift_f10_on_a_focused_row_opens_its_menu_beside_it(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    requests(&mut fake);
    test_support::click(cx, "session-menu-b");
    keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "premise: focus is on b's ⋯ button, inside b's row"
    );
    keys(cx, "f10");
    assert!(!any_layer(cx), "F10 alone opens nothing");
    keys(cx, "shift-f10");
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for b"));
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    let button = test_support::bounds(cx, "session-menu-b");
    assert_eq!(
        test_support::bounds(cx, "session-menu").left(),
        button.right() + px(10.)
    );
    assert_eq!(requests(&mut fake), [], "opening the menu sent nothing");
}

/// R-0R196: "A right press on a group header opens the group's menu the same way". A group's ⋯ menu is the only other
/// row menu in the list, and a right press on its header must not open one of its members' menus instead. Specified:
/// with sessions m (in group 10, "Project") and loose, a right press on the group's header (on its name, the expand
/// toggle) opens the group's menu ("Group actions") at the press and no session's menu.
#[gpui::test]
fn a_right_press_on_a_group_header_opens_the_groups_menu(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[session("m").grouped(10), session("loose")],
        vec![group(10, "Project", 1, false)],
    );
    let (_fake, cx) = open_main(cx, state);
    let at = test_support::center(cx, "session-group-10-toggle");
    right_press(cx, at);
    assert_eq!(
        label_of(cx, "session-group-menu-items").as_deref(),
        Some("Group actions")
    );
    assert!(opens_at(cx, "session-menu", at));
    assert_eq!(row_menu(cx), None, "no session's menu opened");
}

// ---- Marked rows ---------------------------------------------------------------------------------------------------

/// Leave room for the whole menu, but too little to open it below the pointer even after it loses an item.
/// Measure first so that a change to the descriptions or how they wrap still leaves the menu at the bottom.
fn open_at_bottom(cx: &mut VisualTestContext, row: &'static str) -> Point<Pixels> {
    cx.simulate_resize(gpui::size(px(1280.), px(1600.)));
    test_support::settle(cx);
    let at = test_support::center(cx, row);
    right_press(cx, at);
    let height = test_support::bounds(cx, MENU_ID).size.height;
    keys(cx, "escape");

    let chrome = cx.update(|window, _| {
        window.viewport_size().height
            - crate::desktop::linux_title_bar::content_area(window)
                .size
                .height
    });
    cx.simulate_resize(gpui::size(px(1280.), height + chrome + px(32.)));
    test_support::settle(cx);
    let at = test_support::center(cx, row);
    right_press(cx, at);
    // The lifecycle action must already have been presented. Otherwise it would refuse even a correctly aimed click.
    test_support::show_next_frame(cx);
    let menu = test_support::bounds(cx, MENU_ID);
    let bottom =
        cx.update(|window, _| crate::desktop::linux_title_bar::content_area(window).bottom());
    assert_eq!(menu.size.height, height, "the whole menu fits");
    assert!(!opens_at(cx, MENU_ID, at) && menu.top() < at.y);
    assert!(
        (menu.bottom() - bottom).abs() < px(1.),
        "{menu:?}, bottom {bottom:?}"
    );
    at
}

/// Deliver both edges of the click to the changed frame before the deferred close runs. Once the menu
/// disappears, its old location can reach the page behind it. Only the menu's actions are forbidden.
fn click_while_closing(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    order: &[&str],
    changed: super::tests::Fixture,
    click: Point<Pixels>,
) {
    use super::tests::{change, listing_meta};
    use farhelm_helm_client::Method;

    requests(fake);
    let change = change(
        listing_meta(order, order.len() as u64, false),
        &[changed],
        &[],
    );
    let change = farhelm_helm_client::collections::decode_changes(change).unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&change, cx));
        window.draw(cx).clear(cx);
        assert!(window.driver_nodes().iter().all(|node| {
            !matches!(
                node.element_id.as_deref(),
                Some(MENU_START_ID | MENU_DELETE_ID)
            )
        }));
        // Nothing changes on the next draw. The menu must stay empty until the deferred close runs.
        window.draw(cx).clear(cx);
        test_support::click_before_redraw(click, window, cx);
    });
    test_support::settle(cx);
    assert!(!any_layer(cx), "the menu closed without asking a question");
    for (method, path, _) in requests(fake) {
        assert!(
            method != Method::Delete
                && !["/pin", "/restart", "/replace", "/stop"]
                    .iter()
                    .any(|&suffix| path.ends_with(suffix)),
            "a click on the closing menu sent {method:?} {path}"
        );
    }
}

/// Once both marked sessions have unread output, Mark unread goes. Delete must not take a click on Pin
/// as the menu shrinks from the top. Keep a third session open so neither mark is read automatically.
#[test]
fn a_closing_marked_menu_cannot_move_delete_under_pin() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut fake, cx) = open_main(
            cx,
            super::menu_tests::plain_snapshot(
                &[
                    (session("a"), 0),
                    (session("b").activity(100).seen(Some(100)), 0),
                    (session("c").activity(200).seen(Some(100)), 0),
                ],
                true,
            ),
        );
        mark(cx, &["session-row-b", "session-row-c"]);
        let at = open_at_bottom(cx, "session-row-c");
        assert!(drawn(cx, "session-marked-menu-unread"));
        assert!(drawn(cx, "session-marked-menu-read"));
        assert!(drawn(cx, MENU_DELETE_ID));
        // The divider above Pin takes up part of the distance Delete moves.
        let pin = test_support::bounds(cx, "session-marked-menu-pin");
        let click = point(pin.right() - px(20.), pin.top() + pin.size.height / 4.);
        click_while_closing(
            &mut fake,
            cx,
            &["a", "b", "c"],
            session("b").activity(250).seen(Some(100)),
            click,
        );

        right_press(cx, at);
        assert!(!drawn(cx, "session-marked-menu-unread"));
        assert!(
            test_support::bounds(cx, MENU_DELETE_ID).contains(&click),
            "the shorter menu puts Delete where Pin was"
        );
        // A disabled item at the same coordinates would make the negative assertion pass for free.
        test_support::show_next_frame(cx);
        cx.simulate_click(click, Modifiers::none());
        test_support::settle(cx);
        assert!(
            requests(&mut fake)
                .iter()
                .any(|(method, _, _)| *method == farhelm_helm_client::Method::Delete)
        );
    });
}

/// A timed mute can end while the menu is open. Losing Unmute must not turn Stop into Restart/Replace,
/// which could replace both ended sessions without a question when confirmations are skipped.
#[test]
fn a_closing_marked_menu_cannot_move_restart_under_stop() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let deadline = (super::tests::TEST_NOW + 120) * 1_000;
        let (mut fake, cx) = open_main(
            cx,
            super::menu_tests::plain_snapshot(
                &[
                    (ended("a").pinned(1), 0),
                    (ended("b").pinned(2).muted(Some(deadline)), 0),
                ],
                true,
            ),
        );
        mark(cx, &["session-row-a", "session-row-b"]);
        let at = open_at_bottom(cx, "session-row-b");
        assert!(drawn(cx, "session-marked-menu-unmute"));
        assert!(drawn(cx, MENU_START_ID));
        let stop = test_support::bounds(cx, MENU_STOP_ID);
        let click = point(stop.right() - px(20.), stop.center().y);
        click_while_closing(&mut fake, cx, &["a", "b"], ended("b").pinned(2), click);

        right_press(cx, at);
        assert!(!drawn(cx, "session-marked-menu-unmute"));
        assert!(
            test_support::bounds(cx, MENU_START_ID).contains(&click),
            "the shorter menu puts Restart/Replace where Stop was"
        );
        test_support::show_next_frame(cx);
        cx.simulate_click(click, Modifiers::none());
        test_support::settle(cx);
        assert!(
            requests(&mut fake)
                .iter()
                .any(|(_, path, _)| path.ends_with("/restart"))
        );
    });
}

/// A host probe holds Restart and Replace back without removing the action. Closing on every change of help
/// would throw away a menu the user is still navigating.
#[gpui::test]
fn a_changed_description_leaves_the_marked_menu_open(cx: &mut TestAppContext) {
    use super::tests::texts_within;
    use crate::launcher::launch::HOST_CHANGE_IN_FLIGHT;
    use crate::launcher::launch_tests::{HostChange, start_host_change};
    let state = snapshot(
        &[
            (session("a"), 0),
            (session("b").terminal_missing(), 0),
            (session("c").terminal_missing(), 0),
        ],
        false,
    );
    let (mut fake, cx) = open_main(cx, state);
    mark(cx, &["session-row-b", "session-row-c"]);
    let at = on_row(cx, "b");
    right_press(cx, at);
    let explains_wait = |cx: &mut VisualTestContext| {
        let nodes = test_support::frame(cx);
        let words = texts_within(&nodes, MENU_START_ID);
        assert!(!words.is_empty());
        words
            .iter()
            .any(|text| text.text.as_ref() == HOST_CHANGE_IN_FLIGHT)
    };
    assert!(!explains_wait(cx));
    let path = start_host_change(cx, HostChange::Probe);
    assert!(fake.commands().iter().any(|command| command.path == path));
    test_support::settle(cx);
    assert!(drawn(cx, MENU_ID));
    assert!(explains_wait(cx));
}

/// Suspend disappears altogether while a launch holds the host. Its return changes the set of actions, so the old
/// menu must go before a press can land on the newly inserted action.
#[gpui::test]
fn suspend_returning_after_a_launch_closes_the_marked_menu(cx: &mut TestAppContext) {
    use super::environment_tests::{Provider, connected, environment_host, open};
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0), (session("b"), 0)], true, &host);
    let create = crate::launcher::launch_tests::launch_to(&mut fake, cx, host.id);
    mark(cx, &["session-row-a", "session-row-b"]);
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(drawn(cx, MENU_ID));
    assert!(!drawn(cx, "session-marked-menu-suspend"));
    assert!(!drawn(cx, "session-marked-suspend"));
    fake.reply(create.id, 409, Some(serde_json::json!("Launch refused.")));
    test_support::settle(cx);
    assert!(drawn(cx, "session-marked-suspend"));
    assert!(!drawn(cx, MENU_ID));
}

/// A billed sandbox has no plain Stop. Both surfaces must warn about the other sessions before a quiet Stop and
/// suspend can run unasked. Once the host suspends the old menu must close and a new one must focus Resume,
/// which should send a single request immediately for the two marks.
#[gpui::test]
fn marked_environment_controls_follow_the_host_phase(cx: &mut TestAppContext) {
    use super::environment_tests::{
        Provider, connected, environment_host, one, open, pending, push_host, suspended_at,
    };
    use super::host_rail::tests::hover_help;
    use farhelm_helm_client::Method;

    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0), (session("b"), 0)], true, &host);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert!(!drawn(cx, super::bulk::STOP_ID));
    assert!(drawn(cx, "session-marked-suspend"));
    assert!(!drawn(cx, "session-marked-resume"));
    let help = hover_help(cx, "session-marked-stop-and-suspend");
    assert!(
        help.as_deref()
            .is_some_and(|words| words.contains("Other sessions freeze until Resume")
                && words.ends_with(super::environment_tests::STOP_WARNINGS)),
        "{help:?}"
    );
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(!drawn(cx, MENU_STOP_ID));
    assert!(drawn(cx, "session-marked-menu-suspend"));
    assert!(!drawn(cx, "session-marked-menu-resume"));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-marked-menu-stop-and-suspend")
    );
    assert_eq!(hover_help(cx, "session-marked-menu-stop-and-suspend"), help);

    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(1)),
        cx,
    );
    assert!(!drawn(cx, MENU_ID));
    assert!(drawn(cx, "session-marked-resume"));
    assert!(!drawn(cx, "session-marked-suspend"));
    assert!(!drawn(cx, super::bulk::STOP_ID));
    let before = focused_id(cx);
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-marked-menu-resume")
    );
    assert!(pending(&mut fake).is_empty());
    test_support::click(cx, "session-marked-menu-resume");
    test_support::settle(cx);
    assert!(!drawn(cx, MENU_ID));
    assert!(!drawn(cx, "prompt"));
    one(&mut fake, Method::Post, "/api/hosts/2/resume");
    assert_eq!(focused_id(cx), before);
}

/// A stopped container has no frozen processes to restore. Explain the loss before
/// either control can start it without a confirmation.
#[gpui::test]
fn marked_resume_explains_a_stopped_container(cx: &mut TestAppContext) {
    use super::environment_tests::{Provider, environment_host, open};
    use super::host_rail::tests::hover_help;
    let host = environment_host(
        Provider::Container,
        farhelm_proto::ui_channel::HostStateView::Stopped { start_failed: None },
    );
    let (_fake, cx) = open(
        cx,
        &[(session("a").stale(), 0), (session("b").stale(), 0)],
        true,
        &host,
    );
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    let help = hover_help(cx, "session-marked-resume").unwrap();
    assert!(help.contains("exited or interrupted"), "{help}");
    let at = on_row(cx, "a");
    right_press(cx, at);
    assert_eq!(hover_help(cx, "session-marked-menu-resume"), Some(help));
}

/// On a container the two Stop choices coexist. A press on the combined action must check activity once and
/// send both sessions to the grouped route. A plain Stop followed by a separate Suspend could race a failed Stop.
/// If the host reports an ID conflict at preflight, both rows need the same ID to resolve it in Hosts.
#[gpui::test]
fn marked_containers_offer_both_stops(cx: &mut TestAppContext) {
    use super::environment_tests::{
        Provider, connected, environment_host, idle, listing, one, open, pending,
    };
    use farhelm_helm_client::Method;

    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0), (session("b"), 0)], true, &host);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert!(drawn(cx, super::bulk::STOP_ID));
    assert!(drawn(cx, "session-marked-stop-and-suspend"));
    assert!(
        super::host_rail::tests::hover_help(cx, "session-marked-suspend")
            .unwrap()
            .contains("memory")
    );
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(drawn(cx, MENU_STOP_ID));
    assert!(drawn(cx, "session-marked-menu-stop-and-suspend"));
    keys(cx, "escape");
    assert!(!drawn(cx, MENU_ID));
    assert!(pending(&mut fake).is_empty());
    test_support::click(cx, "session-marked-stop-and-suspend");
    test_support::settle(cx);
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[idle("a"), idle("b")], false)));
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    let (request, body) = one(&mut fake, Method::Post, "/api/hosts/2/stop-and-suspend");
    let targets = body["sessions"].as_array().unwrap();
    assert_eq!(targets.len(), 2);
    assert_eq!(targets[0]["id"], "a");
    assert_eq!(targets[1]["id"], "b");
    use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
    fake.reply_duplicate(
        request,
        409,
        vec![],
        None,
        DuplicateIdentityRefusal {
            identity: "prod 1".into(),
            holder_name: Some("builder".into()),
            surface: DuplicateIdentitySurface::HostAction {
                host_name: "sandbox".into(),
            },
        },
    );
    test_support::settle(cx);
    for row in ["session-outcome-a", "session-outcome-b"] {
        let line = label_of(cx, row).unwrap();
        assert!(
            line.contains("prod<U+0020>1") && line.contains("builder"),
            "{line}"
        );
    }
}

/// The marked menu must not turn a mixed Suspend into a silent single-host action. Even with confirmations
/// skipped and every session idle, the user must be able to back out without losing either mark.
#[gpui::test]
fn mixed_suspend_from_the_marked_menu_still_asks(cx: &mut TestAppContext) {
    use super::environment_tests::{
        Provider, connected, environment_host, idle, listing, one, open, pending,
    };
    use farhelm_helm_client::Method;

    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(idle("a"), 0), (idle("b").host(1), 0)], true, &host);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(drawn(cx, MENU_STOP_ID));
    assert!(drawn(cx, "session-marked-menu-suspend"));
    assert!(pending(&mut fake).is_empty());
    test_support::click(cx, "session-marked-menu-suspend");
    test_support::settle(cx);
    assert!(!drawn(cx, MENU_ID));
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[idle("a")], false)));
    test_support::settle(cx);
    assert!(drawn(cx, "prompt"));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "escape");
    assert!(!drawn(cx, "prompt"));
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert!(pending(&mut fake).is_empty());
}

/// A right press must not bypass the bar's disabled Stop. With no host registry yet, both controls explain
/// the missing evidence and the menu refuses to open a question about the two sessions with tabs.
#[gpui::test]
fn unresolved_hosts_disable_both_marked_stop_controls(cx: &mut TestAppContext) {
    use super::host_rail::tests::hover_help;
    use crate::environment_ui::BULK_STOP_UNRESOLVED;

    let (mut fake, _, cx) = open_list(cx, snapshot(&[(session("a"), 1), (session("b"), 1)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert_eq!(
        hover_help(cx, super::bulk::STOP_ID).as_deref(),
        Some(BULK_STOP_UNRESOLVED)
    );
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(drawn(cx, MENU_ID));
    assert_eq!(
        hover_help(cx, MENU_STOP_ID).as_deref(),
        Some(BULK_STOP_UNRESOLVED)
    );
    test_support::click(cx, MENU_STOP_ID);
    test_support::settle(cx);
    assert!(drawn(cx, MENU_ID));
    assert!(!drawn(cx, "prompt"));
    assert!(fake.commands().is_empty());
}

/// R-3VDST: "With two or more marked rows displayed, a right press or Shift+F10 on a marked row opens the combined
/// bulk menu (at the pointer or beside the row, respectively)"; this test covers the right press (Shift+F10's is
/// `shift_f10_on_a_marked_row_opens_the_marked_menu_beside_it`). The combined menu holds "the bar's applicable
/// lifecycle actions (Restart/Replace, Stop, Delete), then a divider and the metadata actions, each acting as the
/// bar's control does". A right press on one of several marked rows is a request about the marks, and
/// the menu must offer what the bar offers, so the user need not travel to the bar. Specified: with a, b and c ended
/// and Skip session confirmations on, a and b marked, a right press on b opens the marked menu ("2 marked") at the press
/// with Restart/Replace (focused), Stop and Delete, and the metadata actions (Pin among them), and no row menu.
/// The short Restart/Replace description must leave the full warning in hover and spoken help. The menu's Delete
/// closes it and, asking nothing, sends a's Delete (with the guard an ended session's Delete carries).
#[gpui::test]
fn a_right_press_on_a_marked_row_opens_the_marked_menu_with_lifecycle_actions(
    cx: &mut TestAppContext,
) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(ended("a"), 0), (ended("b"), 0), (ended("c"), 0)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "premise: two marks");

    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(drawn(cx, MENU_ID), "the marked menu opened");
    assert_eq!(row_menu(cx), None, "no row menu opened");
    assert!(opens_at(cx, MENU_ID, at));
    for item in [
        MENU_START_ID,
        MENU_STOP_ID,
        MENU_DELETE_ID,
        "session-marked-menu-pin",
    ] {
        assert!(drawn(cx, item), "{item}");
    }
    assert_eq!(focused_id(cx).as_deref(), Some(MENU_START_ID));
    let help = super::host_rail::tests::hover_help(cx, MENU_START_ID);
    assert_eq!(help.as_deref(), Some(super::bulk_start_tests::START_HELP));
    assert_eq!(
        test_support::spoken_description(cx, "Restart/Replace"),
        help
    );
    assert_eq!(requests(&mut fake), [], "opening the menu sent nothing");

    test_support::click(cx, MENU_DELETE_ID);
    assert!(!drawn(cx, MENU_ID), "choosing closed the menu");
    let sent: Vec<String> = fake
        .commands()
        .into_iter()
        .map(|command| command.path)
        .collect();
    assert_eq!(
        sent,
        ["/api/sessions/a?only_if_nothing_alive=true"],
        "the batch's first Delete went out, with the ended session's usual guard"
    );
}

/// The marked menu's Delete is the bar's (R-3VDST: "each acting as the bar's control does"), so it must not be a way
/// around the open-tabs question (R-PAD9D). Specified: with Skip session confirmations on and a (one open tab) and b
/// (none) marked, the marked menu's Delete closes the menu, asks about both sessions and sends nothing.
#[gpui::test]
fn the_marked_menus_delete_asks_about_open_tabs_with_confirmations_skipped(
    cx: &mut TestAppContext,
) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 1), (session("b"), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(drawn(cx, MENU_ID), "premise: the marked menu opened");

    test_support::click(cx, MENU_DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, MENU_ID), "choosing closed the menu");
    for row in ["prompt", "bulk-target-a", "bulk-target-b"] {
        assert!(drawn(cx, row), "{row}");
    }
    assert_eq!(requests(&mut fake), [], "nothing before the answer");
}

/// R-3VDST: "A right press or Shift+F10 on an unmarked row opens that row's own menu and leaves the marks as they are";
/// this test covers the right press, which goes through the same opening as the key. The
/// plan's decision: the marks are the user's deliberate choice, and a press on another row asks about that row. Only
/// a marked row's press asks about the marks. Specified: with a and b marked, a right press on c opens c's own menu,
/// not the marked menu, and the bar still says "2 marked".
#[gpui::test]
fn a_right_press_on_an_unmarked_row_opens_its_own_menu_and_keeps_the_marks(
    cx: &mut TestAppContext,
) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[(session("a"), 0), (session("b"), 0), (session("c"), 0)],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    let at = on_row(cx, "c");
    right_press(cx, at);
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for c"));
    assert!(!drawn(cx, MENU_ID), "not the marked menu");
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the marks stay");
}

/// R-3VDST: "with exactly one row marked, a right press or Shift+F10 on it opens its own menu". One mark is no batch,
/// and the row's own menu offers more than the marked one. Specified: with only b marked, a right press on b opens b's
/// own menu, not the marked menu, and the bar still says "1 marked"; with that menu closed and focus on b's ⋯ button
/// (its menu opened and closed with Escape), Shift+F10 also opens b's own menu and not the marked one.
#[gpui::test]
fn with_one_mark_a_right_press_or_shift_f10_on_it_opens_its_own_menu(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-b"]);
    requests(&mut fake);
    assert_eq!(count(cx).as_deref(), Some("1 marked"), "premise: one mark");
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for b"));
    assert!(!drawn(cx, MENU_ID));
    assert_eq!(count(cx).as_deref(), Some("1 marked"), "the mark stays");

    keys(cx, "escape");
    assert!(!any_layer(cx), "premise: the right press's menu closed");
    test_support::click(cx, "session-menu-b");
    keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "premise: focus is on b's ⋯ button"
    );
    keys(cx, "shift-f10");
    assert_eq!(row_menu(cx).as_deref(), Some("Session actions for b"));
    assert!(!drawn(cx, MENU_ID), "not the marked menu");
}

/// The bar's ⋯ keeps its metadata-only menu: the lifecycle actions are already the bar's own buttons beside it, and
/// repeating them in its menu would show each twice. Specified: with a and b ended and marked, the bar's ⋯ opens the
/// marked menu without Restart/Replace, Stop or Delete, with Pin.
#[gpui::test]
fn the_bars_menu_keeps_only_the_metadata_actions(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    test_support::click(cx, MENU_TOGGLE_ID);
    assert!(drawn(cx, MENU_ID));
    for item in [MENU_START_ID, MENU_STOP_ID, MENU_DELETE_ID] {
        assert!(!drawn(cx, item), "{item}");
    }
    assert!(drawn(cx, "session-marked-menu-pin"));
}

/// A marked menu a right press or Shift+F10 opened on a row is that row's open menu, so the row's ⋯ button closes it
/// rather than stacking the row's own menu on it. The layer manager leaves a press on a popover's own anchor (the ⋯
/// button) to the anchor, so without that record a click there opened a second menu over the first, and Escape then
/// left the marked menu open with focus outside it. Specified: with a and b marked and focus on b's ⋯ button (its menu
/// opened and closed with Escape), Shift+F10 opens the marked menu; a click on b's ⋯ then closes it and opens no menu
/// at all.
#[gpui::test]
fn the_rows_button_closes_a_marked_menu_opened_from_its_row(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    test_support::click(cx, "session-menu-b");
    keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "premise: focus is on b's ⋯ button"
    );
    keys(cx, "shift-f10");
    assert!(drawn(cx, MENU_ID), "the marked menu opened");
    test_support::click(cx, "session-menu-b");
    assert!(!drawn(cx, MENU_ID), "the click closed the marked menu");
    assert_eq!(row_menu(cx), None, "and opened no row menu");
    assert!(!any_layer(cx));
}

/// R-0SXN6: on a marked row with two or more marked rows displayed, Shift+F10 "mirrors a right press and opens the
/// combined marked menu (R-3VDST) beside the row, while the row's ⋯ button still opens that row's own menu". The chord
/// is the keyboard's right press, so a keyboard user reaches the same batch commands a pointer user does, placed where
/// the row's own menu would open since a key has no pointer position. Specified: with a and b ended and marked and
/// focus on b's ⋯ button (its own menu opened and closed with Escape), Shift+F10 opens the marked menu, offering the
/// bar's Delete, with its left edge 10 pixels past b's ⋯ button and no row menu.
#[gpui::test]
fn shift_f10_on_a_marked_row_opens_the_marked_menu_beside_it(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(ended("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "premise: two marks");
    test_support::click(cx, "session-menu-b");
    assert_eq!(
        row_menu(cx).as_deref(),
        Some("Session actions for b"),
        "premise: the row's ⋯ opens the row's own menu while rows are marked"
    );
    keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-b"),
        "premise: focus is on b's ⋯ button"
    );
    keys(cx, "shift-f10");
    assert!(drawn(cx, MENU_ID), "the marked menu opened");
    assert!(
        drawn(cx, MENU_DELETE_ID),
        "with the bar's lifecycle actions"
    );
    assert_eq!(row_menu(cx), None, "and no row menu");
    let button = test_support::bounds(cx, "session-menu-b");
    assert_eq!(
        test_support::bounds(cx, MENU_ID).left(),
        button.right() + px(10.)
    );
    assert_eq!(requests(&mut fake), [], "opening the menu sent nothing");
}

/// A right press's marked menu offers the lifecycle actions the bar offered when it opened, and it is a menu about two or
/// more marks, so it must close when those actions change or fewer than two marks are shown, as the bar's own menu
/// closes when its metadata actions change. Otherwise its Restart/Replace would stay on offer for a selection the bar no
/// longer offers it for, or it would act on a single mark as a batch. The metadata actions must stay the same across
/// each change, so that only this rule can close the menu. Specified: with a and b running with their terminals gone
/// (which offers Restart/Replace) and marked, the marked menu a right press on b opened offers Restart/Replace and Mark
/// unread, and it stays open when the helm lists b with only a new title and a newer activity stamp it has already seen
/// (live sessions update constantly, and a menu that closed on every listing would vanish under the pointer); once the
/// helm lists a with its terminal back, a still offering Mark unread, the menu is gone. Opened again by a right press on
/// a, with b with its terminal gone, it is gone once the helm stops listing b, which leaves a's mark alone.
#[gpui::test]
fn a_marked_context_menu_closes_when_its_lifecycle_actions_change(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (session("a").terminal_missing(), 0),
                (session("b").terminal_missing(), 0),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(
        drawn(cx, MENU_START_ID),
        "premise: Restart/Replace is offered"
    );
    assert!(
        drawn(cx, "session-marked-menu-unread"),
        "premise: Mark unread is offered"
    );
    // The control: a listing that renames b and moves its activity stamp (and its seen mark with it, so b stays read)
    // changes neither the marks nor the actions the menu offers, so the menu must survive it. Without this, a menu
    // that closed on every push would pass the closing checks below. The new title shows the push landed.
    let renamed_b = || {
        session("b")
            .terminal_missing()
            .title("b renamed")
            .activity(150)
            .seen(Some(150))
    };
    push(&mut fake, &["a", "b"], &[(renamed_b(), 0)], cx);
    assert_eq!(
        label_of(cx, "session-row-b").as_deref(),
        Some("b renamed"),
        "premise: the update reached the list"
    );
    assert!(
        drawn(cx, MENU_ID),
        "an update that changes no offered action leaves the menu open"
    );
    assert!(drawn(cx, MENU_START_ID), "still offering Restart/Replace");
    push(
        &mut fake,
        &["a", "b"],
        &[(session("a"), 0), (renamed_b(), 0)],
        cx,
    );
    assert!(
        !drawn(cx, MENU_ID),
        "the menu closed with its lifecycle offer"
    );

    push(
        &mut fake,
        &["a", "b"],
        &[(session("a").terminal_missing(), 0), (renamed_b(), 0)],
        cx,
    );
    let at = on_row(cx, "a");
    right_press(cx, at);
    assert!(drawn(cx, MENU_ID), "premise: the marked menu is open again");
    push(
        &mut fake,
        &["a"],
        &[(session("a").terminal_missing(), 0)],
        cx,
    );
    assert!(
        !drawn(cx, MENU_ID),
        "the menu closed with fewer than two marks"
    );
}

/// A right press on a marked row's ⋯ while that row's own question is open must open nothing: the button is inert then,
/// as R-DEXZZ has a row's lifecycle confirmation refuse another lifecycle action. The layer manager leaves a press on
/// the question's anchor (the ⋯ button) to the anchor, so without the list's own check the marked menu opened over the
/// question and overwrote the row's record of it, which ended the order hold and let the button reopen menus over its
/// own question. Specified: with a and b marked, b's Delete question open from its ⋯ menu, a right press on b's ⋯ opens
/// no marked menu and leaves the question open.
#[gpui::test]
fn a_right_press_on_a_marked_rows_button_while_it_asks_opens_nothing(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 0), (session("b"), 0)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-delete");
    assert!(
        drawn(cx, "prompt-confirm"),
        "premise: b's Delete question is open"
    );
    let button = test_support::center(cx, "session-menu-b");
    right_press(cx, button);
    assert!(!drawn(cx, MENU_ID), "no marked menu opened");
    assert!(drawn(cx, "prompt-confirm"), "the question is still open");
}

// ---- Focus after the marked menu's dialogs ------------------------------------------------------------------------
//
// R-DK175: closing something returns focus to where it was before it opened, and (R-WRNKE) a right press moves
// no focus. A dialog a right press's marked menu opened (the bulk Stop or Delete question, Move to group's New group…)
// is part of that gesture, so backing out of it must put focus back where the user was before the right press, usually
// the terminal. Before the fix it went to the marked bar's ⋯, a control the user never touched, and the next keystroke
// meant for the terminal landed on the bar. The same dialogs opened from the bar follow R-DK175 too. Every
// test here runs under both platforms' click rules: on macOS a click focuses no control, so the menu items, the bar's
// buttons and its ⋯ never hold focus themselves, and only the restored opener can put focus anywhere.

/// Sessions a (running, one terminal tab, so its Stop asks) and b (running, so its Delete asks), both marked, with
/// Skip session confirmations off, under the click rule `click_focuses`, and focus on a's ⋯ button; returns the fake,
/// the window, and that button's id. The premise is set up under Linux's click rule whatever `click_focuses` says: a
/// click there focuses the ⋯, so its menu's Escape hands focus back to it (R-DK175), where under macOS's rule the menu
/// would return focus to where it rested.
///
/// Focus starts on a's ⋯ rather than wherever the window rested because the window rests on the open session's
/// terminal, which is also where focus recovers when a control it should return to has gone: a test starting there
/// could not tell "back where it was" from "recovered home", and would pass if the menu sent focus home.
fn two_marked_asking(
    cx: &mut TestAppContext,
    click_focuses: bool,
) -> (FakeHelm, &mut VisualTestContext, Option<String>) {
    let (mut fake, _list, cx) =
        super::bulk_tests::open_list(cx, snapshot(&[(session("a"), 1), (session("b"), 0)], false));
    requests(&mut fake);
    let resting = focused_id(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "premise: two marks");
    test_support::click(cx, "session-menu-a");
    keys(cx, "escape");
    cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
    let before = focused_id(cx);
    assert_eq!(
        before.as_deref(),
        Some("session-menu-a"),
        "premise: focus is on a's ⋯ button"
    );
    assert_ne!(
        before, resting,
        "premise: that is not where the window rests"
    );
    (fake, cx, before)
}

/// The bulk Stop and Delete questions a right press's marked menu asks return focus to where it was before the right
/// press when the user backs out (R-DK175), and Confirm still sends it to "N marked" (R-WDCMN:
/// after confirmation, focus returns to the marked count). Specified, under each click rule: with a and b marked and
/// focus on a's ⋯ button, for Stop and then Delete, a right press on b, the marked menu's item, and Cancel (then, for
/// the same item again, Escape) each leave no question open, send nothing, keep both marks and put focus back on a's ⋯
/// button, where it was before the press, not the bar's ⋯; a right press, Stop and Confirm then focus the marked count.
fn right_press_bulk_questions_return_focus_where_it_was(
    cx: &mut TestAppContext,
    click_focuses: bool,
) {
    let (mut fake, cx, before) = two_marked_asking(cx, click_focuses);
    for item in [MENU_STOP_ID, MENU_DELETE_ID] {
        for dismissal in ["cancel", "escape"] {
            let at = on_row(cx, "b");
            right_press(cx, at);
            test_support::click(cx, item);
            test_support::settle(cx);
            assert!(drawn(cx, "prompt"), "{item}: premise: the question asks");
            match dismissal {
                "cancel" => test_support::click(cx, "prompt-cancel"),
                _ => keys(cx, "escape"),
            }
            test_support::settle(cx);
            assert!(
                !drawn(cx, "prompt"),
                "{item} {dismissal}: the question closed"
            );
            assert_eq!(requests(&mut fake), [], "{item} {dismissal}: nothing sent");
            assert_eq!(count(cx).as_deref(), Some("2 marked"), "{item} {dismissal}");
            assert_eq!(
                focused_id(cx),
                before,
                "{item} {dismissal}: focus is back where it was before the right press"
            );
        }
    }

    let at = on_row(cx, "b");
    right_press(cx, at);
    test_support::click(cx, MENU_STOP_ID);
    test_support::settle(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(COUNT_ID),
        "Confirm focuses the marked count"
    );
}

/// [`right_press_bulk_questions_return_focus_where_it_was`] where a click focuses the control it lands on (Linux).
#[gpui::test]
fn right_press_bulk_questions_return_focus_where_it_was_on_linux(cx: &mut TestAppContext) {
    right_press_bulk_questions_return_focus_where_it_was(cx, true);
}

/// [`right_press_bulk_questions_return_focus_where_it_was`] under the macOS click rule, where a click focuses nothing.
#[gpui::test]
fn right_press_bulk_questions_return_focus_where_it_was_on_macos(cx: &mut TestAppContext) {
    right_press_bulk_questions_return_focus_where_it_was(cx, false);
}

/// When what held focus before the right press goes while the bulk question is open, Cancel cannot return there and
/// must not fall back to the bar's ⋯ either: focus recovers to the open session's terminal or the window's other
/// resting place (R-S0XCJ, R-C6Q1P), as for any control that vanishes. Specified: with a open, a (one tab)
/// and b marked and c listed, focus on c's ⋯ button (its menu opened by a click and closed with Escape, under Linux's
/// click rule so that the click focuses the button and the menu hands focus back to it), a right press on b and
/// the marked menu's Stop ask; once the helm stops listing c, Cancel leaves focus where the window rested before any
/// of this, not on the bar's ⋯. Under each click rule.
fn a_right_press_question_whose_opener_went_recovers_focus(
    cx: &mut TestAppContext,
    click_focuses: bool,
) {
    let (mut fake, _list, cx) = super::bulk_tests::open_list(
        cx,
        snapshot(
            &[(session("a"), 1), (session("b"), 0), (session("c"), 0)],
            false,
        ),
    );
    requests(&mut fake);
    let resting = focused_id(cx);
    assert!(
        resting.is_some(),
        "premise: the window rests on some control"
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "premise: two marks");
    test_support::click(cx, "session-menu-c");
    keys(cx, "escape");
    cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-c"),
        "premise: focus is on c's ⋯ button"
    );
    assert_ne!(
        resting.as_deref(),
        Some("session-menu-c"),
        "premise: the window rested elsewhere"
    );

    let at = on_row(cx, "b");
    right_press(cx, at);
    test_support::click(cx, MENU_STOP_ID);
    test_support::settle(cx);
    assert!(drawn(cx, "prompt"), "premise: the question asks");
    push(
        &mut fake,
        &["a", "b"],
        &[(session("a"), 1), (session("b"), 0)],
        cx,
    );
    assert!(!drawn(cx, "session-menu-c"), "premise: c is gone");
    assert!(drawn(cx, "prompt"), "premise: the question is still open");

    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(
        focused_id(cx),
        resting,
        "focus recovered to where the window rests"
    );
}

/// [`a_right_press_question_whose_opener_went_recovers_focus`] where a click focuses the control it lands on (Linux).
#[gpui::test]
fn a_right_press_question_whose_opener_went_recovers_focus_on_linux(cx: &mut TestAppContext) {
    a_right_press_question_whose_opener_went_recovers_focus(cx, true);
}

/// [`a_right_press_question_whose_opener_went_recovers_focus`] under the macOS click rule, where a click focuses
/// nothing.
#[gpui::test]
fn a_right_press_question_whose_opener_went_recovers_focus_on_macos(cx: &mut TestAppContext) {
    a_right_press_question_whose_opener_went_recovers_focus(cx, false);
}

/// Move to group's New group… returns focus, when the user backs out of it, to where the marked menu that offered it
/// returns focus, which R-DK175 makes where it was before that menu opened: before the right press for a right press's
/// menu, and for the bar's own menu the bar's ⋯ only where the click on it focused it (Linux's click rule; on macOS
/// the click leaves focus where it was). The editor names no control of its own, as the bulk question no longer does
/// (R-0Q647).
/// Specified, under each click rule: with a and b marked and focus on a's ⋯ button, a right press on b, Move to group
/// and New group… open the group name editor, and Escape closes it with both marks kept and focus back on a's ⋯
/// button, where it was before the press; a click on the bar's ⋯, Move to group and New group… then open it again,
/// and Escape puts focus on the bar's ⋯ under Linux's click rule and back on a's ⋯ button under macOS's.
fn new_group_returns_focus_where_its_menu_does(cx: &mut TestAppContext, click_focuses: bool) {
    let (mut fake, cx, before) = two_marked_asking(cx, click_focuses);
    let at = on_row(cx, "b");
    right_press(cx, at);
    assert!(drawn(cx, MENU_ID), "premise: the marked menu opened");
    test_support::click(cx, "session-marked-menu-group");
    test_support::click(cx, "session-marked-menu-group-new");
    assert!(
        drawn(cx, "rename-field"),
        "premise: the group name editor opened"
    );
    keys(cx, "escape");
    assert!(!drawn(cx, "rename-field"));
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the marks stay");
    assert_eq!(
        focused_id(cx),
        before,
        "from a right press: back where focus was before the press"
    );

    test_support::click(cx, MENU_TOGGLE_ID);
    test_support::click(cx, "session-marked-menu-group");
    test_support::click(cx, "session-marked-menu-group-new");
    assert!(
        drawn(cx, "rename-field"),
        "premise: the editor opened from the bar"
    );
    keys(cx, "escape");
    assert!(!drawn(cx, "rename-field"));
    let expected = if click_focuses {
        Some(MENU_TOGGLE_ID.to_string())
    } else {
        before
    };
    assert_eq!(
        focused_id(cx),
        expected,
        "from the bar's ⋯: on the ⋯ only if the click focused it"
    );
    assert_eq!(requests(&mut fake), [], "backing out sent nothing");
}

/// [`new_group_returns_focus_where_its_menu_does`] where a click focuses the control it lands on (Linux).
#[gpui::test]
fn new_group_returns_focus_where_its_menu_does_on_linux(cx: &mut TestAppContext) {
    new_group_returns_focus_where_its_menu_does(cx, true);
}

/// [`new_group_returns_focus_where_its_menu_does`] under the macOS click rule, where a click focuses nothing.
#[gpui::test]
fn new_group_returns_focus_where_its_menu_does_on_macos(cx: &mut TestAppContext) {
    new_group_returns_focus_where_its_menu_does(cx, false);
}

/// How a test opens the marked menu while the open session's terminal holds focus.
#[derive(Clone, Copy, Debug)]
enum MarkedOpening {
    /// A right press on a marked row, which moves no focus.
    RightPress,
    /// A click on the marked bar's ⋯ under the macOS click rule, which focuses nothing.
    BarClickOnMacos,
}

/// A metadata action chosen from the marked menu leaves focus where closing the menu returned it, the terminal it
/// was in before the menu opened (R-DK175: "Closing something the user opened returns focus to where it was before
/// it opened, on every platform, including those where clicking the button that opened it did not move focus to the
/// button"). The action clears the marks, so the bar's ⋯ goes, and focus used to be moved on to the order's title
/// regardless, which took the keyboard away from the terminal the user was typing in; that move is only for focus the
/// menu returned to the vanishing ⋯ (`marking_tests`' Pin test, under Linux's click rule, pins it). Specified, under
/// the macOS click rule and for each opening (a right press on b, a click on the bar's ⋯): with c open and its
/// terminal focused, c's group "Project" listed, and a and b marked, choosing Pin sends requests, clears the marks and
/// leaves the terminal focused; marked again, Move to group then "Project" does the same.
fn a_marked_menus_metadata_action_leaves_the_terminal_focused(
    cx: &mut TestAppContext,
    opening: MarkedOpening,
) {
    let state = grouped_snapshot(
        &[session("c").grouped(10), session("a"), session("b")],
        vec![group(10, "Project", 1, false)],
    );
    let (mut fake, _list, cx) = open_list(cx, state);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    requests(&mut fake);
    test_support::settle(cx);
    assert!(
        test_support::terminal_focused(cx),
        "{opening:?}: premise: c's terminal holds focus"
    );
    for (item, submenu_item) in [
        ("session-marked-menu-pin", None),
        (
            "session-marked-menu-group",
            Some("session-marked-menu-group-10"),
        ),
    ] {
        mark(cx, &["session-row-a", "session-row-b"]);
        requests(&mut fake);
        assert_eq!(
            count(cx).as_deref(),
            Some("2 marked"),
            "{opening:?} {item}: premise: two marks"
        );
        assert!(
            test_support::terminal_focused(cx),
            "{opening:?} {item}: premise: marking left the terminal focused"
        );
        match opening {
            MarkedOpening::RightPress => {
                let at = on_row(cx, "b");
                right_press(cx, at);
            }
            MarkedOpening::BarClickOnMacos => test_support::click(cx, MENU_TOGGLE_ID),
        }
        // The open menu holds focus itself; where focus was before it opened is what closing it restores.
        assert!(
            drawn(cx, MENU_ID),
            "{opening:?} {item}: premise: the marked menu opened"
        );
        test_support::click(cx, item);
        if let Some(submenu_item) = submenu_item {
            test_support::click(cx, submenu_item);
        }
        test_support::settle(cx);
        assert_eq!(
            count(cx),
            None,
            "{opening:?} {item}: the action cleared the marks"
        );
        assert!(
            !requests(&mut fake).is_empty(),
            "{opening:?} {item}: the action's requests went out"
        );
        assert!(
            test_support::terminal_focused(cx),
            "{opening:?} {item}: focus stayed on the terminal, not {:?}",
            focused_id(cx)
        );
    }
}

/// [`a_marked_menus_metadata_action_leaves_the_terminal_focused`] for a right press's marked menu.
#[gpui::test]
fn a_right_press_menus_metadata_action_leaves_the_terminal_focused(cx: &mut TestAppContext) {
    a_marked_menus_metadata_action_leaves_the_terminal_focused(cx, MarkedOpening::RightPress);
}

/// [`a_marked_menus_metadata_action_leaves_the_terminal_focused`] for the bar's own menu, opened by a click under the
/// macOS click rule.
#[gpui::test]
fn a_bar_menus_metadata_action_leaves_the_terminal_focused_on_macos(cx: &mut TestAppContext) {
    a_marked_menus_metadata_action_leaves_the_terminal_focused(cx, MarkedOpening::BarClickOnMacos);
}

/// The other half of [`a_marked_menus_metadata_action_leaves_the_terminal_focused`]: when closing the menu returns
/// focus to the bar's ⋯ itself, the action must still move it on, or clearing the marks takes the ⋯ away with the bar
/// and focus falls to recovery instead of staying in the list the user was working in. Moving to an existing group
/// leaves `apply_metadata` early, so it needs its own pin beside the Pin path `marking_tests` covers. Specified, under
/// Linux's click rule (a click on the ⋯ focuses it): with a and b marked and c's group "Project" listed, a click on the
/// bar's ⋯ then Move to group and "Project" sends the moves, clears the marks and leaves focus on the order's title.
#[gpui::test]
fn a_bar_menus_group_move_moves_focus_from_the_vanishing_toggle_to_the_title(
    cx: &mut TestAppContext,
) {
    let state = grouped_snapshot(
        &[session("c").grouped(10), session("a"), session("b")],
        vec![group(10, "Project", 1, false)],
    );
    let (mut fake, _list, cx) = open_list(cx, state);
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    mark(cx, &["session-row-a", "session-row-b"]);
    requests(&mut fake);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "premise: two marks");
    test_support::click(cx, MENU_TOGGLE_ID);
    assert!(drawn(cx, MENU_ID), "premise: the marked menu opened");
    test_support::click(cx, "session-marked-menu-group");
    test_support::click(cx, "session-marked-menu-group-10");
    test_support::settle(cx);
    assert_eq!(count(cx), None, "the move cleared the marks");
    assert!(
        !requests(&mut fake).is_empty(),
        "the move's requests went out"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-order"));
}

/// R-0SXN6: "Shift+F10 on a focused row or group header, or a control inside it, opens its menu beside the row".
/// Specified: with focus on the group's ⋯ button (its menu opened and closed with Escape), Shift+F10 opens the group's
/// menu ("Group actions") with its left edge 10 pixels past that button.
#[gpui::test]
fn shift_f10_on_a_group_header_opens_its_menu_beside_it(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[session("m").grouped(10), session("loose")],
        vec![group(10, "Project", 1, false)],
    );
    let (_fake, cx) = open_main(cx, state);
    test_support::click(cx, "session-menu-group/10");
    keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-group/10"),
        "premise: focus is on the group's ⋯ button"
    );
    keys(cx, "shift-f10");
    assert_eq!(
        label_of(cx, "session-group-menu-items").as_deref(),
        Some("Group actions")
    );
    let button = test_support::bounds(cx, "session-menu-group/10");
    assert_eq!(
        test_support::bounds(cx, "session-menu").left(),
        button.right() + px(10.)
    );
}
