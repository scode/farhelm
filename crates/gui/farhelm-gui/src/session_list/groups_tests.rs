//! The group layout and controls read the same pushed metadata as a real
//! window. The fake holds writes so the tests can observe pending choices.

use farhelm_helm_client::{
    Method,
    fake::{FakeCommand, FakeHelm},
};
use farhelm_proto::ui_channel::{CollectionState, SessionGroup};
use gpui::{Modifiers, TestAppContext};
use serde_json::json;

use super::host_rail::tests::filtered;
use super::menu_tests::{any_layer, drawn, label_of, snapshot};
use super::pins_tests::over;
use super::row_tests::node;
use super::tests::{Fixture, change, listing_meta, open_main, painted_frame, row_order, session};
use crate::operations::{OpKey, Work};
use crate::session;
use crate::test_support::{self, focused_id, frame};

/// Group layout shifts the status control in both densities without narrowing the row's open control. Each drawn
/// member carries its guide and the loose row after the group has none.
#[gpui::test]
fn members_keep_their_indent_when_the_list_goes_compact(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[
            session("global").pinned(1),
            session("pin").pinned(2).grouped(10),
            session("member").grouped(10),
            session("loose"),
        ],
        vec![group(10, "Project", 2, false)],
    );
    let (_fake, cx) = open_main(cx, state);
    let check = |cx: &mut gpui::VisualTestContext| {
        let nodes = frame(cx);
        assert_eq!(row_order(&nodes), ["global", "pin", "member", "loose"]);
        let bounds = |id: &str| node(&nodes, id).expect(id).bounds;
        let row = bounds("session-row-loose");
        let dot = bounds("session-seen-loose");
        for (item, button, status, guide) in [
            (
                "session-item-pin",
                "session-row-pin",
                "session-seen-pin",
                "session-group-guide-pin",
            ),
            (
                "session-item-member",
                "session-row-member",
                "session-seen-member",
                "session-group-guide-member",
            ),
        ] {
            let member = bounds(button);
            assert_eq!(member.left(), row.left());
            assert_eq!(member.right(), row.right());
            assert_eq!(bounds(status).left() - dot.left(), gpui::px(16.));
            let guide = test_support::bounds(cx, guide);
            assert_eq!(guide.left() - member.left(), gpui::px(20.));
            assert_eq!(guide.top(), member.top());
            assert_eq!(guide.bottom(), bounds(item).bottom());
        }
        assert!(cx.debug_bounds("session-group-guide-loose").is_none());
        row.size.height
    };
    let height = check(cx);
    test_support::click(cx, "session-order");
    test_support::click(cx, super::order::COMPACT_ID);
    assert!(
        check(cx) < height,
        "Compact removed the loose row's second line"
    );

    // Hover's text is the same description the member's open control exposes to accessibility clients.
    let member = "session-row-member";
    let at = test_support::center(cx, member);
    let description = super::row_tests::help_at(cx, member, at).expect("member description");
    assert!(description.starts_with("Group Project. "));
}

/// The marker carries selection while the chosen member is hidden. Choosing it must leave shared collapse alone,
/// and opening the group moves selection back to the member row.
#[gpui::test]
fn a_collapsed_group_marks_its_open_member_without_expanding(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[
            session("loose"),
            session("hidden").title("Review \u{202e} notes").grouped(10),
            session("other").grouped(20),
        ],
        vec![group(10, "Review", 1, true), group(20, "Tools", 1, true)],
    );
    let (mut fake, cx) = open_main(cx, state);
    let _ = group_commands(&mut fake);
    assert_eq!(
        row_order(&frame(cx)),
        ["loose"],
        "both groups start collapsed"
    );
    assert!(cx.debug_bounds("session-group-10-open").is_none());
    cx.update(|_, cx| super::selection::choose("hidden", cx));
    test_support::settle(cx);
    assert_eq!(
        row_order(&frame(cx)),
        ["loose"],
        "the open member is still hidden"
    );
    assert!(
        group_commands(&mut fake).is_empty(),
        "opening sends no collapse write"
    );
    let marker = test_support::bounds(cx, "session-group-10-open");
    assert_eq!(marker.size.width, gpui::px(3.));
    assert!(cx.debug_bounds("session-group-20-open").is_none());

    let toggle = test_support::center(cx, "session-group-10-toggle");
    cx.simulate_mouse_move(toggle, None, gpui::Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    let help = cx
        .update(|window, cx| crate::layers::shown_tooltip(window, cx))
        .expect("group toggle help");
    assert!(
        help.text
            .contains("Holds the open session: Review <U+202E> notes")
    );

    test_support::click(cx, "session-group-10-toggle");
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, "session-item-hidden")
            .expect("expanded member")
            .selected,
        Some(true)
    );
    assert!(cx.debug_bounds("session-group-10-open").is_none());
}

/// A named group as stored by the helm. A filtered fixture can name a
/// member total larger than the number of rows it sends.
pub(super) fn group(id: i64, name: &str, members: u64, collapsed: bool) -> SessionGroup {
    SessionGroup {
        id,
        name: name.to_owned(),
        position: id,
        collapsed,
        members,
    }
}

pub(super) fn grouped_snapshot(
    rows: &[Fixture],
    groups: Vec<SessionGroup>,
) -> Vec<CollectionState> {
    let rows: Vec<_> = rows.iter().cloned().map(|row| (row, 0)).collect();
    let mut state = snapshot(&rows, false);
    state[0].meta.session_groups = groups;
    state
}

/// The test drives just the group writes. Answer the main view's usual
/// selection and read marks as they come in so they cannot hold it up.
fn group_commands(helm: &mut FakeHelm) -> Vec<FakeCommand> {
    helm.commands()
        .into_iter()
        .filter(|command| {
            if command.path.starts_with("/api/session-groups") || command.path.ends_with("/group") {
                true
            } else {
                helm.reply(command.id, 200, None);
                false
            }
        })
        .collect()
}

/// Collapse hides all rows while leaving the muted live wait eligible for
/// the header's dot. Reversing a pending expand stays visible and persists
/// after the first write, even while the pointer holds the row order.
#[gpui::test]
fn grouped_layout_and_collapse_queue_follow_the_latest_choice(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[
            session("loose"),
            session("run").grouped(10),
            session("wait")
                .title("Waiting member")
                .status(json!({"state": "waiting"}))
                .muted(None)
                .pinned(5)
                .grouped(10),
            session("global").pinned(12),
        ],
        vec![group(10, "Project", 2, true)],
    );
    let (mut fake, cx) = open_main(cx, state);
    let _ = group_commands(&mut fake);
    assert_eq!(
        row_order(&frame(cx)),
        ["global", "loose"],
        "premise: the stored group is collapsed"
    );
    let attention = label_of(cx, "session-group-10-attention").expect("one attention mark");
    assert!(
        attention.contains("Waiting member") && attention.ends_with("Waiting"),
        "{attention}"
    );
    test_support::click(cx, "session-group-10-toggle");
    assert_eq!(row_order(&frame(cx)), ["global", "wait", "run", "loose"]);
    assert!(!drawn(cx, "session-group-10-attention"));
    let first = group_commands(&mut fake);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].method, Method::Patch);
    assert_eq!(first[0].path, "/api/session-groups/10");
    assert_eq!(first[0].body, Some(json!({"collapsed": false})));
    test_support::click(cx, "session-group-10-toggle");
    assert_eq!(row_order(&frame(cx)), ["global", "loose"]);
    assert!(group_commands(&mut fake).is_empty());
    fake.reply(first[0].id, 200, None);
    test_support::settle(cx);
    let second = group_commands(&mut fake);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].body, Some(json!({"collapsed": true})));
}

/// The full roster drives a menu even if this list has no matching member
/// of the destination. The menu uses its stored ID and the reply reveals its first visible member and header
/// even when the pointer holds the old layout.
#[gpui::test]
fn row_menu_can_move_to_a_group_with_no_displayed_members(cx: &mut TestAppContext) {
    let state = grouped_snapshot(&[session("a")], vec![group(10, "Offscreen", 2, false)]);
    let (mut fake, cx) = open_main(cx, state);
    let _ = group_commands(&mut fake);
    assert_eq!(row_order(&frame(cx)), ["a"]);
    assert!(!drawn(cx, "session-group-10-toggle"));
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-group");
    assert_eq!(
        label_of(cx, "session-menu-group-10").as_deref(),
        Some("Offscreen")
    );
    test_support::click(cx, "session-menu-group-10");
    let written = group_commands(&mut fake);
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].path, "/api/sessions/a/group");
    assert_eq!(written[0].body, Some(json!({"target": {"group": 10}})));
    over(cx, "session-row-a");
    push_membership(
        &mut fake,
        cx,
        &["a"],
        vec![group(10, "Offscreen", 3, false)],
        &[session("a").grouped(10)],
    );
    assert!(!drawn(cx, "session-group-10-toggle"));
    fake.reply(written[0].id, 200, None);
    test_support::settle(cx);
    assert!(drawn(cx, "session-group-10-toggle"));
}

/// Push a group edit in a separate frame before the reply (R-6XCCZ). Seeing the old layout in this frame
/// establishes that the pointer really holds it and that a push alone can't release it.
fn push_membership(
    fake: &mut FakeHelm,
    cx: &mut gpui::VisualTestContext,
    order: &[&str],
    groups: Vec<SessionGroup>,
    changed: &[Fixture],
) {
    let mut meta = listing_meta(order, order.len() as u64, false);
    meta.session_groups = groups;
    fake.push(change(meta, changed, &[]));
    test_support::settle(cx);
}

/// A pin can change areas without losing its pin. In either direction the menu sends no drag guard, and the
/// reply puts the pin last among its new neighbors even with the pointer still over the rows (R-4WMYZ).
#[gpui::test]
fn a_menu_move_and_global_pins_end_the_hold(cx: &mut TestAppContext) {
    let roster = |members| vec![group(10, "Project", members, false)];
    let rows = [
        session("a").pinned(1),
        session("b").pinned(2),
        session("c").pinned(1).grouped(10),
    ];
    let (mut fake, cx) = open_main(cx, grouped_snapshot(&rows, roster(1)));
    let _ = group_commands(&mut fake);
    let order = ["a", "b", "c"];
    assert_eq!(row_order(&frame(cx)), order);
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-group");
    test_support::click(cx, "session-menu-group-10");
    let [into] = &group_commands(&mut fake)[..] else {
        panic!("one move")
    };
    assert_eq!(into.path, "/api/sessions/a/group");
    assert_eq!(into.body, Some(json!({"target": {"group": 10}})));
    over(cx, "session-row-b");
    push_membership(
        &mut fake,
        cx,
        &order,
        roster(2),
        &[session("a").pinned(2).grouped(10)],
    );
    assert_eq!(row_order(&frame(cx)), order);
    fake.reply(into.id, 200, None);
    test_support::settle(cx);
    assert_eq!(row_order(&frame(cx)), ["b", "c", "a"]);
    assert!(cx.debug_bounds("session-group-guide-a").is_some());

    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-group");
    assert_eq!(
        label_of(cx, "session-menu-group-remove").as_deref(),
        Some("Global pins")
    );
    test_support::click(cx, "session-menu-group-remove");
    let [out] = &group_commands(&mut fake)[..] else {
        panic!("one move back")
    };
    assert_eq!(out.path, "/api/sessions/a/group");
    assert_eq!(out.body, Some(json!({"target": "ungrouped"})));
    over(cx, "session-row-c");
    push_membership(&mut fake, cx, &order, roster(1), &[session("a").pinned(3)]);
    assert_eq!(row_order(&frame(cx)), ["b", "c", "a"]);
    fake.reply(out.id, 200, None);
    test_support::settle(cx);
    assert_eq!(row_order(&frame(cx)), ["b", "a", "c"]);
    assert!(cx.debug_bounds("session-group-guide-a").is_none());
}

/// The pointer can start a fresh hold while the rest of the batch waits. Remove from group must release each
/// hold on that row's own reply, including for an unpinned row emptying the group.
#[gpui::test]
fn each_marked_menu_move_ends_its_own_hold(cx: &mut TestAppContext) {
    use super::marking::{Gesture, MENU_TOGGLE_ID};
    let roster = |members| vec![group(10, "Project", members, false)];
    let rows = [
        session("loose"),
        session("a").pinned(1).grouped(10),
        session("b").grouped(10),
    ];
    let order = ["loose", "a", "b"];
    let (mut fake, list, cx) =
        super::marking_tests::open_list(cx, grouped_snapshot(&rows, roster(2)));
    let _ = group_commands(&mut fake);
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            for key in ["a", "b"] {
                list.row_clicked(key, Gesture::Toggle, cx);
            }
        })
    });
    test_support::settle(cx);
    assert_eq!(row_order(&frame(cx)), ["a", "b", "loose"]);
    test_support::click(cx, MENU_TOGGLE_ID);
    test_support::click(cx, "session-marked-menu-group");
    test_support::click(cx, "session-marked-menu-group-remove");
    let [pin] = &group_commands(&mut fake)[..] else {
        panic!("one move at a time")
    };
    assert_eq!(pin.path, "/api/sessions/a/group");
    assert_eq!(pin.body, Some(json!({"target": "ungrouped"})));
    over(cx, "session-row-loose");
    push_membership(&mut fake, cx, &order, roster(1), &[session("a").pinned(1)]);
    assert!(cx.debug_bounds("session-group-guide-a").is_some());
    fake.reply(pin.id, 200, None);
    test_support::settle(cx);
    assert!(cx.debug_bounds("session-group-guide-a").is_none());
    let [loose] = &group_commands(&mut fake)[..] else {
        panic!("the second move")
    };
    assert_eq!(loose.path, "/api/sessions/b/group");
    assert_eq!(loose.body, Some(json!({"target": "ungrouped"})));
    over(cx, "session-row-a");
    push_membership(&mut fake, cx, &order, vec![], &[session("b")]);
    assert!(drawn(cx, "session-group-10-toggle"));
    assert_eq!(row_order(&frame(cx)), ["a", "b", "loose"]);
    fake.reply(loose.id, 200, None);
    test_support::settle(cx);
    assert!(!drawn(cx, "session-group-10-toggle"));
    assert_eq!(row_order(&frame(cx)), ["a", "loose", "b"]);
}

/// A closing editor can count as pointer movement over the list. It must not revive the old layout after
/// Create succeeds, or the new header and the move that populated it would both be invisible.
#[gpui::test]
fn new_group_shows_its_header_when_the_dialog_closes_over_the_rows(cx: &mut TestAppContext) {
    let state = grouped_snapshot(&[session("loose"), session("a")], vec![]);
    let (mut fake, list, cx) = super::marking_tests::open_list(cx, state);
    let _ = group_commands(&mut fake);
    // GPUI's test window on Linux always reports the pointer outside (see Hold's menu close rule).
    cx.update(|_, cx| list.update(cx, |list, _| list.pointer_in_window_reads(|_| true)));
    over(cx, "session-row-a");
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-group");
    test_support::click(cx, "session-menu-group-new");
    assert!(drawn(cx, "rename-field"));
    over(cx, "session-row-loose");
    test_support::keys(cx, "w o r k enter");
    let (create, sessions) = created_with(&mut fake);
    assert_eq!(sessions, json!(["a"]));
    push_membership(
        &mut fake,
        cx,
        &["loose", "a"],
        vec![group(10, "work", 1, false)],
        &[session("a").grouped(10)],
    );
    assert!(!drawn(cx, "session-group-10-toggle"));
    assert_eq!(row_order(&frame(cx)), ["loose", "a"]);
    fake.reply(create, 200, None);
    test_support::settle(cx);
    assert!(!drawn(cx, "rename-field"));
    assert!(drawn(cx, "session-group-10-toggle"));
    assert_eq!(row_order(&frame(cx)), ["a", "loose"]);
}

/// Keyboard Ungroup returns focus to the opening button. The pushed roster takes the button away before the
/// held header goes, so check focus recovery across that frame too (R-60DWB, R-8GH0R, R-C6Q1P).
#[gpui::test]
fn keyboard_ungroup_returns_focus_home_and_releases_the_header(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[session("loose"), session("a").grouped(10)],
        vec![group(10, "Project", 1, false)],
    );
    let (mut fake, cx) = open_main(cx, state);
    let _ = group_commands(&mut fake);
    let home = cx
        .update(|window, cx| crate::focus::drawn_home(window, cx))
        .expect("a drawn home");
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-group/10");
    test_support::keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-group/10"));
    over(cx, "session-row-loose");
    test_support::keys(cx, "shift-f10");
    assert_eq!(focused_id(cx).as_deref(), Some("session-group-rename"));
    test_support::keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("session-group-ungroup"));
    test_support::keys(cx, "enter");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-group/10"));
    let [ungroup] = &group_commands(&mut fake)[..] else {
        panic!("one Ungroup")
    };
    assert_eq!(ungroup.method, Method::Delete);
    assert_eq!(ungroup.path, "/api/session-groups/10");
    push_membership(&mut fake, cx, &["loose", "a"], vec![], &[session("a")]);
    assert!(drawn(cx, "session-group-10-toggle"));
    assert_eq!(row_order(&frame(cx)), ["a", "loose"]);
    assert!(test_support::focused(cx, &home));
    fake.reply(ungroup.id, 200, None);
    test_support::settle(cx);
    assert!(!drawn(cx, "session-group-10-toggle"));
    assert_eq!(row_order(&frame(cx)), ["loose", "a"]);
    assert!(test_support::focused(cx, &home));
}

/// A refusal must not release an unrelated reorder the pointer is holding back. Leaving the list afterwards
/// shows that the pushed order did reach the client.
#[gpui::test]
fn a_refused_menu_move_keeps_the_hold(cx: &mut TestAppContext) {
    let roster = || vec![group(10, "Project", 1, false)];
    let rows = [session("m").grouped(10), session("a"), session("b")];
    let (mut fake, cx) = open_main(cx, grouped_snapshot(&rows, roster()));
    let _ = group_commands(&mut fake);
    assert_eq!(row_order(&frame(cx)), ["m", "a", "b"]);
    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-group");
    test_support::click(cx, "session-menu-group-10");
    let [request] = &group_commands(&mut fake)[..] else {
        panic!("one menu move")
    };
    assert_eq!(request.path, "/api/sessions/a/group");
    over(cx, "session-row-b");
    push_membership(&mut fake, cx, &["m", "b", "a"], roster(), &[]);
    assert_eq!(row_order(&frame(cx)), ["m", "a", "b"]);
    fake.reply(request.id, 409, Some(json!("move refused")));
    test_support::settle(cx);
    assert!(
        label_of(cx, "session-outcome-a")
            .unwrap()
            .contains("move refused")
    );
    assert_eq!(row_order(&frame(cx)), ["m", "a", "b"]);
    super::pins_tests::away(cx);
    assert_eq!(row_order(&frame(cx)), ["m", "b", "a"]);
}

/// Ungroup asks nothing and cannot be undone, and it is drawn right below Move down. When the group below goes, Move
/// down goes too, and Ungroup would take its exact place and its keyboard focus. So the menu closes instead (R-2805S).
/// A press on the frame that draws the change meets an empty panel, so it goes to the page behind, as a click beside
/// the menu does.
///
/// The menu reopened at the end shows that the hazard is real: its Ungroup is where Move down was. Specified: with the
/// first of two groups' menu open, the second one going closes the menu, and a press where Move down was, on the frame
/// that first draws the change and after the close, sends nothing.
#[gpui::test]
fn the_group_below_going_closes_the_menu_before_ungroup_takes_move_downs_place(
    cx: &mut TestAppContext,
) {
    let state = grouped_snapshot(
        &[session("m").grouped(10), session("n").grouped(20)],
        vec![group(10, "Project", 1, false), group(20, "Other", 1, false)],
    );
    let (mut fake, cx) = open_main(cx, state);
    let _ = group_commands(&mut fake);
    test_support::click(cx, "session-menu-group/10");
    test_support::show_next_frame(cx);
    let move_down = test_support::center(cx, "session-menu-move-down");

    let mut meta = listing_meta(&["m", "n"], 2, false);
    meta.session_groups = vec![group(10, "Project", 1, false)];
    let gone = change(meta, &[session("n")], &[]);
    let gone = farhelm_helm_client::collections::decode_changes(gone).unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&gone, cx));
        // The new frame's listeners are in place from here, and the close waits for the end of this update.
        window.draw(cx).clear(cx);
        test_support::click_before_redraw(move_down, window, cx);
    });
    test_support::settle(cx);
    assert!(!any_layer(cx));
    test_support::show_next_frame(cx);
    cx.simulate_click(move_down, Modifiers::none());
    test_support::settle(cx);
    assert!(group_commands(&mut fake).is_empty());

    test_support::click(cx, "session-menu-group/10");
    assert!(
        test_support::bounds(cx, "session-group-ungroup").contains(&move_down),
        "the premise: Ungroup is drawn where Move down was"
    );
}

/// A group's menu that closed on every push could hardly be used while the group's sessions work, so it stays open
/// while its items keep their words and their places (R-2805S). Specified: the menu stays open, with focus on the item
/// the user moved to, through another member arriving and another name for the group, and stays open while a request on
/// the group greys its items out under the same words. When the group below then goes, Move down goes with it, the menu
/// closes, and focus returns to the group's button as when the user closes it (R-DK175). The click rule is Linux's,
/// under which the click that opened the menu focused the button.
#[gpui::test]
fn a_group_menu_stays_open_while_its_items_stay_the_same(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[session("m").grouped(10), session("n").grouped(20)],
        vec![group(10, "Project", 1, false), group(20, "Other", 1, false)],
    );
    let (mut fake, cx) = open_main(cx, state);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, "session-menu-group/10");
    test_support::keys(cx, "down");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-move-down"),
        "the premise: Move down is the second item"
    );

    let mut meta = listing_meta(&["m", "o", "n"], 3, false);
    meta.session_groups = vec![group(10, "Renamed", 2, false), group(20, "Other", 1, false)];
    fake.push(change(meta, &[session("o").grouped(10)], &[]));
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-move-down"));

    cx.update(|_, cx| {
        let operations = session::current_operations(cx).unwrap();
        let ungroup = super::groups::ungroup(10).unwrap();
        operations.update(cx, |operations, cx| {
            operations
                .start(&OpKey::session_group(10), ungroup, cx, |_, _| {})
                .unwrap()
        });
    });
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-move-down"));
    let _ = group_commands(&mut fake);
    test_support::click(cx, "session-group-ungroup");
    assert!(
        group_commands(&mut fake).is_empty() && drawn(cx, "session-group-ungroup"),
        "greyed out: the press did nothing and the menu is still open"
    );

    let mut meta = listing_meta(&["m", "o", "n"], 3, false);
    meta.session_groups = vec![group(10, "Renamed", 2, false)];
    fake.push(change(meta, &[session("n")], &[]));
    test_support::settle(cx);
    assert!(!any_layer(cx), "the menu lost an item and closed");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-group/10"));
}

/// A duplicate name should cost the user only a name change. Cancel before or after a refusal returns
/// to the marked menu button with both rows still marked. Retrying in the dialog sends one request for
/// the same rows and clears the marks only on the successful reply (R-YF39B).
#[gpui::test]
fn marked_new_group_keeps_marks_through_refusal_and_clears_them_on_success(
    cx: &mut TestAppContext,
) {
    use super::marking::{Gesture, MENU_TOGGLE_ID};
    use super::marking_tests::markers;
    let state = grouped_snapshot(
        &[session("a"), session("b"), session("c").grouped(10)],
        vec![group(10, "work", 1, false)],
    );
    let (mut fake, list, cx) = super::marking_tests::open_list(cx, state);
    let _ = group_commands(&mut fake);
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            list.row_clicked("a", Gesture::Toggle, cx);
            list.row_clicked("b", Gesture::Toggle, cx);
        })
    });
    test_support::settle(cx);
    assert_eq!(markers(cx), ["a", "b"]);
    let open = |cx: &mut gpui::VisualTestContext| {
        test_support::click(cx, MENU_TOGGLE_ID);
        test_support::click(cx, "session-marked-menu-group");
        test_support::click(cx, "session-marked-menu-group-new");
        assert!(test_support::focus_in(cx, "rename-field"));
    };
    open(cx);
    test_support::keys(cx, "escape");
    assert_eq!(markers(cx), ["a", "b"]);
    assert_eq!(focused_id(cx).as_deref(), Some(MENU_TOGGLE_ID));
    assert!(group_commands(&mut fake).is_empty());
    let request = |fake: &mut FakeHelm, name: &str| {
        let [create] = &group_commands(fake)[..] else {
            panic!("one request for both sessions")
        };
        assert_eq!(create.path, "/api/session-groups");
        assert_eq!(create.method, Method::Post);
        assert_eq!(
            create.body,
            Some(json!({"name": name, "sessions": ["a", "b"]}))
        );
        create.id
    };
    let refuse = |fake: &mut FakeHelm, cx: &mut gpui::VisualTestContext| {
        open(cx);
        test_support::keys(cx, "w o r k enter");
        let create = request(fake, "work");
        assert_eq!(markers(cx), ["a", "b"]);
        fake.reply(create, 400, Some(json!("a group already has that name")));
        test_support::settle(cx);
        assert!(test_support::focus_in(cx, "rename-field"));
        assert_eq!(markers(cx), ["a", "b"]);
        assert_eq!(
            label_of(cx, "rename-refusal").as_deref(),
            Some("a group already has that name")
        );
    };
    refuse(&mut fake, cx);
    // The refusal is a tab stop whose name says which dialog it belongs to (R-SA17S).
    assert_eq!(
        label_of(cx, "rename-body-stop").as_deref(),
        Some("New group details")
    );
    test_support::keys(cx, "escape");
    assert!(!drawn(cx, "rename-field"));
    assert_eq!(markers(cx), ["a", "b"]);
    assert_eq!(focused_id(cx).as_deref(), Some(MENU_TOGGLE_ID));

    refuse(&mut fake, cx);
    test_support::keys(cx, "s enter");
    let retry = request(&mut fake, "works");
    // The roster can reach the window a frame before the reply (R-6XCCZ).
    push_membership(
        &mut fake,
        cx,
        &["a", "b", "c"],
        vec![group(10, "work", 1, false), group(20, "works", 2, false)],
        &[session("a").grouped(20), session("b").grouped(20)],
    );
    assert_eq!(markers(cx), ["a", "b"]);
    fake.reply(retry, 200, None);
    test_support::settle(cx);
    assert!(!drawn(cx, "rename-field"));
    assert!(!drawn(cx, MENU_TOGGLE_ID));
    assert!(markers(cx).is_empty());
}

/// Why this matters: the button here is Create, so a line that something was "not saved" would leave the user wondering
/// what. A dropped press with no line at all would look like a broken button (R-08Z5Q, R-NFHE1).
///
/// Specified: another new group is being made when Create is pressed. Nothing is sent, the dialog keeps the name and
/// both marks, and it says that the group was not created.
#[gpui::test]
fn a_new_group_that_finds_another_in_progress_says_it_was_not_created(cx: &mut TestAppContext) {
    use super::marking::{Gesture, MENU_TOGGLE_ID};
    let state = grouped_snapshot(&[session("a"), session("b")], Vec::new());
    let (mut fake, list, cx) = super::marking_tests::open_list(cx, state);
    let _ = group_commands(&mut fake);
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            list.row_clicked("a", Gesture::Toggle, cx);
            list.row_clicked("b", Gesture::Toggle, cx);
        })
    });
    test_support::settle(cx);
    test_support::click(cx, MENU_TOGGLE_ID);
    test_support::click(cx, "session-marked-menu-group");
    test_support::click(cx, "session-marked-menu-group-new");
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("the premise: a connected helm");
        operations.update(cx, |operations, cx| {
            let key = OpKey::new_session_group();
            operations.hold(&key, Work::SessionGroup, cx)
        })
    })
    .expect("the premise: no other group was being made");
    test_support::keys(cx, "w o r k enter");
    assert!(group_commands(&mut fake).is_empty());
    assert!(drawn(cx, "rename-field"));
    assert_eq!(
        label_of(cx, "rename-refusal").as_deref(),
        Some("Not created: another operation was in progress. Try again.")
    );
    test_support::keys(cx, "escape");
    assert!(drawn(cx, MENU_TOGGLE_ID), "both sessions are still marked");
}

/// New group's dialog open for a, b and c, marked in a list that shows them and d, with the list's own requests
/// answered.
fn new_group_for_three(cx: &mut TestAppContext) -> (FakeHelm, &mut gpui::VisualTestContext) {
    use super::marking::{Gesture, MENU_TOGGLE_ID};
    let rows = ["a", "b", "c", "d"].map(session);
    let (mut fake, list, cx) =
        super::marking_tests::open_list(cx, grouped_snapshot(&rows, Vec::new()));
    let _ = group_commands(&mut fake);
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            for key in ["a", "b", "c"] {
                list.row_clicked(key, Gesture::Toggle, cx);
            }
        })
    });
    test_support::settle(cx);
    test_support::click(cx, MENU_TOGGLE_ID);
    test_support::click(cx, "session-marked-menu-group");
    test_support::click(cx, "session-marked-menu-group-new");
    assert!(drawn(cx, "rename-field"), "the premise: the dialog is open");
    assert_eq!(left_out_line(cx), None, "the premise: all three are listed");
    (fake, cx)
}

/// What the naming dialog says about the sessions that are gone, some of them or all, as assistive technology hears it
/// (R-R6TZG): text drawn without a role would still be seen but never announced.
fn left_out_line(cx: &mut gpui::VisualTestContext) -> Option<String> {
    label_of(cx, "rename-unavailable").or_else(|| label_of(cx, "rename-left-out"))
}

/// The sessions named by the one new group sent since the last look, and the request's id.
fn created_with(fake: &mut FakeHelm) -> (u64, serde_json::Value) {
    let [create] = &group_commands(fake)[..] else {
        panic!("one new group is sent");
    };
    assert_eq!(create.path, "/api/session-groups");
    (create.id, create.body.as_ref().unwrap()["sessions"].clone())
}

/// Why this matters: the helm refuses a whole new group over one missing session, and its refusal did not say which.
/// The dialog went on sending the same list, so Create could never work again, and the marks that made the list were
/// already gone (R-YF39B).
///
/// Specified: New group is open for a, b and c when b is deleted. The dialog says that one of the three will be left
/// out, and Create sends a and c.
#[gpui::test]
fn new_group_leaves_out_a_session_that_went_while_it_was_open(cx: &mut TestAppContext) {
    let (mut fake, cx) = new_group_for_three(cx);
    fake.push(change(
        listing_meta(&["a", "c", "d"], 3, false),
        &[],
        &["b"],
    ));
    test_support::settle(cx);
    assert_eq!(
        left_out_line(cx).as_deref(),
        Some("1 of the 3 sessions is no longer available and will be left out.")
    );
    test_support::keys(cx, "w o r k enter");
    assert_eq!(created_with(&mut fake).1, json!(["a", "c"]));
}

/// Why this matters: with none of its sessions left there is no group to make, and a Create that is refused each time
/// explains nothing. The name the user typed stays, since it may be worth keeping (R-YF39B, R-NNG26). Focus stays too
/// (R-WNTDZ): if it passed from Create to Cancel, an Enter meant for Create would throw the name away.
///
/// Specified: New group is open for a, b and c. Once two of them are gone the line counts both. Once all are gone it
/// says so, Create, which held focus, still holds it, and Create and Enter send nothing. The typed name is still in
/// the field.
#[gpui::test]
fn new_group_is_unavailable_once_all_its_sessions_went(cx: &mut TestAppContext) {
    let (mut fake, cx) = new_group_for_three(cx);
    test_support::keys(cx, "w o r k");
    fake.push(change(
        listing_meta(&["a", "d"], 2, false),
        &[],
        &["b", "c"],
    ));
    test_support::settle(cx);
    assert_eq!(
        left_out_line(cx).as_deref(),
        Some("2 of the 3 sessions are no longer available and will be left out.")
    );
    // The line that counts the missing sessions takes focus too, so it comes before Cancel and Create.
    test_support::keys(cx, "tab tab tab");
    let create = Some("rename-save");
    let premise = "the premise: Create holds focus";
    assert_eq!(test_support::focused_id(cx).as_deref(), create, "{premise}");
    fake.push(change(listing_meta(&["d"], 1, false), &[], &["a"]));
    test_support::settle(cx);
    assert_eq!(test_support::focused_id(cx).as_deref(), create);
    assert_eq!(
        left_out_line(cx).as_deref(),
        Some("These sessions are no longer available. You can copy the name or cancel.")
    );
    test_support::keys(cx, "enter");
    test_support::click(cx, "rename-save");
    assert!(group_commands(&mut fake).is_empty(), "nothing to create");
    assert!(
        painted_frame(cx).iter().any(|text| text == "work"),
        "the name stays"
    );
}

/// Why this matters: a row's own New group item passes its session as it was when the menu was drawn, so the session
/// can be gone before the dialog opens. Waiting for the next push to notice would leave a dialog that sends a request
/// it already knows to fail (R-YF39B).
///
/// Specified: the list has a, b, c and d, and none of x and y. New group opened for x alone says so in the words for
/// one session, and Enter sends nothing. Opened for a and y, it says that one of the two will be left out, and Create
/// sends a.
#[gpui::test]
fn new_group_leaves_out_a_session_that_went_before_it_opened(cx: &mut TestAppContext) {
    let (mut fake, cx) = new_group_for_three(cx);
    test_support::keys(cx, "escape");
    let open = |cx: &mut gpui::VisualTestContext, keys: &[&str]| {
        let keys = keys.iter().map(|key| key.to_string()).collect();
        cx.update(|window, cx| {
            let mark = crate::focus::Mark::take(cx);
            super::rename::group(
                None,
                keys,
                None,
                crate::focus::ReturnTo::Home,
                &mark,
                window,
                cx,
            )
        })
        .expect("the dialog opens");
        test_support::settle(cx);
    };
    open(cx, &["x"]);
    assert_eq!(
        left_out_line(cx).as_deref(),
        Some("This session is no longer available. You can copy the name or cancel.")
    );
    test_support::keys(cx, "w o r k enter");
    assert!(group_commands(&mut fake).is_empty(), "nothing to create");
    test_support::keys(cx, "escape");

    open(cx, &["a", "y"]);
    assert_eq!(
        left_out_line(cx).as_deref(),
        Some("1 of the 2 sessions is no longer available and will be left out.")
    );
    test_support::keys(cx, "w o r k enter");
    assert_eq!(created_with(&mut fake).1, json!(["a"]));
}

/// Why this matters: a filter or the listing's cap hides sessions that still exist, and dropping those would make a
/// group smaller than the user asked for (R-YF39B, R-269TH). What the list cannot prove is the helm's to refuse, and
/// the user must see that refusal.
///
/// Specified: New group is open for a, b and c. With b missing from a filtered listing, and then from a cut one, the
/// dialog leaves nothing out and Create sends all three; the helm's refusal shows, and the dialog stays.
#[gpui::test]
fn a_filtered_or_cut_list_leaves_no_session_out_of_a_new_group(cx: &mut TestAppContext) {
    let (mut fake, cx) = new_group_for_three(cx);
    test_support::keys(cx, "w o r k");
    for (listing, removed) in [
        (filtered(&["a", "c"], 4, 2), &["b", "d"][..]),
        (listing_meta(&["a", "c"], 4, true), &[][..]),
    ] {
        fake.push(change(listing, &[], removed));
        test_support::settle(cx);
        assert_eq!(left_out_line(cx), None);
        test_support::keys(cx, "enter");
        let (create, sessions) = created_with(&mut fake);
        assert_eq!(sessions, json!(["a", "b", "c"]));
        fake.reply(create, 404, Some(json!("no such session")));
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, "rename-refusal").as_deref(),
            Some("no such session")
        );
    }
}

/// Why this matters: a listing that cannot prove anything must not undo what an earlier one proved, or the refusal the
/// dialog just avoided comes back (R-YF39B).
///
/// Specified: New group is open for a, b and c, and b is replaced by n. After that a filtered, a cut and a failed
/// listing arrive; the dialog still says that one session will be left out, and Create sends a and c.
#[gpui::test]
fn a_session_proven_gone_stays_out_of_a_new_group(cx: &mut TestAppContext) {
    let (mut fake, cx) = new_group_for_three(cx);
    fake.push(change(
        listing_meta(&["n", "a", "c", "d"], 4, false),
        &[session("n")],
        &["b"],
    ));
    test_support::settle(cx);
    let mut failed = listing_meta(&[], 0, false);
    failed.availability = farhelm_proto::ui_channel::Availability::Unavailable {
        error: "the session list could not be read".into(),
    };
    for (listing, removed) in [
        (filtered(&["a", "d"], 4, 2), &["n", "c"][..]),
        (listing_meta(&["a", "d"], 4, true), &[][..]),
        (failed, &["a", "d"][..]),
    ] {
        fake.push(change(listing, &[], removed));
        test_support::settle(cx);
        assert_eq!(
            left_out_line(cx).as_deref(),
            Some("1 of the 3 sessions is no longer available and will be left out.")
        );
    }
    test_support::keys(cx, "w o r k enter");
    assert_eq!(created_with(&mut fake).1, json!(["a", "c"]));
}

/// Why this matters: a move of several marked sessions sends one request at a time, so the later ones wait. The user has
/// already been promised those moves, and their marks are gone. If a waiting session's move is dropped because a filter
/// hides it, nothing on screen ever says that it stayed behind (R-7VQSH, R-97RYH).
///
/// Specified: a, b and c are moved to "Project" and a's request is in flight. Then b is filtered out of the list, and c
/// joins the group from elsewhere. Once a's request is answered, b's goes out under its own key, and after that nothing
/// is sent for c.
#[gpui::test]
fn a_marked_move_reaches_a_session_hidden_before_its_turn(cx: &mut TestAppContext) {
    use super::marking::{Gesture, MENU_TOGGLE_ID};
    let roster = || vec![group(10, "Project", 1, false)];
    let state = grouped_snapshot(
        &[
            session("m").grouped(10),
            session("a"),
            session("b"),
            session("c"),
        ],
        roster(),
    );
    let (mut fake, list, cx) = super::marking_tests::open_list(cx, state);
    let _ = group_commands(&mut fake);
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            for key in ["a", "b", "c"] {
                list.row_clicked(key, Gesture::Toggle, cx);
            }
        })
    });
    test_support::settle(cx);
    test_support::click(cx, MENU_TOGGLE_ID);
    test_support::click(cx, "session-marked-menu-group");
    test_support::click(cx, "session-marked-menu-group-10");
    test_support::settle(cx);
    let [first] = &group_commands(&mut fake)[..] else {
        panic!("one move at a time")
    };
    assert_eq!(first.path, "/api/sessions/a/group", "the premise");
    cx.update(|_, cx| {
        assert!(
            super::outcome::in_flight("c", cx).is_some(),
            "the premise: c waits for its turn"
        );
    });

    let mut meta = super::host_rail::tests::filtered(&["m", "a", "c"], 4, 3);
    meta.session_groups = roster();
    fake.push(change(meta, &[session("c").grouped(10)], &["b"]));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-row-b"), "the premise: b is hidden");
    assert!(
        group_commands(&mut fake).is_empty(),
        "b still waits for a's answer"
    );
    fake.reply(first.id, 200, None);
    test_support::settle(cx);
    let [second] = &group_commands(&mut fake)[..] else {
        panic!("b's move goes out")
    };
    assert_eq!(second.path, "/api/sessions/b/group");
    assert_eq!(second.body, Some(json!({"target": {"group": 10}})));
    fake.reply(second.id, 200, None);
    test_support::settle(cx);
    assert!(
        group_commands(&mut fake).is_empty(),
        "c is already in the group"
    );
}

/// A collapsed group's mark is how a user sees that something inside it needs them, so a member whose agent said it is
/// blocked must raise it to the waiting mark, past a mute, as a detected question does. Specified: in a collapsed group
/// holding a running member and a muted, blocked, running member, the header's attention mark names the blocked member
/// and reads Waiting.
#[gpui::test]
fn a_blocked_member_raises_its_collapsed_groups_mark_to_waiting(cx: &mut TestAppContext) {
    let state = grouped_snapshot(
        &[
            session("run").title("Running member").grouped(10),
            session("stuck")
                .title("Blocked member")
                .muted(None)
                .blocked()
                .grouped(10),
            session("loose"),
        ],
        vec![group(10, "Project", 2, true)],
    );
    let (_fake, cx) = open_main(cx, state);
    assert_eq!(
        row_order(&frame(cx)),
        ["loose"],
        "premise: the group is collapsed"
    );
    let attention = label_of(cx, "session-group-10-attention").expect("one attention mark");
    assert!(
        attention.contains("Blocked member") && attention.ends_with("Waiting"),
        "{attention}"
    );
}
