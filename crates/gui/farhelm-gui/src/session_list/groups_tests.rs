//! The group layout and controls read the same pushed metadata as a real
//! window. The fake holds writes so the tests can observe pending choices.

use farhelm_helm_client::{
    Method,
    fake::{FakeCommand, FakeHelm},
};
use farhelm_proto::ui_channel::{CollectionState, SessionGroup};
use gpui::{Modifiers, TestAppContext};
use serde_json::json;

use super::menu_tests::{any_layer, drawn, label_of, snapshot};
use super::row_tests::node;
use super::tests::{Fixture, change, listing_meta, open_main, row_order, session};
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
/// of the destination. The same destination is offered by its stored ID.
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

/// Marked New group opens one draft for the selection. Cancel preserves
/// the marks and returns to their menu. A save sends one request and clears
/// them at dispatch. After a refusal, closing the editor must land focus
/// somewhere Tab can work, since the marked menu is already gone.
#[gpui::test]
fn marked_new_group_sends_one_request_and_clears_marks_at_dispatch(cx: &mut TestAppContext) {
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
    assert!(
        drawn(cx, MENU_TOGGLE_ID),
        "premise: two session rows are marked"
    );
    let open = |cx: &mut gpui::VisualTestContext| {
        test_support::click(cx, MENU_TOGGLE_ID);
        test_support::click(cx, "session-marked-menu-group");
        test_support::click(cx, "session-marked-menu-group-new");
        assert!(drawn(cx, "rename-field"));
    };
    open(cx);
    test_support::keys(cx, "escape");
    assert!(drawn(cx, MENU_TOGGLE_ID));
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some(MENU_TOGGLE_ID)
    );
    assert!(group_commands(&mut fake).is_empty());
    open(cx);
    test_support::keys(cx, "w o r k enter");
    let [create] = &group_commands(&mut fake)[..] else {
        panic!("one request for both sessions")
    };
    assert_eq!(create.path, "/api/session-groups");
    assert_eq!(create.method, Method::Post);
    assert_eq!(
        create.body,
        Some(json!({"name": "work", "sessions": ["a", "b"]}))
    );
    assert!(!drawn(cx, MENU_TOGGLE_ID));
    fake.reply(create.id, 400, Some(json!("a group already has that name")));
    test_support::settle(cx);
    assert!(drawn(cx, "rename-field"));
    assert_eq!(
        label_of(cx, "rename-refusal").as_deref(),
        Some("a group already has that name")
    );
    // The refusal is a tab stop whose name says which dialog it belongs to (R-SA17S).
    assert_eq!(
        label_of(cx, "rename-body-stop").as_deref(),
        Some("New group details")
    );
    test_support::keys(cx, "escape");
    assert!(!drawn(cx, "rename-field"));
    assert!(!drawn(cx, MENU_TOGGLE_ID));
    test_support::keys(cx, "tab");
    assert!(
        test_support::focused_id(cx).is_some(),
        "Tab can reach a drawn control after the editor closes"
    );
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
