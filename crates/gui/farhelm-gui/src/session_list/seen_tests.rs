//! Tests of a row's manual Mark read and Mark unread, and of the open session's seen memory: the menu item and the
//! status dot, the exact body each sends, what a pending or refused toggle does to the row, and that a manual Mark
//! unread of the open session survives everything but the user leaving and coming back, or new output, including a
//! listing that hides the session for a while, and that the open session the helm carries outside a filtered list is
//! marked seen as its output arrives.
//!
//! Everything runs in the real main view over the helm client's fake, as the menu's own tests do (whose fixtures and
//! helpers these share), and reads what the window sent from the fake and what it drew from GPUI's driver record of
//! the frame. A row's menu button is `session-menu-<key>`, the menu's toggle is `session-menu-seen`, a row's status dot
//! is `session-seen-<key>`, and the line under a row is `session-outcome-<key>`.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{CollectionMeta, ListCounts, SESSION_QUERY_PATH};
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::host_rail::tests::{hosts, local, remote};
use super::menu_tests::{any_layer, drawn, ended, label_of, push, snapshot};
use super::tests::{
    Fixture, acknowledge_commands, carrying, change, listing_meta, open_main, selected, session,
};
use crate::actions::QUICK_SWITCHER_CHORD;
use crate::session_pane::details::STATUS_ID;
use crate::test_support::{focused_id, meta};
use crate::{layers, test_support};

// ---- Fixtures and helpers ------------------------------------------------------------------------------------------

/// An idle session titled by its key, active and seen at 100, as [`session`] makes it: it reads seen.
fn idle(key: &'static str) -> Fixture {
    session(key).status(json!({"state": "idle"}))
}

/// [`idle`] with output nobody has looked at: active at 250, seen at 100.
fn unseen(key: &'static str) -> Fixture {
    idle(key).activity(250).seen(Some(100))
}

/// Every command the window sent since the last call, as (method, path, body), each answered with success in order, as
/// the helm answers a seen write, a preference write or a session query. For tests about what is sent, so that nothing
/// waits behind a command they do not answer.
fn answered(fake: &mut FakeHelm) -> Vec<(Method, String, Value)> {
    acknowledge_commands(fake)
        .into_iter()
        .map(|command| {
            (
                command.method,
                command.path,
                command.body.unwrap_or_default(),
            )
        })
        .collect()
}

/// The manual toggle or the automatic mark of `key`, as the window sends either: a PUT of `seen_activity_at`.
fn seen_put(key: &str, seen_activity_at: Value) -> (Method, String, Value) {
    (
        Method::Put,
        format!("/api/sessions/{key}/seen"),
        json!({ "seen_activity_at": seen_activity_at }),
    )
}

/// Opening `key` as the window tells the helm: its `last_selected` preference.
fn remembered(key: &str) -> (Method, String, Value) {
    (
        Method::Put,
        "/api/preferences".to_owned(),
        json!({ "last_selected": key }),
    )
}

/// The session query the list sends when `key` becomes the open session under the unfiltered choice, naming it
/// (`filters`, "The query names the open session").
fn named(key: &str) -> (Method, String, Value) {
    (
        Method::Put,
        SESSION_QUERY_PATH.to_owned(),
        json!({ "selected": key }),
    )
}

/// Open the menu of `key`'s row and choose its Mark read or Mark unread, by clicks.
fn toggle_from_menu(cx: &mut VisualTestContext, button: &'static str) {
    test_support::click(cx, button);
    test_support::click(cx, "session-menu-seen");
    test_support::settle(cx);
}

/// The hover help showing once the pointer has crossed into the control drawn under `selector` from the middle of the
/// row around it (`row`), as a pointer reaches a row's dot, and rested for the hover delay.
fn help_after_crossing(
    cx: &mut VisualTestContext,
    row: &'static str,
    selector: &'static str,
) -> Option<String> {
    for at in [
        test_support::center(cx, row),
        test_support::center(cx, selector),
    ] {
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::settle(cx);
    }
    test_support::advance(cx, layers::HOVER_DELAY);
    cx.update(|window, cx| layers::shown_tooltip(window, cx))
        .map(|shown| shown.text.to_string())
}

// ---- The menu item -------------------------------------------------------------------------------------------------

/// R-X848T: a row's menu offers a Mark read / Mark unread toggle that "sets or clears the seen stamp directly", and the
/// label follows the row's seen state each time the menu opens. A menu that is open when the state changes closes
/// instead of relabelling the item (R-2805S), or a click on Mark unread would mark the new output read. The body is the
/// route's contract: a stamp to record, or `null` to clear it (a missing key would be refused, never read as unread).
/// The old `sidebar.spec.ts` case
/// "the mark-seen item is reachable and operable by role and keyboard" is the first half. Specified: with a open and b
/// idle with unseen output, b's menu offers "Mark read" right after Rename (Tab from Rename reaches it) with its
/// description; Enter on it closes the menu, leaves focus on b's button and sends `PUT /api/sessions/b/seen` with b's
/// latest activity; once the helm pushes b seen, b's menu offers "Mark unread"; new output while it is open closes it,
/// and opened again it offers "Mark read"; that output being seen closes it too, and the next one offers "Mark unread",
/// which sends `null`; a stays open throughout; an ended row's menu offers neither.
#[gpui::test]
fn the_menu_item_follows_the_seen_state_and_sends_the_stamp_or_null(cx: &mut TestAppContext) {
    let rows = [(session("a"), 0), (unseen("b"), 0), (ended("c"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);

    test_support::click(cx, "session-menu-b");
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark read")
    );
    test_support::keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-seen"),
        "the item comes right after Rename"
    );
    assert!(
        super::tests::painted(&test_support::frame(cx))
            .iter()
            .any(|text| text == "Clear the unread indicator")
    );
    test_support::keys(cx, "enter");
    test_support::settle(cx);
    assert!(!any_layer(cx), "the menu closed");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-b"));
    assert_eq!(answered(&mut fake), [seen_put("b", json!(250))]);

    let order = ["a", "b", "c"];
    push(&mut fake, &order, &[(unseen("b").seen(Some(250)), 0)], cx);
    test_support::click(cx, "session-menu-b");
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark unread")
    );
    push(
        &mut fake,
        &order,
        &[(unseen("b").activity(300).seen(Some(250)), 0)],
        cx,
    );
    assert!(!any_layer(cx), "new output closes the open menu");
    test_support::click(cx, "session-menu-b");
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark read")
    );
    push(
        &mut fake,
        &order,
        &[(unseen("b").activity(300).seen(Some(300)), 0)],
        cx,
    );
    assert!(!any_layer(cx), "and so does its being seen elsewhere");
    test_support::click(cx, "session-menu-b");
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark unread")
    );
    test_support::click(cx, "session-menu-seen");
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [seen_put("b", Value::Null)]);
    assert_eq!(selected(cx).as_deref(), Some("a"));

    test_support::click(cx, "session-menu-c");
    assert!(
        !drawn(cx, "session-menu-seen"),
        "an ended row offers no toggle"
    );
}

/// R-7BYDX: unlike the automatic mark, a failed toggle "surfaces like any other failed operation", on the session's
/// row, and the old app kept it there as "Seen: <the helm's words>" until the row's next operation. Its menu closed at
/// acceptance, and the refusal must not close or take focus from a menu the user opened meanwhile (the old
/// `sidebar.spec.ts` case "a failed manual mark closes on acceptance and preserves a newer menu"). Specified: b's
/// toggle closes b's menu at once; with it unanswered, a's menu is opened; a refusal with the helm's words leaves a's
/// menu open on Rename and shows the Mark read refusal under b's row and in b's menu. It stays through an unrelated
/// pushed change, and goes once b's next toggle is sent, before it is answered.
#[gpui::test]
fn a_refused_toggle_shows_on_the_row_until_the_next_operation(cx: &mut TestAppContext) {
    let rows = [(session("a"), 0), (unseen("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    answered(&mut fake);
    toggle_from_menu(cx, "session-menu-b");
    assert!(!any_layer(cx), "b's menu closed at acceptance");
    let [refused] = &fake.commands()[..] else {
        panic!("one toggle was sent");
    };
    let refused = refused.id;
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-menu-rename"),
        "the premise: a's menu is open on its Rename"
    );
    fake.reply(refused, 500, Some(json!("seen-failure-sentinel")));
    test_support::settle(cx);
    assert!(drawn(cx, "session-menu"), "a's menu stays open");
    assert_eq!(focused_id(cx).as_deref(), Some("session-menu-rename"));
    test_support::keys(cx, "escape");
    let shown = "Mark read: seen-failure-sentinel";
    assert_eq!(label_of(cx, "session-outcome-b").as_deref(), Some(shown));
    test_support::click(cx, "session-menu-b");
    assert_eq!(
        label_of(cx, "session-menu-outcome-b").as_deref(),
        Some(shown)
    );
    test_support::keys(cx, "escape");
    push(
        &mut fake,
        &["a", "b"],
        &[(session("a").title("renamed"), 0)],
        cx,
    );
    assert_eq!(label_of(cx, "session-outcome-b").as_deref(), Some(shown));

    test_support::click(cx, "session-seen-b");
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-b"),
        None,
        "the refusal goes when the next toggle starts"
    );
    assert_eq!(answered(&mut fake), [seen_put("b", json!(250))]);
}

/// R-DEXZZ: a pending request refuses the session's other actions, and the brief for this port decided that a manual
/// toggle is such a request (the old app ran it beside them). Other sessions stay usable. Specified: with b's toggle
/// sent and unanswered, each of Rename, the toggle, Replace, Stop and Delete in b's menu ignores a click (the menu stays
/// open and asks nothing), and a click on b's dot sends nothing more and does not open b; a's Replace still asks; once
/// the toggle is answered, b's Replace asks. The held dot reports status without advertising a second toggle.
#[gpui::test]
fn a_pending_toggle_makes_the_sessions_other_actions_unavailable(cx: &mut TestAppContext) {
    let rows = [(session("a"), 0), (unseen("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    answered(&mut fake);
    test_support::click(cx, "session-seen-b");
    test_support::settle(cx);
    let [pending] = &fake.commands()[..] else {
        panic!("one toggle was sent");
    };
    let pending = pending.id;

    assert!(
        test_support::frame(cx)
            .iter()
            .any(|node| node.element_id.as_deref() == Some("session-seen-b")
                && node.role == Some(gpui::Role::Status)
                && !node.flags.click)
    );
    test_support::click(cx, "session-menu-b");
    for item in [
        "session-menu-rename",
        "session-menu-seen",
        "session-menu-replace",
        "session-menu-stop",
        "session-menu-delete",
    ] {
        test_support::click(cx, item);
        assert!(
            drawn(cx, "session-menu"),
            "{item} is unavailable: the menu is still open"
        );
        assert!(!drawn(cx, "prompt"), "{item} asks nothing");
    }
    test_support::keys(cx, "escape");
    test_support::click(cx, "session-seen-b");
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the dot opened nothing");
    assert!(fake.commands().is_empty(), "nothing more was sent");

    test_support::click(cx, "session-menu-a");
    test_support::click(cx, "session-menu-replace");
    assert!(drawn(cx, "prompt"), "a's Replace still asks");
    test_support::click(cx, "prompt-cancel");

    fake.reply(pending, 200, None);
    test_support::settle(cx);
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-replace");
    assert!(
        drawn(cx, "prompt"),
        "b's Replace asks once the toggle settled"
    );
}

// ---- The dot -------------------------------------------------------------------------------------------------------

/// R-X848T: the toggle is "reachable there or by clicking the status dot", and R-DQXPF: "a clickable dot also names its
/// mark read or unread action" after the status it explains. The old dot stopped its click so the row did not open, and
/// a click on a row is an open (a selection, a visit, a seen mark), so a dot that let the click through would open the
/// session and send writes the user did not ask for. Specified: with a open and its terminal focused, b's dot's help is
/// "Idle — new output — Mark read"; a click on it sends b's toggle once, and nothing else (no visit), leaves a open and
/// its terminal focused; once the helm pushes b seen, its help is "Idle — Mark unread". Every live row has a dot, so
/// its accessible name says whose it is: b's is "Mark read: b", then "Mark unread: b".
#[gpui::test]
fn the_dot_toggles_once_without_opening_its_row(cx: &mut TestAppContext) {
    let rows = [(session("a"), 0), (unseen("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("terminal-grid"),
        "the premise: a's terminal has focus"
    );
    assert_eq!(
        label_of(cx, "session-seen-b").as_deref(),
        Some("Mark read: b")
    );
    assert_eq!(
        help_after_crossing(cx, "session-row-b", "session-seen-b").as_deref(),
        Some("Idle — new output — Mark read")
    );

    test_support::click(cx, "session-seen-b");
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [seen_put("b", json!(250))]);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(focused_id(cx).as_deref(), Some("terminal-grid"));

    push(
        &mut fake,
        &["a", "b"],
        &[(unseen("b").seen(Some(250)), 0)],
        cx,
    );
    assert_eq!(
        label_of(cx, "session-seen-b").as_deref(),
        Some("Mark unread: b")
    );
    assert_eq!(
        help_after_crossing(cx, "session-row-b", "session-seen-b").as_deref(),
        Some("Idle — Mark unread")
    );
}

// ---- Automatic marks before the helm answers -----------------------------------------------------------------------

/// Take exactly one write and leave it unanswered. The tests below need the interval
/// between dispatch and reply, which the usual command helpers close immediately.
fn take_mark(fake: &mut FakeHelm, activity: Value) -> u64 {
    let commands = fake.commands();
    let [mark] = &commands[..] else {
        panic!("expected one seen write, got {commands:?}");
    };
    assert_eq!(
        (mark.method, mark.path.clone(), mark.body.clone().unwrap()),
        seen_put("a", activity)
    );
    mark.id
}

/// Read both the action on the dot and the status elsewhere in the window. They come
/// from separate views and a refusal doesn't change anything in the store.
fn assert_read_state(cx: &mut VisualTestContext, status: &str, read: bool) {
    let (toggle, word) = if read {
        ("Mark unread: a", "Idle")
    } else {
        ("Mark read: a", "Idle — new output")
    };
    assert_eq!(label_of(cx, "session-seen-a").as_deref(), Some(toggle));
    assert_eq!(label_of(cx, status).as_deref(), Some(word));
}

/// New output must never change a menu item under the pointer, even for one frame.
/// Refusing an older mark leaves the newer one in effect. Refusing that one restores
/// the helm's reading everywhere and closes the menu whose toggle would change.
#[gpui::test]
fn the_open_menu_and_dot_stay_read_until_the_latest_mark_is_refused(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(idle("a"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    answered(&mut fake);
    assert_read_state(cx, STATUS_ID, true);
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark unread")
    );

    push(&mut fake, &["a"], &[(unseen("a"), 0)], cx);
    let first = take_mark(&mut fake, json!(250));
    assert_read_state(cx, STATUS_ID, true);
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark unread")
    );

    push(&mut fake, &["a"], &[(unseen("a").activity(300), 0)], cx);
    let second = take_mark(&mut fake, json!(300));
    fake.reply(first, 500, None);
    test_support::settle(cx);
    assert_read_state(cx, STATUS_ID, true);
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark unread")
    );

    fake.reply(second, 500, None);
    test_support::settle(cx);
    assert_read_state(cx, STATUS_ID, false);
    assert!(!any_layer(cx));
    assert!(!drawn(cx, "session-outcome-a"));
    assert!(fake.commands().is_empty());
}

/// The switcher has its own listing and the group hides this row. Both must still
/// agree with the pane when a mark is dispatched and when it fails without a push.
#[gpui::test]
fn a_collapsed_group_and_the_switcher_follow_an_automatic_mark(cx: &mut TestAppContext) {
    use super::groups_tests::{group, grouped_snapshot};
    use super::host_rail::tests::hover_help;

    let groups = || vec![group(10, "Project", 1, true)];
    let state = grouped_snapshot(&[idle("a").grouped(10)], groups());
    let (mut fake, cx) = open_main(cx, state);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    answered(&mut fake);
    assert!(drawn(cx, "session-group-10-open"));
    assert!(!drawn(cx, "session-row-a"));

    // Start the switcher's read first so the ordered lane can answer it with the
    // newly active row while the automatic write still waits behind it.
    test_support::keys(cx, QUICK_SWITCHER_CHORD);
    let [read] = &fake.commands()[..] else {
        panic!("expected the switcher's read");
    };
    assert_eq!(read.method, Method::Get);
    let row = unseen("a").grouped(10);
    let mut meta = listing_meta(&["a"], 1, false);
    meta.session_groups = groups();
    fake.push(change(meta, std::slice::from_ref(&row), &[]));
    test_support::settle(cx);
    let mark = take_mark(&mut fake, json!(250));
    fake.reply(
        read.id,
        200,
        Some(json!({
            "sessions": [row.entry().value], "total": 1, "truncated": false
        })),
    );
    test_support::settle(cx);
    assert!(!drawn(cx, "session-group-10-attention"));
    let help = hover_help(cx, "quick-switcher-row-a").expect("switcher status");
    assert!(
        help.contains("Idle") && !help.contains("new output"),
        "{help}"
    );

    // A tooltip already showing keeps its original words through a redraw (R-KYSGE).
    // Leave the row first so the next hover reads the result after the refusal.
    let field = hover_help(cx, "quick-switcher-field").expect("search help");
    assert!(field.contains("Search sessions"), "{field}");
    fake.reply(mark, 500, None);
    test_support::settle(cx);
    let help = hover_help(cx, "quick-switcher-row-a").expect("switcher status after refusal");
    assert!(help.contains("Idle — new output"), "{help}");
    test_support::keys(cx, "escape");
    let attention = label_of(cx, "session-group-10-attention").expect("unread member");
    assert!(attention.ends_with("Idle — new output"), "{attention}");
}

/// A stale session shows its status only in the unreachable-host band. Its automatic
/// write goes to the helm as usual, so a refusal has to reach that band too.
#[gpui::test]
fn the_stale_band_follows_the_dot_through_a_refusal(cx: &mut TestAppContext) {
    use crate::session_pane::unavailable::BAND_STATUS_ID;

    let (mut fake, cx) = open_main(cx, snapshot(&[(idle("a").stale(), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    answered(&mut fake);
    assert_read_state(cx, BAND_STATUS_ID, true);
    test_support::click(cx, "session-menu-a");
    push(&mut fake, &["a"], &[(unseen("a").stale(), 0)], cx);
    let mark = take_mark(&mut fake, json!(250));
    assert_read_state(cx, BAND_STATUS_ID, true);
    assert!(!drawn(cx, STATUS_ID));
    assert_eq!(
        label_of(cx, "session-menu-seen").as_deref(),
        Some("Mark unread")
    );
    fake.reply(mark, 500, None);
    test_support::settle(cx);
    assert_read_state(cx, BAND_STATUS_ID, false);
    assert!(!any_layer(cx));
}

/// A manual unread ordered behind an automatic mark must never flash unread, read,
/// unread. Observe the status after each push and reply, including while the dot is
/// busy with the manual write, for both possible outcomes of the automatic one.
#[gpui::test]
fn a_manual_unread_during_an_automatic_mark_turns_the_row_unread_once(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(idle("a"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    answered(&mut fake);

    for (activity, succeeds) in [(250, true), (300, false)] {
        let changed = || {
            idle("a")
                .activity(activity)
                .seen(if succeeds { Some(100) } else { None })
        };
        push(&mut fake, &["a"], &[(changed(), 0)], cx);
        let auto = take_mark(&mut fake, json!(activity));
        assert_read_state(cx, STATUS_ID, true);
        toggle_from_menu(cx, "session-menu-a");
        let manual = take_mark(&mut fake, Value::Null);
        assert_eq!(label_of(cx, STATUS_ID).as_deref(), Some("Idle"));
        if succeeds {
            push(
                &mut fake,
                &["a"],
                &[(changed().seen(Some(activity)), 0)],
                cx,
            );
            assert_eq!(label_of(cx, STATUS_ID).as_deref(), Some("Idle"));
        }
        fake.reply(auto, if succeeds { 200 } else { 500 }, None);
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, STATUS_ID).as_deref(),
            Some(if succeeds {
                "Idle"
            } else {
                "Idle — new output"
            })
        );
        push(&mut fake, &["a"], &[(changed().seen(None), 0)], cx);
        assert_eq!(
            label_of(cx, STATUS_ID).as_deref(),
            Some("Idle — new output")
        );
        fake.reply(manual, 200, None);
        test_support::settle(cx);
        assert_read_state(cx, STATUS_ID, false);
        assert!(
            fake.commands().is_empty(),
            "no automatic write undoes the user's"
        );
    }
}

/// A visit shows the new selection read at once. Reconnecting to that same session
/// with no seen record must drop the unanswered mark and honor a possible Mark unread.
#[gpui::test]
fn opening_marks_read_immediately_and_a_reset_forgets_the_write(cx: &mut TestAppContext) {
    let rows = [(idle("b"), 0), (unseen("a").seen(None), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    assert_eq!(selected(cx).as_deref(), Some("b"));
    answered(&mut fake);
    assert_eq!(
        label_of(cx, "session-seen-a").as_deref(),
        Some("Mark read: a")
    );
    test_support::click(cx, "session-row-a");
    assert_eq!(selected(cx).as_deref(), Some("a"));
    let commands = fake.commands();
    let mark = commands.last().unwrap();
    assert_eq!(mark.path, "/api/sessions/a/seen");
    assert_eq!(mark.body, Some(json!({"seen_activity_at": 250})));
    assert_read_state(cx, STATUS_ID, true);

    fake.break_channel();
    cx.run_until_parked();
    fake.connect(snapshot(&[(unseen("a").seen(None), 0)], false));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_read_state(cx, STATUS_ID, false);
    assert_eq!(answered(&mut fake), [named("a")]);
}

/// A refresh on leaving a running row and a write with an unencodable session id
/// have no effect on display. Only a dispatched mark for the open row qualifies.
#[gpui::test]
fn a_leave_refresh_and_an_unsent_mark_create_no_pending_read(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(&[(session("a"), 0), (idle("b"), 0)], false));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    answered(&mut fake);
    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert!(
        fake.commands()
            .iter()
            .any(|write| write.path == "/api/sessions/a/seen")
    );
    cx.update(|_, cx| {
        assert_eq!(super::seen::pending(&session("a").row(), cx), None);
        // A slash gets encoded and reaches the helm. A dot segment fails locally,
        // so no reply could ever retire a pending mark for it.
        let invalid = "..";
        assert!(farhelm_helm_client::ApiPath::api(&["sessions", invalid, "seen"]).is_err());
        super::seen::mark_open(invalid, 250, cx);
        assert_eq!(super::seen::pending(&idle(invalid).row(), cx), None);
    });
    assert!(fake.commands().is_empty());
}

// ---- The open session's seen memory --------------------------------------------------------------------------------

/// R-91S3P: a manual Mark unread of the open session sticks while the user stays in it, until they leave and return or
/// new output arrives; "the automatic rule does not immediately re-record it as seen". The automatic rule runs on every
/// pushed change, so each of those is a chance to undo the user's choice. Specified, with a open and seen: Mark unread
/// from a's menu sends `null`, and the helm's push of a unseen sends nothing; nor does a pushed change to b; opening b
/// sends only its visit and the query naming it, and opening a again sends its visit, the query naming it and its seen
/// mark at its activity; a second Mark unread, from a's dot, sticks the same way, and new output on a sends its seen
/// mark at the new activity.
#[gpui::test]
fn a_manual_unread_of_the_open_session_sticks_until_the_user_returns_or_output_arrives(
    cx: &mut TestAppContext,
) {
    let rows = [(idle("a"), 0), (idle("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);
    let order = ["a", "b"];

    toggle_from_menu(cx, "session-menu-a");
    assert_eq!(answered(&mut fake), [seen_put("a", Value::Null)]);
    push(&mut fake, &order, &[(idle("a").seen(None), 0)], cx);
    assert_eq!(answered(&mut fake), [], "the helm's push undoes nothing");
    push(&mut fake, &order, &[(idle("b").title("renamed"), 0)], cx);
    assert_eq!(answered(&mut fake), [], "nor does a change elsewhere");
    assert_eq!(
        label_of(cx, "session-seen-a").as_deref(),
        Some("Mark read: a"),
        "a still reads unseen"
    );

    test_support::click(cx, "session-row-b");
    assert_eq!(answered(&mut fake), [remembered("b"), named("b")]);
    test_support::click(cx, "session-row-a");
    assert_eq!(
        answered(&mut fake),
        [remembered("a"), named("a"), seen_put("a", json!(100))],
        "returning to a marks it seen"
    );
    push(&mut fake, &order, &[(idle("a"), 0)], cx);

    test_support::click(cx, "session-seen-a");
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [seen_put("a", Value::Null)]);
    push(&mut fake, &order, &[(idle("a").seen(None), 0)], cx);
    assert_eq!(answered(&mut fake), []);
    push(
        &mut fake,
        &order,
        &[(idle("a").activity(150).seen(None), 0)],
        cx,
    );
    assert_eq!(
        answered(&mut fake),
        [seen_put("a", json!(150))],
        "new output is marked seen"
    );
}

/// R-91S3P meets R-G6GBH's on-leave refresh: until the helm answers a Mark unread, the row still shows the session as
/// seen, so leaving the running session at that moment would send a leave mark that the helm could apply after the
/// clear, silently undoing the user's Mark unread. Specified, with running a open and seen: Mark unread from a's menu
/// sends `null`; switching to b while that request is still unanswered sends b's visit and the query naming it, and no
/// seen mark for a.
#[gpui::test]
fn leaving_a_running_session_while_its_mark_unread_is_in_flight_sends_no_leave_mark(
    cx: &mut TestAppContext,
) {
    let rows = [(session("a"), 0), (idle("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);

    // Nothing is answered until the end: the fake helm answers ordered writes only in the order they were sent, and
    // a's Mark unread must stay unanswered while the user switches away.
    let unanswered = |fake: &mut FakeHelm| {
        fake.commands()
            .into_iter()
            .map(|command| {
                let sent = (
                    command.method,
                    command.path.clone(),
                    command.body.clone().unwrap_or_default(),
                );
                (command.id, sent)
            })
            .collect::<Vec<_>>()
    };
    toggle_from_menu(cx, "session-menu-a");
    let unread = unanswered(&mut fake);
    assert_eq!(
        unread
            .iter()
            .map(|(_, sent)| sent.clone())
            .collect::<Vec<_>>(),
        [seen_put("a", Value::Null)],
        "the premise: a's Mark unread is sent and left unanswered"
    );

    test_support::click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"));
    let opening = unanswered(&mut fake);
    assert_eq!(
        opening
            .iter()
            .map(|(_, sent)| sent.clone())
            .collect::<Vec<_>>(),
        [remembered("b"), named("b")],
        "no leave mark for a while its Mark unread is in flight"
    );
    for (id, _) in unread.into_iter().chain(opening) {
        fake.reply(id, 200, Some(json!({})));
    }
    test_support::settle(cx);
}

/// The M1 follow-up: a listing that hides the open session (the helm's cap cut it) must not make the seen memory
/// forget it, or its return to the list reads as a new opening and marks it seen, undoing a manual Mark unread of a
/// session the user never left. The memory must still notice output that arrived while it was hidden. The cut listing
/// also carries nothing for a, as the helm sends it for a session past its host's own cap, so it pins too that a cut
/// listing proves nothing even under an answered query naming the open session (`selection::absent_while_named`'s
/// NOTE). Specified, with a open and marked unread by hand: a cut listing without a keeps a open and sends nothing; a
/// complete listing with a back, unseen at the same activity, sends nothing; after another cut, a's return with new
/// activity sends its seen mark at that activity.
#[gpui::test]
fn the_seen_memory_survives_a_cut_listing_that_hides_the_open_session(cx: &mut TestAppContext) {
    let rows = [(idle("a"), 0), (idle("b"), 0)];
    let (mut fake, cx) = open_main(cx, snapshot(&rows, false));
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);
    toggle_from_menu(cx, "session-menu-a");
    push(&mut fake, &["a", "b"], &[(idle("a").seen(None), 0)], cx);
    assert_eq!(answered(&mut fake), [seen_put("a", Value::Null)]);

    let cut = || change(listing_meta(&["b"], 500, true), &[], &["a"]);
    fake.push(cut());
    test_support::settle(cx);
    assert_eq!(
        selected(cx).as_deref(),
        Some("a"),
        "a cut listing proves nothing"
    );
    assert!(
        !drawn(cx, "session-row-a"),
        "the premise: the listing hides a"
    );
    assert_eq!(answered(&mut fake), []);

    fake.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[idle("a").seen(None)],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-seen-a").as_deref(),
        Some("Mark read: a"),
        "the premise: a is back, unseen"
    );
    assert_eq!(answered(&mut fake), [], "its return marks nothing");

    fake.push(cut());
    test_support::settle(cx);
    fake.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[idle("a").activity(150).seen(None)],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [seen_put("a", json!(150))]);
}

/// The same follow-up through a filter: R-MQ0PF: "hiding the selected session changes neither selection nor its
/// terminal", so choosing a host the open session is not on hides it without the user leaving it, and choosing All
/// brings it back. Specified, with a open and marked unread by hand, over the local host and one remote: choosing the
/// remote sends its session query; the helm's narrowed listing, which leaves a out of the list and carries it, keeps a
/// open and sends nothing; choosing All and the helm's listing with a back, unseen at the same activity, send nothing
/// but All's query.
#[gpui::test]
fn the_seen_memory_survives_a_host_filter_that_hides_the_open_session(cx: &mut TestAppContext) {
    let rows = [(idle("a"), 0), (idle("b"), 0)];
    let mut state = snapshot(&rows, false);
    state.push(hosts(&[
        local(),
        remote(2, "ops@render-west.example.invalid"),
    ]));
    let (mut fake, cx) = open_main(cx, state);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);
    toggle_from_menu(cx, "session-menu-a");
    push(&mut fake, &["a", "b"], &[(idle("a").seen(None), 0)], cx);
    assert_eq!(answered(&mut fake), [seen_put("a", Value::Null)]);

    test_support::click(cx, "host-rail-host-2");
    assert_eq!(
        answered(&mut fake),
        [(
            Method::Put,
            SESSION_QUERY_PATH.to_owned(),
            json!({ "host": 2, "selected": "a" })
        )]
    );
    fake.push(change(carrying(narrowed(&["b"], 2, 1), "a"), &[], &[]));
    test_support::settle(cx);
    assert_eq!(
        selected(cx).as_deref(),
        Some("a"),
        "a filter proves nothing"
    );
    assert!(
        !drawn(cx, "session-row-a"),
        "the premise: the listing hides a"
    );
    assert_eq!(answered(&mut fake), []);

    test_support::click(cx, "host-rail-all");
    fake.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[idle("a").seen(None)],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-seen-a").as_deref(),
        Some("Mark read: a"),
        "the premise: a is back, unseen"
    );
    assert_eq!(
        answered(&mut fake),
        [named("a")],
        "a's return marks nothing"
    );
}

/// R-G6GBH: the open session's output is marked seen as it arrives, also while a filter hides its row,
/// because the session is still the one open; and a manual Mark unread still sticks. The helm carries the hidden open
/// session in the store, so its activity is known, unlike a moment with no row. Specified, with a open and marked
/// unread by hand, over the local host and one remote: choosing the remote, answered with a listing of b that carries a
/// (unseen, same activity), keeps a open and sends nothing; the helm's push of the carried a with new activity at 150
/// sends a's seen mark at 150.
#[gpui::test]
fn a_carried_open_session_is_marked_seen_as_its_output_arrives(cx: &mut TestAppContext) {
    let rows = [(idle("a"), 0), (idle("b"), 0)];
    let mut state = snapshot(&rows, false);
    state.push(hosts(&[
        local(),
        remote(2, "ops@render-west.example.invalid"),
    ]));
    let (mut fake, cx) = open_main(cx, state);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);
    toggle_from_menu(cx, "session-menu-a");
    push(&mut fake, &["a", "b"], &[(idle("a").seen(None), 0)], cx);
    assert_eq!(answered(&mut fake), [seen_put("a", Value::Null)]);

    test_support::click(cx, "host-rail-host-2");
    answered(&mut fake);
    fake.push(change(carrying(narrowed(&["b"], 2, 1), "a"), &[], &[]));
    test_support::settle(cx);
    assert!(
        !drawn(cx, "session-row-a"),
        "the premise: the listing hides a"
    );
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(answered(&mut fake), [], "a manual unread still sticks");

    fake.push(change(
        carrying(narrowed(&["b"], 2, 1), "a"),
        &[idle("a").activity(150).seen(None)],
        &[],
    ));
    test_support::settle(cx);
    assert_eq!(answered(&mut fake), [seen_put("a", json!(150))]);
}

/// R-91S3P: a manual Mark unread sticks "until the user leaves and returns", and a filter that hides the open session
/// must not hide the user leaving and coming back either. The quick switcher searches every host whatever the sidebar
/// shows, so with a host chosen the user can open sessions the list does not show. Found by the review gate, as a
/// memory kept for whichever hidden session was open. Specified, with a open and marked unread by hand, over the local
/// host and one remote: choosing the remote hides a and c, the helm carrying a; the quick switcher opens c, picked by
/// typing its title and Enter, which widens the query to All (`{"selected": "c"}`, as R-N0X7F asks of the quick
/// switcher), and nothing is marked while c has no row; the helm's widened listing, with a unseen at the same activity,
/// and its reply mark nothing either; the switcher then opens a again, and a is marked seen at that activity.
///
/// NOTE: The review gate's case left and returned with no row for either session, the helm's widened listing held back.
/// That can no longer arrive: the helm pushes a query's listing before replying, and the switcher's read is answered
/// after the query, so by the time a pick can be made the helm carries or lists the open session (R-269TH's exception
/// for the open session now reads a listing without it as its deletion).
#[gpui::test]
fn leaving_and_returning_while_the_session_is_hidden_marks_it_seen(cx: &mut TestAppContext) {
    let rows = [(idle("a"), 0), (idle("b"), 0), (idle("c"), 0)];
    let mut state = snapshot(&rows, false);
    state.push(hosts(&[
        local(),
        remote(2, "ops@render-west.example.invalid"),
    ]));
    let (mut fake, cx) = open_main(cx, state);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    answered(&mut fake);
    toggle_from_menu(cx, "session-menu-a");
    let order = ["a", "b", "c"];
    push(&mut fake, &order, &[(idle("a").seen(None), 0)], cx);
    assert_eq!(answered(&mut fake), [seen_put("a", Value::Null)]);

    test_support::click(cx, "host-rail-host-2");
    answered(&mut fake);
    fake.push(change(carrying(narrowed(&["b"], 3, 1), "a"), &[], &["c"]));
    test_support::settle(cx);
    assert!(
        !drawn(cx, "session-row-a") && !drawn(cx, "session-row-c"),
        "the premise: the listing hides a and c"
    );

    let fleet = [idle("a").seen(None), idle("b"), idle("c")];
    let seen_marks = |sent: &[(Method, String, Value)]| -> Vec<(Method, String, Value)> {
        sent.iter()
            .filter(|(_, path, _)| path.ends_with("/seen"))
            .cloned()
            .collect()
    };
    quick_switch(&mut fake, cx, "c", &fleet);
    assert_eq!(selected(cx).as_deref(), Some("c"), "the premise: c is open");
    // The helm pushes its widened listing before it replies, as it does for every query it accepts.
    fake.push(change(
        listing_meta(&order, 3, false),
        &[idle("a").seen(None), idle("c")],
        &[],
    ));
    test_support::settle(cx);
    let sent = answered(&mut fake);
    assert!(
        sent.contains(&named("c")),
        "the pick of the hidden c widened the query: {sent:?}"
    );
    assert_eq!(
        seen_marks(&sent),
        [],
        "nothing is marked, before c has a row or after"
    );

    quick_switch(&mut fake, cx, "a", &fleet);
    assert_eq!(
        selected(cx).as_deref(),
        Some("a"),
        "the premise: a is open again"
    );
    assert_eq!(
        seen_marks(&answered(&mut fake)),
        [seen_put("a", json!(100))],
        "a's return after the user left it is marked seen"
    );
}

/// Open the quick switcher with its chord, answer its read with `fleet` (every command before the read answered as
/// done), type `title` and press Enter, which picks the first match: the session titled `title`, for these fixtures.
fn quick_switch(fake: &mut FakeHelm, cx: &mut VisualTestContext, title: &str, fleet: &[Fixture]) {
    answered(fake);
    test_support::keys(cx, QUICK_SWITCHER_CHORD);
    let [read] = &fake.commands()[..] else {
        panic!("the switcher sent one read");
    };
    assert_eq!(
        read.method,
        Method::Get,
        "the premise: {read:?} is the read"
    );
    let sessions: Vec<Value> = fleet.iter().map(|row| row.entry().value).collect();
    let total = sessions.len();
    fake.reply(
        read.id,
        200,
        Some(json!({ "sessions": sessions, "total": total, "truncated": false })),
    );
    test_support::settle(cx);
    test_support::keys(cx, title);
    test_support::keys(cx, "enter");
    test_support::settle(cx);
}

/// The sessions collection's metadata for a host query that matched `matching` of `total` sessions, complete.
fn narrowed(order: &[&str], total: u64, matching: u64) -> CollectionMeta {
    let mut meta = meta(order);
    meta.counts = Some(ListCounts {
        total,
        matching: Some(matching),
        truncated: false,
    });
    meta
}
