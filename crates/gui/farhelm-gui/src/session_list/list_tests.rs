//! Tests of the virtualized rows: that a frame draws only the rows in view, that every row is still reachable by
//! scrolling, and that the things virtualization could break stay as they were: the scroll position across a pushed
//! change, a row's height when its content grows, focus on a row that scrolls out of view, and the Delete shortcut's
//! question for an open row the user cannot see.
//!
//! Like the list's other tests, these run the real main view over the helm client's fake and read rows from GPUI's
//! driver record of the frame, which holds only what was drawn. Rows are found by their open control's id
//! (`session-row-<key>`) and a row's menu button by `session-menu-<key>`. The fleets start idle so no running
//! pulse animates while a test measures scrolling.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::SESSION_QUERY_PATH;
use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Role, TestAppContext, VisualTestContext,
    point, px,
};
use serde_json::json;

use super::host_rail::tests::{filtered, hosts, local, sent_queries};
use super::pins_tests::{away, over};
use super::row::ROW_ID_PREFIX;
use super::selection;
use super::tests::{
    Fixture, change, listing, listing_meta, open_main, preferences, scroll_list, selected, session,
};
use crate::actions::{DELETE_SESSION_CHORD, QUICK_SWITCHER_CHORD};
use crate::test_support::{self, focused_id, frame};

/// `n` idle sessions keyed `s000`, `s001`, ... (the listing's order), so the keys sort as the order does and no row
/// pulses.
fn fleet(n: usize) -> Vec<Fixture> {
    (0..n)
        .map(|index| {
            // The fixture keeps a `&'static str` key, as every fixed key in these tests is; a test leaks a few.
            let key: &'static str = Box::leak(format!("s{index:03}").into_boxed_str());
            session(key).status(json!({"state": "idle"}))
        })
        .collect()
}

/// The keys of `rows`, in order.
fn keys(rows: &[Fixture]) -> Vec<&'static str> {
    rows.iter().map(|row| row.key).collect()
}

/// The keys of the rows a fresh frame drew, top to bottom (rows past the list's edges included: the list draws a few
/// beyond its view).
fn drawn_rows(cx: &mut VisualTestContext) -> Vec<String> {
    let mut rows: Vec<_> = frame(cx)
        .into_iter()
        .filter(|node| node.role == Some(Role::Button))
        .filter_map(|node| {
            let key = node.element_id.as_deref()?.strip_prefix(ROW_ID_PREFIX)?;
            Some((f32::from(node.bounds.origin.y), key.to_owned()))
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, key)| key).collect()
}

// ---- Opening a session outside the list ------------------------------------------------------

/// A hold can mask the effect of another reason to skip a reveal, such as a focused question.
fn order_held(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let list = super::window_list(window, cx).unwrap();
        list.read(cx).current.read(cx).unwrap().hold.is_held()
    })
}

/// A row can be drawn for overdraw or focus retention without being visible. Check both edges.
fn fully_visible(cx: &mut VisualTestContext, selector: &'static str) {
    let view = test_support::bounds(cx, "session-rows");
    let row = test_support::bounds(cx, selector);
    assert!(
        row.top() >= view.top() && row.bottom() <= view.bottom(),
        "{selector}: {row:?} in {view:?}"
    );
}

/// Give the switcher a single match. Leave the sidebar's query unanswered so a test can deliver
/// the wider listing and the reply in different frames.
fn pick(fake: &mut FakeHelm, cx: &mut VisualTestContext, target: &Fixture) {
    sent_queries(fake);
    test_support::keys(cx, QUICK_SWITCHER_CHORD);
    let reads = fake.commands();
    assert_eq!(reads.len(), 1, "{reads:?}");
    assert_eq!(reads[0].path, "/api/sessions?sort=activity");
    fake.reply(
        reads[0].id,
        200,
        Some(json!({
            "sessions": [target.entry().value], "total": 1, "truncated": false
        })),
    );
    test_support::settle(cx);
    assert!(cx.debug_bounds("quick-switcher-field").is_some());
    test_support::keys(cx, "enter");
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some(target.key));
}

/// A repeat click may produce no selection notification. It must never swallow the next switcher
/// pick. Once the pick has scrolled into view, scrolling back stays put.
#[gpui::test]
fn a_switcher_pick_after_a_repeat_click_reveals_the_row_once(cx: &mut TestAppContext) {
    let rows = fleet(60);
    let (mut fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s000"], None)],
    );
    assert_eq!(selected(cx).as_deref(), Some("s000"));
    test_support::click(cx, "session-row-s000");
    away(cx);
    assert!(cx.debug_bounds("session-row-s059").is_none());
    pick(&mut fake, cx, &rows[59]);
    fully_visible(cx, "session-row-s059");
    scroll_list(cx, px(-100_000.));
    away(cx);
    fully_visible(cx, "session-row-s000");
    assert_eq!(selected(cx).as_deref(), Some("s059"));
}

/// The filtered list contains only the idle sessions. The running session at the end first appears
/// on a push, a full frame before the reply resets the scroll (R-3E27M). A reveal on the push would
/// both move the list too early and leave the session offscreen after the reply.
fn widen_and_reveal(cx: &mut TestAppContext, launch: bool) {
    let rows = fleet(60);
    let mut order = keys(&rows);
    let target = session("made").host(1);
    let (mut fake, cx) = open_main(
        cx,
        vec![
            listing(&order, &rows),
            preferences(&["s000"], None),
            hosts(&[local()]),
        ],
    );
    sent_queries(&mut fake);
    test_support::click(cx, "session-status-Idle");
    fake.push(change(filtered(&order, 60, 60), &[], &[]));
    assert_eq!(
        sent_queries(&mut fake),
        [json!({"status":"idle", "selected":"s000"})]
    );
    test_support::settle(cx);

    let create = launch.then(|| crate::launcher::launch_tests::launch_to(&mut fake, cx, 1));
    fake.push(change(filtered(&order, 61, 60), &[], &[]));
    test_support::settle(cx);
    if let Some(create) = create {
        fake.reply(create.id, 200, Some(target.entry().value));
        test_support::settle(cx);
    } else {
        pick(&mut fake, cx, &target);
    }
    assert_eq!(selected(cx).as_deref(), Some("made"));
    let commands = fake.commands();
    let queries: Vec<_> = commands
        .iter()
        .filter(|command| command.path == SESSION_QUERY_PATH)
        .collect();
    assert_eq!(queries.len(), 1, "{commands:?}");
    assert_eq!(queries[0].body, Some(json!({"selected":"made"})));
    order.push("made");
    fake.push(change(listing_meta(&order, 61, false), &[target], &[]));
    test_support::settle(cx);
    assert!(cx.update(|window, cx| {
        let list = super::window_list(window, cx).unwrap();
        list.read(cx)
            .entries
            .last()
            .is_some_and(|(key, _)| key == "made")
    }));
    fully_visible(cx, "session-row-s000");
    for command in commands {
        fake.reply(command.id, 204, None);
    }
    test_support::settle(cx);
    fully_visible(cx, "session-row-made");
}

/// A hidden switcher pick widens the filters. Its reveal must survive the query's scroll reset.
#[gpui::test]
fn a_switcher_pick_waits_for_the_wider_query_reply(cx: &mut TestAppContext) {
    widen_and_reveal(cx, false);
}

/// A launch can open a session before its row arrives. Reveal it after the widened query settles.
#[gpui::test]
fn a_launch_waits_for_the_wider_query_reply(cx: &mut TestAppContext) {
    widen_and_reveal(cx, true);
}

/// The collapsed header is the only visible marker for a hidden member. Reveal that header past
/// the global pins without changing the group's shared collapse setting.
#[gpui::test]
fn opening_a_collapsed_member_reveals_its_header(cx: &mut TestAppContext) {
    let mut rows: Vec<_> = fleet(60)
        .into_iter()
        .enumerate()
        .map(|(i, row)| row.pinned(i as i64 + 1))
        .collect();
    rows.push(session("hidden").grouped(10));
    let mut state = listing(&keys(&rows), &rows);
    state.meta.session_groups = vec![super::groups_tests::group(10, "Tools", 1, true)];
    let (_fake, cx) = open_main(cx, vec![state, preferences(&["s000"], None)]);
    assert!(cx.debug_bounds("session-group-10-toggle").is_none());
    cx.update(|_, cx| selection::choose("hidden", cx));
    test_support::settle(cx);
    fully_visible(cx, "session-group-10-open");
    assert!(cx.debug_bounds("session-row-hidden").is_none());
}

/// A sibling still matches Running, so the collapsed header still marks the open session. If the
/// automatic pick went idle behind Hosts, returning to Sessions must leave the list alone, even
/// when the pick starts running again later (R-F5QE5).
#[gpui::test]
fn a_carried_member_marks_its_group_without_revealing_it(cx: &mut TestAppContext) {
    let mut rows: Vec<_> = fleet(60)
        .into_iter()
        .enumerate()
        .map(|(i, row)| row.status(json!({"state": "running"})).pinned(i as i64 + 1))
        .collect();
    rows.extend([session("sibling").grouped(10), session("pick").grouped(10)]);
    let roster = || vec![super::groups_tests::group(10, "Tools", 2, true)];
    let mut order = keys(&rows);
    let mut state = listing(&order, &rows);
    state.meta.session_groups = roster();
    let (mut fake, cx) = open_main(cx, vec![state, preferences(&["s000", "pick"], None)]);
    sent_queries(&mut fake);
    test_support::click(cx, "session-status-Running");
    let mut meta = filtered(&order, 62, 62);
    meta.session_groups = roster();
    fake.push(change(meta, &[], &[]));
    assert_eq!(
        sent_queries(&mut fake),
        [json!({"status":"running","selected":"s000"})]
    );
    test_support::settle(cx);
    fully_visible(cx, "session-row-s000");
    assert!(cx.debug_bounds("session-group-10-toggle").is_none());
    test_support::click(cx, "hosts-panel-toggle");
    assert!(cx.debug_bounds("session-rows").is_none());
    assert!(!order_held(cx));

    // Losing the previous selection lets the next visit in history open automatically.
    order.remove(0);
    let mut listed = filtered(&order, 61, 61);
    listed.session_groups = roster();
    fake.push(change(listed.clone(), &[], &["s000"]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("pick"));
    assert_eq!(
        sent_queries(&mut fake),
        [json!({"status":"running","selected":"pick"})]
    );
    test_support::settle(cx);
    assert_eq!(order.pop(), Some("pick"));
    let mut outside = super::tests::carrying(filtered(&order, 61, 60), "pick");
    outside.session_groups = roster();
    let idle = [session("pick").grouped(10).status(json!({"state":"idle"}))];
    fake.push(change(outside.clone(), &idle, &[]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("pick"));
    test_support::click(cx, "hosts-panel-toggle");
    fully_visible(cx, "session-row-s001");
    // Check the later push before scrolling by hand. A pointer hold would cancel any pending reveal.
    assert!(!order_held(cx));
    fake.push(change(listed, &[session("pick").grouped(10)], &[]));
    test_support::settle(cx);
    fully_visible(cx, "session-row-s001");
    fake.push(change(outside, &idle, &[]));
    test_support::settle(cx);
    for _ in 0..3 {
        scroll_list(cx, px(100_000.));
    }
    fully_visible(cx, "session-group-10-open");
}

/// The first automatic pick has to reveal the remembered session. Carrying it through a reset after
/// the user scrolled away is a different case (R-TQH4R).
#[gpui::test]
fn a_reset_keeps_the_open_session_without_revealing_it_again(cx: &mut TestAppContext) {
    let rows = fleet(60);
    let snapshot = || vec![listing(&keys(&rows), &rows), preferences(&["s059"], None)];
    let (mut fake, cx) = open_main(cx, snapshot());
    fully_visible(cx, "session-row-s059");
    scroll_list(cx, px(-100_000.));
    away(cx);
    fully_visible(cx, "session-row-s000");
    fake.break_channel();
    test_support::settle(cx);
    fake.connect(snapshot());
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("s059"));
    fully_visible(cx, "session-row-s000");
}

/// An automatic pick must neither move the row under the pointer nor surprise the user on leaving.
#[gpui::test]
fn a_pointer_hold_cancels_the_opened_rows_reveal(cx: &mut TestAppContext) {
    let rows = fleet(60);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s000"], None)],
    );
    over(cx, "session-row-s001");
    assert!(order_held(cx));
    cx.update(|_, cx| selection::open_automatically("s059", cx));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("s059"));
    fully_visible(cx, "session-row-s001");
    away(cx);
    fully_visible(cx, "session-row-s001");
}

/// A height-only resize while Hosts covers the list puts a previously visible row below the window.
/// On returning, use the new viewport to reveal that session without taking focus from the toggle.
#[gpui::test]
fn the_opened_row_waits_for_hosts_to_close(cx: &mut TestAppContext) {
    let rows = fleet(60);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s000"], None)],
    );
    cx.simulate_resize(gpui::size(px(1100.), px(1500.)));
    test_support::settle(cx);
    fully_visible(cx, "session-row-s009");
    assert!(test_support::bounds(cx, "session-row-s009").top() > px(440.));
    test_support::click(cx, "hosts-panel-toggle");
    cx.simulate_resize(gpui::size(px(1100.), px(440.)));
    test_support::settle(cx);
    assert!(cx.debug_bounds("session-rows").is_none());
    cx.update(|_, cx| selection::open_automatically("s009", cx));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("s009"));
    test_support::click(cx, "hosts-panel-toggle");
    fully_visible(cx, "session-row-s009");
    assert_eq!(focused_id(cx).as_deref(), Some("hosts-panel-toggle"));
}

/// A selection made without taking focus leaves a listed Replace answer visible. A deferred jump
/// when the user dismisses the question would be just as surprising.
#[gpui::test]
fn a_focused_row_question_cancels_the_opened_rows_reveal(cx: &mut TestAppContext) {
    let rows = fleet(60);
    let (mut fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s000"], None)],
    );
    sent_queries(&mut fake);
    super::tests::choose_menu_item(cx, "session-menu-s001", "session-menu-replace");
    test_support::click(cx, "prompt-confirm");
    let commands = fake.commands();
    let replace = commands
        .iter()
        .find(|command| command.path.ends_with("/replace"))
        .unwrap();
    super::lifecycle_tests::refuse_for_yolo(&mut fake, cx, replace.id);
    away(cx);
    assert!(!order_held(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(super::lifecycle_tests::drawn_inside(
        cx,
        "prompt-cancel",
        "session-rows"
    ));
    cx.update(|_, cx| selection::open_automatically("s059", cx));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("s059"));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    fully_visible(cx, "prompt-cancel");
    test_support::keys(cx, "escape");
    fully_visible(cx, "session-row-s001");
}

// ---- Scrolling and focus across the virtualized rows -----------------------------------------

/// The 200-row measurement on the test Mac (2026-11-14) found every window redraw building every row, about 20 ms of
/// CPU per frame at 200 rows, because the pulse and the cursor blink redraw the window several times a second. What
/// virtualization promises is that a frame builds the rows in view and a few past its edges, whatever the fleet's
/// size, and that the list is still whole: R-H5R6G has the list "served and held whole", so (R-SH1ET) every row must be
/// reachable. Rows the list has not drawn count at an estimated height, so one long scroll can stop a row or so short
/// of the end; the next scroll, as a user would make, reaches it. Specified: with 200 sessions the first frame draws
/// s000 first and fewer than 40 rows; after at most three long scrolls down, the frame draws s199 last and no longer
/// draws s000.
#[gpui::test]
fn only_the_rows_in_view_are_drawn_and_scrolling_reaches_every_row(cx: &mut TestAppContext) {
    let rows = fleet(200);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s000"], None)],
    );
    let drawn = drawn_rows(cx);
    assert_eq!(drawn.first().map(String::as_str), Some("s000"));
    assert!(
        !drawn.is_empty() && drawn.len() < 40,
        "{} rows drawn of 200",
        drawn.len()
    );

    let mut drawn = Vec::new();
    for _ in 0..3 {
        scroll_list(cx, px(100_000.));
        drawn = drawn_rows(cx);
        if drawn.last().map(String::as_str) == Some("s199") {
            break;
        }
    }
    assert_eq!(drawn.last().map(String::as_str), Some("s199"));
    assert!(!drawn.iter().any(|key| key == "s000"));
}

/// The helm re-sends the listing whenever the fleet changes, and under "Recently active" running sessions reorder it
/// all the time; the list state is spliced on each such change. A splice that dropped the scroll position would throw
/// the user back to the top on every push. The old page kept its scroll offset; the port keeps the same row index and
/// offset. Specified: scrolled down so the first drawn row is row i, and with the pointer then moved off the rows (over
/// them, the order hold would keep the new session at the bottom), a pushed listing with a new session at its top
/// still draws row i of the new order first, and does not draw the new session.
#[gpui::test]
fn a_change_to_the_listing_keeps_the_scroll_position(cx: &mut TestAppContext) {
    let rows = fleet(200);
    let order = keys(&rows);
    let (mut fake, cx) = open_main(
        cx,
        vec![listing(&order, &rows), preferences(&["s000"], None)],
    );
    scroll_list(cx, px(3_000.));
    let before = drawn_rows(cx);
    let first = order
        .iter()
        .position(|key| Some(*key) == before.first().map(String::as_str))
        .unwrap();
    assert!(first > 0, "the premise: the list is scrolled down");
    super::pins_tests::away(cx);

    let mut grown = vec!["new"];
    grown.extend(&order);
    fake.push(change(
        listing_meta(&grown, 201, false),
        &[session("new").status(json!({"state": "idle"}))],
        &[],
    ));
    test_support::settle(cx);
    let after = drawn_rows(cx);
    assert!(!after.iter().any(|key| key == "new"), "{after:?}");
    assert_eq!(
        after.first().map(String::as_str),
        Some(grown[first]),
        "the same row index stays first"
    );
}

/// All rows here are idle. Accepting Idle changes the query without changing a single key, so a reset tied to
/// rebuilding the rows would leave the top of the new list out of sight (R-3E27M).
#[gpui::test]
fn a_different_query_starts_at_the_top_even_with_identical_rows(cx: &mut TestAppContext) {
    let rows = fleet(200);
    let order = keys(&rows);
    let (mut fake, cx) = open_main(
        cx,
        vec![listing(&order, &rows), preferences(&["s000"], None)],
    );
    super::host_rail::tests::sent_queries(&mut fake);
    let top = test_support::bounds(cx, "session-row-s000").top();
    scroll_list(cx, px(3_017.));
    assert!(!drawn_rows(cx).iter().any(|key| key == "s000"));
    test_support::click(cx, "session-status-Idle");
    let (query, _) = super::host_rail::tests::one_query(&mut fake);
    fake.push(change(listing_meta(&order, 200, false), &[], &[]));
    test_support::settle(cx);
    assert!(!drawn_rows(cx).iter().any(|key| key == "s000"));
    fake.reply(query.id, 204, None);
    test_support::settle(cx);
    assert_eq!(test_support::bounds(cx, "session-row-s000").top(), top);

    // A stored sort change takes a separate path through preferences, without a query reply.
    scroll_list(cx, px(3_017.));
    assert!(!drawn_rows(cx).iter().any(|key| key == "s000"));
    super::order::tests::stored_order(&mut fake, Some("title"), cx);
    assert_eq!(test_support::bounds(cx, "session-row-s000").top(), top);
}

/// GPUI's list draws a row only while it is near its view, and a control's focus handle kept in its element state ends
/// with the row's last frame (a trap recorded as R-DQE7Y), which would throw
/// focus home to the terminal while the user's focus was on the row. Each row's item carries a handle of the list's
/// that contains its controls' focus, and the list state keeps drawing the row whose handle contains focus. Specified:
/// after s000's menu is opened and closed with Escape, focus is on s000's menu button; scrolled far down by the wheel,
/// it still is, and the focus invariant holds.
#[gpui::test]
fn a_rows_menu_button_keeps_focus_when_its_row_scrolls_out_of_view(cx: &mut TestAppContext) {
    let rows = fleet(200);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s001"], None)],
    );
    test_support::click(cx, "session-menu-s000");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-s000"),
        "the premise: focus is on s000's menu button"
    );

    scroll_list(cx, px(5_000.));
    assert!(
        drawn_rows(cx).iter().any(|key| key == "s100"),
        "the premise: the list scrolled far down"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-s000"));
}

/// R-X3S14 has the Delete shortcut invoke the open session's header Delete, so its question hangs under the header's
/// button wherever the open session's row is in the list; a question beside a row nobody can see would point at
/// nothing. The list builds the rows just below its view to measure them without painting them, so such a row's anchor
/// is still recorded, which is the trap. Specified: with the list scrolled so the open session is the last row painted,
/// then scrolled back up by one row so that row sits just below the view and is no longer painted, the shortcut asks a
/// question below the header's Delete.
#[gpui::test]
fn the_delete_shortcut_asks_under_the_headers_delete_with_the_open_row_out_of_view(
    cx: &mut TestAppContext,
) {
    let rows = fleet(200);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s000"], None)],
    );
    let row_height = test_support::bounds(cx, "session-row-s001").top()
        - test_support::bounds(cx, "session-row-s000").top();
    scroll_list(cx, px(1_000.));
    let target = drawn_rows(cx).last().cloned().unwrap();
    cx.update(|_, cx| selection::choose(&target, cx));
    test_support::settle(cx);
    assert_eq!(
        selected(cx),
        Some(target.clone()),
        "the premise: {target} is open"
    );

    scroll_list(cx, -row_height);
    assert!(
        !drawn_rows(cx).contains(&target),
        "the premise: {target} is just below the list's view, no longer painted"
    );
    test_support::keys(cx, DELETE_SESSION_CHORD);
    let question = test_support::bounds(cx, "prompt");
    let button = test_support::bounds(cx, "session-header-delete");
    assert!(
        question.top() >= button.bottom(),
        "asked below the header's Delete: {question:?}, the button {button:?}"
    );
}

/// R-W4PPP: every scrollable region can be reached and scrolled with the keyboard alone. GPUI's Tab order holds only
/// what was painted, so with only the rows in view painted, Tab from the last of them would leave the list (the review
/// gate saw it go to the terminal). The list scrolls a focused row's neighbors into view. Specified: with 200 sessions
/// and focus on s000's menu button, sixty presses of Tab (every control is a stop in these tests, as on Linux) leave
/// focus on a control of a row at or past s029, far below the first frame's painted rows, and it is painted.
#[gpui::test]
fn tab_walks_past_the_painted_rows(cx: &mut TestAppContext) {
    let rows = fleet(200);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s001"], None)],
    );
    let first_frame = drawn_rows(cx);
    test_support::click(cx, "session-menu-s000");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-s000"),
        "the premise: focus is on s000's menu button"
    );

    for _ in 0..60 {
        test_support::keys(cx, "tab");
    }
    let focused = focused_id(cx).unwrap_or_default();
    let key = focused
        .strip_prefix(ROW_ID_PREFIX)
        .or_else(|| focused.strip_prefix("session-menu-"))
        .unwrap_or_else(|| panic!("focus left the rows: {focused}"));
    let index: usize = key[1..].parse().unwrap();
    assert!(
        index >= 29 && !first_frame.iter().any(|drawn| drawn == key),
        "focus reached {key}; the first frame painted {first_frame:?}"
    );
    assert!(
        drawn_rows(cx).iter().any(|drawn| drawn == key),
        "{key} is painted"
    );
}

/// A row's menu button keeps focus through a wheel scroll that takes its row out of view, and a press on it must still
/// do what it says beside a row the user can see (the review gate saw Space do nothing there). The row is scrolled back
/// before its menu opens. Specified: with focus on s000's menu button and the list scrolled far down (s000 still drawn,
/// below the window, because it holds focus), Space opens the row's menu and s000's row is back inside the window.
#[gpui::test]
fn a_press_on_a_scrolled_away_menu_button_brings_its_row_back_and_opens_the_menu(
    cx: &mut TestAppContext,
) {
    let rows = fleet(200);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s001"], None)],
    );
    test_support::click(cx, "session-menu-s000");
    test_support::keys(cx, "escape");
    scroll_list(cx, px(5_000.));
    assert!(
        !drawn_rows(cx).iter().any(|key| key == "s001"),
        "the premise: the rows around s000 are scrolled away"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-s000"));

    let view = cx.update(|window, _| window.viewport_size().height);
    assert!(
        test_support::bounds(cx, "session-row-s000").top() >= view,
        "the premise: s000 is drawn, but below the window"
    );

    test_support::keys(cx, "space");
    assert!(
        cx.debug_bounds("session-menu").is_some(),
        "the menu is open"
    );
    assert!(
        test_support::bounds(cx, "session-row-s000").bottom() <= view,
        "s000 is back in view"
    );
}

/// A mouse press can hold the order and suppress scrolling all by itself. With the pointer away,
/// pressing Enter on a partly clipped row must still switch sessions without moving that row.
#[gpui::test]
fn activating_a_clipped_row_without_a_pointer_hold_keeps_it_in_place(cx: &mut TestAppContext) {
    let rows = fleet(60);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s001"], None)],
    );
    let row = "session-row-s000";
    test_support::focus_without_pressing(cx, row);
    let height = test_support::bounds(cx, row).size.height;
    scroll_list(cx, height / 2.);
    away(cx);
    let before = test_support::bounds(cx, row);
    let top = test_support::bounds(cx, "session-rows").top();
    assert!(
        before.top() < top && before.bottom() > top,
        "{before:?} at {top:?}"
    );
    assert!(!order_held(cx));
    assert_eq!(selected(cx).as_deref(), Some("s001"));
    assert_eq!(focused_id(cx).as_deref(), Some(row));
    test_support::keys(cx, "enter");
    assert_eq!(selected(cx).as_deref(), Some("s000"));
    assert_eq!(test_support::bounds(cx, row).top(), before.top());
}

/// A click on a row's control focuses it under Linux's rule, and focus moving into a row is what scrolls its neighbors
/// into view for the keyboard. Scrolling on a click's press would move the row away before the release, which then
/// lands on something else, and the click is lost (the review gate reproduced it with a frame between press and
/// release, which the bridge never leaves). Only keyboard focus moves scroll. Specified: pressing the last row painted
/// whose top lies inside the list's view (the rows painted past the view's edge are clipped, so a press there misses
/// them), drawing a frame, then releasing at the same point opens that session, and the row did not move in between.
#[gpui::test]
fn a_click_on_an_edge_row_opens_it_without_scrolling(cx: &mut TestAppContext) {
    let rows = fleet(200);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s000"], None)],
    );
    let view = test_support::bounds(cx, "session-rows");
    // The bounds helper takes a static selector, as every test's fixed selector is; a test leaks these.
    let selector_of =
        |key: &str| -> &'static str { Box::leak(format!("{ROW_ID_PREFIX}{key}").into_boxed_str()) };
    let edge = drawn_rows(cx)
        .into_iter()
        .filter(|key| test_support::bounds(cx, selector_of(key)).top() + px(4.) < view.bottom())
        .last()
        .unwrap();
    let selector = selector_of(&edge);
    let before = test_support::bounds(cx, selector);
    let at = point(before.center().x, before.top() + px(4.));
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    test_support::redraw(cx);
    // The harness runs Linux's click rule on every OS (`test_support::install`), so the press focuses the row's control
    // here on a Mac too, which is the premise the test exists for.
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(selector),
        "the premise: the press focused the row's control"
    );
    assert_eq!(
        test_support::bounds(cx, selector).top(),
        before.top(),
        "the row stays under the pointer between press and release"
    );
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
    });
    test_support::settle(cx);
    assert_eq!(selected(cx), Some(edge));
    away(cx);
    assert_eq!(test_support::bounds(cx, selector).top(), before.top());
}

/// A Tab onto a row already fully in view must not move the list: GPUI's reveal scrolls even a visible row, which
/// snapped a slightly scrolled list back (round two of the review). Specified: with the list scrolled 30 pixels, the
/// rows do not move when Escape returns focus from s002's menu to its menu button, nor when a Tab then moves focus on
/// within the view. Both are keyboard focus moves into a fully visible row.
#[gpui::test]
fn a_tab_within_the_view_does_not_scroll(cx: &mut TestAppContext) {
    let rows = fleet(200);
    let (_fake, cx) = open_main(
        cx,
        vec![listing(&keys(&rows), &rows), preferences(&["s001"], None)],
    );
    scroll_list(cx, px(30.));
    // Read before the menu opens: Escape out of it is itself a keyboard focus move, and a reveal on it would already
    // snap the list back and leave the Tab nothing to move.
    let before = test_support::bounds(cx, "session-row-s004").top();
    test_support::click(cx, "session-menu-s002");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-s002"),
        "the premise: focus is on s002's menu button"
    );
    assert_eq!(
        test_support::bounds(cx, "session-row-s004").top(),
        before,
        "Escape into a visible row does not move the list"
    );
    test_support::keys(cx, "tab");
    assert_eq!(
        test_support::bounds(cx, "session-row-s004").top(),
        before,
        "a Tab within the view does not move the list"
    );
}
