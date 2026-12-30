//! Tests of the rail's notices bell and its panel: what the bell says, what the panel shows, the read mark every close
//! sends, Clear resolved, ages between pushes, copying saved and live paths, the trash cleanup notice's Retry now
//! and Open Trash, and scrolling from the keyboard.
//!
//! The pure rules (unread, the bell's words and ink, the order) are tested as functions. Everything a user sees or the
//! helm receives is tested in the real main view over the helm client's fake. The Trash button reads each connected
//! host's trash on its own. The fixtures answer those reads. Controls are found by their element ids in
//! GPUI's driver record of the frame.

use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::collections::decode_changes;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::notices::Notice;
use farhelm_proto::ui_channel::{Collection, CollectionChanges, CollectionState, KeyedEntry};
use gpui::{DriverNode, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::{
    ANNOUNCEMENT_REFUSAL_ID, BELL_ID, CLEAR_ID, CLEAR_REFUSAL_ID, CLOSE_ID, COUNT_ID,
    OPEN_TRASH_ID_PREFIX, PANEL_ID, RETRY_ID_PREFIX, SEND_FEEDBACK_ID_PREFIX, bell_help, bell_ink,
    bell_label, is_unread, newest_first,
};
use crate::focus::TabReach;
use crate::hosts::tests::hosts;
use crate::local_time;
use crate::session_list::tests::{Fixture, TEST_NOW, listing, open_main, painted, session};
use crate::test_support::{self, any_open, focused_id, frame, meta};
use crate::theme;
use crate::trash::tests::{checkout, epoch, local, push_hosts, remote};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The trash cleanup notice `id` about checkout `checkout` on host `host`, raised `raised` seconds after a fixed
/// instant, as the helm serves it.
fn notice(id: i64, host: i64, checkout: &str, raised: i64, read: bool, resolved: bool) -> Value {
    json!({
        "id": id,
        "host": host,
        "raised_at": 1_794_591_000 + raised,
        "read": read,
        "resolved": resolved,
        "content": {
            "kind": "stuck_trash",
            "checkout_id": checkout,
            "name": format!("{checkout}-20261113T174055Z"),
            "repository": "acme/web",
            "bytes": 4096,
            "reason": "Permission denied",
            "at": 1_794_591_900,
        },
    })
}

/// The notices collection holding `notices`, in the order given.
fn notices(notices: &[Value]) -> CollectionState {
    let keys: Vec<String> = notices
        .iter()
        .map(|notice| notice["id"].to_string())
        .collect();
    let order: Vec<&str> = keys.iter().map(String::as_str).collect();
    CollectionState {
        collection: Collection::Notices,
        meta: meta(&order),
        entries: notices
            .iter()
            .map(|notice| KeyedEntry {
                key: notice["id"].to_string(),
                value: notice.clone(),
            })
            .collect(),
    }
}

/// The main view over an empty fleet on the local host and `build-box`, with `held` as the helm's notices, its first
/// trash reads answered: `build-box` (host 2) lists checkout `c1` stuck, and the local host nothing.
fn open<'a>(cx: &'a mut TestAppContext, held: &[Value]) -> (FakeHelm, &'a mut VisualTestContext) {
    open_over(cx, &[], held)
}

/// [`open`] over the sessions `fleet` in that order, none of them open, for a test that marks a row.
fn open_over<'a>(
    cx: &'a mut TestAppContext,
    fleet: &[Fixture],
    held: &[Value],
) -> (FakeHelm, &'a mut VisualTestContext) {
    let order: Vec<&str> = fleet.iter().map(|session| session.key).collect();
    let (mut fake, cx) = open_main(
        cx,
        vec![
            listing(&order, fleet),
            hosts(&[local(), remote()]),
            notices(held),
        ],
    );
    answer_trash(&mut fake, cx, true);
    (fake, cx)
}

/// Answer every pending command: each trash read with `build-box`'s checkout `c1` (stuck when `stuck`) or the local
/// host's empty trash, and anything else but a notice mark with an empty success. Returns the marks, unanswered.
fn answer_trash(fake: &mut FakeHelm, cx: &mut VisualTestContext, stuck: bool) -> Vec<(u64, Value)> {
    let mut marks = Vec::new();
    for command in fake.commands() {
        let body = command.body.clone().unwrap_or_default();
        if command.path == "/api/notices/marks" {
            marks.push((command.id, body));
            continue;
        }
        let reply = if command.path == "/api/checkout-trash/list" {
            let mut entry = checkout("c1", Some(4096));
            // The display name in the notice cannot tell us the hidden removal path.
            entry["path"] = json!("/work/.farhelm-trash/.rm:c1");
            if stuck {
                entry["stuck"] = json!({ "reason": "Permission denied", "at": 1_794_591_900 });
            }
            let listed = if body["host"] == json!(2) {
                vec![entry]
            } else {
                Vec::new()
            };
            Some(crate::trash::tests::listing(&listed, false))
        } else {
            None
        };
        fake.reply(command.id, 200, reply);
    }
    test_support::settle(cx);
    marks
}

/// The notice marks sent since the last call, as their bodies, each answered with `status`.
fn marks(fake: &mut FakeHelm, cx: &mut VisualTestContext, status: u16) -> Vec<Value> {
    let marks = answer_trash(fake, cx, true);
    for (id, _) in &marks {
        fake.reply(*id, status, None);
    }
    test_support::settle(cx);
    marks.into_iter().map(|(_, body)| body).collect()
}

/// The node drawn under `id`, if any.
fn node<'a>(nodes: &'a [DriverNode], id: &str) -> Option<&'a DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
}

/// Open the panel with a click on the bell, checking that it opened.
fn open_panel(cx: &mut VisualTestContext) {
    test_support::click(cx, BELL_ID);
    assert!(
        node(&frame(cx), PANEL_ID).is_some(),
        "the click opened the panel"
    );
}

/// Whether the control drawn under `id` is drawn unavailable: an unavailable button tracks no focus (as the Trash
/// dialog's tests tell one apart).
fn disabled(cx: &mut VisualTestContext, id: &str) -> bool {
    !node(&frame(cx), id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
        .flags
        .focusable
}

/// A decoded notice from its wire form.
fn decoded(value: Value) -> Notice {
    serde_json::from_value(value).unwrap()
}

// ---- What the bell says ----------------------------------------------------------------------------------------------

/// R-ZHGRB: "Unread items make the rail bell filled red with an unread count, and its accessible name reports that
/// count", and resolved items "are quiet even if never opened" (R-91YA1). Counting a resolved item would keep the bell
/// loud for a problem that went away. Specified: a notice is unread only while unread and unresolved; the name is
/// "Notifications: N unread" and the help adds what the bell opens; the ink is the strong red while loud, the rail's
/// quiet ink otherwise, and the inverse ink on the open look's fill; the panel's order is newest raised first, then
/// highest id.
#[test]
fn the_bell_counts_unread_unresolved_notices_and_the_panel_is_newest_first() {
    assert!(is_unread(&decoded(notice(1, 2, "c1", 0, false, false))));
    assert!(!is_unread(&decoded(notice(1, 2, "c1", 0, true, false))));
    assert!(!is_unread(&decoded(notice(1, 2, "c1", 0, false, true))));
    assert_eq!(bell_label(2), "Notifications: 2 unread");
    assert_eq!(
        bell_help(0),
        "Notifications (0 unread). Click to view host and app notifications."
    );
    let palette = &theme::DARK;
    assert_eq!(bell_ink(palette, true, false), palette.danger_strong);
    assert_eq!(bell_ink(palette, false, false), palette.fg_1);
    assert_eq!(bell_ink(palette, true, true), palette.on_fill);
    let held: Vec<Notice> = [
        notice(1, 2, "a", 10, false, false),
        notice(3, 2, "b", 20, false, false),
        notice(2, 2, "c", 20, false, false),
    ]
    .into_iter()
    .map(decoded)
    .collect();
    let order: Vec<i64> = newest_first(held.iter().collect())
        .iter()
        .map(|notice| notice.id)
        .collect();
    assert_eq!(order, [3, 2, 1]);
}

/// The bell on the rail is the user's only sign of a host problem outside the Trash, so its name must say the count
/// a sighted user reads off the red. Specified: with one unread and one resolved notice, the bell is named
/// "Notifications: 1 unread" and draws its count; once the helm pushes the unread one as read, it is named
/// "Notifications: 0 unread" and draws no count.
#[gpui::test]
fn the_bell_reports_its_unread_count_in_its_name_and_beside_the_glyph(cx: &mut TestAppContext) {
    let held = [
        notice(1, 2, "c1", 0, false, false),
        notice(2, 1, "c2", 10, true, true),
    ];
    let (mut fake, cx) = open(cx, &held);
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, BELL_ID).and_then(|bell| bell.label.as_deref()),
        Some("Notifications: 1 unread")
    );
    assert!(node(&nodes, COUNT_ID).is_some(), "the count is drawn");
    let quiet = notices(&[notice(1, 2, "c1", 0, true, false), held[1].clone()]);
    fake.push(CollectionChanges {
        collection: Collection::Notices,
        meta: quiet.meta,
        upsert: quiet.entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, BELL_ID).and_then(|bell| bell.label.as_deref()),
        Some("Notifications: 0 unread")
    );
    assert!(
        node(&nodes, COUNT_ID).is_none(),
        "no count while nothing is unread"
    );
}

// ---- The panel -------------------------------------------------------------------------------------------------------

/// A resolved failure stays in the history so the user can see what went wrong even after cleanup
/// finishes (R-HN20X, R-T8NVH, R-91YA1). Clicking the bell opens "Notifications" beside it (its left edge past the
/// bell's right), headed "Notifications" over "About your hosts and Farhelm"; the newer notice comes first; an
/// unresolved notice paints its host's name with ": couldn't clean up trash", the checkout's name, its repository and
/// "4.0 KiB last measured", the reason, "Last failed" with the failure's minute in the viewer's local time (the app's
/// zone pinned three hours west of UTC here, with no zone named) and the promise of a retry, with Retry now and Open
/// Trash; the resolved one paints "Resolved" and offers Open Trash but no Retry now.
#[gpui::test]
fn the_panel_lists_notices_newest_first_beside_the_bell(cx: &mut TestAppContext) {
    let held = [
        notice(1, 2, "c1", 20, false, false),
        notice(2, 1, "c2", 10, true, true),
    ];
    let (_fake, cx) = open(cx, &held);
    cx.simulate_resize(size(px(1200.), px(800.)));
    cx.update(|_, cx| local_time::pin(-3 * 3_600, cx));
    test_support::settle(cx);
    open_panel(cx);
    let nodes = frame(cx);
    let panel = node(&nodes, PANEL_ID).unwrap();
    assert_eq!(panel.label.as_deref(), Some("Notifications"));
    let bell = node(&nodes, BELL_ID).unwrap().bounds;
    assert!(panel.bounds.left() > bell.right(), "beside the bell");
    let top = |id: &str| {
        node(&nodes, id)
            .unwrap_or_else(|| panic!("{id}"))
            .bounds
            .top()
    };
    assert!(top("rail-notice-1") < top("rail-notice-2"), "newest first");
    let texts = painted(&nodes);
    for expected in [
        "Notifications",
        "About your hosts and Farhelm",
        "Permission denied",
        "Resolved",
        "Farhelm tries again when this host\u{2019}s supervisor restarts. You can also retry now.",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "{expected}: {texts:?}"
        );
    }
    let label =
        |id: &str| node(&nodes, id).and_then(|node| node.label.as_deref().map(str::to_owned));
    assert_eq!(
        label("rail-notice-1-title").as_deref(),
        Some("build-box: couldn't clean up trash")
    );
    assert_eq!(
        label("rail-notice-1-name").as_deref(),
        Some("Farhelm could not finish removing c1-20261113T174055Z.")
    );
    assert_eq!(
        label("rail-notice-1-checkout").as_deref(),
        Some("acme/web · 4.0 KiB last measured")
    );
    assert_eq!(
        label("rail-notice-1-time").as_deref(),
        Some("Last failed 2026-11-13 14:45")
    );
    assert!(node(&nodes, "rail-notice-1-age").is_none());
    assert!(node(&nodes, &format!("{RETRY_ID_PREFIX}1")).is_some());
    assert!(
        node(&nodes, &format!("{RETRY_ID_PREFIX}2")).is_none(),
        "no Retry for a resolved notice"
    );
    assert!(node(&nodes, &format!("{OPEN_TRASH_ID_PREFIX}2")).is_some());
}

/// An open panel can go a long time without a push. Its single clock
/// advances the ages while the name and hover keep the original instant
/// in the viewer's zone. Closing the panel releases that clock.
#[gpui::test]
fn notice_ages_advance_without_a_push(cx: &mut TestAppContext) {
    use crate::ticker;
    let held = [
        json!({
            "id": 1, "host": 2, "raised_at": TEST_NOW, "read": false, "resolved": false,
            "content": { "kind": "late_delete", "detail": "Folder left behind." }
        }),
        json!({
            "id": 2, "host": null, "raised_at": TEST_NOW - 45, "read": false, "resolved": false,
            "content": { "kind": "new_announcement" }
        }),
        json!({
            "id": 3, "host": null, "raised_at": TEST_NOW - 100, "read": true, "resolved": true,
            "content": { "kind": "fleet_session_limit" }
        }),
    ];
    let (_fake, cx) = open(cx, &held);
    cx.simulate_resize(size(px(1200.), px(900.)));
    cx.update(|_, cx| local_time::pin(2 * 3_600, cx));
    test_support::settle(cx);
    open_panel(cx);
    // A test frame itself can redraw the whole window. Check that this
    // particular view gets notified even without such a redraw.
    let panel = cx.update(|window, cx| {
        let main = crate::main_view::MainView::for_window(window, cx).unwrap();
        let list = main.read(cx).session_list().read(cx);
        let bell = list.notices_button().read(cx);
        let (_, panel) = bell.panel.as_ref().unwrap();
        panel.upgrade().unwrap().entity_id()
    });
    assert_eq!(cx.update(|_, cx| ticker::clock_holders(panel, cx)), (0, 1));
    let nodes = frame(cx);
    let texts = painted(&nodes);
    for words in ["now", "<1m ago", "1m ago"] {
        assert!(texts.iter().any(|text| text == words), "{texts:?}");
    }
    let age = "rail-notice-1-age";
    let stamp = "Raised 2025-07-02 01:59:58";
    assert_eq!(
        node(&nodes, age).and_then(test_support::spoken),
        Some(stamp)
    );
    test_support::advance(cx, ticker::CLOCK_PERIOD);
    let texts = cx.update(|window, _| painted(window.driver_nodes()));
    assert!(!texts.iter().any(|text| text == "now"), "{texts:?}");
    for words in ["<1m ago", "1m ago", "2m ago"] {
        assert!(texts.iter().any(|text| text == words), "{texts:?}");
    }
    let at = test_support::center(cx, age);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    test_support::redraw(cx);
    let shown = cx
        .update(|window, cx| crate::layers::shown_tooltip(window, cx))
        .unwrap();
    assert_eq!(shown.text.as_ref(), stamp);
    assert_eq!(shown.side(), crate::layers::TooltipSide::Beside);
    test_support::click(cx, CLOSE_ID);
    assert_eq!(cx.update(|_, cx| ticker::clock_holders(panel, cx)), (0, 0));
}

/// The old panel said so when there was nothing to show, rather than drawing an empty box. Specified: with no notices
/// the bell is quiet and the panel paints "No notifications" between its header and its footer, and Tab goes to its
/// Close rather than to an empty scroll stop.
#[gpui::test]
fn an_empty_panel_says_there_are_no_notifications(cx: &mut TestAppContext) {
    let (_fake, cx) = open(cx, &[]);
    open_panel(cx);
    assert!(painted(&frame(cx)).contains(&"No notifications".to_owned()));
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(CLOSE_ID));
}

/// Filters can recover sessions only from the merged cut, so only that
/// notice should suggest them. Both explain how to make room. The panel's
/// feedback action hands focus to the regular dialog and marks the shown
/// notices read through the same close path as the bell.
#[gpui::test]
fn session_limit_notices_explain_the_two_lists_and_open_feedback(cx: &mut TestAppContext) {
    let held = [
        json!({
            "id": 1, "host": 2, "raised_at": 10, "read": false, "resolved": false,
            "content": { "kind": "host_session_limit" }
        }),
        json!({
            "id": 2, "host": null, "raised_at": 11, "read": false, "resolved": false,
            "content": { "kind": "fleet_session_limit" }
        }),
    ];
    let (mut fake, cx) = open(cx, &held);
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    open_panel(cx);
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, "rail-notice-1-title").and_then(|node| node.label.as_deref()),
        Some("build-box: session limit reached")
    );
    assert_eq!(
        node(&nodes, "rail-notice-2-title").and_then(|node| node.label.as_deref()),
        Some("Farhelm session limit reached")
    );
    let host = test_support::label(cx, "rail-notice-1-detail").unwrap();
    assert!(host.contains("more than 500 sessions"), "{host}");
    assert!(host.contains("newest 500 by creation time"), "{host}");
    assert!(host.contains("still running"), "{host}");
    assert!(
        host.contains("Delete sessions you no longer need on this host to see older ones again"),
        "{host}"
    );
    assert!(!host.contains("Running, Waiting, or Idle"), "{host}");
    let fleet = test_support::label(cx, "rail-notice-2-detail").unwrap();
    assert!(
        fleet.contains("only 500 sessions across all hosts"),
        "{fleet}"
    );
    assert!(fleet.contains("Choose one host"), "{fleet}");
    assert!(
        fleet.contains(
            "For sessions that haven’t ended, you can also choose Running, Waiting, or Idle"
        ),
        "{fleet}"
    );
    assert!(
        fleet.contains("Delete sessions you no longer need"),
        "{fleet}"
    );
    let texts = painted(&nodes).join(" ");
    assert!(
        texts.contains("need this many or think a bug caused it"),
        "{texts}"
    );
    assert!(node(&nodes, &format!("{SEND_FEEDBACK_ID_PREFIX}1")).is_some());
    test_support::click(cx, "rail-notice-send-feedback-2");
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(node(&nodes, PANEL_ID).is_none());
    assert!(node(&nodes, "feedback-cancel").is_some());
    assert_eq!(
        marks(&mut fake, cx, 200),
        [json!({ "action": "read", "ids": [2, 1] })],
    );
    test_support::click(cx, "feedback-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some(BELL_ID));
}

/// Each late problem names the action, host and intended session and gives the reason.
/// Saying a session or tab failed to open when the answer was lost could invite a duplicate.
/// A Stop that left tabs open and a Delete cleanup notice also need their own wording (R-PHXYW, R-BBMQG).
#[gpui::test]
fn late_delete_and_replace_notices_say_how_they_ended_and_name_the_session(
    cx: &mut TestAppContext,
) {
    let late = |id: i64, ended: Option<(&str, &str)>| {
        let mut content = json!({ "kind": "late_delete", "detail": format!("Reason {id}.") });
        if let Some((action, outcome)) = ended {
            content["problem"] = json!({
                "action": action, "outcome": outcome, "session_title": format!("Fix build {id}")
            });
            // Keep the older Delete and Replace fixtures without IDs. Notices
            // from before the helm saved them still have to display.
            if matches!(action, "open_tab" | "close_tab") {
                content["problem"]["session_id"] = json!("00000000-0000-0000-0000-000000000002:s");
            }
            if action == "close_tab" {
                content["problem"]["tab_id"] = json!("tab-1");
            }
        }
        json!({
            "id": id, "host": 2, "raised_at": id, "read": false, "resolved": false,
            "content": content
        })
    };
    let (mut fake, cx) = open(cx, &[]);
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    open_panel(cx);
    for (id, ended, title) in [
        (1, None, "Session deleted on build-box"),
        (2, Some(("delete", "failed")), "Delete failed on build-box"),
        (
            3,
            Some(("delete", "unconfirmed")),
            "Could not confirm Delete on build-box",
        ),
        (
            4,
            Some(("replace", "failed")),
            "Replace failed on build-box",
        ),
        (
            5,
            Some(("replace", "unconfirmed")),
            "Could not confirm Replace on build-box",
        ),
        (
            6,
            Some(("stop", "partial")),
            "Stop may have left tabs open on build-box",
        ),
        (7, Some(("stop", "failed")), "Stop failed on build-box"),
        (
            8,
            Some(("stop", "unconfirmed")),
            "Could not confirm Stop on build-box",
        ),
        (
            9,
            Some(("restart", "failed")),
            "Restart failed on build-box",
        ),
        (
            10,
            Some(("restart", "unconfirmed")),
            "Could not confirm Restart on build-box",
        ),
        (11, Some(("rename", "failed")), "Rename failed on build-box"),
        (
            12,
            Some(("rename", "unconfirmed")),
            "Could not confirm Rename on build-box",
        ),
        (
            13,
            Some(("create", "failed")),
            "Session launch failed on build-box",
        ),
        (
            14,
            Some(("create", "unconfirmed")),
            "Could not confirm session launch on build-box",
        ),
        (
            15,
            Some(("open_tab", "failed")),
            "Failed to open a terminal tab on build-box",
        ),
        (
            16,
            Some(("open_tab", "unconfirmed")),
            "Could not confirm that a terminal tab opened on build-box",
        ),
        (
            17,
            Some(("close_tab", "failed")),
            "Failed to close a terminal tab on build-box",
        ),
        (
            18,
            Some(("close_tab", "unconfirmed")),
            "Could not confirm that a terminal tab closed on build-box",
        ),
    ] {
        // One at a time, so none is scrolled out of the panel.
        let held = notices(&[late(id, ended)]);
        fake.push(CollectionChanges {
            collection: Collection::Notices,
            meta: held.meta,
            upsert: held.entries,
            remove: if id > 1 {
                vec![(id - 1).to_string()]
            } else {
                Vec::new()
            },
        });
        test_support::settle(cx);
        let nodes = frame(cx);
        assert_eq!(
            node(&nodes, &format!("rail-notice-{id}-title")).and_then(|node| node.label.as_deref()),
            Some(title)
        );
        let session = ended.map(|_| format!("Session: Fix build {id}"));
        assert_eq!(
            node(&nodes, &format!("rail-notice-{id}-session"))
                .and_then(|node| node.label.as_deref()),
            session.as_deref()
        );
        let texts = painted(&nodes).join(" ");
        assert!(texts.contains(&format!("Reason {id}.")), "{texts}");
    }
}

/// An uncertain move can name two folders for a session that's gone.
/// Each button names its own escaped path, copies its original spelling
/// and leaves the list open without taking focus or marking it read.
#[gpui::test]
fn a_cleanup_notice_names_the_session_and_copies_each_recorded_path(cx: &mut TestAppContext) {
    let held = json!({
        "id": 1, "host": 2, "raised_at": TEST_NOW, "read": false, "resolved": false,
        "content": {
            "kind": "late_delete", "detail": "Could not confirm the move.",
            "session_title": "Fix\u{202e}build", "paths": ["/work/a\nb", "/trash/a"]
        }
    });
    let (mut fake, cx) = open(cx, &[held]);
    open_panel(cx);
    assert_eq!(
        test_support::label(cx, "rail-notice-1-session").as_deref(),
        Some("Session: Fix<U+202E>build")
    );
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("rail-notices-entries-stop"));
    for (copy, raw, shown) in [
        (
            "rail-notice-1-copy-path-/work/a\nb",
            "/work/a\nb",
            "/work/a<U+000A>b",
        ),
        ("rail-notice-1-copy-path-/trash/a", "/trash/a", "/trash/a"),
    ] {
        assert_eq!(
            test_support::label(cx, &format!("rail-notice-1-path-{raw}")).as_deref(),
            Some(shown)
        );
        assert_eq!(
            test_support::label(cx, copy),
            Some(format!("Copy path {shown}"))
        );
        test_support::click(cx, copy);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some(raw)
        );
        assert!(node(&frame(cx), PANEL_ID).is_some());
        assert_eq!(focused_id(cx).as_deref(), Some("rail-notices-entries-stop"));
    }
    assert!(fake.commands().is_empty(), "copy sends no mark or cleanup");
}

/// A checkout path may contain a line feed. Spell it out so the path can't
/// add a line to a cleanup notice. A command failure can use separate lines
/// even when, like the cleanup notice, it has no session to name.
#[gpui::test]
fn failures_keep_lines_and_cleanup_notices_spell_out_path_characters(cx: &mut TestAppContext) {
    let entry = |id: i64, content: Value| {
        json!({
            "id": id, "host": 2, "raised_at": id, "read": false, "resolved": false,
            "content": content
        })
    };
    const FAILURE: &str = "Podman failed\npermission denied";
    let (_fake, cx) = open(
        cx,
        &[
            entry(
                1,
                json!({
                    "kind": "late_delete", "detail": "Checkout not archived: /work/a\nb"
                }),
            ),
            entry(
                2,
                json!({
                    "kind": "late_environment_delete_failed", "provider": "podman",
                    "detail": FAILURE
                }),
            ),
            entry(
                3,
                json!({
                    "kind": "late_delete", "detail": "Stop failed\nhost offline",
                    "problem": { "action": "stop", "outcome": "failed", "session_title": "Fix build" }
                }),
            ),
        ],
    );
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    open_panel(cx);
    let nodes = frame(cx);
    let text = painted(&nodes).join("\n");
    for (id, expected) in [
        (1, "Checkout not archived: /work/a<U+000A>b"),
        (2, FAILURE),
        (3, "Stop failed\nhost offline"),
    ] {
        let detail = node(&nodes, &format!("rail-notice-{id}-detail")).expect("notice detail");
        assert_eq!(detail.label.as_deref(), Some(expected));
        assert!(text.contains(expected), "{text}");
    }
}

/// The launch left no session or host to look up. The saved destination
/// must distinguish a sandbox from a container, and all three values from
/// the helm must show invisible characters even inside the title.
#[gpui::test]
fn failed_agent_launch_notices_name_the_destination_and_removal(cx: &mut TestAppContext) {
    let launch = |id, provider: &str, place: Option<&str>| {
        json!({
            "id": id, "host": null, "raised_at": 10, "read": false, "resolved": false,
            "content": {
                "kind": "agent_environment_launch_failed", "provider": provider,
                "recipe": "dev\u{202e}", "place_name": place, "reason": "Refused\nBusy\u{202e}"
            }
        })
    };
    let (_fake, cx) = open(
        cx,
        &[
            launch(1, "tensorlake", None),
            launch(2, "podman", Some("builder\u{202e}")),
        ],
    );
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    open_panel(cx);
    let nodes = frame(cx);
    for (id, title) in [
        (
            1,
            "An agent couldn't launch a session from recipe dev<U+202E> on Tensorlake. Farhelm removed the sandbox.",
        ),
        (
            2,
            "An agent couldn't launch a session from recipe dev<U+202E> on builder<U+202E>. Farhelm removed the container.",
        ),
    ] {
        assert_eq!(
            node(&nodes, &format!("rail-notice-{id}-title")).and_then(|node| node.label.as_deref()),
            Some(title)
        );
        assert!(node(&nodes, &format!("rail-notice-{id}-session")).is_none());
    }
    let texts = painted(&nodes).join("\n");
    assert!(texts.contains("Refused\nBusy<U+202E>"), "{texts}");
    assert!(!texts.contains("Not launched."), "{texts}");
}

/// The recipe helps identify the work, but several machines can share it.
/// Every notice that names a host must also give the resource name or alias,
/// including when the host's name follows the action in the title.
#[gpui::test]
fn notices_name_the_environment_and_its_exact_resource_or_alias(cx: &mut TestAppContext) {
    use crate::hosts::identity::tests::listed_environment;
    use crate::session_list::environment_tests::Provider;

    let sandbox = listed_environment(Provider::Sandbox);
    let mut container = listed_environment(Provider::Container);
    container.id = 3;
    container.name = "Builder".into();
    container.alias = Some(container.name.clone());
    let held = [
        notice(1, sandbox.id, "c1", 1, false, false),
        json!({
            "id": 2, "host": container.id, "raised_at": 2, "read": false, "resolved": false,
            "content": { "kind": "host_session_limit" }
        }),
        json!({
            "id": 3, "host": sandbox.id, "raised_at": 3, "read": false, "resolved": false,
            "content": { "kind": "late_delete", "detail": "Checkout not archived" }
        }),
        json!({
            "id": 4, "host": container.id, "raised_at": 4, "read": false, "resolved": false,
            "content": { "kind": "late_environment_delete_failed", "provider": "podman",
                         "detail": "Host offline" }
        }),
    ];
    let (mut fake, cx) = open_main(
        cx,
        vec![
            listing(&[], &[]),
            hosts(&[local(), sandbox, container]),
            notices(&held),
        ],
    );
    cx.simulate_resize(size(px(1200.), px(1400.)));
    answer_trash(&mut fake, cx, true);
    open_panel(cx);
    let nodes = frame(cx);
    for (id, title) in [
        (
            1,
            "dev sandbox (farhelm-sess-dev-a12f): couldn't clean up trash",
        ),
        (
            2,
            "dev container on Build machine (Builder): session limit reached",
        ),
        (3, "Session deleted on dev sandbox (farhelm-sess-dev-a12f)"),
        (
            4,
            "Couldn't finish deleting the container · dev container on Build machine (Builder)",
        ),
    ] {
        assert_eq!(
            node(&nodes, &format!("rail-notice-{id}-title")).and_then(|n| n.label.as_deref()),
            Some(title)
        );
    }
}

/// The user may have started Delete from one session, but the failure
/// concerns the entire machine. Name its kind and host and leave out the session line.
/// The reason can include recovery instructions. A screen reader must get the same
/// escaped words a sighted user sees for either provider.
#[gpui::test]
fn a_whole_environment_failure_names_the_machine_without_a_session(cx: &mut TestAppContext) {
    let entry = |id: i64, provider: &str| {
        json!({
            "id": id, "host": 2, "raised_at": id, "read": false, "resolved": false,
            "content": { "kind": "late_environment_delete_failed", "provider": provider,
                         "detail": format!("Reason {id}.\u{202e}") }
        })
    };
    let (_fake, cx) = open(cx, &[entry(2, "podman"), entry(1, "tensorlake")]);
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    open_panel(cx);
    let nodes = frame(cx);
    for (id, title) in [
        (1, "Couldn't finish deleting the sandbox · build-box"),
        (2, "Couldn't finish deleting the container · build-box"),
    ] {
        assert_eq!(
            node(&nodes, &format!("rail-notice-{id}-title")).and_then(|n| n.label.as_deref()),
            Some(title)
        );
        assert!(node(&nodes, &format!("rail-notice-{id}-session")).is_none());
        let texts = painted(&nodes).join(" ");
        let expected = format!("Reason {id}.<U+202E>");
        assert!(texts.contains(&expected), "{texts}");
        let reason = node(&nodes, &format!("rail-notice-{id}-detail")).expect("failure reason");
        assert_eq!(reason.role, Some(crate::components::Role::Label));
        assert_eq!(reason.label.as_deref(), Some(expected.as_str()));
    }
}

/// The old notice recorded a fallback but no cause. Even after resolution it should
/// explain that earlier launch without guessing at a timeout and still open feedback.
#[gpui::test]
fn desktop_login_path_notice_explains_the_fallback_and_opens_feedback(cx: &mut TestAppContext) {
    let held = [json!({
        "id": 1, "host": null, "raised_at": 10, "read": true, "resolved": true,
        "content": { "kind": "desktop_login_path_unavailable" }
    })];
    let (mut fake, cx) = open(cx, &held);
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    open_panel(cx);
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, "rail-notice-1-title").and_then(|node| node.label.as_deref()),
        Some("Could not read your login shell's PATH")
    );
    let text = painted(&nodes).join(" ");
    assert!(text.contains("Resolved"), "{text}");
    assert!(text.contains("On an earlier launch"), "{text}");
    assert!(
        text.contains("PATH it inherited to find tools like ssh"),
        "{text}"
    );
    assert!(text.contains("Tools outside that PATH"), "{text}");
    assert!(!text.contains("more than 5 seconds"), "{text}");
    test_support::click(cx, "rail-notice-send-feedback-1");
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(node(&nodes, PANEL_ID).is_none());
    assert!(node(&nodes, "feedback-cancel").is_some());
    assert!(marks(&mut fake, cx, 200).is_empty());
    test_support::click(cx, "feedback-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some(BELL_ID));
}

/// The notice can arrive before its queue push. A failed read explains the error in the still-open panel. Retrying
/// waits for a fresh pending snapshot, and dismissing the dialog records only its visible entries.
#[gpui::test]
fn network_announcements_open_from_the_bell_and_record_only_the_displayed_batch(
    cx: &mut TestAppContext,
) {
    use crate::announcements::tests::{announcement, queue};

    let (mut fake, cx) = open(cx, &[]);
    assert!(!any_open(cx), "premise: no startup dialog is open");
    let first = announcement("first", "First message", "An urgent note.");
    let second = announcement("second", "Second message", "Another note.");
    let notice = |id, resolved| {
        json!({
            "id": id, "host": null, "raised_at": id, "read": resolved, "resolved": resolved,
            "content": { "kind": "new_announcement" }
        })
    };
    let push = |fake: &mut FakeHelm, state: CollectionState, remove| {
        fake.push(CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove,
        });
    };
    push(&mut fake, notices(&[notice(1, false)]), vec![]);
    test_support::settle(cx);
    assert!(!any_open(cx), "live delivery opens no dialog by itself");
    assert_eq!(
        test_support::label(cx, BELL_ID).as_deref(),
        Some("Notifications: 1 unread")
    );
    open_panel(cx);
    test_support::click(cx, "rail-notice-open-announcements-1");
    let (read, _) = test_support::one_command(
        &mut fake,
        farhelm_helm_client::Method::Get,
        "/api/announcements",
    );
    assert!(
        node(&frame(cx), PANEL_ID).is_some(),
        "no mark before the pending read"
    );
    fake.reply(
        read,
        503,
        Some(json!("Announcements are temporarily unavailable.")),
    );
    test_support::settle(cx);
    assert!(
        node(&frame(cx), PANEL_ID).is_some(),
        "the refusal keeps the panel open"
    );
    assert_eq!(
        test_support::label(cx, ANNOUNCEMENT_REFUSAL_ID).as_deref(),
        Some("Could not open announcements: Announcements are temporarily unavailable.")
    );
    test_support::click(cx, "rail-notice-open-announcements-1");
    let (read, _) = test_support::one_command(&mut fake, Method::Get, "/api/announcements");
    assert!(node(&frame(cx), ANNOUNCEMENT_REFUSAL_ID).is_none());
    fake.reply(
        read,
        200,
        Some(queue(vec![first.clone()], vec![]).entries.remove(0).value),
    );
    test_support::settle(cx);
    assert!(node(&frame(cx), PANEL_ID).is_none());
    assert_eq!(focused_id(cx).as_deref(), Some("announcements-got-it"));
    assert!(painted(&frame(cx)).contains(&first.title));
    assert_eq!(
        marks(&mut fake, cx, 200),
        [json!({"action": "read", "ids": [1]})]
    );

    push(
        &mut fake,
        queue(vec![first.clone(), second.clone()], vec![]),
        vec![],
    );
    push(&mut fake, notices(&[notice(2, false)]), vec!["1".into()]);
    test_support::settle(cx);
    assert!(!painted(&frame(cx)).contains(&second.title));
    test_support::keys(cx, "escape");
    let (id, shown) = test_support::one_command(
        &mut fake,
        farhelm_helm_client::Method::Post,
        "/api/announcements/shown",
    );
    assert_eq!(shown, json!({"ids": ["first"]}));
    fake.reply(id, 204, None);
    test_support::settle(cx);
    assert!(!any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some(BELL_ID));
    assert_eq!(
        test_support::label(cx, BELL_ID).as_deref(),
        Some("Notifications: 1 unread")
    );

    // Moving focus inside the panel supersedes the click. Closing the panel without input tests its identity guard
    // independently of the focus mark. A nonempty reply should create no dialog in either case.
    let pending = queue(vec![second.clone()], vec![]).entries.remove(0).value;
    for press_tab in [true, false] {
        open_panel(cx);
        test_support::click(cx, "rail-notice-open-announcements-2");
        let (read, _) = test_support::one_command(&mut fake, Method::Get, "/api/announcements");
        let mark = cx.cx.update(|cx| crate::focus::Mark::take(cx));
        if press_tab {
            test_support::keys(cx, "tab");
        } else {
            cx.cx.update(crate::layers::close_all);
        }
        let moved = cx.cx.update(|cx| crate::focus::has_moved_on(&mark, cx));
        assert_eq!(moved, press_tab, "only the Tab case supersedes the click");
        assert_eq!(node(&frame(cx), PANEL_ID).is_some(), press_tab);
        fake.reply(read, 200, Some(pending.clone()));
        test_support::settle(cx);
        assert!(node(&frame(cx), "announcements-got-it").is_none());
        assert_eq!(node(&frame(cx), PANEL_ID).is_some(), press_tab);
        if press_tab {
            test_support::keys(cx, "escape");
        }
        marks(&mut fake, cx, 200);
    }

    // Simulate another window handling the remaining batch, leaving the latest bell history entry resolved.
    push(&mut fake, queue(vec![], vec![second, first]), vec![]);
    push(&mut fake, notices(&[notice(2, true)]), vec![]);
    test_support::settle(cx);
    open_panel(cx);
    assert!(painted(&frame(cx)).contains(&"Resolved".to_string()));
    assert!(node(&frame(cx), "rail-notice-open-announcements-2").is_none());
}

/// R-CNFDP: closing the dialog Open Announcements opened returns focus to where it was before the bell's popover
/// opened (R-DK175), not to the bell, which a macOS click never focuses. The test above runs under Linux's click rule,
/// where that place is the bell itself, so this pins the Mac's case. Specified, under macOS's click rule: with one
/// unread announcement notice, a click on the bell and on Open Announcements, and the pending read answered, the
/// dialog opens on Got it; Escape closes it (its shown record answered) with focus back where it was before the click
/// on the bell.
#[gpui::test]
fn closing_announcements_opened_from_the_bell_returns_focus_where_it_was_on_macos(
    cx: &mut TestAppContext,
) {
    use crate::announcements::tests::{announcement, queue};

    let (mut fake, cx) = open(cx, &[]);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let first = announcement("first", "First message", "An urgent note.");
    let state = notices(&[json!({
        "id": 1, "host": null, "raised_at": 1, "read": false, "resolved": false,
        "content": { "kind": "new_announcement" }
    })]);
    fake.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: vec![],
    });
    test_support::settle(cx);
    let before = focused_id(cx);
    assert_ne!(
        before.as_deref(),
        Some(BELL_ID),
        "premise: the bell is unfocused"
    );

    open_panel(cx);
    test_support::click(cx, "rail-notice-open-announcements-1");
    let (read, _) = test_support::one_command(&mut fake, Method::Get, "/api/announcements");
    fake.reply(
        read,
        200,
        Some(queue(vec![first], vec![]).entries.remove(0).value),
    );
    test_support::settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("announcements-got-it"));
    marks(&mut fake, cx, 200);

    test_support::keys(cx, "escape");
    let (id, _) = test_support::one_command(&mut fake, Method::Post, "/api/announcements/shown");
    fake.reply(id, 204, None);
    test_support::settle(cx);
    assert!(!any_open(cx), "Escape closed the dialog");
    assert_eq!(
        focused_id(cx),
        before,
        "back where focus was, not on the bell"
    );
}

// ---- Closing marks what the panel showed read ------------------------------------------------------------------------

/// R-K4XZ4: "Escape, clicking outside, clicking the bell again, or leaving the panel with keyboard focus closes the
/// panel and marks the unread items in its last drawn list as read." A close path that forgot the mark would leave the
/// bell loud after the user read it, and a mark of an item never drawn would hide it. Specified: with notices 1 and 3
/// unread and 2 resolved, each of Escape, the bell again, Close, a press elsewhere in the window, and Tab out past the
/// panel's last control closes the panel and sends one `POST /api/notices/marks` with
/// `{"action": "read", "ids": [3, 1]}`, never the resolved one (the helm's answer is left without a push, so each close
/// sends again). Under Linux's click rule, where the click that opens the panel focuses the bell, Escape, the bell and
/// Close leave focus on the bell (R-DK175 returns it there because the bell held focus), and Tab out of the panel
/// leaves it on Hosts, the control after the bell. Then, under macOS's click rule, where the click that opens the panel
/// leaves the bell unfocused, Escape, the bell and Close each send the same mark and leave focus on Hosts, where it was
/// before that click.
#[gpui::test]
fn every_close_path_marks_only_the_unread_notices_shown(cx: &mut TestAppContext) {
    let held = [
        notice(1, 2, "c1", 10, false, false),
        notice(2, 1, "c2", 20, true, true),
        notice(3, 2, "c3", 30, false, false),
    ];
    let (mut fake, cx) = open(cx, &held);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    cx.simulate_resize(size(px(1200.), px(800.)));
    test_support::settle(cx);
    let read = json!({ "action": "read", "ids": [3, 1] });
    type Close = fn(&mut VisualTestContext);
    let paths: [(&str, Close, Option<&str>); 5] = [
        (
            "Escape",
            |cx| test_support::keys(cx, "escape"),
            Some(BELL_ID),
        ),
        (
            "the bell",
            |cx| test_support::click(cx, BELL_ID),
            Some(BELL_ID),
        ),
        (
            "Close",
            |cx| test_support::click(cx, CLOSE_ID),
            Some(BELL_ID),
        ),
        (
            "a press elsewhere",
            |cx| {
                // The window's bottom right corner: the empty fleet's pane, clear of the panel, which a tall panel stretches
                // up the window's left side.
                cx.simulate_click(point(px(1150.), px(780.)), Modifiers::none());
                test_support::check(cx);
            },
            None,
        ),
        (
            "Tab out",
            |cx| {
                // From the panel: the entries' own stop, Open Trash on 3 (its Retry now is drawn but unavailable, since
                // the host does not list c3 stuck, so it is no Tab stop), Open Trash on 2, Copy path, Retry now and
                // Open Trash on 1, Clear resolved, Close. The ninth Tab goes on out to Hosts.
                for _ in 0..9 {
                    test_support::keys(cx, "tab");
                }
            },
            Some("hosts-panel-toggle"),
        ),
    ];
    for (path, close, focus) in paths {
        open_panel(cx);
        assert!(
            marks(&mut fake, cx, 200).is_empty(),
            "{path}: opening sends nothing"
        );
        close(cx);
        test_support::settle(cx);
        assert!(!any_open(cx), "{path} closed the panel");
        assert_eq!(
            marks(&mut fake, cx, 200),
            std::slice::from_ref(&read),
            "{path}"
        );
        if let Some(focus) = focus {
            assert_eq!(focused_id(cx).as_deref(), Some(focus), "{path}");
        }
    }

    // The macOS leg, for the paths whose focus R-DK175 decides (a press elsewhere and Tab out move focus themselves).
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let before = focused_id(cx);
    assert_eq!(
        before.as_deref(),
        Some("hosts-panel-toggle"),
        "the premise: the Tab out left focus on Hosts, off the bell"
    );
    for (path, close, _) in &paths[..3] {
        open_panel(cx);
        assert!(
            marks(&mut fake, cx, 200).is_empty(),
            "{path} (macOS): opening sends nothing"
        );
        close(cx);
        test_support::settle(cx);
        assert!(!any_open(cx), "{path} (macOS) closed the panel");
        assert_eq!(
            marks(&mut fake, cx, 200),
            std::slice::from_ref(&read),
            "{path} (macOS)"
        );
        assert_eq!(focused_id(cx), before, "{path} (macOS)");
    }
}

/// What the close marks is what the user was shown, never what merely arrived: a notice the store holds when the
/// panel closes, but that no frame has drawn, must stay unread. GPUI's test mode draws a window as soon as a change is
/// applied, so the change and the close go in one update, which no frame interrupts. Specified: with notice 1 unread
/// and shown, notice 2 reaching the store and the panel closing in the same update sends a mark of `[1]` alone, and the
/// bell, with no read mark pushed yet, counts both unread.
#[gpui::test]
fn the_close_marks_only_what_a_frame_drew(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    open_panel(cx);
    let both = notices(&[
        notice(2, 2, "c2", 20, false, false),
        notice(1, 2, "c1", 10, false, false),
    ]);
    let changes = decode_changes(CollectionChanges {
        collection: Collection::Notices,
        meta: both.meta,
        upsert: both.entries,
        remove: Vec::new(),
    })
    .unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).expect("a UI session");
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert!(
            crate::layers::dismiss_top(window, cx),
            "premise: the panel was open"
        );
    });
    test_support::settle(cx);
    assert_eq!(
        marks(&mut fake, cx, 200),
        [json!({ "action": "read", "ids": [1] })]
    );
    assert_eq!(
        test_support::label(cx, BELL_ID).as_deref(),
        Some("Notifications: 2 unread"),
        "the helm has pushed no read mark yet"
    );
}

/// The old reader skipped a mark with nothing to acknowledge. Specified: with the only notice already read, opening and
/// closing the panel sends no mark.
#[gpui::test]
fn closing_with_nothing_unread_shown_sends_nothing(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, true, false)]);
    open_panel(cx);
    test_support::keys(cx, "escape");
    assert!(
        marks(&mut fake, cx, 200).is_empty(),
        "nothing unread was shown"
    );
}

// ---- Clear resolved --------------------------------------------------------------------------------------------------

/// R-Q48J6: "**Clear resolved** removes the resolved items in the panel's last drawn list", and R-0GZCQ: a failed clear
/// must surface. Specified: Clear resolved, with notices 2 and 4 resolved and 1 unresolved, sends
/// `{"action": "clear_resolved", "ids": [4, 2]}` alone; a refusal "notices locked" shows in the panel, which stays
/// open.
#[gpui::test]
fn clear_resolved_removes_only_the_resolved_notices_shown(cx: &mut TestAppContext) {
    let held = [
        notice(1, 2, "c1", 10, false, false),
        notice(2, 1, "c2", 20, true, true),
        notice(4, 1, "c4", 40, true, true),
    ];
    let (mut fake, cx) = open(cx, &held);
    open_panel(cx);
    assert!(!disabled(cx, CLEAR_ID));
    test_support::click(cx, CLEAR_ID);
    let sent = answer_trash(&mut fake, cx, true);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(
        sent[0].1,
        json!({ "action": "clear_resolved", "ids": [4, 2] })
    );
    fake.reply(sent[0].0, 409, Some(json!("notices locked")));
    test_support::settle(cx);
    assert!(any_open(cx), "the panel stays open");
    assert_eq!(
        test_support::label(cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("notices locked")
    );
}

/// Clear resolved removes resolved notices only, so with none shown it has nothing to do and is drawn unavailable, as
/// the old button was. Specified: with one unresolved notice, Clear resolved is unavailable.
#[gpui::test]
fn clear_resolved_is_unavailable_with_nothing_resolved(cx: &mut TestAppContext) {
    let (_fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    open_panel(cx);
    assert!(disabled(cx, CLEAR_ID), "nothing resolved to clear");
}

// ---- The trash cleanup notice's actions ------------------------------------------------------------------------------

/// The path comes from the live listing, so a disconnect must remove it even while
/// the failure stays in the bell. Copying it keeps the panel open and the notice unread.
#[gpui::test]
fn copy_path_in_the_bell_follows_the_hosts_connection(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    open_panel(cx);
    let copy = "rail-notice-1-copy-path";
    let path = "rail-notice-1-path";
    assert_eq!(
        test_support::label(cx, path).as_deref(),
        Some("/work/.farhelm-trash/.rm:c1")
    );
    assert_eq!(test_support::label(cx, copy).as_deref(), Some("Copy path"));
    test_support::keys(cx, "tab tab");
    assert_eq!(focused_id(cx).as_deref(), Some(copy));
    assert_eq!(cx.read_from_clipboard(), None);
    test_support::click(cx, copy);
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("/work/.farhelm-trash/.rm:c1")
    );
    assert_eq!(focused_id(cx).as_deref(), Some(copy));
    assert!(node(&frame(cx), PANEL_ID).is_some());
    assert!(fake.commands().is_empty(), "copy sends no mark or cleanup");

    let mut disconnected = remote();
    disconnected.state = crate::hosts::tests::connecting(1, None);
    push_hosts(&mut fake, &[local(), disconnected]);
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(node(&nodes, "rail-notice-1").is_some());
    assert!(node(&nodes, copy).is_none());
    assert!(node(&nodes, path).is_none());
}

/// Saved cleanup notices survive an upgrade. Their old absolute paths can contradict the
/// live listing or remain visible after resolution, unlike a relative entry in a new error.
#[gpui::test]
fn old_cleanup_reasons_cannot_supply_a_folder_path(cx: &mut TestAppContext) {
    let mut moved = notice(1, 2, "c1", 10, true, true);
    moved["content"]["reason"] = json!(
        "could not move this archive aside for background removal; its record is retained at /old/.farhelm-trash/.rm:c1: Permission denied"
    );
    let mut replaced = notice(2, 2, "c2", 11, true, true);
    replaced["content"]["reason"] = json!("identity mismatch at /old/.farhelm-trash/.rm:c2");
    let (_fake, cx) = open(cx, &[moved, replaced]);
    open_panel(cx);
    let text = painted(&frame(cx)).join(" ");
    assert!(
        text.contains("finish setting the folder aside for cleanup"),
        "{text}"
    );
    assert!(
        text.contains("an item it checked no longer matches"),
        "{text}"
    );
    assert!(!text.contains("/old/"), "{text}");
    let relative = "Permission denied for build/tmp. Check ownership and folder permissions.";
    assert_eq!(super::trash_reason(relative), relative);
    // A directory name can end in a space, putting a slash right after the old prefix.
    let ambiguous = "Couldn’t remove identity mismatch at /output: Directory not empty";
    assert_eq!(super::trash_reason(ambiguous), ambiguous);
}

/// A Retry refusal can repeat the folder path in its message. Once the notice resolves or the host
/// disconnects, even that copy must disappear from the bell while the failure stays visible (R-20W3N).
#[gpui::test]
fn a_retry_refusal_cannot_keep_a_stale_path_in_the_bell(cx: &mut TestAppContext) {
    for resolve in [false, true] {
        let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, true, false)]);
        open_panel(cx);
        test_support::click(cx, "rail-notice-retry-1");
        assert!(node(&frame(cx), "prompt-confirm").is_some());
        test_support::click(cx, "prompt-confirm");
        let commands = fake.commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].path, "/api/checkout-trash/delete");
        let path = "/work/.farhelm-trash/.rm:c1";
        let message = format!("Trash lists it at {path}.");
        fake.reply(
            commands[0].id,
            200,
            Some(json!({ "removed": [], "issues": [{"id": "c1", "path": path, "message": message}] })),
        );
        test_support::settle(cx);
        answer_trash(&mut fake, cx, true);
        open_panel(cx);
        assert!(painted(&frame(cx)).join(" ").contains("Trash lists it at"));
        if resolve {
            let resolved = notices(&[notice(1, 2, "c1", 10, true, true)]);
            fake.push(CollectionChanges {
                collection: Collection::Notices,
                meta: resolved.meta,
                upsert: resolved.entries,
                remove: Vec::new(),
            });
        } else {
            let mut disconnected = remote();
            disconnected.state = crate::hosts::tests::connecting(1, None);
            push_hosts(&mut fake, &[local(), disconnected]);
        }
        test_support::settle(cx);
        let text = painted(&frame(cx)).join(" ");
        assert!(text.contains("Permission denied"), "{text}");
        assert!(
            !text.contains(".rm:c1") && !text.contains("Trash lists it at"),
            "{text}"
        );
    }
}

/// A listing alone doesn't make a path current for a notice. Even with c1 listed
/// on host 2, omit both the row and its button for a resolved notice, a matching
/// ID on another host, or a different checkout on the same host.
#[gpui::test]
fn only_an_unresolved_notice_for_the_listed_checkout_shows_a_path(cx: &mut TestAppContext) {
    for held in [
        notice(1, 2, "c1", 10, true, true),
        notice(1, 1, "c1", 10, false, false),
        notice(1, 2, "c2", 10, false, false),
    ] {
        let (_fake, cx) = open(cx, &[held]);
        open_panel(cx);
        let nodes = frame(cx);
        assert!(node(&nodes, "rail-notice-1").is_some());
        assert!(node(&nodes, "rail-notice-1-copy-path").is_none());
        assert!(node(&nodes, "rail-notice-1-path").is_none());
    }
}

/// A disabled retry can mean the attempt is already running, another operation
/// has to finish, or the host couldn't be checked. Its help must tell these
/// apart so a user doesn't try to fix a connection that's working.
#[test]
fn retry_help_explains_each_trash_guard() {
    use crate::trash::listing::{RetryState, Target};

    let target = Target {
        host: 2,
        incarnation: 1,
        ids: vec!["c1".into()],
    };
    for (state, reason) in [
        (RetryState::Ready(target), "asks to confirm"),
        (RetryState::Retrying, "Retrying cleanup for this checkout"),
        (RetryState::Checking, "checking Trash"),
        (RetryState::Disconnected, "isn’t connected"),
        (RetryState::ReadFailed, "couldn’t check Trash. Open Trash"),
        (
            RetryState::HostNeedsUpdate,
            "Update Farhelm on this host to retry from here. Open Trash",
        ),
        (RetryState::TooManyCheckouts, "too many entries in Trash"),
        (RetryState::Unavailable, "no longer lists this checkout"),
        (RetryState::BusyOtherCleanup, "Another Trash cleanup"),
        (RetryState::HostBusy, "Another operation on this host"),
    ] {
        let help = super::retry_help(&state);
        assert!(help.contains(reason), "expected {reason:?} in {help:?}");
    }
}

/// R-8P5AM: Retry now asks the Trash row's question, then makes one attempt through the existing checks. It is
/// unavailable without a current connected listing showing that checkout stuck, or while a guarded operation blocks it. A Retry
/// that went out past those guards could act on a checkout the host no longer has. It also permanently deletes what is
/// left of the checkout, so it asks what a Trash row's Retry asks (R-KJ5VF). Specified: with `build-box`'s listing
/// showing `c1` stuck, Retry now closes the panel, opens the question on Cancel and sends nothing; Cancel sends nothing
/// and returns focus where it was. Confirming a second one sends one trash delete of `["c1"]` on host 2's connection.
/// While the delete is in flight, keep the failure visible beside progress so it can't be mistaken for a
/// fresh refusal. Acceptance alone keeps progress up until the host lists `c1` without a failure or removal.
#[gpui::test]
fn retry_now_follows_the_trashs_guards(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    // macOS's click rule, under which the bell takes no focus of its own.
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let before = focused_id(cx);
    open_panel(cx);
    let retry = "rail-notice-retry-1";
    assert_eq!(retry, format!("{RETRY_ID_PREFIX}1"));
    assert!(!disabled(cx, retry), "the listing shows c1 stuck");
    test_support::click(cx, retry);
    assert!(node(&frame(cx), PANEL_ID).is_none(), "the panel closed");
    assert_eq!(
        test_support::label(cx, "trash-confirm-entry").as_deref(),
        Some("Permanently delete c1-20261113T174055Z on build-box?")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::keys(cx, "enter");
    assert!(!any_open(cx), "Cancel closed the question");
    assert_eq!(focused_id(cx), before);
    // Only the closed panel's read mark went out.
    assert_eq!(
        marks(&mut fake, cx, 200),
        [json!({ "action": "read", "ids": [1] })]
    );

    open_panel(cx);
    test_support::click(cx, retry);
    test_support::click(cx, "prompt-confirm");
    let deletes: Vec<_> = fake
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/checkout-trash/delete")
        .collect();
    assert_eq!(deletes.len(), 1, "{deletes:?}");
    assert_eq!(
        deletes[0].body.clone().unwrap_or_default(),
        json!({ "host": 2, "expected_incarnation": 1, "ids": ["c1"] })
    );
    test_support::settle(cx);
    assert!(!any_open(cx), "confirming closed the question");
    open_panel(cx);
    assert!(
        disabled(cx, retry),
        "unavailable while the delete is in flight"
    );
    assert!(!disabled(cx, "rail-notice-open-trash-1"));
    assert_eq!(
        test_support::label(cx, "rail-notice-1-progress").as_deref(),
        Some("Retrying…")
    );
    assert_eq!(
        test_support::label(cx, retry).as_deref(),
        Some("Retrying cleanup of c1-20261113T174055Z")
    );
    let text = painted(&frame(cx)).join(" ");
    assert!(text.contains("Permission denied"), "{text}");
    assert_eq!(text.matches("Retrying…").count(), 2, "{text}");
    assert!(!text.contains("You can also retry now"), "{text}");
    let center = test_support::center(cx, retry);
    cx.simulate_mouse_move(center, None, Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    let help = cx
        .update(|window, cx| crate::layers::shown_tooltip(window, cx))
        .unwrap();
    assert_eq!(help.text.as_ref(), "Retrying cleanup for this checkout.");
    fake.reply(
        deletes[0].id,
        200,
        Some(json!({ "removed": ["c1"], "issues": [] })),
    );
    test_support::settle(cx);
    assert_eq!(
        test_support::label(cx, "rail-notice-1-progress").as_deref(),
        Some("Retrying…")
    );
    answer_trash(&mut fake, cx, false);
    assert!(disabled(cx, retry), "the listing no longer shows c1 stuck");
    assert_eq!(test_support::label(cx, "rail-notice-1-progress"), None);
    assert_eq!(test_support::label(cx, retry).as_deref(), Some("Retry now"));
}

/// R-2805S: the question Retry now asks goes with the checkout it names, as the Trash dialog's does. Left up, it could
/// only answer with a refusal. Specified: with the question open, `build-box` being read again changes nothing, and its
/// new listing without `c1` closes the question. No delete goes out.
#[gpui::test]
fn retry_nows_question_closes_once_its_checkout_is_unlisted(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    open_panel(cx);
    test_support::click(cx, "rail-notice-retry-1");
    assert!(node(&frame(cx), "prompt-confirm").is_some(), "the premise");
    push_hosts(&mut fake, &[local(), epoch(remote(), 1)]);
    test_support::settle(cx);
    assert!(any_open(cx), "a read under way proves nothing gone");
    let mut lists = 0;
    for command in fake.commands() {
        assert_ne!(command.path, "/api/checkout-trash/delete");
        let list = command.path == "/api/checkout-trash/list";
        lists += usize::from(list);
        let reply = list.then(|| crate::trash::tests::listing(&[], false));
        fake.reply(command.id, 200, reply);
    }
    assert_eq!(lists, 1, "the epoch made the button read build-box again");
    test_support::settle(cx);
    assert!(!any_open(cx));
}

/// R-2805S's other way to lose the subject: the host leaves the list. Specified: with the question open, dropping
/// `build-box` closes it, and no delete goes out.
#[gpui::test]
fn retry_nows_question_closes_once_its_host_is_gone(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    open_panel(cx);
    test_support::click(cx, "rail-notice-retry-1");
    assert!(node(&frame(cx), "prompt-confirm").is_some(), "the premise");
    crate::trash::dialog::tests::drop_host(&mut fake, &[local()], 2);
    test_support::settle(cx);
    assert!(!any_open(cx));
    let deleting = |path: &str| path == "/api/checkout-trash/delete";
    assert!(
        !fake
            .commands()
            .iter()
            .any(|command| deleting(&command.path))
    );
}

/// R-J7ZH8: "**Open Trash** opens the existing Trash dialog, even while host management is visible or sessions are
/// marked; closing it returns focus as R-DK175 says (the rail bell if it held focus)." Both click rules run because
/// only Linux's has the click that opens the panel focus the bell. Specified: with the Hosts panel shown, Open Trash
/// closes the notices panel (sending its read mark) and opens the Trash dialog with focus on its footer Close; Escape
/// closes the dialog with focus where it was before the click on the bell under macOS's click rule, and on the bell
/// under Linux's.
#[gpui::test]
fn open_trash_opens_the_dialog_and_closing_it_returns_focus_where_it_was(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    test_support::click(cx, "hosts-panel-toggle");
    assert!(
        node(&frame(cx), "hosts-panel").is_some(),
        "premise: host management shows"
    );
    for click_focuses in [false, true] {
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(click_focuses, cx));
        let expected = if click_focuses {
            Some(BELL_ID.to_string())
        } else {
            focused_id(cx)
        };
        open_panel(cx);
        let open_trash = "rail-notice-open-trash-1";
        assert_eq!(open_trash, format!("{OPEN_TRASH_ID_PREFIX}1"));
        test_support::click(cx, open_trash);
        assert!(
            node(&frame(cx), PANEL_ID).is_none(),
            "the notices panel closed"
        );
        assert!(
            node(&frame(cx), "checkout-trash-dialog").is_some(),
            "the Trash dialog opened"
        );
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("trash-close"),
            "on its footer Close"
        );
        assert_eq!(
            marks(&mut fake, cx, 200),
            [json!({ "action": "read", "ids": [1] })]
        );
        test_support::keys(cx, "escape");
        assert!(!any_open(cx), "Escape closed the Trash dialog");
        assert_eq!(focused_id(cx), expected, "click focuses: {click_focuses}");
    }
}

/// The old case's marking half ("rail Retry and Open Trash share the permanent guarded cleanup owner"): a marked
/// session puts the marked bar in the list heading's place, which hides the Trash button while the panel's actions
/// stay on screen. Both actions call into the button's owner, so neither may depend on the button being drawn, as the
/// archive cue does. Specified: with `a` marked and the Trash button not drawn, Open Trash opens the Trash dialog with
/// focus on its footer Close, and Escape closes it with focus where it was before the click on the bell (R-DK175, under
/// macOS's click rule); Retry now on the reopened panel is available and, once confirmed, sends one trash delete of
/// `["c1"]` on host 2's connection; `a` stays marked.
#[gpui::test]
fn open_trash_and_retry_work_while_marks_hide_the_trash_button(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_over(cx, &[session("a")], &[notice(1, 2, "c1", 10, false, false)]);
    // Under macOS's click rule no click leaves focus behind, so where focus lands after Escape is the dialog's doing.
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    let row = test_support::center(cx, "session-row-a");
    // Ctrl and Cmd both toggle a mark on every OS (`Gesture::from_modifiers`), so this Ctrl-click marks on a Mac too.
    let toggle = Modifiers {
        control: true,
        ..Modifiers::default()
    };
    cx.simulate_click(row, toggle);
    test_support::settle(cx);
    let marked = || Some("1 marked".to_owned());
    assert_eq!(
        test_support::label(cx, "session-marked-count"),
        marked(),
        "the premise"
    );
    assert!(
        node(&frame(cx), crate::trash::BUTTON_ID).is_none(),
        "the premise: the bar hides the Trash button"
    );

    let before = focused_id(cx);
    open_panel(cx);
    test_support::click(cx, "rail-notice-open-trash-1");
    assert!(node(&frame(cx), "checkout-trash-dialog").is_some());
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));
    // Answer the dialog's measured reads (c1 still stuck) and the panel's read mark, so only Retry's delete follows.
    marks(&mut fake, cx, 200);
    test_support::keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed the Trash dialog");
    assert_eq!(focused_id(cx), before);

    open_panel(cx);
    let retry = "rail-notice-retry-1";
    assert!(!disabled(cx, retry), "the listing shows c1 stuck");
    test_support::click(cx, retry);
    test_support::click(cx, "prompt-confirm");
    let deletes: Vec<_> = fake
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/checkout-trash/delete")
        .filter_map(|command| command.body)
        .collect();
    let once = json!({ "host": 2, "expected_incarnation": 1, "ids": ["c1"] });
    assert_eq!(deletes, [once]);
    assert_eq!(test_support::label(cx, "session-marked-count"), marked());
}

/// The old case "rail close marks only shown notices and preserves independent focus": a press on another control
/// while the panel is open is both an outside press, which closes the panel and marks what it showed, and a press on
/// that control, which must still take effect. Specified: with the panel open over one unread notice, a click on Hosts
/// closes the panel, sends the read mark of `[1]`, and shows host management.
#[gpui::test]
fn a_press_on_hosts_closes_the_panel_marks_it_and_shows_host_management(cx: &mut TestAppContext) {
    let (mut fake, cx) = open(cx, &[notice(1, 2, "c1", 10, false, false)]);
    assert!(
        node(&frame(cx), "hosts-panel").is_none(),
        "premise: the session list shows"
    );
    open_panel(cx);
    test_support::click(cx, "hosts-panel-toggle");
    assert!(
        node(&frame(cx), PANEL_ID).is_none(),
        "the press closed the panel"
    );
    assert_eq!(
        marks(&mut fake, cx, 200),
        [json!({ "action": "read", "ids": [1] })]
    );
    assert!(
        node(&frame(cx), "hosts-panel").is_some(),
        "and showed host management"
    );
}

/// Why this matters: a notice need not offer an action, so in a short window the last ones could be reached only with
/// a pointer (R-W4PPP, R-A06TZ), also on a Mac, where plain Tab passes over the panel's buttons.
///
/// Specified, with Tab reaching every control and then only text fields: more announcements already dealt with, which
/// hold no button, than a short window fits. Tab from the opened panel reaches a region named "Notification list"; End
/// brings the oldest into view, and Page Up scrolls back from there.
#[gpui::test]
fn the_keyboard_scrolls_the_panels_entries(cx: &mut TestAppContext) {
    let held: Vec<Value> = (1..=20)
        .map(|id| {
            json!({
                "id": id, "host": null, "raised_at": id, "read": true, "resolved": true,
                "content": { "kind": "new_announcement" }
            })
        })
        .collect();
    let (_fake, cx) = open(cx, &held);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    for reach in [TabReach::EveryControl, TabReach::TextFieldsAndPopups] {
        cx.update(|_, cx| crate::focus::follow_tab_reach(Rc::new(move || reach), cx));
        open_panel(cx);
        test_support::entries_scroll_by_keyboard(cx, "rail-notices-entries");
        test_support::keys(cx, "escape");
        assert!(!any_open(cx));
    }
}
