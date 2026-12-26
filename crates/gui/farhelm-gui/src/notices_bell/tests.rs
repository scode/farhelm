//! Tests of a session row's notification bell and its list: what the bell says and how it looks, where the list opens
//! and what it shows, the read mark every close sends, Clear all, the docs-link rule, scrolling from the keyboard, and
//! the open list following its bell through what changes underneath it.
//!
//! The rules that are pure (the unread count, the bell's words and inks, the docs-link recogniser) are tested as
//! functions. Everything a user sees or the helm receives is tested in the real main view over the helm client's fake,
//! which hands the test every command the window sent and answers only when told; the session list's own fixtures build
//! the sessions. Controls are found by their element ids in GPUI's driver record of the frame, and links are checked
//! through GPUI's test platform, which records the address the app asked it to open, so nothing reaches a browser.

use std::cmp::Ordering;
use std::rc::Rc;
use std::time::Duration;

use farhelm_helm_client::Method;
use farhelm_helm_client::collections::decode_changes;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::SessionNotification;
use farhelm_proto::ui_channel::{
    Availability, CollectionChanges, CollectionState, HostView, Preferences, SessionRow,
};
use gpui::{DriverNode, Modifiers, Role, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::{
    CLEAR_ID, CLEAR_REFUSAL_ID, DOCS_LINK_PREFIX, LIST_ID, TextRun, bell_help, bell_hover_ink,
    bell_icon, bell_ink, bell_label, is_unread, newest_first, notification_runs, unread,
};
use crate::assets::Icon;
use crate::focus::TabReach;
use crate::host_text::HostText;
use crate::host_text::tests::SPOOFING_CORPUS;
use crate::hosts::tests::{connected, host, hosts};
use crate::local_time;
use crate::session_list::COUNT_ID;
use crate::session_list::menu_tests::{self, drawn, ended, label_of};
use crate::session_list::row_tests::texts_within;
use crate::session_list::tests::{
    Fixture, TEST_NOW, change, listing, listing_meta, open_main, painted, preferences,
    preferences_state, row_order, selected, session,
};
use crate::test_support::{self, any_open, focused_id, frame};
use crate::theme;

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The bell of row `a`, the row every window test gives notifications.
const BELL_A: &str = "session-bell-a";

/// One notification in the helm's wire form: sequence number `seq`, recorded `ago` seconds before the test clock's
/// start, saying `text`.
fn note(seq: u64, ago: i64, text: &str) -> Value {
    json!({ "seq": seq, "at": TEST_NOW - ago, "text": text })
}

/// [`note`], resolved.
fn resolved(seq: u64, ago: i64, text: &str) -> Value {
    json!({ "seq": seq, "at": TEST_NOW - ago, "text": text, "resolved": true })
}

/// Session `a` with `notifications` (a JSON array) under the helm's read mark `read_through`.
fn belled(notifications: Value, read_through: u64) -> Fixture {
    session("a").notifications(notifications, read_through)
}

/// A window with `a` above a plain `b`, and `b` open (the visit history names it), so a click that opened `a` would
/// show as a change of selection.
fn snapshot(a: Fixture) -> Vec<CollectionState> {
    vec![
        listing(&["a", "b"], &[a, session("b")]),
        preferences(&["b"], None),
    ]
}

/// Push `a` as the helm would after a change to it, in the same order beside `b`.
fn push_a(fake: &mut FakeHelm, a: Fixture) {
    fake.push(change(listing_meta(&["a", "b"], 2, false), &[a], &[]));
}

/// The node drawn under `id`, if any.
fn node<'a>(nodes: &'a [DriverNode], id: &str) -> Option<&'a DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
}

/// Every command the window sent since the last call that is about notifications, as (envelope id, path, body). The
/// others (opening a session sends its own, the remembered selection and the seen mark) are answered with an empty
/// success and dropped, so they neither pile up nor hide a notification command.
fn notification_commands(fake: &mut FakeHelm) -> Vec<(u64, String, Value)> {
    let mut found = Vec::new();
    for command in fake.commands() {
        if command.path.contains("/notifications/") {
            found.push((command.id, command.path, command.body.unwrap_or_default()));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// A way the user closes the open list, as a step of a test.
type ClosePath = fn(&mut VisualTestContext);

/// The read mark through `through` on `a`, as (path, body).
fn read_mark(through: u64) -> (String, Value) {
    (
        "/api/sessions/a/notifications/read".into(),
        json!({ "through": through }),
    )
}

/// The notification commands sent since the last call, without their envelope ids, each answered with `status`.
fn answered(fake: &mut FakeHelm, cx: &mut VisualTestContext, status: u16) -> Vec<(String, Value)> {
    let sent = notification_commands(fake);
    for (id, _, _) in &sent {
        fake.reply(*id, status, None);
    }
    test_support::settle(cx);
    sent.into_iter()
        .map(|(_, path, body)| (path, body))
        .collect()
}

/// Open `a`'s list with a click on its bell, checking that it opened.
fn open_list(cx: &mut VisualTestContext) {
    test_support::click(cx, BELL_A);
    assert!(
        node(&frame(cx), LIST_ID).is_some(),
        "the click on the bell opened its list"
    );
}

/// The accessible name of `a`'s bell in a fresh frame, or `None` when no bell is drawn.
fn bell_name(cx: &mut VisualTestContext) -> Option<String> {
    test_support::label(cx, BELL_A)
}

/// Whether focus is inside the open list, the topmost layer that takes focus. That a list is open is not enough: focus
/// on the bell does not count as leaving its list, so the list stays open with focus outside it.
fn focus_in_list(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        crate::layers::top_container(window, cx)
            .is_some_and(|list| list.contains_focused(window, cx))
    })
}

/// A notification decoded from its wire form.
fn decoded(value: Value) -> SessionNotification {
    serde_json::from_value(value).unwrap()
}

// ---- What the bell says ----------------------------------------------------------------------------------------------

/// R-22CEA, R-CX011: the bell is "unmistakable when something is unread", and resolved entries "count as read even if
/// the user has never opened them". Counting a resolved entry would keep a bell loud for a problem that went away.
/// Specified: an entry is unread when it is unresolved and above the read mark; at the mark or below, or resolved above
/// it, it is read; a row's count is its unread entries.
#[test]
fn only_unresolved_entries_above_the_read_mark_are_unread() {
    assert!(is_unread(&decoded(note(5, 0, "x")), 4));
    assert!(!is_unread(&decoded(note(4, 0, "x")), 4));
    assert!(!is_unread(&decoded(resolved(9, 0, "x")), 4));
    let mut entry = session("a")
        .notifications(
            json!([
                note(6, 0, "x"),
                resolved(5, 0, "y"),
                note(4, 0, "z"),
                note(3, 0, "w")
            ]),
            3,
        )
        .entry();
    let row: SessionRow = serde_json::from_value(entry.value.take()).unwrap();
    assert_eq!(unread(&row), 2);
}

/// R-22CEA: the bell's "accessible name says how many are unread", since a screen reader cannot hear the red, and the
/// session's title is a host value, which must reach the accessible name escaped. Specified: the name is
/// "Notifications for <title>: N unread", or "none unread", with a hidden character in the title escaped; the hover
/// help gives the same count, then what a click does.
#[test]
fn the_bells_name_and_help_count_the_unread_and_escape_the_title() {
    let title = HostText::from_host("build\u{200B} \u{202E}lanif");
    let name = bell_label(&title, 2);
    assert_eq!(
        name,
        "Notifications for build<U+200B> <U+202E>lanif: 2 unread"
    );
    assert!(!name.contains('\u{202E}') && !name.contains('\u{200B}'));
    assert_eq!(
        bell_label(&HostText::from_host("plain"), 0),
        "Notifications for plain: none unread"
    );
    assert_eq!(bell_help(1), "Notifications (1 unread). Click to view.");
    assert_eq!(bell_help(0), "Notifications (none unread). Click to view.");
}

/// The bell's look carries the same news as its name: the old sheet drew an unread bell filled and in the strong red
/// (filled so it stays obvious without the red), a read one grey, an open one in the primary ink, and every bell on
/// the selected row in the inverse ink, red or not. Specified, in the dark palette: loud is the filled drawing in
/// `--danger-strong`; quiet is the outline in `--fg-2`, `--fg-0` under the pointer or while open; on the selected row
/// both are `--on-fill` and the pointer changes nothing; a loud bell does not brighten under the pointer either.
#[test]
fn the_bells_ink_and_drawing_follow_unread_selection_and_open() {
    let palette = &theme::DARK;
    assert_eq!(bell_icon(true), Icon::BellFilled);
    assert_eq!(bell_icon(false), Icon::Bell);
    assert_eq!(bell_ink(palette, true, false, false), palette.danger_strong);
    assert_eq!(bell_ink(palette, true, false, true), palette.danger_strong);
    assert_eq!(bell_ink(palette, false, false, false), palette.fg_2);
    assert_eq!(bell_ink(palette, false, false, true), palette.fg_0);
    assert_eq!(bell_ink(palette, true, true, false), palette.on_fill);
    assert_eq!(bell_ink(palette, false, true, true), palette.on_fill);
    assert_eq!(bell_hover_ink(palette, false, false), Some(palette.fg_0));
    assert_eq!(bell_hover_ink(palette, true, false), None);
    assert_eq!(bell_hover_ink(palette, false, true), None);
}

/// A fixed label hides the clipboard bytes. A peer cannot use it to
/// supply shell syntax, ambiguous targets or more IDs than a warning
/// can name. Legacy prose alone never enables Copy.
#[test]
fn copy_requires_valid_explicit_ids() {
    let mut warning = decoded(note(3, 10, "Lost abc-123"));
    assert_eq!(super::copy_details(&warning), None);
    for id in ["$(id)", ";reboot", "`id`", "abc def", "-opt", "å", ""] {
        warning.dropped_conversation_id = Some(id.into());
        assert_eq!(super::copy_details(&warning), None, "{id:?}");
    }
    let valid = "A".repeat(64);
    warning.dropped_conversation_id = Some("abc-123".into());
    warning.podman_container_ids = vec![valid.clone()];
    assert_eq!(super::copy_details(&warning), None);
    warning.dropped_conversation_id = None;
    assert_eq!(
        super::copy_details(&warning),
        Some((
            "Copy container ID",
            "Copy the full container ID to the clipboard",
            valid.clone()
        ))
    );
    for ids in [
        vec!["abc".into()],
        vec![valid.clone(), "g".repeat(64)],
        vec![valid; 5],
    ] {
        warning.podman_container_ids = ids;
        assert_eq!(super::copy_details(&warning), None);
    }
}

/// Restart with closes the list, so keyboard users need to copy the
/// conversation first. Both buttons must leave focus where it was,
/// announce the click, and count the write so a pending copy can yield.
#[gpui::test]
fn keyboard_copy_keeps_the_list_open_and_confirms_the_last_click(cx: &mut TestAppContext) {
    let mut conversation = note(9, 10, "Lost abc-123_X");
    conversation["dropped_conversation_id"] = json!("abc-123_X");
    let (a, b) = ("a".repeat(64), "b".repeat(64));
    let mut containers = note(7, 20, &format!("Failed to stop db ({a}), web ({b})"));
    containers["podman_container_ids"] = json!([a, b]);
    let (mut fake, cx) = open_main(cx, snapshot(belled(json!([conversation, containers]), 0)));
    cx.update(|_, cx| crate::focus::follow_tab_reach(Rc::new(|| TabReach::EveryControl), cx));
    open_list(cx);
    assert!(focus_in_list(cx));
    assert!(cx.read_from_clipboard().is_none());
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("notification-entries-stop"));
    for (seq, label, expected) in [
        (9, "Copy conversation ID", "abc-123_X".to_owned()),
        (7, "Copy container IDs", format!("{a} {b}")),
    ] {
        let button = format!("notification-copy-{seq}");
        test_support::keys(cx, "tab");
        assert_eq!(focused_id(cx).as_deref(), Some(button.as_str()));
        assert_eq!(test_support::label(cx, &button).as_deref(), Some(label));
        let before = cx.update(|_, cx| crate::components::clipboard_writes(cx));
        test_support::keys(cx, "enter");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some(expected)
        );
        assert_eq!(
            cx.update(|_, cx| crate::components::clipboard_writes(cx)),
            before + 1
        );
        assert!(drawn(cx, LIST_ID) && focus_in_list(cx));
        assert_eq!(focused_id(cx).as_deref(), Some(button.as_str()));
        assert_eq!(
            test_support::announced(cx, &format!("notification-copied-{seq}")),
            Some(("Copied".into(), gpui::accesskit::Live::Polite))
        );
        assert!(notification_commands(&mut fake).is_empty());
    }
    assert!(node(&frame(cx), "notification-copied-9").is_none());
    test_support::advance(cx, crate::components::CONFIRMATION);
    assert!(node(&frame(cx), "notification-copied-7").is_none());
    assert_eq!(focused_id(cx).as_deref(), Some("notification-copy-7"));
}

/// The wheel can leave focus on a Copy button the user can no longer see. Enter and Space then bring it back
/// without overwriting the clipboard, advancing the write count or announcing success. The next press copies the ID.
#[gpui::test]
fn a_scrolled_out_copy_button_leaves_the_clipboard_alone(cx: &mut TestAppContext) {
    const COPY: &str = "notification-copy-10";
    let mut entries: Vec<_> = (1..10)
        .map(|seq| note(seq, 60, &"Some more words. ".repeat(12)))
        .collect();
    let mut conversation = note(10, 10, "Lost abc-123_X");
    conversation["dropped_conversation_id"] = json!("abc-123_X");
    entries.push(conversation);
    let (_fake, cx) = open_main(cx, snapshot(belled(json!(entries), 0)));
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    cx.update(|_, cx| crate::focus::follow_tab_reach(Rc::new(|| TabReach::EveryControl), cx));
    open_list(cx);
    test_support::keys(cx, "tab tab");
    assert_eq!(focused_id(cx).as_deref(), Some(COPY));
    assert!(!node(&frame(cx), COPY).unwrap().visible_bounds.is_empty());
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("keep".into()));
    let clipboard =
        |cx: &mut VisualTestContext| cx.read_from_clipboard().and_then(|item| item.text());
    let writes =
        |cx: &mut VisualTestContext| cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let before = writes(cx);
    assert_eq!(clipboard(cx).as_deref(), Some("keep"));

    for key in ["enter", "space"] {
        let position = node(&frame(cx), "notification-entries")
            .unwrap()
            .bounds
            .center();
        cx.simulate_mouse_move(position, None, Modifiers::none());
        cx.simulate_event(gpui::ScrollEvent {
            position,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-5000.))),
            ..Default::default()
        });
        test_support::settle(cx);
        let hidden = frame(cx);
        let copy = node(&hidden, COPY).unwrap();
        assert!(
            copy.flags.focused,
            "the wheel left Copy focused before {key}"
        );
        assert!(
            copy.visible_bounds.is_empty(),
            "Copy still visible before {key}: {:?}",
            copy.visible_bounds
        );

        test_support::keys(cx, key);
        assert_eq!(clipboard(cx).as_deref(), Some("keep"), "{key}");
        assert_eq!(writes(cx), before, "{key}");
        let revealed = frame(cx);
        assert!(node(&revealed, "notification-copied-10").is_none());
        let copy = node(&revealed, COPY).unwrap();
        assert!(copy.flags.focused);
        assert_eq!(copy.visible_bounds, copy.bounds, "{key}");
    }
    test_support::keys(cx, "space");
    assert_eq!(clipboard(cx).as_deref(), Some("abc-123_X"));
    assert_eq!(writes(cx), before + 1);
    assert!(node(&frame(cx), "notification-copied-10").is_some());
}

/// Why this matters: the list lets Tab through and closes once focus has left it (R-6Z885), so a screen reader may
/// leave it as Tab does; bringing focus back, as an open dialog does, would trap a user the list means to let go.
///
/// Specified: with the list open, a focus request for a control on the page closes the list and focus stays there.
#[gpui::test]
fn a_focus_request_for_the_page_closes_the_list(cx: &mut TestAppContext) {
    let (_fake, cx) = open_main(cx, snapshot(belled(json!([note(1, 60, "one")]), 1)));
    test_support::keys(cx, "tab");
    let page = test_support::focused_handle(cx);
    open_list(cx);
    assert!(focus_in_list(cx), "the premise: focus is in the list");
    test_support::request_focus(cx, &page);
    assert!(!any_open(cx), "leaving the list closed it");
    assert!(test_support::focused(cx, &page));
}

/// R-ACM8Z: "The session notification list is newest first". The helm sends them so, but the list must not depend on
/// arrival order. Specified: entries come back by sequence number, highest first.
#[test]
fn the_list_is_newest_first_whatever_order_arrives() {
    let entries: Vec<SessionNotification> = [note(2, 0, "b"), note(9, 0, "c"), note(5, 0, "a")]
        .into_iter()
        .map(decoded)
        .collect();
    let order: Vec<u64> = newest_first(&entries)
        .iter()
        .map(|entry| entry.seq)
        .collect();
    assert_eq!(order, [9, 5, 2]);
}

// ---- The docs-link rule ----------------------------------------------------------------------------------------------

/// R-92FCZ: in notification text, a link to a page of Farhelm's docs is cut out as a link, ending at
/// whitespace and without trailing sentence punctuation; the text around it stays plain. A notice can end with the docs
/// page to read, and a user who cannot click it has to copy an address out of a small list. Ported from the old app's
/// test of the same name.
#[test]
fn a_docs_link_in_notification_text_is_cut_out() {
    use TextRun::{DocsLink, Plain};
    assert_eq!(
        notification_runs("See https://farhelm.io/docs/using/session-list/"),
        vec![
            Plain("See "),
            DocsLink("https://farhelm.io/docs/using/session-list/")
        ]
    );
    assert_eq!(
        notification_runs(
            "Read https://farhelm.io/docs/a/#b. Then https://farhelm.io/docs/c..d/?e=1&f=2), done"
        ),
        vec![
            Plain("Read "),
            DocsLink("https://farhelm.io/docs/a/#b"),
            Plain(". Then "),
            DocsLink("https://farhelm.io/docs/c..d/?e=1&f=2"),
            Plain("), done"),
        ]
    );
    assert_eq!(
        notification_runs(DOCS_LINK_PREFIX),
        vec![DocsLink(DOCS_LINK_PREFIX)]
    );
}

/// R-92FCZ: "any other address stays plain text", because "a host's supervisor must not be able to put a link to
/// anywhere it likes in front of the user". Notification text comes from a host, which the app does not trust, so a
/// clickable link must never lead anywhere but Farhelm's docs, and an odd-looking one costs only its clickability.
/// Specified: another site, another part of farhelm.io, plain http, look-alike hosts (`farhelm.io.evil`,
/// `farhelm.io.example.com`) and paths (`/docsx`), an address whose remainder holds a quote, angle bracket, backslash,
/// percent sign, `@` or invisible character, and a path with a `.` or `..` segment, literal or percent-encoded, all
/// stay plain text, whole; text without any link, empty text included, is one plain run; a refused candidate does not
/// hide a good link after it; and every link recognised spells exactly as host text's escaping would draw it, so the
/// link's unescaped words cannot show anything the escaping would have exposed.
#[test]
fn nothing_but_a_plain_docs_link_is_ever_a_link() {
    use TextRun::{DocsLink, Plain};
    for text in [
        "Go to https://example.com/docs/x now",
        "https://farhelm.io/blog/x",
        "http://farhelm.io/docs/x",
        "https://farhelm.io.evil/docs/x",
        "https://farhelm.io.example.com/docs/x",
        "https://farhelm.io/docsx",
        "https://farhelm.io/docs",
        "https://farhelm.io/docs/x\"y",
        "https://farhelm.io/docs/<b>",
        "https://farhelm.io/docs/x\\..\\y",
        "https://farhelm.io/docs/x\u{202E}y",
        "https://farhelm.io/docs/x\u{200B}y",
        "https://farhelm.io/docs/@evil.example",
        "https://farhelm.io/docs/../api/feedback",
        "https://farhelm.io/docs/a/./b",
        "https://farhelm.io/docs/%2e%2e/api/feedback",
        "https://farhelm.io/docs/.%2E/api/feedback",
        "",
    ] {
        assert_eq!(notification_runs(text), vec![Plain(text)], "{text:?}");
    }
    // Trailing dots are sentence punctuation and are trimmed before the check, so a trailing `..` leaves a link that
    // stays in the docs.
    assert_eq!(
        notification_runs("https://farhelm.io/docs/a/.."),
        vec![DocsLink("https://farhelm.io/docs/a/"), Plain("..")]
    );
    assert_eq!(
        notification_runs("https://farhelm.io/docs/<x> https://farhelm.io/docs/ok"),
        vec![
            Plain("https://farhelm.io/docs/<x> "),
            DocsLink("https://farhelm.io/docs/ok"),
        ]
    );
    // Supported URL punctuation must stay in a clickable link and must be unchanged by display escaping.
    let url = "https://farhelm.io/docs/a-b_c~d/e.f?g=h&i+j#k";
    assert_eq!(notification_runs(url), vec![DocsLink(url)]);
    assert_eq!(farhelm_proto::text::escaped(url), url);
}

// ---- The bell on the row ---------------------------------------------------------------------------------------------

/// R-ZD3HY: "A session row with notifications shows a bell; a row without notifications shows none", placed after the
/// agent marks and before the last activity time, grey once everything is read. A bell on every row, or one that pushed
/// the age out of its column, would be noise. Specified: `a`, with two unread, has a button named "Notifications for a:
/// 2 unread" whose hover help gives the count, wholly between its agent track and its age and on the age's line; `b`,
/// with none, has no bell; once the helm pushes a read mark past both, the name says none unread.
#[gpui::test]
fn only_a_row_with_notifications_draws_a_bell_before_its_age(cx: &mut TestAppContext) {
    let notes = json!([note(2, 60, "newer problem"), note(1, 600, "older problem")]);
    let (mut fake, cx) = open_main(cx, snapshot(belled(notes.clone(), 0)));
    test_support::settle(cx);
    let nodes = frame(cx);
    let bell = node(&nodes, BELL_A).expect("a's bell is drawn");
    assert_eq!(bell.role, Some(Role::Button));
    assert_eq!(bell.label.as_deref(), Some("Notifications for a: 2 unread"));
    assert!(node(&nodes, "session-bell-b").is_none(), "b has no bell");
    assert_bell_before_age(&nodes);
    let at = test_support::center(cx, BELL_A);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
            .as_deref(),
        Some("Notifications (2 unread). Click to view.")
    );
    push_a(&mut fake, belled(notes, 2));
    test_support::settle(cx);
    assert_eq!(
        bell_name(cx).as_deref(),
        Some("Notifications for a: none unread")
    );
}

/// Assert that `a`'s bell is drawn wholly between its agent track and its age and centred on the age's line: the slot
/// the old row kept for it (`.session-bell-slot`), in either density.
fn assert_bell_before_age(nodes: &[DriverNode]) {
    let bell = node(nodes, BELL_A).expect("a's bell is drawn").bounds;
    let agent = node(nodes, "session-row-a-agent")
        .expect("a's agent track")
        .bounds;
    let age = node(nodes, "session-row-a-age").expect("a's age").bounds;
    assert!(bell.left() >= agent.right(), "after the agent marks");
    assert!(bell.right() <= age.left(), "before the age");
    assert!(
        (bell.center().y - age.center().y).abs() <= px(2.),
        "on the age's line"
    );
}

/// The old bell case checked the bell's place in both densities. A compact row drops its last line (R-VPZTC), and the
/// bell must stay on the one line left, in the age's slot, rather than go with the hidden line or push the age out.
/// Specified: with the helm-wide compact preference on, `a`'s row, active a minute ago, paints exactly its title and
/// its age (`a`, `1m`), as `session_list::compact_tests` pins for every compact row, and its bell is drawn between its
/// agent track and its age, on the age's line.
#[gpui::test]
fn a_compact_row_keeps_its_bell_before_its_age(cx: &mut TestAppContext) {
    let compact = preferences_state(Preferences {
        compact: Some(true),
        visit_history: vec!["b".into()],
        welcome_seen: Some(true),
        ..Preferences::default()
    });
    let a = belled(json!([note(1, 60, "one")]), 0)
        .activity(TEST_NOW - 60)
        .seen(Some(TEST_NOW - 60));
    let (_fake, cx) = open_main(cx, vec![listing(&["a", "b"], &[a, session("b")]), compact]);
    test_support::settle(cx);
    let nodes = frame(cx);
    let texts: Vec<String> = texts_within(&nodes, "session-item-a")
        .into_iter()
        .map(|text| text.text.to_string())
        .collect();
    assert_eq!(texts, ["a", "1m"], "the premise: a's row is compact");
    assert_bell_before_age(&nodes);
}

// ---- Opening the list ------------------------------------------------------------------------------------------------

/// R-0CABA: clicking the bell "opens the session's notifications in a list in the style of the row's actions menu,
/// never clipped by the sidebar, and does not open the session". Opening the session on a bell click would yank the
/// user away from the session they were in. Specified: with `b` open, a click on `a`'s bell opens the list, named
/// "Notifications for a" and headed "Notifications", beside the bell (its left edge past the bell's right) and reaching
/// past the row's right edge, which is the sidebar's; `b` stays open and nothing is sent; focus is in the list but not
/// on Clear all; Escape closes it with focus back where it was before the click under the macOS click rule (R-DK175:
/// the click never focused the bell). Under Linux's rule the click focuses the bell and Escape returns there, and Enter
/// on the bell opens it again, still without opening `a`.
#[gpui::test]
fn the_bell_opens_its_list_beside_it_without_opening_the_session(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(belled(json!([note(1, 60, "one")]), 1)));
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
    cx.simulate_resize(size(px(1200.), px(700.)));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"), "premise: b is open");
    notification_commands(&mut fake);
    let before = focused_id(cx);
    open_list(cx);
    let nodes = frame(cx);
    let list = node(&nodes, LIST_ID).expect("the list is drawn");
    assert_eq!(list.label.as_deref(), Some("Notifications for a"));
    assert!(painted(&nodes).contains(&"Notifications".to_owned()));
    let bell = node(&nodes, BELL_A).unwrap().bounds;
    let row = node(&nodes, "session-item-a").expect("a's row").bounds;
    assert!(list.bounds.left() > bell.right(), "beside the bell");
    assert!(
        list.bounds.right() > row.right(),
        "past the sidebar, not clipped by it"
    );
    assert_eq!(
        selected(cx).as_deref(),
        Some("b"),
        "the click opened nothing"
    );
    assert!(notification_commands(&mut fake).is_empty());
    let focused = focused_id(cx);
    assert!(focus_in_list(cx), "focus is in the list");
    assert_ne!(
        focused.as_deref(),
        Some(CLEAR_ID),
        "a stray Enter clears nothing"
    );
    test_support::keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed the list");
    assert_eq!(
        focused_id(cx),
        before,
        "back where focus was before the click"
    );

    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    open_list(cx);
    test_support::keys(cx, "escape");
    assert!(!any_open(cx));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some(BELL_A),
        "under Linux's rule the click focused the bell"
    );
    test_support::keys(cx, "enter");
    assert!(
        node(&frame(cx), LIST_ID).is_some(),
        "Enter on the bell opened it"
    );
    assert_eq!(selected(cx).as_deref(), Some("b"));
}

/// R-ACM8Z: "The session notification list is newest first, shows each entry's age with full time available, and sets
/// apart entries new since it was last opened", the full time "the same way the row's activity age has it"; and
/// resolved entries "stay visible, greyed and marked "Resolved"" (R-CX011), never new. Specified: under a read mark of
/// 4, with entries 4 (an hour ago), 5 (two minutes ago, unresolved) and 6 (resolved), the list draws 6, 5, 4 top to
/// bottom; the word New appears once and Resolved once; entry 5's age reads "2m ago", and its name and hover help are
/// "Sent" with its full stamp in the viewer's local time (two hours east of UTC here, which moves it into the next
/// day), not in the row's words, which speak of the session's activity; the bell counts one unread, the resolved entry
/// not among them.
#[gpui::test]
fn entries_are_newest_first_with_new_ones_set_apart_and_resolved_greyed(cx: &mut TestAppContext) {
    let notes = json!([
        note(4, 3_600, "already seen"),
        note(5, 120, "just happened"),
        resolved(6, 60, "went away"),
    ]);
    let (_fake, cx) = open_main(cx, snapshot(belled(notes, 4)));
    test_support::settle(cx);
    assert_eq!(
        bell_name(cx).as_deref(),
        Some("Notifications for a: 1 unread")
    );
    cx.update(|_, cx| local_time::pin(2 * 3_600, cx));
    open_list(cx);
    let nodes = frame(cx);
    let top = |seq: u64| {
        node(&nodes, &format!("notification-entry-{seq}"))
            .unwrap_or_else(|| panic!("entry {seq} is drawn"))
            .bounds
            .top()
    };
    assert!(top(6) < top(5) && top(5) < top(4), "newest first");
    let texts = painted(&nodes);
    assert_eq!(texts.iter().filter(|text| *text == "New").count(), 1);
    assert_eq!(texts.iter().filter(|text| *text == "Resolved").count(), 1);
    let age = node(&nodes, "notification-age-5").expect("entry 5's age");
    assert!(texts.contains(&"2m ago".to_owned()), "{texts:?}");
    assert_eq!(age.label.as_deref(), Some("Sent 2025-07-02 01:57:58"));
    let at = test_support::center(cx, "notification-age-5");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
            .as_deref(),
        Some("Sent 2025-07-02 01:57:58"),
        "the hover help says the same"
    );
}

/// R-BHA03: notification text is written by a host's supervisor, so it is drawn escaped,
/// like every host value, and a look-alike docs address is no link. Specified: each spoofing string in an entry's text
/// paints as its escaped form, with no link drawn; `https://farhelm.io.evil/docs/x` paints as plain text with no link.
#[gpui::test]
fn entry_text_is_host_text_and_a_look_alike_is_no_link(cx: &mut TestAppContext) {
    let mut notes: Vec<Value> = SPOOFING_CORPUS
        .iter()
        .enumerate()
        .map(|(at, (raw, _))| note(at as u64 + 1, 60, raw))
        .collect();
    notes.push(note(100, 60, "https://farhelm.io.evil/docs/x"));
    let (_fake, cx) = open_main(cx, snapshot(belled(Value::Array(notes), 1_000)));
    test_support::settle(cx);
    open_list(cx);
    let nodes = frame(cx);
    let texts = painted(&nodes);
    for (raw, shown) in SPOOFING_CORPUS {
        assert!(
            texts.iter().any(|text| text == shown),
            "{raw:?} paints as {shown:?}"
        );
    }
    assert!(
        texts
            .iter()
            .any(|text| text == "https://farhelm.io.evil/docs/x")
    );
    assert!(
        nodes.iter().all(|node| node.role != Some(Role::Link)),
        "no link is drawn"
    );
}

/// R-92FCZ: a link to a page of Farhelm's docs "is clickable and opens the way the app's other external links do; any
/// other address stays plain text". Specified: in "Not <foreign> but see <docs>", exactly one link is drawn, named by
/// the docs address; the foreign address is painted as plain text; a click on the link asks the app's opener for
/// exactly the docs address and leaves the list open.
#[gpui::test]
fn only_a_docs_link_is_clickable_and_it_opens_through_the_apps_opener(cx: &mut TestAppContext) {
    let docs = "https://farhelm.io/docs/using/session-list/";
    let foreign = "https://example.com/docs/using/session-list/";
    let text = format!("Not {foreign} but see {docs}");
    let (_fake, cx) = open_main(cx, snapshot(belled(json!([note(1, 60, &text)]), 0)));
    test_support::settle(cx);
    open_list(cx);
    let nodes = frame(cx);
    let links: Vec<&DriverNode> = nodes
        .iter()
        .filter(|node| node.role == Some(Role::Link))
        .collect();
    assert_eq!(links.len(), 1, "one link");
    assert_eq!(links[0].label.as_deref(), Some(docs));
    assert!(
        painted(&nodes)
            .iter()
            .any(|painted| painted.contains(foreign)),
        "the foreign address is plain text"
    );
    test_support::click(cx, "notification-link-1-1");
    assert_eq!(cx.opened_url().as_deref(), Some(docs));
    assert!(any_open(cx), "the list stays open");
}

// ---- Closing marks what it showed read -------------------------------------------------------------------------------

/// R-0NJM3: "Closing the session notification list (click away, Escape, clicking the bell) marks everything it showed
/// as read", and an overlay also closes when its row goes. A close path that forgot the mark would leave a bell loud
/// after the user read it. Specified: with entries 5 (unread) and 4 under a mark of 4, each of Escape, a second click
/// on the bell and a press elsewhere in the window closes the list and sends exactly one
/// `PUT /api/sessions/a/notifications/read` with `{"through": 5}` (the helm's answer is left without a push, so each
/// close sends again); and the row leaving the list while the list is open closes it and sends the same mark.
#[gpui::test]
fn every_close_path_marks_what_the_list_showed_read(cx: &mut TestAppContext) {
    let notes = json!([
        note(5, 120, "just happened"),
        note(4, 3_600, "already seen")
    ]);
    let (mut fake, cx) = open_main(cx, snapshot(belled(notes, 4)));
    cx.simulate_resize(size(px(1200.), px(700.)));
    test_support::settle(cx);
    notification_commands(&mut fake);
    let paths: [(&str, ClosePath); 3] = [
        ("Escape", |cx| test_support::keys(cx, "escape")),
        ("the bell again", |cx| test_support::click(cx, BELL_A)),
        ("a press elsewhere", |cx| {
            cx.simulate_click(point(px(1100.), px(650.)), Modifiers::none());
            test_support::check(cx);
        }),
    ];
    for (path, close) in paths {
        open_list(cx);
        assert!(
            notification_commands(&mut fake).is_empty(),
            "{path}: opening sends nothing"
        );
        close(cx);
        test_support::settle(cx);
        assert!(!any_open(cx), "{path} closed the list");
        assert_eq!(answered(&mut fake, cx, 200), [read_mark(5)], "{path}");
    }
    open_list(cx);
    fake.push(change(listing_meta(&["b"], 1, false), &[], &["a"]));
    test_support::settle(cx);
    assert!(!any_open(cx), "the row's going closed the list");
    assert_eq!(answered(&mut fake, cx, 200), [read_mark(5)]);
}

/// R-0NJM3's old acceptance case: closing a list that showed nothing unread has nothing to mark and sends nothing; the
/// old app skipped it too. Specified: with every entry at or below the read mark, opening and closing the list sends no
/// notification command.
#[gpui::test]
fn closing_a_list_with_nothing_unread_sends_nothing(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(belled(json!([note(3, 60, "old")]), 3)));
    test_support::settle(cx);
    notification_commands(&mut fake);
    open_list(cx);
    test_support::keys(cx, "escape");
    test_support::settle(cx);
    assert!(notification_commands(&mut fake).is_empty());
}

/// The list draws from the store, so a push while it is open shows at once; what the close marks is what the user was
/// shown, never what merely arrived. An entry the store already holds when the list closes, but that no frame has drawn
/// yet, must stay unread, or the user would never learn of it. GPUI's test mode draws a window as soon as a change is
/// applied, so the second half applies the change to the store and closes the list in one update, which no frame
/// interrupts: the list's release, which sends the mark, runs as that update's effects are flushed, ahead of the next
/// frame. Specified: with entry 1 unread, a push adding entry 2 while the list is open draws it, and Escape then marks
/// through 2; after the helm's push of that mark, with the list open again, entry 3 reaching the store and the list
/// closing in the same update sends nothing (the last frame showed nothing above the mark of 2), and the bell then
/// counts one unread. A close that marked through the store's newest entry instead would send a mark through 3.
#[gpui::test]
fn a_push_is_marked_read_only_once_the_list_has_shown_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(belled(json!([note(1, 60, "first")]), 0)));
    test_support::settle(cx);
    notification_commands(&mut fake);
    open_list(cx);
    push_a(
        &mut fake,
        belled(json!([note(2, 30, "second"), note(1, 60, "first")]), 0),
    );
    test_support::settle(cx);
    assert!(
        node(&frame(cx), "notification-entry-2").is_some(),
        "the open list shows the pushed entry"
    );
    test_support::keys(cx, "escape");
    assert_eq!(answered(&mut fake, cx, 200), [read_mark(2)]);
    let two = json!([note(2, 30, "second"), note(1, 60, "first")]);
    push_a(&mut fake, belled(two, 2));
    test_support::settle(cx);
    assert_eq!(
        bell_name(cx).as_deref(),
        Some("Notifications for a: none unread")
    );
    open_list(cx);
    let three = json!([
        note(3, 10, "third"),
        note(2, 30, "second"),
        note(1, 60, "first")
    ]);
    let changes = decode_changes(change(
        listing_meta(&["a", "b"], 2, false),
        &[belled(three, 2)],
        &[],
    ))
    .unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).expect("a UI session");
        store.update(cx, |store, cx| store.apply(&changes, cx));
        let holds_three = store
            .read(cx)
            .collections()
            .get::<SessionRow>("a")
            .is_some_and(|row| row.info.notifications.iter().any(|entry| entry.seq == 3));
        assert!(holds_three, "premise: the store holds entry 3");
        assert!(
            crate::layers::dismiss_top(window, cx),
            "premise: the list was open to close"
        );
    });
    test_support::settle(cx);
    assert!(!any_open(cx), "premise: the list closed");
    assert!(
        notification_commands(&mut fake).is_empty(),
        "the close marks only what a frame showed, and that was already read"
    );
    assert_eq!(
        bell_name(cx).as_deref(),
        Some("Notifications for a: 1 unread")
    );
}

/// R-82DE0: the read mark is best effort, and "a lost mark costs a bell that stays loud until
/// the list is next closed". The old acceptance case had the next close try again. Specified: a mark the helm refuses
/// shows nothing and leaves the bell loud, and the next open and close sends the same mark again.
#[gpui::test]
fn a_refused_read_mark_is_sent_again_on_the_next_close(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(belled(json!([note(1, 60, "retry me")]), 0)));
    test_support::settle(cx);
    notification_commands(&mut fake);
    open_list(cx);
    test_support::keys(cx, "escape");
    assert_eq!(answered(&mut fake, cx, 500), [read_mark(1)]);
    assert_eq!(
        bell_name(cx).as_deref(),
        Some("Notifications for a: 1 unread")
    );
    open_list(cx);
    test_support::keys(cx, "escape");
    assert_eq!(answered(&mut fake, cx, 200), [read_mark(1)]);
}

// ---- Clear all -------------------------------------------------------------------------------------------------------

/// R-MT19N: "A clear button removes all of a session's notifications, and the bell disappears until a new one arrives."
/// Specified: Clear all sends `PUT /api/sessions/a/notifications/cleared` with `{"through": 7}`, the newest entry
/// shown; once the helm pushes the emptied row (with its read mark at 7) and answers, the bell and the list are gone
/// and no read mark follows; a notification pushed after that brings the bell back with one unread.
#[gpui::test]
fn clear_all_removes_the_bell_until_a_new_notification_arrives(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(belled(json!([note(7, 30, "clear me")]), 0)));
    test_support::settle(cx);
    notification_commands(&mut fake);
    open_list(cx);
    test_support::click(cx, CLEAR_ID);
    let sent = notification_commands(&mut fake);
    assert_eq!(sent.len(), 1, "{sent:?}");
    let (id, path, body) = sent[0].clone();
    assert_eq!(
        (path.as_str(), body),
        (
            "/api/sessions/a/notifications/cleared",
            json!({ "through": 7 })
        )
    );
    push_a(&mut fake, belled(json!([]), 7));
    fake.reply(id, 200, None);
    test_support::settle(cx);
    assert!(bell_name(cx).is_none(), "the bell is gone");
    assert!(!any_open(cx), "the list went with it");
    assert!(
        notification_commands(&mut fake).is_empty(),
        "nothing unread is left to mark"
    );
    push_a(&mut fake, belled(json!([note(8, 0, "a new one")]), 7));
    test_support::settle(cx);
    assert_eq!(
        bell_name(cx).as_deref(),
        Some("Notifications for a: 1 unread")
    );
}

/// R-7BYDX: "a failed one surfaces to the row, or the list, like any other operation". A clear that failed silently
/// would read as done. Specified: when the helm refuses the clear with "the session's host is not connected", the list
/// stays open with the bell, and under Clear all it says "Clear notifications: the session's host is not connected".
#[gpui::test]
fn a_refused_clear_says_why_in_the_list(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot(belled(json!([note(7, 30, "keep me")]), 7)));
    test_support::settle(cx);
    notification_commands(&mut fake);
    open_list(cx);
    test_support::click(cx, CLEAR_ID);
    let sent = notification_commands(&mut fake);
    assert_eq!(sent.len(), 1, "{sent:?}");
    fake.reply(
        sent[0].0,
        409,
        Some(json!("the session's host is not connected")),
    );
    test_support::settle(cx);
    assert!(any_open(cx), "the list stays open");
    assert!(bell_name(cx).is_some(), "the bell stays");
    assert_eq!(
        test_support::label(cx, CLEAR_REFUSAL_ID).as_deref(),
        Some("Couldn't clear notifications: the session's host is not connected")
    );
}

// ---- The list through changes underneath ---------------------------------------------------------------------------

/// The bell of row `b`, the row [`an_open_list_follows_its_bell_through_what_changes_underneath`] opens.
const BELL_B: &str = "session-bell-b";

/// Which way a step of [`an_open_list_follows_its_bell_through_what_changes_underneath`] moves b's bell, as the signs of
/// its vertical and horizontal distances: down and right are greater than nothing.
const DOWN: (Ordering, Ordering) = (Ordering::Greater, Ordering::Equal);
const UP: (Ordering, Ordering) = (Ordering::Less, Ordering::Equal);
const LEFT: (Ordering, Ordering) = (Ordering::Equal, Ordering::Less);
const STILL: (Ordering, Ordering) = (Ordering::Equal, Ordering::Equal);

/// What the supervisor writes when a deleted session's checkout could not be archived: d's Delete is answered with it.
const NOT_ARCHIVED: &str = "The managed checkout at /work/d was not archived and stays where it is; Farhelm no \
                            longer manages it.";

/// A stop annotation long enough to wrap a's ended line onto several lines at any sidebar width.
const LONG_ANNOTATION: &str = "stopped with a note long enough that the ended line it sits on cannot hold it, so the \
                               line wraps under itself again and again until every last word of the note has a place";

/// What one step of [`an_open_list_follows_its_bell_through_what_changes_underneath`] does while b's list is open.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// The helm answers d's Delete, held since before the list opened, with [`NOT_ARCHIVED`], which the Delete band
    /// above the rows shows.
    DeleteAnswered,
    /// The test clock moves on this many seconds, through ticks of the ticker's 30-second clock, after which a's and
    /// b's ages read these.
    Clock(u64, &'static str, &'static str),
    /// a pushed with this stop annotation on its ended line.
    Annotation(&'static str),
    /// The helm-wide compact preference pushed as this: the setup for a change compact hides.
    Compact(bool),
    /// The listing in this order, metadata only.
    Order(&'static [&'static str]),
    /// A complete listing without d, the row below b: d's Delete settling.
    WithoutD,
    /// The host registry in the other order. Neither host needs attention, so nothing above the rows changes.
    HostsReversed,
    /// The listing as one the helm's cap cut, whose count turns into a warning on a line of its own above the rows.
    Cut,
    /// The listing as one the helm could not read: the rows stay, under a line that says so.
    Failed,
    /// The listing read again, whole.
    Read,
}

/// `state` as the push that replaces it whole.
fn replacing(state: CollectionState) -> CollectionChanges {
    CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    }
}

/// The host registry's ids in the order the store holds them.
fn registry(cx: &mut VisualTestContext) -> Vec<i64> {
    cx.update(|_, cx| {
        let Some(store) = crate::session::current_store(cx) else {
            return Vec::new();
        };
        let hosts = store.read(cx).collections().ordered::<HostView>();
        hosts.iter().map(|host| host.id).collect()
    })
}

/// The words painted inside what was drawn under `id` in a fresh frame: a row's age, here.
fn painted_inside(cx: &mut VisualTestContext, id: &str) -> Vec<String> {
    let nodes = frame(cx);
    let Some(area) = node(&nodes, id).map(|drawn| drawn.bounds) else {
        return Vec::new();
    };
    nodes
        .iter()
        .flat_map(|drawn| drawn.texts.iter())
        .filter(|text| area.contains(&text.bounds.center()))
        .map(|text| text.text.to_string())
        .collect()
}

/// R-ZQ9X6: "when the session list shifts or reorders, a focused row or a menu opened from its ⋯ button (or
/// Shift+F10) moves with its session" (the bell's list opens from its button), and "Nothing closes a dialog, menu,
/// popup list or confirmation that it did not open". The old app
/// closed a row's open notification list whenever something moved its bell (the bell cases of
/// `popover-movement.spec.ts`, `popover-header-movement.spec.ts`, `popover-host-movement.spec.ts` and
/// `popover-width-movement.spec.ts` at reference commit `24bc0580`, superseded by that rule), because its measured place
/// went stale. Here the list is a popover anchored to the bell, and this pins that it stays open and moves with the bell
/// through every kind of change those cases made: content above the rows growing, a row above rewrapping, compact rows,
/// a reorder that puts the row at another index of the virtualized list, a change that moves nothing, and the bell
/// sliding sideways as its own age widens. The list is opened by its keys with the pointer off the rows, so no order
/// hold freezes a reorder; an open list keeps no hold (a recorded deviation in the sidebar parity file).
///
/// Specified: with a (open, ended), b (whose bell has one unread entry), c and d (ended) listed, d's Delete sent and
/// unanswered, and b's list opened by Enter on its bell, each step of the table leaves the list open with focus inside
/// it, and moves it by as much as b's bell, which moves the way the table says: down for the Delete band, a's ended
/// line rewrapping, b moving down the order, and the cut or failed listing's line; up when b moves back up, when such
/// a line goes, and when compact goes on; left as b's own age widens; nowhere for anything else.
#[gpui::test]
fn an_open_list_follows_its_bell_through_what_changes_underneath(cx: &mut TestAppContext) {
    // Idle, so no status dot pulses through the clock steps, and seen when last active 9m45s and 9m15s before the
    // clock's start: its first tick turns a's age to 10m, its second b's.
    let idle = json!({"state": "idle"});
    let a = ended("a")
        .annotation("short")
        .activity(TEST_NOW - 585)
        .seen(Some(TEST_NOW - 585));
    let b = session("b")
        .status(idle.clone())
        .activity(TEST_NOW - 555)
        .seen(Some(TEST_NOW - 555))
        .notifications(json!([note(1, 60, "one")]), 0);
    let rows = [
        (a.clone(), 0),
        (b, 0),
        (session("c").status(idle), 0),
        (ended("d"), 0),
    ];
    let mut state = menu_tests::snapshot(&rows, false);
    state.push(hosts(&[
        host(2, "ssh", connected()),
        host(3, "ssh", connected()),
    ]));
    let (mut fake, cx) = open_main(cx, state);
    // Tall enough that the list never meets the window's bottom edge, which would hold it there rather than beside b.
    cx.simulate_resize(size(px(900.), px(1100.)));
    test_support::settle(cx);
    for command in fake.commands() {
        fake.reply(command.id, 200, None);
    }
    // An ended session with no tabs deletes from its menu without asking; its answer waits for the first step.
    test_support::click(cx, "session-menu-d");
    test_support::click(cx, "session-menu-delete");
    let mut deletes = Vec::new();
    for command in fake.commands() {
        if command.method == Method::Delete {
            deletes.push(command.id);
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    let [delete] = deletes[..] else {
        panic!("the premise: d's Delete was sent once: {deletes:?}");
    };
    // The click and Escape leave focus on b's bell; moving the pointer to the window's far corner lets go of the hold
    // the click took, and Enter opens the list.
    test_support::click(cx, BELL_B);
    test_support::keys(cx, "escape");
    cx.simulate_mouse_move(point(px(890.), px(1090.)), None, Modifiers::none());
    test_support::settle(cx);
    test_support::keys(cx, "enter");
    let (bell, list) = (
        test_support::bounds(cx, BELL_B),
        test_support::bounds(cx, LIST_ID),
    );
    assert!(
        list.left() > bell.right() && (list.top() - bell.top()).abs() < px(8.),
        "the premise: the list opened beside the bell, at {list:?} for the bell at {bell:?}"
    );

    let mut order: &[&str] = &["a", "b", "c", "d"];
    for (change_made, moves) in [
        (Step::DeleteAnswered, DOWN),
        (Step::Clock(30, "10m", "9m"), STILL),
        (Step::Clock(30, "10m", "10m"), LEFT),
        (Step::Clock(60, "11m", "11m"), STILL),
        (Step::Annotation(LONG_ANNOTATION), DOWN),
        (Step::Order(&["a", "c", "b", "d"]), DOWN),
        (Step::Order(&["c", "a", "b", "d"]), STILL),
        (Step::Order(&["a", "b", "c", "d"]), UP),
        (Step::WithoutD, STILL),
        (Step::HostsReversed, STILL),
        (Step::Cut, DOWN),
        (Step::Read, UP),
        (Step::Failed, DOWN),
        (Step::Read, UP),
        (Step::Compact(true), UP),
        (Step::Annotation("short"), STILL),
    ] {
        let step = format!("{change_made:?}");
        let (bell, list) = (
            test_support::bounds(cx, BELL_B),
            test_support::bounds(cx, LIST_ID),
        );
        let three = listing_meta(&["a", "b", "c"], 3, false);
        match change_made {
            Step::DeleteAnswered => {
                fake.reply(delete, 200, Some(json!({ "notice": NOT_ARCHIVED })));
            }
            Step::Clock(seconds, _, _) => test_support::advance(cx, Duration::from_secs(seconds)),
            Step::Annotation(annotation) => fake.push(change(
                listing_meta(order, order.len() as u64, false),
                &[a.clone().annotation(annotation)],
                &[],
            )),
            Step::Compact(on) => fake.push(replacing(preferences_state(Preferences {
                compact: Some(on),
                visit_history: vec!["a".into()],
                welcome_seen: Some(true),
                ..Preferences::default()
            }))),
            Step::Order(next) => {
                order = next;
                fake.push(change(listing_meta(next, 4, false), &[], &[]));
            }
            Step::WithoutD => {
                order = &["a", "b", "c"];
                fake.push(change(three, &[], &["d"]));
            }
            Step::HostsReversed => fake.push(replacing(hosts(&[
                host(3, "ssh", connected()),
                host(2, "ssh", connected()),
            ]))),
            Step::Cut => fake.push(change(listing_meta(order, 10, true), &[], &[])),
            Step::Failed => {
                let mut failed = three;
                failed.availability = Availability::Unavailable {
                    error: "down".into(),
                };
                fake.push(change(failed, &[], &[]));
            }
            Step::Read => fake.push(change(three, &[], &[])),
        }
        test_support::settle(cx);
        assert_eq!(row_order(&frame(cx)), order, "{step}: the premise: no hold");
        match change_made {
            Step::DeleteAnswered => assert!(
                drawn(cx, "session-delete-notice"),
                "{step}: the premise: the band shows"
            ),
            Step::Clock(_, a_age, b_age) => assert_eq!(
                (
                    painted_inside(cx, "session-row-a-age"),
                    painted_inside(cx, "session-row-b-age")
                ),
                (vec![a_age.to_owned()], vec![b_age.to_owned()]),
                "{step}: the premise: the ages a and b read"
            ),
            Step::HostsReversed => assert_eq!(registry(cx), [3, 2], "{step}: the premise"),
            _ => {}
        }
        let cut = label_of(cx, COUNT_ID).is_some_and(|count| count.contains("list truncated"));
        assert_eq!(
            cut,
            matches!(change_made, Step::Cut),
            "{step}: the premise: the cut warning shows over the cut listing alone"
        );
        assert_eq!(
            label_of(cx, "session-list-error").is_some(),
            matches!(change_made, Step::Failed),
            "{step}: the premise: the failure line shows over the failed listing alone"
        );

        assert!(drawn(cx, LIST_ID), "{step}: b's list is still open");
        assert!(focus_in_list(cx), "{step}: focus is still in the list");
        let now = test_support::bounds(cx, BELL_B);
        let moved = now.origin - bell.origin;
        let followed = test_support::bounds(cx, LIST_ID).origin - list.origin;
        assert!(
            (followed.x - moved.x).abs() < px(1.) && (followed.y - moved.y).abs() < px(1.),
            "{step}: the list moved {followed:?} with its bell's {moved:?}"
        );
        // Rounded to a whole pixel, so layout rounding does not read as a move.
        let went = (
            moved.y.round().partial_cmp(&px(0.)),
            moved.x.round().partial_cmp(&px(0.)),
        );
        assert_eq!(
            went,
            (Some(moves.0), Some(moves.1)),
            "{step}: b's bell moved {moved:?}"
        );
    }
}

/// Why this matters: entries need not hold a link, so in a short window the last ones could be reached only with a
/// pointer (R-W4PPP, R-A06TZ), also on a Mac, where plain Tab passes over buttons.
///
/// Specified, with Tab reaching every control and then only text fields: more entries than a short window fits, none
/// with a link. Tab from the opened list reaches a region named "Notification list"; End brings the oldest entry into
/// view, and Page Up scrolls back from there.
#[gpui::test]
fn the_keyboard_scrolls_entries_that_hold_no_control(cx: &mut TestAppContext) {
    let entries: Vec<Value> = (1..=10)
        .map(|seq| {
            note(
                seq,
                60,
                &format!("entry {seq}. {}", "Some more words. ".repeat(12)),
            )
        })
        .collect();
    let (_fake, cx) = open_main(cx, snapshot(belled(json!(entries), 0)));
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    test_support::settle(cx);
    for reach in [TabReach::EveryControl, TabReach::TextFieldsAndPopups] {
        cx.update(|_, cx| crate::focus::follow_tab_reach(Rc::new(move || reach), cx));
        open_list(cx);
        test_support::entries_scroll_by_keyboard(cx, "notification-entries");
        test_support::keys(cx, "escape");
        assert!(!any_open(cx));
    }
}
